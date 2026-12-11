// SPDX-License-Identifier: AGPL-3.0-only
//! Shared helpers of the end-to-end tests: an in-process server on ephemeral ports and a headless
//! client that logs in, creates and selects a character and finishes loading town.
#![allow(dead_code)]

use std::path::Path;

use darkblood_protocol::messages::{lobby, quests, social, system};
use darkblood_server::handlers::life::OPCODE_GTARGET_LIST_REQ;
use darkblood_server::handlers::lobby::OPCODE_AUTH_REQ;
use darkblood_server::headless::HeadlessClient;
use darkblood_server::{RunningServer, ServerConfig, spawn_server};

/// Start a server with an in-memory database and the bundled assets.
pub async fn start_server() -> RunningServer {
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

/// Start a server with `[server] gm_mode = 1`.
pub async fn start_gm_server() -> RunningServer {
    let srv = start_server().await;
    srv.state.options.write().gm_mode = true;
    srv
}

/// Connect and authenticate `account` (`5386` -> `5020`).
pub async fn connect_and_auth(srv: &RunningServer, account: &str) -> HeadlessClient {
    let mut c = HeadlessClient::connect(srv.game_addr).await.unwrap();
    c.recv_opcode(2).await.unwrap();
    c.send_event(OPCODE_AUTH_REQ, format!("DBACC:{account};").as_bytes(), 1)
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
    c
}

/// The client finished loading town (`5124` -> `5125`): peers are announced both ways.
/// The first town load of a connection ends with the `[Server]` banner chat line.
pub async fn town_ready(c: &mut HeadlessClient) {
    c.send_event(OPCODE_GTARGET_LIST_REQ, &[], 9).await.unwrap();
    c.recv_opcode(system::GTargetListAck::OPCODE).await.unwrap();
    let banner =
        social::ChatAck::from_bytes(&c.recv_opcode(social::ChatAck::OPCODE).await.unwrap().body)
            .unwrap();
    assert_eq!(banner.sender, "[Server]");
}

/// Authenticate, create `name` of `class`, select it and finish loading town.
pub async fn login_select(
    srv: &RunningServer,
    account: &str,
    name: &str,
    class: u8,
) -> (HeadlessClient, i64) {
    let mut c = connect_and_auth(srv, account).await;
    let create = lobby::CreateCharacterReq {
        char_class: class,
        name: name.to_owned(),
        ..Default::default()
    };
    c.send_event(lobby::CreateCharacterReq::OPCODE, &create.to_bytes(), 2)
        .await
        .unwrap();
    let cr = lobby::CreateCharacterAck::from_bytes(
        &c.recv_opcode(lobby::CreateCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(cr.result, 0);
    let cid = cr.character.char_id as i64;
    let sel = lobby::SelectCharacterReq {
        char_id: cid as u64,
        ..Default::default()
    };
    c.send_event(lobby::SelectCharacterReq::OPCODE, &sel.to_bytes(), 3)
        .await
        .unwrap();
    let ack = lobby::SelectCharacterAck::from_bytes(
        &c.recv_opcode(lobby::SelectCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    c.recv_opcode(quests::QuestHistoryNot::OPCODE)
        .await
        .unwrap();
    town_ready(&mut c).await;
    (c, cid)
}
