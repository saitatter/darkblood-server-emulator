// SPDX-License-Identifier: AGPL-3.0-only
//! Port of Python `test_quest_flow.py`, `test_dungeon_flow.py`, `test_shared_dungeon_room.py`,
//! and `test_monster_exp.py`.

mod common;
use common::*;

use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::{dungeon, inventory, lobby, quests, skills, system};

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
        // Step 1 filled the 5-slot starter bag; free it so the promotion rewards fit.
        {
            let mut ch = srv.state.db.get_character(cid).unwrap().unwrap();
            ch.items.retain(|i| i.container != 3);
            srv.state.db.save_character(&ch).unwrap();
        }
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
        // Python order: 2077 first, then the roulette point and 2283 PromotionNot.
        let comp_ack = quests::QuestCompleteAck::from_bytes(
            &c.recv_opcode(quests::QuestCompleteAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert_eq!(comp_ack.result, 0);
        let promo_not = system::PromotionNot::from_bytes(
            &c.recv_opcode(system::PromotionNot::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert_eq!(promo_not.result, 0);
        assert_eq!(promo_not.new_class, promo_class);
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

    // 25 kills without a client score tail -> fallback rank 6 (3 paid extra boxes).
    srv.state.with_run(cid, |r| r.kill_count = 25);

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
    assert_eq!(my_reward.extra_box_count, 3);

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

#[tokio::test]
async fn citadel_round_clear_advances_to_the_next_round() {
    use darkblood_protocol::messages::guild::{CitadelRoundClearAck, CitadelRoundClearReq};

    let srv = start_server().await;
    let (mut c, _) = login_select(&srv, "CitAcc", "CitHero", 0).await;
    let req = CitadelRoundClearReq {
        cur_round: 1,
        ..Default::default()
    };
    c.send_event(CitadelRoundClearReq::OPCODE, &req.to_bytes(), 10)
        .await
        .unwrap();
    let ack = CitadelRoundClearAck::from_bytes(
        &c.recv_opcode(CitadelRoundClearAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    assert_eq!(ack.next_round, 2);
    for cur_round in [-1, 0, 11, i32::MAX] {
        let request = CitadelRoundClearReq {
            cur_round,
            ..Default::default()
        };
        c.send_event(CitadelRoundClearReq::OPCODE, &request.to_bytes(), 11)
            .await
            .unwrap();
        let reply = c.recv_opcode(CitadelRoundClearAck::OPCODE).await.unwrap();
        assert_ne!(
            CitadelRoundClearAck::from_bytes(&reply.body)
                .unwrap()
                .result,
            0
        );
    }
}

#[tokio::test]
async fn citadel_final_round_records_a_ranked_clear_time() {
    use darkblood_protocol::messages::guild::{CitadelRoundClearAck, CitadelRoundClearReq};

    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "RankAcc", "Runner", 0).await;
    // Two other characters: one with two maps cleared, one with a single faster map.
    for (name, best) in [
        (
            "TwoMaps",
            vec![("Citadel_A13", 90_000), ("Citadel_A23", 95_000)],
        ),
        ("OneMap", vec![("Citadel_A13", 30_000)]),
    ] {
        let mut ch = srv
            .state
            .db
            .create_character(darkblood_database::CharacterRecord::new(
                0,
                "Others".to_owned(),
                name.to_owned(),
                0,
            ))
            .unwrap();
        for (map, ms) in best {
            ch.citadel_best.insert(map.to_owned(), (ms, 1_700_000_000));
        }
        ch.citadel_season = current_week();
        srv.state.db.save_character(&ch).unwrap();
    }

    srv.state.with_run(cid, |r| {
        r.map_code = "Citadel_A13".to_owned();
        r.reset_stats();
    });
    let req = CitadelRoundClearReq {
        cur_round: 10,
        ..Default::default()
    };
    c.send_event(CitadelRoundClearReq::OPCODE, &req.to_bytes(), 10)
        .await
        .unwrap();
    let ack = CitadelRoundClearAck::from_bytes(
        &c.recv_opcode(CitadelRoundClearAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    let ch = srv.state.db.get_character(cid).unwrap().unwrap();
    assert!(ch.citadel_best.contains_key("Citadel_A13"));

    let req = dungeon::ClearCitadelRankInfoReq {
        page: 0,
        ..Default::default()
    };
    c.send_event(
        dungeon::ClearCitadelRankInfoReq::OPCODE,
        &req.to_bytes(),
        11,
    )
    .await
    .unwrap();
    let ack = dungeon::ClearCitadelRankInfoAck::from_bytes(
        &c.recv_opcode(dungeon::ClearCitadelRankInfoAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    let names: Vec<&str> = ack.ranks.iter().map(|r| r.name.as_str()).collect();
    // More maps first, then the lower total: Runner's near-instant clear beats OneMap.
    assert_eq!(names, ["TwoMaps", "Runner", "OneMap"]);
    assert_eq!(ack.ranks[0].clears.len(), 2);
    assert_eq!(
        ack.ranks[0].clears[&jhash("Citadel_A23")].clear_time_ms,
        95_000
    );
    assert_eq!(ack.my_rank.rank, 2);
    assert_eq!(ack.my_rank.char_uid, cid);
}

fn current_week() -> String {
    use chrono::Datelike;
    let iso = chrono::Local::now().iso_week();
    format!("{}-W{:02}", iso.year(), iso.week())
}

#[tokio::test]
async fn finished_citadel_season_mails_rank_rewards() {
    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "SeasonAcc", "Champion", 0).await;
    {
        let mut ch = srv.state.db.get_character(cid).unwrap().unwrap();
        ch.citadel_best
            .insert("Citadel_A13".to_owned(), (60_000, 1_700_000_000));
        ch.citadel_season = "2000-W01".to_owned();
        srv.state.db.save_character(&ch).unwrap();
    }
    let req = dungeon::ClearCitadelRankInfoReq {
        page: 0,
        ..Default::default()
    };
    c.send_event(
        dungeon::ClearCitadelRankInfoReq::OPCODE,
        &req.to_bytes(),
        10,
    )
    .await
    .unwrap();
    let ack = dungeon::ClearCitadelRankInfoAck::from_bytes(
        &c.recv_opcode(dungeon::ClearCitadelRankInfoAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert!(ack.ranks.is_empty());
    let ch = srv.state.db.get_character(cid).unwrap().unwrap();
    assert!(ch.citadel_best.is_empty());
    assert_eq!(ch.citadel_last_rank, 1);
    assert_eq!(ch.citadel_last_season, "2000-W01");
    let mail = srv.state.db.mail_inbox(cid).unwrap();
    let codes: Vec<&str> = mail
        .iter()
        .flat_map(|m| m.items.iter().map(|i| i.code.as_str()))
        .collect();
    assert!(
        codes.contains(&"IRdp1M274"),
        "rank 1 gets the mount: {codes:?}"
    );
    assert!(codes.contains(&"IRpr1R277"));
}

#[tokio::test]
async fn citadel_boxes_are_incremental_and_replayed_rounds_do_not_pay_twice() {
    use darkblood_protocol::messages::{
        events::CitadelRewardNot,
        guild::{CitadelRoundClearAck, CitadelRoundClearReq},
    };
    let srv = start_server().await;
    let (mut client, id) = login_select(&srv, "BoxAcc", "BoxHero", 0).await;
    srv.state.with_run(id, |run| {
        run.map_code = "Citadel_A13".into();
        run.in_dungeon = true;
        run.reset_stats();
    });
    let count = || {
        srv.state
            .db
            .get_character(id)
            .unwrap()
            .unwrap()
            .items
            .iter()
            .map(|it| i64::from(it.count))
            .sum::<i64>()
    };
    let initial = count();
    let mut after = 0;
    for (i, round) in [1, 1, 2, 3].into_iter().enumerate() {
        let req = CitadelRoundClearReq {
            cur_round: round,
            ..Default::default()
        };
        client
            .send_event(CitadelRoundClearReq::OPCODE, &req.to_bytes(), 30 + i as u64)
            .await
            .unwrap();
        if i == 0 || i == 3 {
            let notice = client.recv_opcode(CitadelRewardNot::OPCODE).await.unwrap();
            let reward = CitadelRewardNot::from_bytes(&notice.body).unwrap();
            assert!(!reward.items.is_empty());
        }
        let reply = client
            .recv_opcode(CitadelRoundClearAck::OPCODE)
            .await
            .unwrap();
        assert_eq!(
            CitadelRoundClearAck::from_bytes(&reply.body)
                .unwrap()
                .next_round,
            round + 1
        );
        match i {
            0 => {
                after = count();
                assert!(after > initial)
            }
            1 | 2 => assert_eq!(count(), after),
            _ => assert!(count() > after),
        }
    }
}

#[tokio::test]
async fn cronos_and_forest_claims_persist_and_reject_replays() {
    use darkblood_server::game::{
        inventory::{add_reward_items, bag_item_count},
        progression::{consume_stress, now},
    };
    use dungeon::*;
    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "ForestAcc", "ForestHero", 0).await;
    macro_rules! exchange {
        ($req:ident,$value:expr,$ack:ident) => {{
            c.send_event($req::OPCODE, &$value.to_bytes(), 10)
                .await
                .unwrap();
            $ack::from_bytes(&c.recv_opcode($ack::OPCODE).await.unwrap().body).unwrap()
        }};
    }
    let daily = CronosRewardReq::default();
    assert_ne!(exchange!(CronosRewardReq, daily, CronosRewardAck).result, 0);
    let get = || srv.state.db.get_character(cid).unwrap().unwrap();
    let mut ch = get();
    for day in (0..10).rev() {
        consume_stress(&mut ch, 20, now() - 86400.0 * f64::from(day));
    }
    consume_stress(&mut ch, 150, now());
    assert_eq!(ch.attendance.streak, 10);
    add_reward_items(&srv.state.game_data, &mut ch, &[("IticR1".into(), 1)]);
    srv.state.db.save_character(&ch).unwrap();
    for index in [0, 1] {
        let req = CronosRewardReq {
            index,
            ..Default::default()
        };
        let ack = exchange!(CronosRewardReq, req, CronosRewardAck);
        assert_eq!(ack.result, 0);
        assert!(!ack.items.is_empty());
        assert_ne!(exchange!(CronosRewardReq, req, CronosRewardAck).result, 0);
    }
    let req = ExploreStartReq {
        char_uid: cid,
        explore_time: 2,
        ..Default::default()
    };
    assert_eq!(exchange!(ExploreStartReq, req, ExploreStartAck).result, 0);
    assert_ne!(exchange!(ExploreStartReq, req, ExploreStartAck).result, 0);
    let mut ch = get();
    assert_eq!(bag_item_count(&ch, "IticR1"), 0);
    let e = ch.expedition.as_mut().unwrap();
    let req = ExploreGetRewardReq {
        reward_uid: *e.rewards.keys().next().unwrap(),
        ..Default::default()
    };
    assert_ne!(
        exchange!(ExploreGetRewardReq, req, ExploreGetRewardAck).result,
        0
    );
    e.due = 1;
    srv.state.db.save_character(&ch).unwrap();
    let join = exchange!(ExploreJoinReq, ExploreJoinReq::default(), ExploreJoinAck);
    assert_eq!(join.explore_rewards[&cid].len(), 2);
    for &reward_uid in join.explore_rewards[&cid].keys() {
        let req = ExploreGetRewardReq {
            reward_uid,
            ..Default::default()
        };
        let ack = exchange!(ExploreGetRewardReq, req, ExploreGetRewardAck);
        assert_eq!(ack.result, 0);
        assert!(!ack.items.is_empty());
        assert_ne!(
            exchange!(ExploreGetRewardReq, req, ExploreGetRewardAck).result,
            0
        );
    }
    assert!(get().expedition.is_none());
}

#[tokio::test]
async fn shared_dungeon_single_pickup_host_disconnect_and_town_reconnect() {
    use darkblood_server::game::inventory::bag_item_count;
    use dungeon::*;
    use inventory::{PickUpItemReq, PickUpItemResultAck};
    let srv = start_server().await;
    let (mut host, h) = login_select(&srv, "RunFirst", "RunAlpha", 0).await;
    let (mut peer, p) = login_select(&srv, "RunSecond", "RunBeta", 1).await;
    macro_rules! receive {
        ($c:ident,$ty:ident) => {{ $ty::from_bytes(&$c.recv_opcode($ty::OPCODE).await.unwrap().body).unwrap() }};
    }
    macro_rules! send {
        ($c:ident,$ty:ident,$req:expr) => {{
            $c.send_event($ty::OPCODE, &$req.to_bytes(), 12)
                .await
                .unwrap()
        }};
    }
    send!(
        host,
        CreateRoomReq,
        CreateRoomReq {
            name: "Party".into(),
            ..Default::default()
        }
    );
    let room_id = receive!(host, CreateRoomAck).room.room_id;
    let join = JoinRoomReq {
        room_id,
        ..Default::default()
    };
    send!(peer, JoinRoomReq, join);
    assert_eq!(receive!(peer, JoinRoomAck).result, 0);
    send!(
        host,
        StartGameReq,
        StartGameReq {
            map_code: "Act1_G1_A10".into(),
            ..Default::default()
        }
    );
    assert_eq!(receive!(host, StartGameAck).result, 0);
    assert_eq!(receive!(peer, StartGameAck).result, 0);
    let kill = MonsterDeadReq {
        monster_id: jhash("110Aihm9"),
        param: 43,
        ..Default::default()
    };
    send!(host, MonsterDeadReq, kill);
    send!(peer, MonsterDeadReq, kill);
    for c in [&mut host, &mut peer] {
        send!(c, JoinRoomReq, join);
        assert_eq!(receive!(c, JoinRoomAck).result, 0);
    }
    for id in [h, p] {
        assert_eq!(srv.state.with_run(id, |r| r.kill_count), 1);
    }
    let amount = |id| bag_item_count(&srv.state.db.get_character(id).unwrap().unwrap(), "IticR1");
    let before = amount(h) + amount(p);
    let drop_uid = 9999;
    srv.state
        .dungeon_rooms
        .lock()
        .get_mut(&room_id)
        .unwrap()
        .floor_drops
        .insert(drop_uid, "IticR1".into());
    let pick = PickUpItemReq {
        drop_uid,
        ..Default::default()
    };
    send!(host, PickUpItemReq, pick);
    send!(peer, PickUpItemReq, pick);
    let winner = receive!(host, PickUpItemResultAck).picker_uid;
    assert_eq!(receive!(peer, PickUpItemResultAck).picker_uid, winner);
    assert!([h, p].contains(&winner));
    drop(host);
    assert_eq!(receive!(peer, ChangeRoomHostAck).new_host_uid, p);
    assert_eq!(amount(h) + amount(p), before + 1);
    assert!(srv.state.in_dungeon(p));
    assert!(!srv.state.in_dungeon(h));
    let mut back = connect_and_auth(&srv, "RunFirst").await;
    let sel = lobby::SelectCharacterReq {
        char_id: h as u64,
        ..Default::default()
    };
    back.send_event(lobby::SelectCharacterReq::OPCODE, &sel.to_bytes(), 13)
        .await
        .unwrap();
    back.recv_opcode(lobby::SelectCharacterAck::OPCODE)
        .await
        .unwrap();
    back.recv_opcode(quests::QuestHistoryNot::OPCODE)
        .await
        .unwrap();
    town_ready(&mut back).await;
    send!(back, JoinRoomReq, join);
    assert_ne!(receive!(back, JoinRoomAck).result, 0);
    assert_eq!(srv.state.dungeon_rooms.lock()[&room_id].members, [p]);
    send!(
        peer,
        FinishGameReq,
        FinishGameReq {
            is_clear: true,
            ..Default::default()
        }
    );
    assert_eq!(receive!(peer, FinishGameAck).result, 0);
}
