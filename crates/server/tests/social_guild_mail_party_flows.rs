// SPDX-License-Identifier: AGPL-3.0-only
//! Port of Python `test_social_flow.py`, `test_mail_flow.py`, `test_party_flow.py`,
//! `test_guild_flow.py`, `test_guild_founding.py`, and `test_achievement_flow.py`.

use std::path::Path;

use darkblood_protocol::messages::{lobby, mail, party, quests, social, system};
use darkblood_server::handlers::lobby::OPCODE_AUTH_REQ;
use darkblood_server::handlers::social::OPCODE_FRIEND_LIST_REQ;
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
async fn chat_5040_normal_whisper_and_item_links() {
    let srv = start_server().await;
    let (mut c1, cid1) = login_select(&srv, "ChatA", "Alice", 0).await;
    let (mut c2, _cid2) = login_select(&srv, "ChatB", "Bob", 1).await;

    let linked_uid = srv.state.db.get_character(cid1).unwrap().unwrap().items[0].uid;

    // 1. Normal chat (channel 1) with linked item broadcasts to Bob
    let chat = social::ChatReq {
        channel: 1,
        message: "Hello town!".to_owned(),
        linked_item_uid: linked_uid,
        ..Default::default()
    };
    c1.send_event(social::ChatReq::OPCODE, &chat.to_bytes(), 10)
        .await
        .unwrap();
    let ack1 =
        social::ChatAck::from_bytes(&c1.recv_opcode(social::ChatAck::OPCODE).await.unwrap().body)
            .unwrap();
    assert_eq!(ack1.result, 0);
    assert_eq!(ack1.sender, "Alice");
    assert_eq!(ack1.message, "Hello town!");
    assert_eq!(ack1.link_char_uid, cid1);
    assert_eq!(ack1.linked_item_uid, linked_uid);

    let recv2 =
        social::ChatAck::from_bytes(&c2.recv_opcode(social::ChatAck::OPCODE).await.unwrap().body)
            .unwrap();
    assert_eq!(recv2.sender, "Alice");
    assert_eq!(recv2.message, "Hello town!");

    // 2. Whisper (channel 2) to Bob
    let whisper = social::ChatReq {
        channel: 2,
        target: "Bob".to_owned(),
        message: "Secret!".to_owned(),
        ..Default::default()
    };
    c1.send_event(social::ChatReq::OPCODE, &whisper.to_bytes(), 11)
        .await
        .unwrap();
    c1.recv_opcode(social::ChatAck::OPCODE).await.unwrap();
    let w_recv =
        social::ChatAck::from_bytes(&c2.recv_opcode(social::ChatAck::OPCODE).await.unwrap().body)
            .unwrap();
    assert_eq!(w_recv.channel, 2);
    assert_eq!(w_recv.message, "Secret!");
}

#[tokio::test]
async fn friends_mail_party_and_achievements_flow() {
    let srv = start_server().await;
    let (mut c1, cid1) = login_select(&srv, "SocA", "FriendA", 0).await;
    let (mut c2, cid2) = login_select(&srv, "SocB", "FriendB", 2).await;

    // Add friend (2139 -> 2140) and list (2131 -> 2132)
    let add = social::FriendListAddReq {
        char_name: "FriendB".to_owned(),
        ..Default::default()
    };
    c1.send_event(social::FriendListAddReq::OPCODE, &add.to_bytes(), 20)
        .await
        .unwrap();
    let add_ack = social::FriendListAddAck::from_bytes(
        &c1.recv_opcode(social::FriendListAddAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(add_ack.result, 0);
    assert_eq!(add_ack.friend.uid, cid2);

    c1.send_event(OPCODE_FRIEND_LIST_REQ, &[], 21)
        .await
        .unwrap();
    let list_ack = social::FriendListAck::from_bytes(
        &c1.recv_opcode(social::FriendListAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert!(list_ack.friends.contains_key(&cid2));

    // Party invite (5050) -> FriendB gets 5052 PartyInviteNot -> accepts (5053 -> 5054)
    let inv = party::PartyInviteReq {
        target_uid: cid2,
        is_invite: true,
        ..Default::default()
    };
    c1.send_event(party::PartyInviteReq::OPCODE, &inv.to_bytes(), 22)
        .await
        .unwrap();
    c1.recv_opcode(party::PartyInviteAck::OPCODE).await.unwrap();
    let inv_not = party::PartyInviteNot::from_bytes(
        &c2.recv_opcode(party::PartyInviteNot::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(inv_not.inviter_uid, cid1);

    let acc = party::PartyAcceptInviteReq {
        host_uid: cid1,
        ..Default::default()
    };
    c2.send_event(party::PartyAcceptInviteReq::OPCODE, &acc.to_bytes(), 23)
        .await
        .unwrap();
    let acc_ack = party::PartyAcceptInviteAck::from_bytes(
        &c2.recv_opcode(party::PartyAcceptInviteAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(acc_ack.result, 0);

    // Send mail (2221 -> 2222) and list on recipient
    let send = mail::PostSendReq {
        recipient: "FriendB".to_owned(),
        title: "Hi".to_owned(),
        ..Default::default()
    };
    c1.send_event(mail::PostSendReq::OPCODE, &send.to_bytes(), 24)
        .await
        .unwrap();
    let send_ack = mail::PostSendAck::from_bytes(
        &c1.recv_opcode(mail::PostSendAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(send_ack.result, 0);

    c2.send_event(mail::PostListReq::OPCODE, &[], 25)
        .await
        .unwrap();
    let plist = mail::PostListAck::from_bytes(
        &c2.recv_opcode(mail::PostListAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(plist.inbox.len(), 1);

    // Achievement division update (2415) persists onto character
    let mut amounts = std::collections::BTreeMap::new();
    amounts.insert(21u32, 5i64);
    let ach = system::AchieveDivUpdateReq { amounts };
    c1.send_event(system::AchieveDivUpdateReq::OPCODE, &ach.to_bytes(), 26)
        .await
        .unwrap();
    // Synchronize via a friend list roundtrip before checking DB
    c1.send_event(OPCODE_FRIEND_LIST_REQ, &[], 27)
        .await
        .unwrap();
    c1.recv_opcode(social::FriendListAck::OPCODE).await.unwrap();
    let ch1 = srv.state.db.get_character(cid1).unwrap().unwrap();
    assert!(ch1.achievements.get(&21).copied().unwrap_or(0) >= 5);
}
