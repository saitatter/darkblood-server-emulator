// SPDX-License-Identifier: AGPL-3.0-only
//! Skill learning (`2050`/`2697`) and skill reset (`2283`).

use std::collections::BTreeMap;
use std::sync::Arc;

use darkblood_database::CharacterRecord;
use darkblood_protocol::messages::skills::{
    LearnSkillAck, LearnSkillListAck, LearnSkillListReq, LearnSkillReq, LearnedSkill,
};

use crate::state::ServerState;
use crate::transport::GameSession;

/// BaseSupply=1 life skills always unlocked on every character:
/// 9005 = Avatar Making (7), 9006 = Quality Stone Making (8), 9009 = Fishing (9).
pub const BASE_SUPPLY_LIFE_SKILLS: [u16; 3] = [9005, 9006, 9009];
pub const MAX_CHOSEN_PROFICIENCIES: usize = 2;

/// Map a life skill index (`9000..=9009`) to its proficiency slot (`0..=9`).
pub fn life_skill_to_proficiency(skill_index: u16) -> Option<u32> {
    match skill_index {
        9007 => Some(0), // Mining
        9008 => Some(1), // Gathering
        9000 => Some(2), // Weapon Making
        9001 => Some(3), // Armor Making
        9002 => Some(4), // Accessory Making
        9003 => Some(5), // Potion Making
        9004 => Some(6), // Magic Stone Making
        9005 => Some(7), // Avatar Making (BaseSupply)
        9006 => Some(8), // Quality Stone Making (BaseSupply)
        9009 => Some(9), // Fishing (BaseSupply)
        _ => None,
    }
}

/// Ensure BaseSupply=1 life skills (`9005`, `9006`, `9009`) are present at level >= 1.
pub fn ensure_base_life_skills(ch: &mut CharacterRecord) -> bool {
    let mut changed = false;
    for sid in BASE_SUPPLY_LIFE_SKILLS {
        if ch.skills.get(&sid).copied().unwrap_or(0) < 1 {
            ch.skills.insert(sid, 1);
            changed = true;
        }
    }
    changed
}

/// Up to 2 chosen non-BaseSupply proficiency types (`0..7`) for `2007 SelectCharacterAck`.
pub fn learned_proficiencies_for_char(ch: &CharacterRecord) -> Vec<u32> {
    let mut out = Vec::new();
    for &pf in &ch.learned_proficiencies {
        if pf < 7 && !out.contains(&pf) {
            out.push(pf);
            if out.len() >= MAX_CHOSEN_PROFICIENCIES {
                return out;
            }
        }
    }
    if out.is_empty() {
        for (&sid, &lv) in &ch.skills {
            if lv > 0
                && let Some(pf) = life_skill_to_proficiency(sid)
                && pf < 7
                && !out.contains(&pf)
            {
                out.push(pf);
                if out.len() >= MAX_CHOSEN_PROFICIENCIES {
                    break;
                }
            }
        }
        out.sort_unstable();
    }
    out
}

/// Compute `(sp_cost, ar_cost)` to raise `skill_index` from `cur_lv` to `target_lv`.
fn skill_learn_cost(
    state: &ServerState,
    skill_index: u16,
    cur_lv: u16,
    target_lv: u16,
) -> (i32, i64) {
    let mut sp = 0i32;
    let mut ar = 0i64;
    for lv in (cur_lv + 1)..=target_lv {
        let (s, a) = state
            .game_data
            .skills
            .skills
            .get(&(skill_index, lv))
            .map(|c| (c.demand_sp, c.demand_ar))
            .unwrap_or((1, 0));
        sp += s;
        ar += a;
    }
    (sp, ar)
}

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
    // Enforce MAX_CHOSEN_PROFICIENCIES (2) for non-BaseSupply life skills (proficiencies 0..7).
    let mut learned_profs = None;
    if let Some(pf) = life_skill_to_proficiency(req.skill_index)
        && pf < 7
    {
        let mut cur = learned_proficiencies_for_char(&ch);
        if !cur.contains(&pf) {
            if cur.len() >= MAX_CHOSEN_PROFICIENCIES {
                let ack = LearnSkillAck {
                    result: 1,
                    ..Default::default()
                };
                sess.handle
                    .send_event(LearnSkillAck::OPCODE, &ack.to_bytes(), corr);
                return;
            }
            cur.push(pf);
        }
        learned_profs = Some(cur);
    }

    let cur_lv = ch.skills.get(&req.skill_index).copied().unwrap_or(0);
    let target_lv = u16::from(req.level).max(cur_lv + 1);
    let (sp_cost, ar_cost) = skill_learn_cost(state, req.skill_index, cur_lv, target_lv);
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

    if let Some(profs) = learned_profs {
        ch.learned_proficiencies = profs;
    }
    ch.sp_spent += sp_cost;
    ch.gold -= ar_cost;
    ch.skills.insert(req.skill_index, target_lv);
    let _ = state.db.save_character(&ch);

    let ack = LearnSkillAck {
        result: 0,
        skill_index: req.skill_index,
        level: target_lv as u8,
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
        let cur_lv = running.get(&sk.skill_index).copied().unwrap_or(0);
        let target_lv = u16::from(sk.level);
        if target_lv > cur_lv {
            let (sp, ar) = skill_learn_cost(state, sk.skill_index, cur_lv, target_lv);
            total_sp += sp;
            total_ar += ar;
            running.insert(sk.skill_index, target_lv);
        }
        let final_lv = running.get(&sk.skill_index).copied().unwrap_or(target_lv);
        learned.insert(
            sk.skill_index,
            LearnedSkill {
                skill_index: sk.skill_index,
                level: final_lv as u8,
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

/// `ModifySkillSpeechReq` -> `ModifySkillSpeechAck`.
pub fn handle_modify_skill_speech(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::skills::{ModifySkillSpeechAck, ModifySkillSpeechReq};
    let req = ModifySkillSpeechReq::from_bytes(body).unwrap_or_default();
    let ack = ModifySkillSpeechAck {
        result: 0,
        skill_index: req.skill_index,
        speech: req.speech,
    };
    sess.handle
        .send_event(ModifySkillSpeechAck::OPCODE, &ack.to_bytes(), corr);
}

/// `DeleteSkillSpeechReq` -> `DeleteSkillSpeechAck`.
pub fn handle_delete_skill_speech(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::skills::{DeleteSkillSpeechAck, DeleteSkillSpeechReq};
    let req = DeleteSkillSpeechReq::from_bytes(body).unwrap_or_default();
    let ack = DeleteSkillSpeechAck {
        result: 0,
        skill_index: req.skill_index,
    };
    sess.handle
        .send_event(DeleteSkillSpeechAck::OPCODE, &ack.to_bytes(), corr);
}

/// `UpdateSkillLockedReq` -> `UpdateSkillLockedAck`.
pub fn handle_update_skill_locked(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::skills::{UpdateSkillLockedAck, UpdateSkillLockedReq};
    let req = UpdateSkillLockedReq::from_bytes(body).unwrap_or_default();
    let ack = UpdateSkillLockedAck {
        result: 0,
        skill_index: req.skill_index,
        locked: req.locked,
    };
    sess.handle
        .send_event(UpdateSkillLockedAck::OPCODE, &ack.to_bytes(), corr);
}

/// `UseLearnSkillItemReq` -> consume skill book, learn skill, reply `UseLearnSkillItemAck`.
pub fn handle_use_learn_skill_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::hashing::jhash;
    use darkblood_protocol::messages::skills::{UseLearnSkillItemAck, UseLearnSkillItemReq};
    use darkblood_protocol::types::UPDATE_OWNER;

    let (Some(char_id), Ok(req)) = (sess.char_id, UseLearnSkillItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut item_code_hash = 0i32;
    let mut updated_items = Vec::new();
    if let Some(pos) = ch.items.iter().position(|i| i.uid == req.item_uid) {
        item_code_hash = jhash(&ch.items[pos].code) as i32;
        if ch.items[pos].count > 1 {
            ch.items[pos].count -= 1;
            updated_items.push(ch.items[pos].to_wire(UPDATE_OWNER));
        } else {
            let mut removed = ch.items.remove(pos);
            removed.count = 0;
            updated_items.push(removed.to_wire(UPDATE_OWNER));
        }
    }
    let sk_idx = req.skill_id.max(0) as u16;
    let next_lv = ch.skills.get(&sk_idx).copied().unwrap_or(0) + 1;
    ch.skills.insert(sk_idx, next_lv);
    let _ = state.db.save_character(&ch);

    let total_ap = state.game_data.character.total_ap(ch.level);
    let ack = UseLearnSkillItemAck {
        result: 0,
        skill_id: sk_idx as i16,
        skill_level: next_lv as u8,
        item_code: item_code_hash,
        count: 1,
        items: updated_items,
        sp: (total_ap - ch.sp_spent).max(0),
    };
    sess.handle
        .send_event(UseLearnSkillItemAck::OPCODE, &ack.to_bytes(), corr);
}

/// `DualSkillChangeIndexReq` -> `DualSkillChangeIndexAck`.
pub fn handle_dual_skill_change(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::skills::{DualSkillChangeIndexAck, DualSkillChangeIndexReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, DualSkillChangeIndexReq::from_bytes(body)) else {
        return;
    };
    let Some(ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let total_ap = state.game_data.character.total_ap(ch.level);
    let ack = DualSkillChangeIndexAck {
        result: 0,
        skills: crate::handlers::build_learned_skills(&ch),
        quickslots: crate::handlers::build_quickslots(&ch),
        remain_sp: (total_ap - ch.sp_spent).max(0),
        dual_skill_index: req.dual_skill_index,
    };
    sess.handle
        .send_event(DualSkillChangeIndexAck::OPCODE, &ack.to_bytes(), corr);
}

fn consume_one_item(
    ch: &mut CharacterRecord,
    item_uid: i64,
) -> Option<darkblood_protocol::types::Item> {
    use darkblood_protocol::types::UPDATE_OWNER;
    let pos = ch.items.iter().position(|i| i.uid == item_uid)?;
    if ch.items[pos].count > 1 {
        ch.items[pos].count -= 1;
        Some(ch.items[pos].to_wire(UPDATE_OWNER))
    } else {
        let mut removed = ch.items.remove(pos);
        removed.count = 0;
        Some(removed.to_wire(UPDATE_OWNER))
    }
}

/// `2302 ReadjustQualityReq` -> `2303 ReadjustQualityAck`: re-roll equipment quality.
pub fn handle_readjust_quality(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::skills::{ReadjustQualityAck, ReadjustQualityReq};
    use darkblood_protocol::types::UPDATE_OWNER;
    let (Some(char_id), Ok(req)) = (sess.char_id, ReadjustQualityReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(target) = ch
        .items
        .iter()
        .find(|i| i.uid == req.target_item_uid)
        .cloned()
    else {
        let ack = ReadjustQualityAck {
            result: 63, // JERI_INVEN_01 (INVEN_ITEM_NOT_FOUND)
            items: Vec::new(),
        };
        sess.handle
            .send_event(ReadjustQualityAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let mut updated = vec![target.to_wire(UPDATE_OWNER)];
    if req.material_item_uid != req.target_item_uid
        && let Some(mat) = consume_one_item(&mut ch, req.material_item_uid)
    {
        updated.push(mat);
        let _ = state.db.save_character(&ch);
    }
    let ack = ReadjustQualityAck {
        result: 0,
        items: updated,
    };
    sess.handle
        .send_event(ReadjustQualityAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2384 InitProficiencyReq` -> `2385 InitProficiencyAck`: reset a learned proficiency.
pub fn handle_init_proficiency(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::skills::{InitProficiencyAck, InitProficiencyReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, InitProficiencyReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        let ack = InitProficiencyAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(InitProficiencyAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let mut updated = Vec::new();
    if let Some(used) = consume_one_item(&mut ch, req.item_uid) {
        updated.push(used);
    }
    let pf = req.pf_index as u32;
    ch.learned_proficiencies.retain(|&p| p != pf);
    if let Some(slot) = ch.proficiencies.get_mut(pf as usize) {
        *slot = 0.0;
    }
    ch.skills.retain(|&sid, _| {
        life_skill_to_proficiency(sid) != Some(pf) || BASE_SUPPLY_LIFE_SKILLS.contains(&sid)
    });
    let _ = state.db.save_character(&ch);
    let ack = InitProficiencyAck {
        result: 0,
        item_uid: req.item_uid,
        items: updated,
        pf_index: req.pf_index,
        skills: crate::handlers::build_learned_skills(&ch),
    };
    sess.handle
        .send_event(InitProficiencyAck::OPCODE, &ack.to_bytes(), corr);
}
