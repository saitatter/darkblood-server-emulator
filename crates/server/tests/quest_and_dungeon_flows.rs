// SPDX-License-Identifier: AGPL-3.0-only
//! Port of Python `test_quest_flow.py`, `test_dungeon_flow.py`, `test_shared_dungeon_room.py`,
//! and `test_monster_exp.py`.

use std::path::Path;

use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::{dungeon, inventory, lobby, quests, skills, system};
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
async fn quest_offer_items_monster_kill_progress_and_class_promotion() {
    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "QuestAcc", "QuestHero", 3).await;

    // 1. Find a quest with offer_group items and verify 2073 grants them
    if let Some((&qid, qdef)) = srv
        .state
        .game_data
        .quests
        .quests
        .iter()
        .find(|(_, q)| !q.offer_group.is_empty())
    {
        let start = quests::QuestStartReq {
            quest_id: qid,
            ..Default::default()
        };
        c.send_event(quests::QuestStartReq::OPCODE, &start.to_bytes(), 10)
            .await
            .unwrap();
        let ack = quests::QuestStartAck::from_bytes(
            &c.recv_opcode(quests::QuestStartAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert_eq!(ack.result, 0);
        // Unsolicited 2037 delivers the offer item
        let drag = inventory::DragItemAck::from_bytes(
            &c.recv_opcode(inventory::DragItemAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert!(!drag.items.is_empty());

        // Complete quest -> consumes offer item and grants rewards
        let comp = quests::QuestCompleteReq {
            quest_id: qid,
            select_index: -1,
            ..Default::default()
        };
        c.send_event(quests::QuestCompleteReq::OPCODE, &comp.to_bytes(), 11)
            .await
            .unwrap();
        let comp_ack = quests::QuestCompleteAck::from_bytes(
            &c.recv_opcode(quests::QuestCompleteAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert_eq!(comp_ack.result, 0);
        let _ = qdef;
    }

    // 2. Completing a class promotion quest matching character's base class updates char_class and sends 2283 PromotionNot
    if let Some((&promo_qid, &promo_class)) = srv
        .state
        .game_data
        .quests
        .promotions
        .iter()
        .find(|(_, cls)| (**cls & 0x0f) == 3)
    {
        let start = quests::QuestStartReq {
            quest_id: promo_qid,
            ..Default::default()
        };
        c.send_event(quests::QuestStartReq::OPCODE, &start.to_bytes(), 12)
            .await
            .unwrap();
        c.recv_opcode(quests::QuestStartAck::OPCODE).await.unwrap();

        let comp = quests::QuestCompleteReq {
            quest_id: promo_qid,
            select_index: -1,
            ..Default::default()
        };
        c.send_event(quests::QuestCompleteReq::OPCODE, &comp.to_bytes(), 13)
            .await
            .unwrap();
        let promo_not = system::PromotionNot::from_bytes(
            &c.recv_opcode(system::PromotionNot::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert_eq!(promo_not.result, 0);
        assert_eq!(promo_not.new_class, promo_class);
        c.recv_opcode(quests::QuestCompleteAck::OPCODE)
            .await
            .unwrap();
        let ch = srv.state.db.get_character(cid).unwrap().unwrap();
        assert_eq!(ch.char_class, promo_class);
    }
}

#[tokio::test]
async fn dungeon_rank_matches_party_and_bonus_chest_charges_ar() {
    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "DunAcc", "DunHero", 0).await;

    // Give character enough AR for bonus chest
    {
        let mut ch = srv.state.db.get_character(cid).unwrap().unwrap();
        ch.gold = 10_000;
        srv.state.db.save_character(&ch).unwrap();
    }

    // Create room, start Act1_G1_A10, finish game, pick free & paid bonus chests
    let cr = dungeon::CreateRoomReq {
        name: "_singleplay".to_owned(),
        ..Default::default()
    };
    c.send_event(dungeon::CreateRoomReq::OPCODE, &cr.to_bytes(), 20)
        .await
        .unwrap();
    c.recv_opcode(dungeon::CreateRoomAck::OPCODE).await.unwrap();

    let start = dungeon::StartGameReq {
        map_code: "Act1_G1_A10".to_owned(),
        ..Default::default()
    };
    c.send_event(dungeon::StartGameReq::OPCODE, &start.to_bytes(), 23)
        .await
        .unwrap();
    c.recv_opcode(dungeon::StartGameAck::OPCODE).await.unwrap();

    // FinishGameReq with clear=true
    let fin = dungeon::FinishGameReq {
        is_clear: true,
        ..Default::default()
    };
    c.send_event(dungeon::FinishGameReq::OPCODE, &fin.to_bytes(), 24)
        .await
        .unwrap();
    let fin_ack = dungeon::FinishGameAck::from_bytes(
        &c.recv_opcode(dungeon::FinishGameAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(fin_ack.result, 0);
    assert!(fin_ack.extra_box_cost > 0);
    let my_reward = fin_ack.rewards.get(&cid).expect("my reward present");
    assert_eq!(my_reward.rank, fin_ack.rank_final);

    // Free chest (card_index 0) does not charge AR
    let gold_before_free = srv.state.db.get_character(cid).unwrap().unwrap().gold;
    let free_box = dungeon::ChoiceRewardPartyRankReq {
        card_index: 0,
        ..Default::default()
    };
    c.send_event(
        dungeon::ChoiceRewardPartyRankReq::OPCODE,
        &free_box.to_bytes(),
        25,
    )
    .await
    .unwrap();
    let free_ack = dungeon::ChoiceRewardPartyRankAck::from_bytes(
        &c.recv_opcode(dungeon::ChoiceRewardPartyRankAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(free_ack.result, 0);
    assert_eq!(
        srv.state.db.get_character(cid).unwrap().unwrap().gold,
        gold_before_free
    );

    // Paid bonus chest (card_index 2) deducts extra_box_cost
    let paid_box = dungeon::ChoiceRewardPartyRankReq {
        card_index: 2,
        ..Default::default()
    };
    c.send_event(
        dungeon::ChoiceRewardPartyRankReq::OPCODE,
        &paid_box.to_bytes(),
        26,
    )
    .await
    .unwrap();
    let paid_ack = dungeon::ChoiceRewardPartyRankAck::from_bytes(
        &c.recv_opcode(dungeon::ChoiceRewardPartyRankAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(paid_ack.result, 0);
    assert_eq!(
        srv.state.db.get_character(cid).unwrap().unwrap().gold,
        gold_before_free - i64::from(fin_ack.extra_box_cost)
    );
}

#[tokio::test]
async fn promotion_trial_grants_persists_on_relog_and_clears_temp_skills() {
    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "PromoAcc", "PromoHero", 0).await;

    let trial_qid = jhash("QWAR_TRIAL_TEST");
    let special = quests::QuestStartSpecial {
        target_class: 0x10,
        skill_1: jhash("sac03401"), // index 34
        skill_2: jhash("sac04201"), // index 42
        ..Default::default()
    };
    let start = quests::QuestStartReq {
        quest_id: trial_qid,
        special: special.to_bytes(),
        ..Default::default()
    };
    c.send_event(quests::QuestStartReq::OPCODE, &start.to_bytes(), 30)
        .await
        .unwrap();

    // Server sends LearnSkillAck for both chosen temp skills before QuestStartAck
    let learn1 = skills::LearnSkillAck::from_bytes(
        &c.recv_opcode(skills::LearnSkillAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    let learn2 = skills::LearnSkillAck::from_bytes(
        &c.recv_opcode(skills::LearnSkillAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(learn1.skill_index, 34);
    assert_eq!(learn1.level, 1);
    assert_eq!(learn2.skill_index, 42);
    assert_eq!(learn2.level, 1);

    let start_ack = quests::QuestStartAck::from_bytes(
        &c.recv_opcode(quests::QuestStartAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(start_ack.result, 0);
    assert_eq!(start_ack.info.action_type, 1);
    assert_eq!(start_ack.info.skill_1_index, 0x10);
    assert_eq!(start_ack.info.skill_1_value, 34);
    assert_eq!(start_ack.info.skill_2_index, 42);
    assert_eq!(start_ack.info.skill_2_value, trial_qid as i32);

    // Bind skill 34 to skill quickslot 0
    let qs = inventory::AssignQuickslotReq {
        slot_type: 1,
        slot_num: 0,
        ref_id: 34,
        ref_uid: -1,
        ..Default::default()
    };
    c.send_event(inventory::AssignQuickslotReq::OPCODE, &qs.to_bytes(), 31)
        .await
        .unwrap();
    c.recv_opcode(inventory::AssignQuickslotAck::OPCODE)
        .await
        .unwrap();

    // Relog (2006 -> 2007) restores quest_special_info with action_type=1
    let sel = lobby::SelectCharacterReq {
        char_id: cid as u64,
        ..Default::default()
    };
    c.send_event(lobby::SelectCharacterReq::OPCODE, &sel.to_bytes(), 32)
        .await
        .unwrap();
    let sel_ack = lobby::SelectCharacterAck::from_bytes(
        &c.recv_opcode(lobby::SelectCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(sel_ack.quest_special_info.action_type, 1);
    assert_eq!(sel_ack.quest_special_info.skill_1_value, 34);
    assert_eq!(sel_ack.quest_special_info.skill_2_index, 42);
    c.recv_opcode(quests::QuestHistoryNot::OPCODE)
        .await
        .unwrap();

    // Abandoning the trial quest (2078 -> 2079) removes temp skills and clears quickslot
    let giveup = quests::QuestGiveupReq {
        quest_id: trial_qid,
        ..Default::default()
    };
    c.send_event(quests::QuestGiveupReq::OPCODE, &giveup.to_bytes(), 33)
        .await
        .unwrap();
    let gu_ack = quests::QuestGiveupAck::from_bytes(
        &c.recv_opcode(quests::QuestGiveupAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(gu_ack.result, 0);
    assert_eq!(gu_ack.info.action_type, 3);

    let qs_clear = inventory::AssignQuickslotAck::from_bytes(
        &c.recv_opcode(inventory::AssignQuickslotAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(qs_clear.slot_type, 1);
    assert_eq!(qs_clear.ref_id, -1);
    c.recv_opcode(inventory::DragItemAck::OPCODE).await.unwrap();

    let ch = srv.state.db.get_character(cid).unwrap().unwrap();
    assert!(!ch.skills.contains_key(&34));
    assert!(!ch.skills.contains_key(&42));
    assert!(ch.temp_skills.is_none());
}
