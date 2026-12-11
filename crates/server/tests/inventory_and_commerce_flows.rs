// SPDX-License-Identifier: AGPL-3.0-only
//! Port of Python `test_inventory_flow.py`, `test_bag_flow.py`, `test_cash_shop_flow.py`,
//! `test_stall_flow.py`, and `test_trade_flow.py`.

mod common;
use common::*;

use darkblood_database::ItemRecord;
use darkblood_protocol::messages::{commerce, inventory};
use darkblood_server::handlers::commerce::cash_shop::OPCODE_STEAM_FINALIZE_BUY_REQ;

#[tokio::test]
async fn drag_merges_stacks_partial_delete_and_full_delete_clears_quickslots() {
    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "InvAcc", "InvHero", 0).await;

    // Seed two stacks of a stackable potion in bag 3 (slots 0 and 1)
    let (uid_a, uid_b) = {
        let mut ch = srv.state.db.get_character(cid).unwrap().unwrap();
        let ua = ch.alloc_item_uid();
        let ub = ch.alloc_item_uid();
        ch.items.push(ItemRecord {
            uid: ua,
            code: "Ipotion0001".to_owned(),
            container: 3,
            slot: 0,
            count: 3,
            durability: Some(100.0),
            upgrade: 0xffff,
            quality: 0,
            rand_attrs: Vec::new(),
            mark: None,
            dyes: None,
        });
        ch.items.push(ItemRecord {
            uid: ub,
            code: "Ipotion0001".to_owned(),
            container: 3,
            slot: 1,
            count: 4,
            durability: Some(100.0),
            upgrade: 0xffff,
            quality: 0,
            rand_attrs: Vec::new(),
            mark: None,
            dyes: None,
        });
        srv.state.db.save_character(&ch).unwrap();
        (ua, ub)
    };

    // Drag stack A onto stack B -> merges to count 7 in slot 1, slot 0 vacated
    let drag = inventory::DragItemReq {
        item_uid: uid_a,
        to_container: 3,
        to_slot: 1,
    };
    c.send_event(inventory::DragItemReq::OPCODE, &drag.to_bytes(), 10)
        .await
        .unwrap();
    let drag_ack = inventory::DragItemAck::from_bytes(
        &c.recv_opcode(inventory::DragItemAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(drag_ack.result, 0);
    let ch = srv.state.db.get_character(cid).unwrap().unwrap();
    let merged = ch.items.iter().find(|i| i.uid == uid_b).unwrap();
    assert_eq!(merged.count, 7);
    assert!(ch.items.iter().all(|i| i.uid != uid_a));

    // Bind uid_b to quickslot 0
    let qs = inventory::AssignQuickslotReq {
        slot_type: 0,
        slot_num: 0,
        ref_id: 1,
        ref_uid: uid_b,
        ..Default::default()
    };
    c.send_event(inventory::AssignQuickslotReq::OPCODE, &qs.to_bytes(), 11)
        .await
        .unwrap();
    c.recv_opcode(inventory::AssignQuickslotAck::OPCODE)
        .await
        .unwrap();

    // Partial delete of 2 units leaves 5 units and keeps quickslot bound
    let pdel = inventory::DeleteItemReq {
        item_uid: uid_b,
        amount: 2,
        ..Default::default()
    };
    c.send_event(inventory::DeleteItemReq::OPCODE, &pdel.to_bytes(), 12)
        .await
        .unwrap();
    let pdel_ack = inventory::DeleteItemAck::from_bytes(
        &c.recv_opcode(inventory::DeleteItemAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(pdel_ack.del_amount, 2);
    c.recv_opcode(inventory::DragItemAck::OPCODE).await.unwrap();
    let ch = srv.state.db.get_character(cid).unwrap().unwrap();
    assert_eq!(ch.items.iter().find(|i| i.uid == uid_b).unwrap().count, 5);
    assert_eq!(ch.quickslots.len(), 1);

    // Full delete removes stack and clears UID-bound quickslot
    let fdel = inventory::DeleteItemReq {
        item_uid: uid_b,
        amount: 5,
        ..Default::default()
    };
    c.send_event(inventory::DeleteItemReq::OPCODE, &fdel.to_bytes(), 13)
        .await
        .unwrap();
    c.recv_opcode(inventory::DeleteItemAck::OPCODE)
        .await
        .unwrap();
    let qs_clear = inventory::AssignQuickslotAck::from_bytes(
        &c.recv_opcode(inventory::AssignQuickslotAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(qs_clear.ref_uid, -1);
    c.recv_opcode(inventory::DragItemAck::OPCODE).await.unwrap();
}

#[tokio::test]
async fn sell_item_populates_repurchase_and_bundle_sale_toggle_persists() {
    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "ShopAcc", "ShopHero", 0).await;

    let item_uid = {
        let mut ch = srv.state.db.get_character(cid).unwrap().unwrap();
        let uid = ch.alloc_item_uid();
        ch.items.push(ItemRecord {
            uid,
            code: "Ipotion0001".to_owned(),
            container: 3,
            slot: 0,
            count: 2,
            durability: Some(100.0),
            upgrade: 0xffff,
            quality: 0,
            rand_attrs: Vec::new(),
            mark: None,
            dyes: None,
        });
        srv.state.db.save_character(&ch).unwrap();
        uid
    };

    // Toggle Allow for Bundle Sale (2592 -> 2593)
    let toggle = inventory::BagChangeSellEnableReq {
        bag_id: 3,
        enabled: false,
    };
    c.send_event(
        inventory::BagChangeSellEnableReq::OPCODE,
        &toggle.to_bytes(),
        20,
    )
    .await
    .unwrap();
    let toggle_ack = inventory::BagChangeSellEnableAck::from_bytes(
        &c.recv_opcode(inventory::BagChangeSellEnableAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(toggle_ack.result, 0);
    assert!(!toggle_ack.enabled);
    let ch = srv.state.db.get_character(cid).unwrap().unwrap();
    assert!(!ch.bags.iter().find(|b| b.bag_id == 3).unwrap().sell_enabled);

    // Sell item (2069 -> 2070) populates repurchase_item and clears slot
    let sell = commerce::SellItemReq {
        item_uid,
        count: 2,
        ..Default::default()
    };
    c.send_event(commerce::SellItemReq::OPCODE, &sell.to_bytes(), 21)
        .await
        .unwrap();
    let sell_ack = commerce::SellItemAck::from_bytes(
        &c.recv_opcode(commerce::SellItemAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(sell_ack.result, 0);
    assert_eq!(sell_ack.repurchase_item.uid, item_uid);
    assert_eq!(sell_ack.repurchase_item.count, 2);
}

#[tokio::test]
async fn cash_shop_buy_and_open_random_box() {
    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "CashAcc", "CashHero", 0).await;

    // 2712 SteamInitBuyItemNot -> 2713 finalize
    if let Some((&prod_id, _)) = srv.state.game_data.economy.cash_shop.iter().next() {
        let prod_u32 = prod_id as u32;
        let init = commerce::SteamInitBuyItemNot {
            product_ids: vec![prod_u32],
            ..Default::default()
        };
        c.send_event(commerce::SteamInitBuyItemNot::OPCODE, &init.to_bytes(), 30)
            .await
            .unwrap();
        c.send_event(OPCODE_STEAM_FINALIZE_BUY_REQ, &[], 31)
            .await
            .unwrap();
        let fin = commerce::SteamFinalizeBuyItemAck::from_bytes(
            &c.recv_opcode(commerce::SteamFinalizeBuyItemAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert_eq!(fin.result, 0);
        assert!(fin.cash_items.contains(&prod_u32));
    }

    // Open a Random Box item (IRanCashbod1) via 2038 UseItemReq -> 2039 + RandomboxResultItemNot
    if srv
        .state
        .game_data
        .economy
        .cash_items
        .contains_key("IRanCashbod1")
    {
        let box_uid = {
            let mut ch = srv.state.db.get_character(cid).unwrap().unwrap();
            let uid = ch.alloc_item_uid();
            ch.items.push(ItemRecord {
                uid,
                code: "IRanCashbod1".to_owned(),
                container: 3,
                slot: 0,
                count: 1,
                durability: Some(100.0),
                upgrade: 0xffff,
                quality: 0,
                rand_attrs: Vec::new(),
                mark: None,
                dyes: None,
            });
            srv.state.db.save_character(&ch).unwrap();
            uid
        };
        let use_req = inventory::UseItemReq {
            item_uid: box_uid,
            ..Default::default()
        };
        c.send_event(inventory::UseItemReq::OPCODE, &use_req.to_bytes(), 32)
            .await
            .unwrap();
        let use_ack = inventory::UseItemAck::from_bytes(
            &c.recv_opcode(inventory::UseItemAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert_eq!(use_ack.result, 0);
        let rb_not = inventory::RandomboxResultItemNot::from_bytes(
            &c.recv_opcode(inventory::RandomboxResultItemNot::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert!(rb_not.item_code != 0);
        assert!(rb_not.count >= 1);
    }
}

#[tokio::test]
async fn mount_dye_is_stored_on_the_riding_and_pushed_to_the_client() {
    use darkblood_database::RidingRecord;
    use darkblood_protocol::hashing::jhash;
    use darkblood_protocol::messages::pets;

    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "DyeAcc", "DyeHero", 0).await;
    let ride = "ridecall24";
    let dye_uid = {
        let mut ch = srv.state.db.get_character(cid).unwrap().unwrap();
        let uid = ch.alloc_item_uid();
        ch.items.push(ItemRecord {
            uid,
            code: "IdyeV1Cash29".to_owned(),
            container: 3,
            slot: 0,
            count: 1,
            durability: None,
            upgrade: 0xffff,
            quality: 0,
            rand_attrs: Vec::new(),
            mark: None,
            dyes: None,
        });
        ch.ridings.insert(ride.to_owned(), RidingRecord::default());
        ch.ridings
            .insert("ridecall14".to_owned(), RidingRecord::default());
        srv.state.db.save_character(&ch).unwrap();
        uid
    };

    // The coloring page sends the riding id (sign-extended hash) as the target.
    let req = inventory::UseDyeingItemReq {
        dye_uid,
        target_uid: i64::from(jhash(ride) as i32),
        dye: inventory::DyeInfo {
            part: 1,
            effect: -1,
            color: 0xFF94_5A4C,
        },
        flag: false,
    };
    c.send_event(inventory::UseDyeingItemReq::OPCODE, &req.to_bytes(), 10)
        .await
        .unwrap();
    let list = pets::RidingChangeListNot::from_bytes(
        &c.recv_opcode(pets::RidingChangeListNot::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    let info = &list.ridings[&jhash(ride)];
    assert_eq!(info.dye_colors.len(), 1);
    assert_eq!(&info.dye_colors[0][..2], &1u16.to_le_bytes());
    assert_eq!(&info.dye_colors[0][2..6], &0xFF94_5A4Cu32.to_le_bytes());
    assert!(list.ridings[&jhash("ridecall14")].dye_colors.is_empty());
    let ack = inventory::UseDyeingItemAck::from_bytes(
        &c.recv_opcode(inventory::UseDyeingItemAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);

    let ch = srv.state.db.get_character(cid).unwrap().unwrap();
    assert_eq!(ch.ridings[ride].dye_colors.len(), 1);
    assert!(ch.items.iter().all(|i| i.uid != dye_uid));
}
