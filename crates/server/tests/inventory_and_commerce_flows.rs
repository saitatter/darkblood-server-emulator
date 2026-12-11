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
            magic_slots: None,
            enchants: Vec::new(),
            zams: Vec::new(),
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
            magic_slots: None,
            enchants: Vec::new(),
            zams: Vec::new(),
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
            magic_slots: None,
            enchants: Vec::new(),
            zams: Vec::new(),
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
                magic_slots: None,
                enchants: Vec::new(),
                zams: Vec::new(),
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
            magic_slots: None,
            enchants: Vec::new(),
            zams: Vec::new(),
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

#[tokio::test]
async fn costume_gems_and_magic_enchants_fill_item_sockets() {
    use darkblood_protocol::hashing::jhash;

    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "GemAcc", "GemHero", 5).await;
    let seed = |ch: &mut darkblood_database::CharacterRecord, code: &str, slot: u8| {
        let uid = ch.alloc_item_uid();
        ch.items.push(ItemRecord::new(uid, code, 3, slot, 1));
        uid
    };
    let (costume, gem, weapon, stone) = {
        let mut ch = srv.state.db.get_character(cid).unwrap().unwrap();
        let ids = (
            seed(&mut ch, "CbelF1N1164", 10),
            seed(&mut ch, "CmagbelCash12", 11),
            seed(&mut ch, "WTof1N", 12),
            seed(&mut ch, "Imag0M433", 13),
        );
        ch.gold = 100_000;
        srv.state.db.save_character(&ch).unwrap();
        ids
    };

    // Costume: ZamSlotNum 3 sockets; the gem fills one.
    let req = inventory::AvatarZamInsertReq {
        avatar_item_uid: costume,
        zam_item_uid: gem,
        ..Default::default()
    };
    c.send_event(inventory::AvatarZamInsertReq::OPCODE, &req.to_bytes(), 10)
        .await
        .unwrap();
    let ack = inventory::AvatarZamInsertAck::from_bytes(
        &c.recv_opcode(inventory::AvatarZamInsertAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    let wire = ack.updated_items.iter().find(|i| i.uid == costume).unwrap();
    assert_eq!(wire.magic_slots, 3);
    assert_eq!(wire.avatar_zams, vec![jhash("CmagbelCash12")]);

    // Weapon: two default enchant slots; the magic stone fills one for its price.
    let req = inventory::MagicEnchantEnchantReq {
        item_uid: weapon,
        catalyst_uid: stone,
        ..Default::default()
    };
    c.send_event(
        inventory::MagicEnchantEnchantReq::OPCODE,
        &req.to_bytes(),
        11,
    )
    .await
    .unwrap();
    let ack = inventory::MagicEnchantEnchantAck::from_bytes(
        &c.recv_opcode(inventory::MagicEnchantEnchantAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    assert_eq!(ack.gold, 100_000 - 24_000);
    let wire = ack.items.iter().find(|i| i.uid == weapon).unwrap();
    assert_eq!(wire.magic_slots, 2);
    assert_eq!(wire.magic_opts.len(), 1);
    let (id, value) = wire.magic_opts[0];
    assert_eq!(id, jhash("MEA20S0A263"));
    assert!((1.2..=1.8).contains(&value));

    let req = inventory::MagicEnchantEraseOptionReq {
        item_uid: weapon,
        enchant_id: id as i32,
        ..Default::default()
    };
    c.send_event(
        inventory::MagicEnchantEraseOptionReq::OPCODE,
        &req.to_bytes(),
        12,
    )
    .await
    .unwrap();
    let ack = inventory::MagicEnchantEraseOptionAck::from_bytes(
        &c.recv_opcode(inventory::MagicEnchantEraseOptionAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    assert_eq!(ack.gold, 100_000 - 24_000 - 4_800);

    let ch = srv.state.db.get_character(cid).unwrap().unwrap();
    assert!(ch.items.iter().all(|i| i.uid != gem && i.uid != stone));
    let costume = ch.items.iter().find(|i| i.uid == costume).unwrap();
    assert_eq!(costume.zams.len(), 1);
    assert!(
        ch.items
            .iter()
            .find(|i| i.uid == weapon)
            .unwrap()
            .enchants
            .is_empty()
    );
}
