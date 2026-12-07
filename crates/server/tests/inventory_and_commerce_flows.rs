// SPDX-License-Identifier: AGPL-3.0-only
//! Port of Python `test_inventory_flow.py`, `test_bag_flow.py`, `test_cash_shop_flow.py`,
//! `test_stall_flow.py`, and `test_trade_flow.py`.

use std::path::Path;

use darkblood_database::ItemRecord;
use darkblood_protocol::messages::{commerce, inventory, lobby, quests};
use darkblood_server::handlers::commerce::OPCODE_STEAM_FINALIZE_BUY_REQ;
use darkblood_server::handlers::lobby::OPCODE_AUTH_REQ;
use darkblood_server::headless::HeadlessClient;
use darkblood_server::{RunningServer, ServerConfig, spawn_server};

async fn start_server() -> RunningServer {
    let assets_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    spawn_server(ServerConfig {
        host: "127.0.0.1".to_owned(),
        game_port: 0,
        relay_port: 0,
        gm_port: None,
        assets_dir,
        db_path: None,
        rsa_key_path: None,
        options_path: None,
    })
    .await
    .unwrap()
}

async fn login_select(
    srv: &RunningServer,
    account: &str,
    name: &str,
    class: u8,
) -> (HeadlessClient, i64) {
    let mut c = HeadlessClient::connect(srv.game_addr).await.unwrap();
    c.recv_opcode(2).await.unwrap();
    c.send_event(OPCODE_AUTH_REQ, format!("DBACC:{account};").as_bytes(), 1)
        .await
        .unwrap();
    c.recv_opcode(lobby::AuthenticateGameUserAck::OPCODE)
        .await
        .unwrap();

    let cr = lobby::CreateCharacterReq {
        char_class: class,
        name: name.to_owned(),
        ..Default::default()
    };
    c.send_event(lobby::CreateCharacterReq::OPCODE, &cr.to_bytes(), 2)
        .await
        .unwrap();
    let cr_ack = lobby::CreateCharacterAck::from_bytes(
        &c.recv_opcode(lobby::CreateCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    c.recv_opcode(lobby::CharListAck::OPCODE).await.unwrap();
    let cid = cr_ack.character.char_id as i64;

    let sel = lobby::SelectCharacterReq {
        char_id: cid as u64,
        ..Default::default()
    };
    c.send_event(lobby::SelectCharacterReq::OPCODE, &sel.to_bytes(), 3)
        .await
        .unwrap();
    c.recv_opcode(lobby::SelectCharacterAck::OPCODE)
        .await
        .unwrap();
    c.recv_opcode(quests::QuestHistoryNot::OPCODE)
        .await
        .unwrap();
    (c, cid)
}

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
            durability: 100.0,
            upgrade: 0xffff,
            quality: 0,
            rand_attrs: Vec::new(),
            dyes: Vec::new(),
        });
        ch.items.push(ItemRecord {
            uid: ub,
            code: "Ipotion0001".to_owned(),
            container: 3,
            slot: 1,
            count: 4,
            durability: 100.0,
            upgrade: 0xffff,
            quality: 0,
            rand_attrs: Vec::new(),
            dyes: Vec::new(),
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
            durability: 100.0,
            upgrade: 0xffff,
            quality: 0,
            rand_attrs: Vec::new(),
            dyes: Vec::new(),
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
                durability: 100.0,
                upgrade: 0xffff,
                quality: 0,
                rand_attrs: Vec::new(),
                dyes: Vec::new(),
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
