// SPDX-License-Identifier: AGPL-3.0-only
//! Port of Python `test_lobby_flow.py`, `test_character_defaults.py`, `test_character_store.py`,
//! `test_select_char_from_world.py`, `test_tutorial_flow.py`, `test_world_flow.py`,
//! `test_two_clients.py`, and `test_world_sessions.py`.

use std::path::Path;

use darkblood_database::{CharacterAppearance, CharacterRecord, Database};
use darkblood_protocol::messages::{lobby, quests};
use darkblood_protocol::types::{EQUIPPED_CONTAINER, layer_net_id};
use darkblood_server::handlers::lobby::{
    OPCODE_AUTH_REQ, OPCODE_CHANNEL_LIST_REQ, OPCODE_CHAR_LIST_REQ, OPCODE_DB_LIST_REQ,
    OPCODE_SERVER_LIST_REQ, OPCODE_UNDELETE_CHAR_REQ,
};
use darkblood_server::handlers::square::{
    OPCODE_BACK_TO_SQUARE_REQ, OPCODE_JOIN_LAYER_ACK, OPCODE_LEAVE_LAYER_REQ,
    OPCODE_LEAVE_SQUARE_REQ,
};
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

async fn connect_and_auth(srv: &RunningServer, account: &str) -> HeadlessClient {
    let mut c = HeadlessClient::connect(srv.game_addr).await.unwrap();
    c.recv_opcode(2).await.unwrap();
    let ticket = format!("DBACC:{account};");
    c.send_event(OPCODE_AUTH_REQ, ticket.as_bytes(), 1)
        .await
        .unwrap();
    let ack = lobby::AuthenticateGameUserAck::from_bytes(
        &c.recv_opcode(lobby::AuthenticateGameUserAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    assert_eq!(ack.account, account);
    assert_eq!(ack.account_id, 0);
    c
}

#[tokio::test]
async fn lobby_full_flow_pending_delete_undelete_and_expiry_purge() {
    let srv = start_server().await;
    let mut c = connect_and_auth(&srv, "OfflinePlayer").await;

    // 2402 -> 2403, 2001 -> 2002, 2021 -> 2022, 5028 -> 5029 + 5134, 2008 -> 2009
    c.send_event(OPCODE_DB_LIST_REQ, &[], 10).await.unwrap();
    let db_ack =
        lobby::DbListAck::from_bytes(&c.recv_opcode(lobby::DbListAck::OPCODE).await.unwrap().body)
            .unwrap();
    assert_eq!(db_ack.result, 0);
    assert_eq!(db_ack.servers.get(&1).unwrap().name, "Offline");

    c.send_event(OPCODE_SERVER_LIST_REQ, &[], 11).await.unwrap();
    assert_eq!(
        lobby::KnockSquareListAck::from_bytes(
            &c.recv_opcode(lobby::KnockSquareListAck::OPCODE)
                .await
                .unwrap()
                .body
        )
        .unwrap()
        .result,
        0
    );

    c.send_event(OPCODE_CHANNEL_LIST_REQ, &[], 12)
        .await
        .unwrap();
    let sq_ack = lobby::SquareListAck::from_bytes(
        &c.recv_opcode(lobby::SquareListAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(sq_ack.result, 0);
    assert_eq!(sq_ack.squares.len(), 1);

    let join_sq = lobby::JoinSquareReq {
        square_id: 1,
        ..Default::default()
    };
    c.send_event(lobby::JoinSquareReq::OPCODE, &join_sq.to_bytes(), 13)
        .await
        .unwrap();
    assert_eq!(
        lobby::JoinSquareAck::from_bytes(
            &c.recv_opcode(lobby::JoinSquareAck::OPCODE)
                .await
                .unwrap()
                .body
        )
        .unwrap()
        .result,
        0
    );
    c.recv_opcode(lobby::RelayAddressNot::OPCODE).await.unwrap();

    c.send_event(OPCODE_CHAR_LIST_REQ, &[], 14).await.unwrap();
    let empty_list = lobby::CharListAck::from_bytes(
        &c.recv_opcode(lobby::CharListAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(empty_list.result, 0);
    assert!(empty_list.characters.is_empty());

    // Create character with distinct sliders, face, hair, and extra byte
    let create = lobby::CreateCharacterReq {
        char_class: 1,
        name: "LobbyWarrior".to_owned(),
        face: 0x1122_3344,
        hair: 0x5566_7788,
        body_sliders: [11, 22, 33, 44, 55],
        extra: 7,
        ..Default::default()
    };
    c.send_event(lobby::CreateCharacterReq::OPCODE, &create.to_bytes(), 42)
        .await
        .unwrap();
    let ev2013 = c
        .recv_opcode(lobby::CreateCharacterAck::OPCODE)
        .await
        .unwrap();
    assert_eq!(ev2013.correlation, 42);
    let ack2013 = lobby::CreateCharacterAck::from_bytes(&ev2013.body).unwrap();
    assert_eq!(ack2013.result, 0);
    let char_id = ack2013.character.char_id as i64;
    assert_eq!(ack2013.character.name, "LobbyWarrior");
    assert_eq!(ack2013.character.level, 1);
    assert_eq!(ack2013.character.char_class, 1);
    assert_eq!(ack2013.character.face, 0x1122_3344);
    assert_eq!(ack2013.character.hair, 0x5566_7788);
    assert_eq!(ack2013.character.body_sliders, vec![11, 22, 33, 44, 55]);
    assert_eq!(ack2013.character.join_layer_net_id, layer_net_id("Act1", 0));

    // Unsolicited 2009 with matching correlation delivers worn gear preview
    let ev2009 = c.recv_opcode(lobby::CharListAck::OPCODE).await.unwrap();
    assert_eq!(ev2009.correlation, 42);
    let preview = lobby::CharListAck::from_bytes(&ev2009.body).unwrap();
    assert_eq!(preview.characters.len(), 1);
    assert!(!preview.worn_items.is_empty());
    assert!(preview.worn_items.iter().all(|i| i.owner == char_id));

    // Daily rebirth coin reset on 2006 SelectCharacterReq
    {
        let mut ch = srv.state.db.get_character(char_id).unwrap().unwrap();
        ch.daily_rebirth_day = "2000-01-01".to_owned();
        ch.daily_rebirth_recv = 3;
        ch.rebirth_coins = 1;
        srv.state.db.save_character(&ch).unwrap();
    }
    let sel = lobby::SelectCharacterReq {
        char_id: char_id as u64,
        ..Default::default()
    };
    c.send_event(lobby::SelectCharacterReq::OPCODE, &sel.to_bytes(), 43)
        .await
        .unwrap();
    let ack2007 = lobby::SelectCharacterAck::from_bytes(
        &c.recv_opcode(lobby::SelectCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack2007.result, 0);
    assert_eq!(ack2007.character.rebirth_coins, 1);
    assert_eq!(ack2007.character.daily_rebirth_recv, 0);
    assert_eq!(ack2007.character.roulette_points, 100.0);
    assert_eq!(ack2007.citadel_play_count, 3);
    c.recv_opcode(quests::QuestHistoryNot::OPCODE)
        .await
        .unwrap();

    // Pending deletion (2014 -> 2015) holds character for 48h
    let del = lobby::DeleteCharacterReq {
        char_uid: char_id,
        ..Default::default()
    };
    c.send_event(lobby::DeleteCharacterReq::OPCODE, &del.to_bytes(), 44)
        .await
        .unwrap();
    let ack2015 = lobby::DeleteCharacterAck::from_bytes(
        &c.recv_opcode(lobby::DeleteCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack2015.result, 0);
    assert_eq!(ack2015.char_uid, char_id);
    assert!((2 * 86400 - 10..=2 * 86400).contains(&ack2015.complete_time));

    // Undelete (2246 -> 2247) clears pending deletion
    c.send_event(OPCODE_UNDELETE_CHAR_REQ, &del.to_bytes(), 45)
        .await
        .unwrap();
    let ack2247 = lobby::UndeleteCharacterAck::from_bytes(
        &c.recv_opcode(lobby::UndeleteCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack2247.result, 0);
    assert_eq!(ack2247.char_uid, char_id);
    assert!(
        srv.state
            .db
            .get_character(char_id)
            .unwrap()
            .unwrap()
            .delete_time
            .is_none()
    );

    // Expired pending deletion is purged on 2008 CharListReq
    {
        let mut ch = srv.state.db.get_character(char_id).unwrap().unwrap();
        ch.delete_time = Some(1); // long expired
        srv.state.db.save_character(&ch).unwrap();
    }
    c.send_event(OPCODE_CHAR_LIST_REQ, &[], 46).await.unwrap();
    let purged = lobby::CharListAck::from_bytes(
        &c.recv_opcode(lobby::CharListAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert!(purged.characters.is_empty());
    assert!(srv.state.db.get_character(char_id).unwrap().is_none());
}

#[tokio::test]
async fn saved_knight_without_appearance_gets_fallback_in_lobby_and_town() {
    let srv = start_server().await;
    let mut ch = srv
        .state
        .db
        .create_character(
            "OfflinePlayer",
            "LegacyKnight",
            0x11,
            CharacterAppearance::default(),
            Some(&srv.state.game_data),
        )
        .unwrap();
    ch.appearance.face = 0;
    ch.appearance.hair = 0;
    srv.state.db.save_character(&ch).unwrap();

    let mut c = connect_and_auth(&srv, "OfflinePlayer").await;
    c.send_event(OPCODE_CHAR_LIST_REQ, &[], 2).await.unwrap();
    let list = lobby::CharListAck::from_bytes(
        &c.recv_opcode(lobby::CharListAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(list.characters[0].face, 0x7e01_bf4a);
    assert_eq!(list.characters[0].hair, 0xbc20_c6cc);

    let sel = lobby::SelectCharacterReq {
        char_id: ch.id as u64,
        ..Default::default()
    };
    c.send_event(lobby::SelectCharacterReq::OPCODE, &sel.to_bytes(), 3)
        .await
        .unwrap();
    let ack2007 = lobby::SelectCharacterAck::from_bytes(
        &c.recv_opcode(lobby::SelectCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack2007.character.face, 0x7e01_bf4a);
    assert_eq!(ack2007.character.hair, 0xbc20_c6cc);
}

#[tokio::test]
async fn server_list_shows_account_character_count() {
    let srv = start_server().await;
    let mut c = connect_and_auth(&srv, "CountAcc").await;
    for name in ["CountA", "CountB"] {
        let req = lobby::CreateCharacterReq {
            char_class: 5,
            name: name.to_owned(),
            ..Default::default()
        };
        c.send_event(lobby::CreateCharacterReq::OPCODE, &req.to_bytes(), 2)
            .await
            .unwrap();
        c.recv_opcode(lobby::CreateCharacterAck::OPCODE)
            .await
            .unwrap();
        c.recv_opcode(lobby::CharListAck::OPCODE).await.unwrap();
    }
    c.send_event(OPCODE_DB_LIST_REQ, &[], 3).await.unwrap();
    let db_ack =
        lobby::DbListAck::from_bytes(&c.recv_opcode(lobby::DbListAck::OPCODE).await.unwrap().body)
            .unwrap();
    assert_eq!(db_ack.servers.get(&1).unwrap().u16, 2);
}

#[tokio::test]
async fn two_clients_separate_accounts_and_town_layer_visibility() {
    let srv = start_server().await;
    let mut c1 = connect_and_auth(&srv, "AccOne").await;
    let mut c2 = connect_and_auth(&srv, "AccTwo").await;

    let mut ids = Vec::new();
    for (c, name, cls) in [(&mut c1, "HeroOne", 0u8), (&mut c2, "HeroTwo", 3u8)] {
        let req = lobby::CreateCharacterReq {
            char_class: cls,
            name: name.to_owned(),
            ..Default::default()
        };
        c.send_event(lobby::CreateCharacterReq::OPCODE, &req.to_bytes(), 2)
            .await
            .unwrap();
        let ack = lobby::CreateCharacterAck::from_bytes(
            &c.recv_opcode(lobby::CreateCharacterAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        c.recv_opcode(lobby::CharListAck::OPCODE).await.unwrap();
        let cid = ack.character.char_id as i64;
        ids.push(cid);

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
    }

    // Both join Act1 layer 2 -> mutual 5027 JoinLayerNot spawns
    let join = lobby::JoinLayerReq {
        layer_net_id: layer_net_id("Act1", 2),
        ..Default::default()
    };
    c1.send_event(lobby::JoinLayerReq::OPCODE, &join.to_bytes(), 4)
        .await
        .unwrap();
    c1.recv_opcode(OPCODE_JOIN_LAYER_ACK).await.unwrap();

    c2.send_event(lobby::JoinLayerReq::OPCODE, &join.to_bytes(), 5)
        .await
        .unwrap();
    c2.recv_opcode(OPCODE_JOIN_LAYER_ACK).await.unwrap();
    let seen_by_c1 = lobby::JoinLayerNot::from_bytes(
        &c1.recv_opcode(lobby::JoinLayerNot::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    let seen_by_c2 = lobby::JoinLayerNot::from_bytes(
        &c2.recv_opcode(lobby::JoinLayerNot::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(seen_by_c1.players[0].name, "HeroTwo");
    assert_eq!(seen_by_c2.players[0].name, "HeroOne");

    // BackToSquare remembers Act1 layer 2
    c1.send_event(OPCODE_BACK_TO_SQUARE_REQ, &[], 6)
        .await
        .unwrap();
    let bts = lobby::BackToSquareAck::from_bytes(
        &c1.recv_opcode(lobby::BackToSquareAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(bts.layer_net_id, layer_net_id("Act1", 2));

    // LeaveLayer (5037 -> 5038) removes player from town and broadcasts 5039 LeaveLayerNot
    c1.send_event(OPCODE_LEAVE_LAYER_REQ, &[], 7).await.unwrap();
    assert_eq!(
        lobby::LeaveLayerAck::from_bytes(
            &c1.recv_opcode(lobby::LeaveLayerAck::OPCODE)
                .await
                .unwrap()
                .body
        )
        .unwrap()
        .result,
        0
    );
    let left_not = lobby::LeaveLayerNot::from_bytes(
        &c2.recv_opcode(lobby::LeaveLayerNot::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(left_not.char_uid, ids[0]);

    // LeaveSquare (5032 -> 5033)
    c2.send_event(OPCODE_LEAVE_SQUARE_REQ, &[], 8)
        .await
        .unwrap();
    assert_eq!(
        lobby::LeaveSquareAck::from_bytes(
            &c2.recv_opcode(lobby::LeaveSquareAck::OPCODE)
                .await
                .unwrap()
                .body
        )
        .unwrap()
        .result,
        0
    );
}

#[test]
fn character_defaults_and_sqlite_store_invariants() {
    let ch = CharacterRecord::new(1, "Acc".to_owned(), "Defaults".to_owned(), 2);
    assert_eq!(ch.roulette_points, 100.0);
    assert_eq!(ch.citadel_play_count, 3);
    assert_eq!(ch.rebirth_coins, 3);
    assert_eq!(ch.bags.len(), 2);
    assert_eq!(ch.bags[0].bag_id, EQUIPPED_CONTAINER);
    assert_eq!(ch.bags[1].bag_id, 3);
    assert_eq!(ch.bags[1].capacity, 5);

    let db = Database::open_in_memory().unwrap();
    let created = db
        .create_character("Acc", "UniqueName", 0, CharacterAppearance::default(), None)
        .unwrap();
    assert!(
        db.create_character("Acc", "uniquename", 1, CharacterAppearance::default(), None)
            .is_err()
    );
    assert_eq!(db.list_characters("Acc").unwrap().len(), 1);
    assert!(db.delete_character(created.id).unwrap());
    assert!(db.list_characters("Acc").unwrap().is_empty());
}
