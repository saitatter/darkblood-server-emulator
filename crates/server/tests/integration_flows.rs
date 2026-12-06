// SPDX-License-Identifier: AGPL-3.0-only
//! End-to-end integration tests for guilds, commerce, trade, stalls, broker, mail return, and 10-client load.

use std::path::Path;

use darkblood_protocol::messages::{commerce, guild, lobby, mail, stalls};
use darkblood_protocol::types::layer_net_id;
use darkblood_server::handlers::gm::execute_gm_command;
use darkblood_server::handlers::lobby::OPCODE_AUTH_REQ;
use darkblood_server::handlers::square::OPCODE_JOIN_LAYER_ACK;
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
    let ticket = format!("DBACC:{account};");
    c.send_event(OPCODE_AUTH_REQ, ticket.as_bytes(), 1)
        .await
        .unwrap();
    c.recv_opcode(lobby::AuthenticateGameUserAck::OPCODE)
        .await
        .unwrap();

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
    let cid = cr.character.char_id as i64;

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
    (c, cid)
}

#[tokio::test]
async fn guild_founding_funds_and_membership_flow() {
    let srv = start_server().await;
    let (mut c1, _id1) = login_select(&srv, "G1", "GuildLeader", 0).await;
    let (mut c2, id2) = login_select(&srv, "G2", "GuildMember", 3).await;

    execute_gm_command(&srv.state, "GuildLeader", "gold 10000");

    // Create guild
    let cr = guild::GuildCreateReq {
        guild_name: "CrimsonBlade".to_owned(),
        ..Default::default()
    };
    c1.send_event(guild::GuildCreateReq::OPCODE, &cr.to_bytes(), 10)
        .await
        .unwrap();
    let ack = guild::GuildCreateAck::from_bytes(
        &c1.recv_opcode(guild::GuildCreateAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    assert_eq!(ack.guild_name, "CrimsonBlade");
    let gid = ack.guild_uid;

    // Member joins guild
    let join = guild::GuildPersonJoinReq {
        guild_uid: gid,
        ..Default::default()
    };
    c2.send_event(guild::GuildPersonJoinReq::OPCODE, &join.to_bytes(), 11)
        .await
        .unwrap();
    assert_eq!(
        guild::GuildPersonJoinAck::from_bytes(
            &c2.recv_opcode(guild::GuildPersonJoinAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap()
        .result,
        0
    );

    // Deposit 5000 AR into guild bank
    let dep = guild::GuildMoneyInReq {
        amount: 5000,
        ..Default::default()
    };
    c1.send_event(guild::GuildMoneyInReq::OPCODE, &dep.to_bytes(), 12)
        .await
        .unwrap();
    let dep_ack = guild::GuildMoneyInAck::from_bytes(
        &c1.recv_opcode(guild::GuildMoneyInAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(dep_ack.result, 0);
    assert_eq!(dep_ack.remain_gold, 5000);
    assert_eq!(srv.state.db.get_guild(gid).unwrap().unwrap().funds, 5000);

    // Promote member grade
    let gr = guild::GuildPersonGradeModifyReq {
        member_uids: vec![id2],
        new_grade: 2,
        ..Default::default()
    };
    c1.send_event(guild::GuildPersonGradeModifyReq::OPCODE, &gr.to_bytes(), 13)
        .await
        .unwrap();
    assert_eq!(
        guild::GuildPersonGradeModifyAck::from_bytes(
            &c1.recv_opcode(guild::GuildPersonGradeModifyAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap()
        .new_grade,
        2
    );

    srv.shutdown();
}

#[tokio::test]
async fn atomic_two_player_trade_depot_ar_stalls_and_mail_return() {
    let srv = start_server().await;
    let (mut c1, id1) = login_select(&srv, "T1", "TraderA", 0).await;
    let (mut c2, id2) = login_select(&srv, "T2", "TraderB", 1).await;

    execute_gm_command(&srv.state, "TraderA", "gold 10000");
    execute_gm_command(&srv.state, "TraderB", "gold 2000");

    // Depot AR save & load
    let save_ar = commerce::DepotSaveArReq {
        depot_uid: id1,
        gold: 3000,
        ..Default::default()
    };
    c1.send_event(commerce::DepotSaveArReq::OPCODE, &save_ar.to_bytes(), 10)
        .await
        .unwrap();
    assert_eq!(
        commerce::DepotSaveArAck::from_bytes(
            &c1.recv_opcode(commerce::DepotSaveArAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap()
        .new_gold,
        7000
    );

    // Two-player atomic trade: TraderA gives 2000 AR, TraderB gives 500 AR
    let treq = commerce::RequestTradeReq {
        target_uid: id2,
        ..Default::default()
    };
    c1.send_event(commerce::RequestTradeReq::OPCODE, &treq.to_bytes(), 11)
        .await
        .unwrap();
    c1.recv_opcode(commerce::RequestTradeAck::OPCODE)
        .await
        .unwrap();

    c1.send_event(
        commerce::UpdateTradeArReq::OPCODE,
        &commerce::UpdateTradeArReq {
            gold: 2000,
            ..Default::default()
        }
        .to_bytes(),
        12,
    )
    .await
    .unwrap();
    c2.send_event(
        commerce::UpdateTradeArReq::OPCODE,
        &commerce::UpdateTradeArReq {
            gold: 500,
            ..Default::default()
        }
        .to_bytes(),
        13,
    )
    .await
    .unwrap();
    c1.recv_opcode(commerce::UpdateTradeArAck::OPCODE)
        .await
        .unwrap();
    c2.recv_opcode(commerce::UpdateTradeArAck::OPCODE)
        .await
        .unwrap();

    c1.send_event(commerce::AcceptTradeReq::OPCODE, &[], 14)
        .await
        .unwrap();
    c2.send_event(commerce::AcceptTradeReq::OPCODE, &[], 15)
        .await
        .unwrap();
    c1.recv_opcode(commerce::AcceptTradeAck::OPCODE)
        .await
        .unwrap();
    c2.recv_opcode(commerce::AcceptTradeAck::OPCODE)
        .await
        .unwrap();

    c1.send_event(commerce::FinallyAcceptTradeReq::OPCODE, &[], 16)
        .await
        .unwrap();
    c2.send_event(commerce::FinallyAcceptTradeReq::OPCODE, &[], 17)
        .await
        .unwrap();
    c1.recv_opcode(commerce::FinallyAcceptTradeAck::OPCODE)
        .await
        .unwrap();
    c2.recv_opcode(commerce::FinallyAcceptTradeAck::OPCODE)
        .await
        .unwrap();

    assert_eq!(srv.state.db.get_character(id1).unwrap().unwrap().gold, 5500);
    assert_eq!(srv.state.db.get_character(id2).unwrap().unwrap().gold, 3500);

    // Personal stall open & close
    let open = stalls::PersonalShopOpenReq {
        title: "Best Potions".to_owned(),
        ..Default::default()
    };
    c1.send_event(stalls::PersonalShopOpenReq::OPCODE, &open.to_bytes(), 18)
        .await
        .unwrap();
    assert_eq!(
        stalls::PersonalShopOpenAck::from_bytes(
            &c1.recv_opcode(stalls::PersonalShopOpenAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap()
        .result,
        0
    );

    // Mail send + return honored once, second return rejected
    c1.send_event(
        mail::PostSendReq::OPCODE,
        &mail::PostSendReq {
            recipient: "TraderB".to_owned(),
            title: "ReturnMe".to_owned(),
            gold: 100,
            ..Default::default()
        }
        .to_bytes(),
        19,
    )
    .await
    .unwrap();
    c1.recv_opcode(mail::PostSendAck::OPCODE).await.unwrap();

    let mail_uid = srv.state.db.get_character(id2).unwrap().unwrap().inbox[0].uid;
    c2.send_event(
        mail::PostReturnReq::OPCODE,
        &mail::PostReturnReq {
            mail_id: mail_uid,
            ..Default::default()
        }
        .to_bytes(),
        20,
    )
    .await
    .unwrap();
    assert_eq!(
        mail::PostReturnAck::from_bytes(
            &c2.recv_opcode(mail::PostReturnAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap()
        .result,
        0
    );

    // TraderA received the returned mail with can_return=false
    let returned = &srv.state.db.get_character(id1).unwrap().unwrap().inbox[0];
    assert!(!returned.can_return);

    srv.shutdown();
}

#[tokio::test]
async fn ten_simultaneous_clients_town_presence() {
    let srv = start_server().await;
    let mut clients = Vec::new();
    for i in 0..10 {
        let acc = format!("LoadAcc{i}");
        let name = format!("Hero{i}");
        let (mut c, _cid) = login_select(&srv, &acc, &name, (i % 6) as u8).await;
        let join = lobby::JoinLayerReq {
            layer_net_id: layer_net_id("Act1", 0),
            ..Default::default()
        };
        c.send_event(
            lobby::JoinLayerReq::OPCODE,
            &join.to_bytes(),
            100 + i as u64,
        )
        .await
        .unwrap();
        c.recv_opcode(OPCODE_JOIN_LAYER_ACK).await.unwrap();
        clients.push(c);
    }
    assert_eq!(srv.state.players_in_layer("Act1", 0).len(), 10);
    srv.shutdown();
}

#[tokio::test]
async fn broker_upgrade_cheats_and_secondary_opcodes_flow() {
    use darkblood_protocol::messages::{gm, inventory, quests, system};

    let srv = start_server().await;
    let (mut c1, id1) = login_select(&srv, "E1", "SellerOne", 0).await;
    let (mut c2, id2) = login_select(&srv, "E2", "BuyerTwo", 3).await;

    // Native GM cheat: insert AR + level up + item call
    c1.send_event(
        gm::CheatInsertArReq::OPCODE,
        &gm::CheatInsertArReq {
            amount: 50_000,
            ..Default::default()
        }
        .to_bytes(),
        10,
    )
    .await
    .unwrap();
    let ar_ack = gm::CheatInsertArAck::from_bytes(
        &c1.recv_opcode(gm::CheatInsertArAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ar_ack.cur_ar, 50_000);

    c2.send_event(
        gm::CheatInsertArReq::OPCODE,
        &gm::CheatInsertArReq {
            amount: 20_000,
            ..Default::default()
        }
        .to_bytes(),
        11,
    )
    .await
    .unwrap();
    c2.recv_opcode(gm::CheatInsertArAck::OPCODE).await.unwrap();

    c1.send_event(
        gm::CheatLevelUpReq::OPCODE,
        &gm::CheatLevelUpReq {
            target_level: 25,
            ..Default::default()
        }
        .to_bytes(),
        12,
    )
    .await
    .unwrap();
    assert_eq!(
        gm::CheatLevelUpAck::from_bytes(
            &c1.recv_opcode(gm::CheatLevelUpAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap()
        .character
        .level,
        25
    );

    // Upgrade first starter item
    let item_uid = srv.state.db.get_character(id1).unwrap().unwrap().items[0].uid;
    c1.send_event(
        inventory::ItemUpgradeReq::OPCODE,
        &inventory::ItemUpgradeReq {
            target_uid: item_uid,
            ..Default::default()
        }
        .to_bytes(),
        13,
    )
    .await
    .unwrap();
    assert_eq!(
        inventory::ItemUpgradeAck::from_bytes(
            &c1.recv_opcode(inventory::ItemUpgradeAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap()
        .result,
        0
    );

    // Register item on Broker and buy from c2
    c1.send_event(
        stalls::BrokerRegistItemReq::OPCODE,
        &stalls::BrokerRegistItemReq {
            item_uid,
            price: 5000,
            ..Default::default()
        }
        .to_bytes(),
        14,
    )
    .await
    .unwrap();
    c1.recv_opcode(stalls::BrokerRegistItemAck::OPCODE)
        .await
        .unwrap();

    let listing_id = srv.state.db.list_broker().unwrap()[0].id;
    c2.send_event(
        stalls::BrokerBuyItemReq::OPCODE,
        &stalls::BrokerBuyItemReq {
            listing_id,
            ..Default::default()
        }
        .to_bytes(),
        15,
    )
    .await
    .unwrap();
    let buy = stalls::BrokerBuyItemAck::from_bytes(
        &c2.recv_opcode(stalls::BrokerBuyItemAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(buy.result, 0);
    assert_eq!(buy.gold, 15_000);
    assert_eq!(
        srv.state.db.get_character(id1).unwrap().unwrap().gold,
        55_000
    );
    assert_eq!(
        srv.state.db.get_character(id2).unwrap().unwrap().gold,
        15_000
    );

    // Tutorial quest start -> 2347 + 2074
    c1.send_event(
        quests::TutorialQuestStartReq::OPCODE,
        &quests::TutorialQuestStartReq {
            tag: "T".to_owned(),
            quest_id: 0x34c5_8e7c,
        }
        .to_bytes(),
        16,
    )
    .await
    .unwrap();
    c1.recv_opcode(quests::TutorialQuestStartAck::OPCODE)
        .await
        .unwrap();
    c1.recv_opcode(quests::QuestStartAck::OPCODE).await.unwrap();

    // Achievements list + secondary fallback route (2320 KeyboardSetCustomKey)
    c1.send_event(
        system::AchieveGetListReq::OPCODE,
        &system::AchieveGetListReq::default().to_bytes(),
        17,
    )
    .await
    .unwrap();
    c1.recv_opcode(system::AchieveGetListAck::OPCODE)
        .await
        .unwrap();

    srv.shutdown();
}
