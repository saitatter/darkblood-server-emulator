// SPDX-License-Identifier: AGPL-3.0-only
//! Skill learning (`2050`/`2697`) and skill reset (`2283`).

use std::collections::BTreeMap;
use std::sync::Arc;

use darkblood_protocol::messages::skills::{
    LearnSkillAck, LearnSkillListAck, LearnSkillListReq, LearnSkillReq, LearnedSkill,
};

use crate::state::ServerState;
use crate::transport::GameSession;

/// `2050 LearnSkillReq` -> `2051 LearnSkillAck`.
pub fn handle_learn_skill(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, LearnSkillReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let next_lv = ch.skills.get(&req.skill_index).copied().unwrap_or(0) + 1;
    let cost = state
        .game_data
        .skills
        .skills
        .get(&(req.skill_index, next_lv))
        .copied();
    let (sp_cost, ar_cost) = cost.map(|c| (c.demand_sp, c.demand_ar)).unwrap_or((1, 0));
    let total_ap = state.game_data.character.total_ap(ch.level);
    if ch.sp_spent + sp_cost > total_ap || ch.gold < ar_cost {
        let ack = LearnSkillAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(LearnSkillAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    ch.sp_spent += sp_cost;
    ch.gold -= ar_cost;
    ch.skills.insert(req.skill_index, next_lv);
    let _ = state.db.save_character(&ch);

    let ack = LearnSkillAck {
        result: 0,
        skill_index: req.skill_index,
        level: next_lv as u8,
        remain_sp: (total_ap - ch.sp_spent).max(0),
        remain_gold: ch.gold,
    };
    sess.handle
        .send_event(LearnSkillAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2697 LearnSkillListReq` -> `2698 LearnSkillListAck`.
pub fn handle_learn_skill_list(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, LearnSkillListReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };

    let mut total_sp = 0i32;
    let mut total_ar = 0i64;
    let mut running = ch.skills.clone();
    let mut learned = BTreeMap::new();
    for sk in &req.skills {
        let next_lv = running.get(&sk.skill_index).copied().unwrap_or(0) + 1;
        let (sp, ar) = state
            .game_data
            .skills
            .skills
            .get(&(sk.skill_index, next_lv))
            .map(|c| (c.demand_sp, c.demand_ar))
            .unwrap_or((1, 0));
        total_sp += sp;
        total_ar += ar;
        running.insert(sk.skill_index, next_lv);
        learned.insert(
            sk.skill_index,
            LearnedSkill {
                skill_index: sk.skill_index,
                level: next_lv as u8,
                ..Default::default()
            },
        );
    }

    let total_ap = state.game_data.character.total_ap(ch.level);
    if ch.sp_spent + total_sp > total_ap || ch.gold < total_ar {
        let ack = LearnSkillListAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(LearnSkillListAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    ch.sp_spent += total_sp;
    ch.gold -= total_ar;
    ch.skills = running;
    let _ = state.db.save_character(&ch);

    let ack = LearnSkillListAck {
        result: 0,
        skills: learned,
        remain_sp: (total_ap - ch.sp_spent).max(0),
        remain_gold: ch.gold,
    };
    sess.handle
        .send_event(LearnSkillListAck::OPCODE, &ack.to_bytes(), corr);
}
