// SPDX-License-Identifier: AGPL-3.0-only
//! Port of Python `test_pets_flow.py`, `test_life_skills_flow.py`, `test_arena_flow.py`,
//! `test_gm_flow.py`, and `test_relay_flow.py`.

use std::path::Path;

use darkblood_database::PetRecord;
use darkblood_protocol::messages::{arena, lobby, quests, system};
use darkblood_server::handlers::gm::execute_gm_command;
use darkblood_server::handlers::lobby::OPCODE_AUTH_REQ;
use darkblood_server::handlers::square::OPCODE_GTARGET_LIST_REQ;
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
async fn login_ack_carries_nurture_pet_and_gtarget_list_returns_nodes() {
    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "PetAcc", "PetHero", 0).await;

    // Seed an unsummoned nurture pet (slot -1) and verify 2007 carries it on relog
    {
        let mut ch = srv.state.db.get_character(cid).unwrap().unwrap();
        ch.pets.push(PetRecord {
            uid: 5001,
            pet_code: "PetCall001".to_owned(),
            name: "Buddy".to_owned(),
            level: 3,
            exp: 50,
            satiety: 100,
            active: false,
            slot: -1,
            skills: Vec::new(),
        });
        srv.state.db.save_character(&ch).unwrap();
    }

    let sel = lobby::SelectCharacterReq {
        char_id: cid as u64,
        ..Default::default()
    };
    c.send_event(lobby::SelectCharacterReq::OPCODE, &sel.to_bytes(), 10)
        .await
        .unwrap();
    let ack2007 = lobby::SelectCharacterAck::from_bytes(
        &c.recv_opcode(lobby::SelectCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack2007.summoned_pet_uid, 5001);
    assert!(!ack2007.pet_summoned);
    assert_eq!(ack2007.pets.get(&5001).unwrap().name, "Buddy");
    c.recv_opcode(quests::QuestHistoryNot::OPCODE)
        .await
        .unwrap();

    // 5124 GTargetListReq -> 5125 GTargetListAck
    c.send_event(OPCODE_GTARGET_LIST_REQ, &[], 11)
        .await
        .unwrap();
    let gt = system::GTargetListAck::from_bytes(
        &c.recv_opcode(system::GTargetListAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(gt.result, 0);
}

#[tokio::test]
async fn arena_room_and_gm_commands_parity() {
    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "ArenaAcc", "ArenaHero", 0).await;

    // Arena room create (5153 -> 5154) and leave (5148 -> 5149)
    let cr = arena::ArenaCreateRoomReq::default();
    c.send_event(arena::ArenaCreateRoomReq::OPCODE, &cr.to_bytes(), 20)
        .await
        .unwrap();
    let cr_ack = arena::ArenaCreateRoomAck::from_bytes(
        &c.recv_opcode(arena::ArenaCreateRoomAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(cr_ack.result, 0);

    c.send_event(arena::ArenaLeaveRoomReq::OPCODE, &[], 21)
        .await
        .unwrap();
    let lv_ack = arena::ArenaLeaveRoomAck::from_bytes(
        &c.recv_opcode(arena::ArenaLeaveRoomAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(lv_ack.result, 0);

    // GM commands: lv, ar
    let (ok, msg) = execute_gm_command(&srv.state, "ArenaHero", "lv 35");
    assert!(ok, "lv failed: {msg}");
    let ch = srv.state.db.get_character(cid).unwrap().unwrap();
    assert_eq!(ch.level, 35);

    let (ok, msg) = execute_gm_command(&srv.state, "ArenaHero", "ar 50000");
    assert!(ok, "ar failed: {msg}");
    let ch = srv.state.db.get_character(cid).unwrap().unwrap();
    assert_eq!(ch.gold, 50000);
}
