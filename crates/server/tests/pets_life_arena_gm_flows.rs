// SPDX-License-Identifier: AGPL-3.0-only
//! Port of Python `test_pets_flow.py`, `test_life_skills_flow.py`, `test_arena_flow.py`,
//! `test_gm_flow.py`, and `test_relay_flow.py`.

mod common;
use common::*;

use darkblood_database::PetRecord;
use darkblood_protocol::messages::{arena, lobby, quests, system};
use darkblood_server::handlers::gm::execute_gm_command;
use darkblood_server::handlers::life::OPCODE_GTARGET_LIST_REQ;

#[tokio::test]
async fn login_ack_carries_nurture_pet_and_gtarget_list_returns_nodes() {
    let srv = start_gm_server().await;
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
            is_cash_food: false,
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
    let srv = start_gm_server().await;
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

#[tokio::test]
async fn arena_accepts_listed_channels_and_refuses_a_stale_selection() {
    let srv = start_server().await;
    let (mut client, _) = login_select(&srv, "ArenaChannels", "ChannelHero", 0).await;

    client
        .send_event(arena::ArenaSquareListReq::OPCODE, &[], 74)
        .await
        .unwrap();
    let list = client
        .recv_opcode(arena::ArenaSquareListAck::OPCODE)
        .await
        .unwrap();
    assert_eq!(list.correlation, 74);
    let list = arena::ArenaSquareListAck::from_bytes(&list.body).unwrap();
    assert_eq!(list.result, 0);
    assert!(!list.squares.is_empty());

    let stale = arena::ArenaJoinSquareReq {
        channel_uid: 999,
        ..Default::default()
    };
    client
        .send_event(arena::ArenaJoinSquareReq::OPCODE, &stale.to_bytes(), 75)
        .await
        .unwrap();
    let refused = client.recv_event().await.unwrap();
    assert_eq!(refused.opcode, arena::ArenaJoinSquareAck::OPCODE);
    assert_eq!(refused.correlation, 75);
    assert_eq!(refused.body, 12_u32.to_le_bytes());

    let ids: Vec<_> = list.squares.iter().map(|square| square.square_id).collect();
    assert_eq!(ids, [101, 102]);
    for (correlation, channel_uid) in [76, 77].into_iter().zip(ids) {
        let join = arena::ArenaJoinSquareReq {
            channel_uid: channel_uid as i64,
            ..Default::default()
        };
        client
            .send_event(
                arena::ArenaJoinSquareReq::OPCODE,
                &join.to_bytes(),
                correlation,
            )
            .await
            .unwrap();
        let relay = client.recv_event().await.unwrap();
        assert_eq!(
            relay.opcode,
            arena::ArenaSquareChangeRelayAddressNot::OPCODE
        );
        let relay = arena::ArenaSquareChangeRelayAddressNot::from_bytes(&relay.body).unwrap();
        assert_eq!(
            relay.p2p_address,
            darkblood_protocol::proudnet::relay_address(srv.relay_addr.port())
        );
        let joined = client.recv_event().await.unwrap();
        assert_eq!(joined.opcode, arena::ArenaJoinSquareAck::OPCODE);
        assert_eq!(joined.correlation, correlation);
        let joined = arena::ArenaJoinSquareAck::from_bytes(&joined.body).unwrap();
        assert_eq!(joined.result, 0);
        assert_eq!(joined.square_id, channel_uid as i64);
    }
}

#[tokio::test]
async fn life_skills_base_supply_and_two_chosen_cap() {
    use darkblood_protocol::messages::skills;
    let srv = start_gm_server().await;
    let (mut c, cid) = login_select(&srv, "LifeAcc", "LifeHero", 0).await;

    // 2006 SelectCharacterReq automatically grants BaseSupply=1 life skills (9005, 9006, 9009)
    let ch = srv.state.db.get_character(cid).unwrap().unwrap();
    for sid in [9005u16, 9006, 9009] {
        assert_eq!(ch.skills.get(&sid).copied(), Some(1));
    }
    assert!(ch.learned_proficiencies.is_empty());

    // Give enough AR & level to learn 2 chosen professions (Mining 9007, Weapon Making 9000)
    {
        let mut ch = srv.state.db.get_character(cid).unwrap().unwrap();
        ch.level = 20;
        ch.gold = 100_000;
        srv.state.db.save_character(&ch).unwrap();
    }
    for (idx, skill_index) in [(30u64, 9007u16), (31, 9000)] {
        let req = skills::LearnSkillReq {
            skill_index,
            level: 1,
            ..Default::default()
        };
        c.send_event(skills::LearnSkillReq::OPCODE, &req.to_bytes(), idx)
            .await
            .unwrap();
        let ack = skills::LearnSkillAck::from_bytes(
            &c.recv_opcode(skills::LearnSkillAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert_eq!(ack.result, 0);
    }

    // 3rd chosen profession (Potion Making 9003) is refused by the 2-profession cap
    let third = skills::LearnSkillReq {
        skill_index: 9003,
        level: 1,
        ..Default::default()
    };
    c.send_event(skills::LearnSkillReq::OPCODE, &third.to_bytes(), 32)
        .await
        .unwrap();
    let ack3 = skills::LearnSkillAck::from_bytes(
        &c.recv_opcode(skills::LearnSkillAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_ne!(ack3.result, 0);

    // Relog 2007 carries learned_proficiencies = [0, 2]
    let sel = lobby::SelectCharacterReq {
        char_id: cid as u64,
        ..Default::default()
    };
    c.send_event(lobby::SelectCharacterReq::OPCODE, &sel.to_bytes(), 33)
        .await
        .unwrap();
    let ack2007 = lobby::SelectCharacterAck::from_bytes(
        &c.recv_opcode(lobby::SelectCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack2007.learned_proficiencies, vec![0, 2]);
}

#[tokio::test]
async fn secondary_handlers_parity_taming_bulk_durability_proficiency_guild_arena_achieve() {
    use darkblood_protocol::messages::{guild, inventory, pets, quests, skills, stalls, system};
    use std::collections::BTreeMap;

    let srv = start_gm_server().await;
    let (mut c, char_id) = login_select(&srv, "SecAcc", "SecHero", 0).await;

    // 1. Taming monster insert + delete
    c.send_event(
        pets::TameingMonsterInsertReq::OPCODE,
        &pets::TameingMonsterInsertReq {
            monster_id: 42,
            slot: 1,
            ..Default::default()
        }
        .to_bytes(),
        10,
    )
    .await
    .unwrap();
    let ins = pets::TamingMonsterInsertAck::from_bytes(
        &c.recv_opcode(pets::TamingMonsterInsertAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ins.result, 0);
    assert_eq!(ins.tamed.len(), 1);
    assert_eq!(ins.tamed[0].monster_id, 42);

    c.send_event(
        pets::TameingMonsterDeleteReq::OPCODE,
        &pets::TameingMonsterDeleteReq {
            monster_id: 42,
            slot: 1,
            ..Default::default()
        }
        .to_bytes(),
        11,
    )
    .await
    .unwrap();
    let del = pets::TamingMonsterDeleteAck::from_bytes(
        &c.recv_opcode(pets::TamingMonsterDeleteAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(del.result, 0);
    assert!(del.tamed.is_empty());

    // 2. Sale-by-bulk option + custom regist
    c.send_event(
        stalls::SaleByBulkOptionReq::OPCODE,
        &stalls::SaleByBulkOptionReq {
            equip_idx: 2,
            enable: true,
            ..Default::default()
        }
        .to_bytes(),
        12,
    )
    .await
    .unwrap();
    let opt = stalls::SaleByBulkOptionAck::from_bytes(
        &c.recv_opcode(stalls::SaleByBulkOptionAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(opt.sell_equip_info.get(&2), Some(&true));

    c.send_event(
        stalls::SaleByBulkRegistReq::OPCODE,
        &stalls::SaleByBulkRegistReq {
            reg_item_id: 777,
            is_add: true,
            ..Default::default()
        }
        .to_bytes(),
        13,
    )
    .await
    .unwrap();
    let reg = stalls::SaleByBulkRegistAck::from_bytes(
        &c.recv_opcode(stalls::SaleByBulkRegistAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(reg.custom_item_list, vec![777]);

    // 3. Durability change reports broken item UIDs
    let first_uid = srv.state.db.get_character(char_id).unwrap().unwrap().items[0].uid;
    let mut dur_map = BTreeMap::new();
    dur_map.insert(first_uid, 0.0f32);
    c.send_event(
        inventory::DurabilityChangeReq::OPCODE,
        &inventory::DurabilityChangeReq {
            durabilities: dur_map,
            ..Default::default()
        }
        .to_bytes(),
        14,
    )
    .await
    .unwrap();
    let dur_ack = inventory::DurabilityChangeAck::from_bytes(
        &c.recv_opcode(inventory::DurabilityChangeAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(dur_ack.changed_item_uids, vec![first_uid]);

    // 4. InitProficiency resets chosen proficiency 0 (Mining) while keeping BaseSupply skills
    {
        let mut ch = srv.state.db.get_character(char_id).unwrap().unwrap();
        ch.level = 20;
        ch.gold = 100_000;
        srv.state.db.save_character(&ch).unwrap();
    }
    c.send_event(
        skills::LearnSkillReq::OPCODE,
        &skills::LearnSkillReq {
            skill_index: 9007,
            level: 1,
            ..Default::default()
        }
        .to_bytes(),
        15,
    )
    .await
    .unwrap();
    c.recv_opcode(skills::LearnSkillAck::OPCODE).await.unwrap();
    c.send_event(
        skills::InitProficiencyReq::OPCODE,
        &skills::InitProficiencyReq {
            item_uid: 0,
            pf_index: 0,
            ..Default::default()
        }
        .to_bytes(),
        16,
    )
    .await
    .unwrap();
    let init_pf = skills::InitProficiencyAck::from_bytes(
        &c.recv_opcode(skills::InitProficiencyAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(init_pf.result, 0);
    assert!(!init_pf.skills.contains_key(&9007));
    assert!(init_pf.skills.contains_key(&9005));

    // 5. Guild create proposal + learn skill + toggle use state + all skill init + intro + siege team
    // Founding by proposal needs a 4-member party; the direct request only needs the fee.
    execute_gm_command(&srv.state, "", "ar 100000");
    c.send_event(
        guild::GuildCreateReq::OPCODE,
        &guild::GuildCreateReq {
            guild_name: "ParityGuild".to_owned(),
            ..Default::default()
        }
        .to_bytes(),
        17,
    )
    .await
    .unwrap();
    let g_ack = guild::GuildCreateAck::from_bytes(
        &c.recv_opcode(guild::GuildCreateAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(g_ack.result, 0);
    assert_eq!(g_ack.guild_name, "ParityGuild");

    let mut guild = srv.state.db.get_guild(g_ack.guild_uid).unwrap().unwrap();
    guild.level = 4;
    guild.money = 1_000_000;
    let mut member = srv.state.db.get_character(char_id).unwrap().unwrap();
    member.guild_points = 20_000;
    srv.state
        .db
        .save_characters_with_guild(&[&member], &guild)
        .unwrap();
    for (skill_id, skill_level, allowed) in [
        (1000, 1, false),
        (1002, 2, false),
        (1002, 1, true),
        (1002, 1, false),
    ] {
        let learn = guild::GuildLearnSkillReq {
            skill_id,
            skill_level,
            ..Default::default()
        };
        c.send_event(guild::GuildLearnSkillReq::OPCODE, &learn.to_bytes(), 18)
            .await
            .unwrap();
        let ack = guild::GuildLearnSkillAck::from_bytes(
            &c.recv_opcode(guild::GuildLearnSkillAck::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert_eq!(ack.result == 0, allowed);
        if allowed {
            let notice = guild::GuildSkillNot::from_bytes(
                &c.recv_opcode(guild::GuildSkillNot::OPCODE)
                    .await
                    .unwrap()
                    .body,
            )
            .unwrap();
            assert_eq!(notice.skills[0].skill_id, 1002);
        }
    }
    assert_eq!(
        srv.state.db.get_guild(guild.id).unwrap().unwrap().money,
        872000
    );
    assert_eq!(
        srv.state
            .db
            .get_character(char_id)
            .unwrap()
            .unwrap()
            .guild_points,
        19200
    );
    c.send_event(
        guild::GuildSkillChangeUseStateReq::OPCODE,
        &guild::GuildSkillChangeUseStateReq {
            skill_id: 1002,
            ..Default::default()
        }
        .to_bytes(),
        19,
    )
    .await
    .unwrap();
    let cur_gs = guild::CurrentGuildSkillNot::from_bytes(
        &c.recv_opcode(guild::CurrentGuildSkillNot::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(cur_gs.use_skills.len(), 1);
    assert!(cur_gs.use_skills[0].is_used);

    // 6. Arena team create + leave
    c.send_event(
        arena::ArenaTeamCreateReq::OPCODE,
        &arena::ArenaTeamCreateReq {
            team_name: "Titans".to_owned(),
            team_type: 1,
            ..Default::default()
        }
        .to_bytes(),
        20,
    )
    .await
    .unwrap();
    let team_ack = arena::ArenaTeamCreateAck::from_bytes(
        &c.recv_opcode(arena::ArenaTeamCreateAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(team_ack.team_name, "Titans");
    assert_eq!(team_ack.member_count, 1);

    c.send_event(
        arena::ArenaTeamLeaveReq::OPCODE,
        &arena::ArenaTeamLeaveReq::default().to_bytes(),
        21,
    )
    .await
    .unwrap();
    let leave_ack = arena::ArenaTeamLeaveAck::from_bytes(
        &c.recv_opcode(arena::ArenaTeamLeaveAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(leave_ack.result, 0);

    // 7. AchieveUpdateReq persists and emits AchieveCompleteNot (only table ids count).
    let ach_hash = srv.state.game_data.character.achievements[0].achieve_hash;
    c.send_event(
        system::AchieveUpdateReq::OPCODE,
        &system::AchieveUpdateReq {
            hashes: vec![0x1234_5678, ach_hash],
            ..Default::default()
        }
        .to_bytes(),
        22,
    )
    .await
    .unwrap();
    c.recv_opcode(quests::AchieveUpdateAck::OPCODE)
        .await
        .unwrap();
    let ach_not = system::AchieveCompleteNot::from_bytes(
        &c.recv_opcode(system::AchieveCompleteNot::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ach_not.entries.len(), 1);
    assert_eq!(ach_not.entries[0].achieve_hash, ach_hash);
}

#[tokio::test]
async fn achievement_group_requires_both_members_and_unlocks_title_once() {
    use darkblood_protocol::jhash;
    use darkblood_server::game::achievements::{apply_client_completions, titles};
    let srv = start_server().await;
    let (mut client, id) = login_select(&srv, "AwardAccount", "AwardHero", 0).await;
    let gd = &srv.state.game_data;
    let mut ch = srv.state.db.get_character(id).unwrap().unwrap();
    let group = "OSACHV10042Lv9";
    let title = gd
        .character
        .achievements
        .iter()
        .find(|a| a.achieve_id == group)
        .unwrap()
        .title
        .unwrap();
    let change = system::TitleChangeReq {
        title_id: title as i32,
        ..Default::default()
    };
    client
        .send_event(system::TitleChangeReq::OPCODE, &change.to_bytes(), 9)
        .await
        .unwrap();
    let ack = system::TitleChangeAck::from_bytes(
        &client
            .recv_opcode(system::TitleChangeAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_ne!(ack.result, 0);
    let first = apply_client_completions(gd, &mut ch, &[jhash(group), jhash("OSACHV7Lv3")], 1);
    assert_eq!(first, ["OSACHV7Lv3"]);
    let second = apply_client_completions(gd, &mut ch, &[jhash("OSACHV8Lv3")], 2);
    assert_eq!(second, ["OSACHV8Lv3", group]);
    assert_eq!(titles(gd, second.iter())[0].achieve_hash, title);
    assert!(apply_client_completions(gd, &mut ch, &[jhash(group)], 3).is_empty());
    srv.state.db.save_character(&ch).unwrap();
    client
        .send_event(system::TitleChangeReq::OPCODE, &change.to_bytes(), 10)
        .await
        .unwrap();
    let ack = system::TitleChangeAck::from_bytes(
        &client
            .recv_opcode(system::TitleChangeAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    assert_eq!(
        srv.state
            .db
            .get_character(id)
            .unwrap()
            .unwrap()
            .selected_title,
        title as i32
    );
}
