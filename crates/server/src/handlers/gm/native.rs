// SPDX-License-Identifier: AGPL-3.0-only
//! Extended native client GM opcode handlers (items, quests, guild, arena, world, character).

use std::sync::Arc;

use darkblood_database::ActiveQuestRecord;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::gm::{
    CheatArenaLevelUpAck, CheatChangeItemQualityAck, CheatChangeItemQualityReq,
    CheatChangeValidGuildCountAck, CheatDepotSizeIncreaseAck, CheatExploreCompleteAck,
    CheatForceItemUpgradeAck, CheatForceItemUpgradeReq, CheatGuildAddPointAck,
    CheatGuildAllSkillInitAck, CheatGuildBrokerExitAck, CheatGuildBrokerRewardAck,
    CheatGuildDismissalFinishAck, CheatGuildFalloutFinishAck, CheatInitProficiencyAck,
    CheatInitProficiencyReq, CheatItemDropAck, CheatMonsterCardClearAck, CheatPetEvolutionAck,
    CheatPleaseAck, CheatProficiencyChangeAck, CheatProficiencyChangeReq, CheatQuestCompleteReq,
    CheatQuestStartReq, CheatSecondPassDeleteAck, CheatTeachingChangeInfoAck,
    CheatTeachingChangeInfoReq,
};
use darkblood_protocol::types::UPDATE_OWNER;

use crate::state::ServerState;
use crate::transport::GameSession;

pub fn handle_cheat_please(sess: &mut GameSession, corr: u64) {
    let ack = CheatPleaseAck::default();
    sess.handle
        .send_event(CheatPleaseAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_proficiency_change(sess: &mut GameSession, corr: u64, body: &[u8]) {
    let req = CheatProficiencyChangeReq::from_bytes(body).unwrap_or_default();
    let ack = CheatProficiencyChangeAck {
        result: 0,
        prof_type: req.prof_type,
        value: req.value,
    };
    sess.handle
        .send_event(CheatProficiencyChangeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_init_proficiency(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = CheatInitProficiencyReq::from_bytes(body).unwrap_or_default();
    let skills = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
        .map(|ch| crate::handlers::build_learned_skills(&ch))
        .unwrap_or_default();
    let ack = CheatInitProficiencyAck {
        result: 0,
        pf_index: req.pf_index,
        skills,
    };
    sess.handle
        .send_event(CheatInitProficiencyAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_pet_evolution(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let pet_uid = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
        .and_then(|ch| ch.pets.first().map(|p| p.uid))
        .unwrap_or(0);
    let ack = CheatPetEvolutionAck {
        result: 0,
        pet_uid,
        new_pet_id: 0,
        skills: Vec::new(),
    };
    sess.handle
        .send_event(CheatPetEvolutionAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_item_drop(sess: &mut GameSession, corr: u64) {
    let ack = CheatItemDropAck {
        result: 0,
        drop_char_uid: sess.char_id.unwrap_or(0),
        drops: Vec::new(),
    };
    sess.handle
        .send_event(CheatItemDropAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_change_item_quality(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = CheatChangeItemQualityReq::from_bytes(body).unwrap_or_default();
    let mut items = Vec::new();
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(it) = ch.items.iter_mut().find(|i| i.container == 3)
    {
        it.quality = req.quality as u16;
        items.push(it.to_wire(UPDATE_OWNER));
        let _ = state.db.save_character(&ch);
    }
    let ack = CheatChangeItemQualityAck { result: 0, items };
    sess.handle
        .send_event(CheatChangeItemQualityAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_force_item_upgrade(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = CheatForceItemUpgradeReq::from_bytes(body).unwrap_or_default();
    let mut items = Vec::new();
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(it) = ch.items.iter_mut().find(|i| i.container == 1)
    {
        it.upgrade = req.level.clamp(0, 15) as u16;
        items.push(it.to_wire(UPDATE_OWNER));
        let _ = state.db.save_character(&ch);
    }
    let ack = CheatForceItemUpgradeAck { result: 0, items };
    sess.handle
        .send_event(CheatForceItemUpgradeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_quest_complete(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::quests::QuestCompleteAck;
    let Ok(req) = CheatQuestCompleteReq::from_bytes(body) else {
        return;
    };
    let qhash = jhash(&req.quest_code);
    let mut total = 0i64;
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.active_quests.remove(&qhash);
        if !ch.completed_quests.contains(&qhash) {
            ch.completed_quests.push(qhash);
        }
        total = ch.gold;
        let _ = state.db.save_character(&ch);
    }
    let ack = QuestCompleteAck {
        result: 0,
        quest_id: qhash,
        total,
        ..Default::default()
    };
    sess.handle
        .send_event(QuestCompleteAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_quest_start(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::quests::QuestStartAck;
    let Ok(req) = CheatQuestStartReq::from_bytes(body) else {
        return;
    };
    let qhash = req.quest_id;
    let mut uid = 1i64;
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        let mission_count = state
            .game_data
            .quests
            .chains
            .get(&qhash)
            .map(|c| c.len())
            .unwrap_or(0);
        let tracked = ch.active_quests.values().filter(|q| q.tracked).count() < 5;
        let rec = ch.active_quests.entry(qhash).or_insert(ActiveQuestRecord {
            quest_id: qhash,
            uid: state.alloc_uid(),
            tracked,
            counters: vec![0; mission_count],
            start_time: 0,
        });
        uid = rec.uid;
        let _ = state.db.save_character(&ch);
    }
    let ack = QuestStartAck {
        result: 0,
        quest_id: qhash,
        quest_uid: uid,
        ..Default::default()
    };
    sess.handle
        .send_event(QuestStartAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_mission_complete(state: &Arc<ServerState>, sess: &mut GameSession) {
    use darkblood_protocol::messages::quests::{QuestObjective, QuestUpdateNot};
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        let mut updates = Vec::new();
        for (&qid, q) in &mut ch.active_quests {
            for (idx, c) in q.counters.iter_mut().enumerate() {
                *c = (*c).max(99);
                updates.push(QuestObjective {
                    quest_id: qid,
                    objective_index: idx as i32,
                    count: *c,
                });
            }
        }
        let _ = state.db.save_character(&ch);
        if !updates.is_empty() {
            let not = QuestUpdateNot { updates };
            sess.handle
                .send_event(QuestUpdateNot::OPCODE, &not.to_bytes(), 0);
        }
    }
}

pub fn handle_cheat_guild_add_point(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.gp = ch.gp.saturating_add(1000);
        let _ = state.db.save_character(&ch);
    }
    let ack = CheatGuildAddPointAck { result: 0 };
    sess.handle
        .send_event(CheatGuildAddPointAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_arena_level_up(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.league_arena.rating = ch.league_arena.rating.saturating_add(100);
        let _ = state.db.save_character(&ch);
    }
    let ack = CheatArenaLevelUpAck::default();
    sess.handle
        .send_event(CheatArenaLevelUpAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_teaching_change_info(sess: &mut GameSession, corr: u64, body: &[u8]) {
    let req = CheatTeachingChangeInfoReq::from_bytes(body).unwrap_or_default();
    let ack = CheatTeachingChangeInfoAck {
        result: 0,
        novice: req.kind == 0 && req.on,
        request: req.kind != 0 && req.on,
    };
    sess.handle
        .send_event(CheatTeachingChangeInfoAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_ok_ack(sess: &mut GameSession, opcode: u32, corr: u64) {
    match opcode {
        CheatDepotSizeIncreaseAck::OPCODE => {
            sess.handle.send_event(
                CheatDepotSizeIncreaseAck::OPCODE,
                &CheatDepotSizeIncreaseAck { result: 0 }.to_bytes(),
                corr,
            );
        }
        CheatMonsterCardClearAck::OPCODE => {
            sess.handle.send_event(
                CheatMonsterCardClearAck::OPCODE,
                &CheatMonsterCardClearAck { result: 0 }.to_bytes(),
                corr,
            );
        }
        CheatExploreCompleteAck::OPCODE => {
            sess.handle.send_event(
                CheatExploreCompleteAck::OPCODE,
                &CheatExploreCompleteAck { result: 0 }.to_bytes(),
                corr,
            );
        }
        CheatGuildFalloutFinishAck::OPCODE => {
            sess.handle.send_event(
                CheatGuildFalloutFinishAck::OPCODE,
                &CheatGuildFalloutFinishAck { result: 0 }.to_bytes(),
                corr,
            );
        }
        CheatGuildDismissalFinishAck::OPCODE => {
            sess.handle.send_event(
                CheatGuildDismissalFinishAck::OPCODE,
                &CheatGuildDismissalFinishAck { result: 0 }.to_bytes(),
                corr,
            );
        }
        CheatGuildAllSkillInitAck::OPCODE => {
            sess.handle.send_event(
                CheatGuildAllSkillInitAck::OPCODE,
                &CheatGuildAllSkillInitAck { result: 0 }.to_bytes(),
                corr,
            );
        }
        CheatGuildBrokerExitAck::OPCODE => {
            sess.handle.send_event(
                CheatGuildBrokerExitAck::OPCODE,
                &CheatGuildBrokerExitAck { result: 0 }.to_bytes(),
                corr,
            );
        }
        CheatGuildBrokerRewardAck::OPCODE => {
            sess.handle.send_event(
                CheatGuildBrokerRewardAck::OPCODE,
                &CheatGuildBrokerRewardAck { result: 0 }.to_bytes(),
                corr,
            );
        }
        CheatChangeValidGuildCountAck::OPCODE => {
            sess.handle.send_event(
                CheatChangeValidGuildCountAck::OPCODE,
                &CheatChangeValidGuildCountAck { result: 0 }.to_bytes(),
                corr,
            );
        }
        CheatSecondPassDeleteAck::OPCODE => {
            sess.handle.send_event(
                CheatSecondPassDeleteAck::OPCODE,
                &CheatSecondPassDeleteAck { result: 0 }.to_bytes(),
                corr,
            );
        }
        _ => {}
    }
}
