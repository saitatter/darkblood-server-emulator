// SPDX-License-Identifier: AGPL-3.0-only
//! Skills: learning (`2050`/`2697`), speeches, locks, cooldown display, skill books, dual skill
//! sets, quality re-rolls and proficiency resets.

use std::collections::BTreeMap;

use darkblood_database::CharacterRecord;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::skills::{
    DeleteSkillSpeechAck, DeleteSkillSpeechReq, DualSkillChangeIndexAck, DualSkillChangeIndexReq,
    InitProficiencyAck, InitProficiencyReq, LearnSkillAck, LearnSkillListAck, LearnSkillListReq,
    LearnSkillReq, LearnedSkill, ModifySkillSpeechAck, ModifySkillSpeechReq, ReadjustQualityAck,
    ReadjustQualityReq, SkillUpdateShowCoolTimeReq, UpdateSkillLockedAck, UpdateSkillLockedReq,
    UseLearnSkillItemAck, UseLearnSkillItemReq,
};
use darkblood_protocol::results;
use darkblood_protocol::types::UPDATE_OWNER;

use crate::game::progression::total_ap;
use crate::handlers::inventory::consumables::take_from_stack;
use crate::handlers::lobby::select::{learned_skill_map, quickslots};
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

/// The 10 proficiency values for `2007` (`JProficiencyMgr+0x14`).
pub fn proficiency_values_for_char(ch: &CharacterRecord) -> Vec<f32> {
    (0..10)
        .map(|i| ch.proficiencies.get(i).copied().unwrap_or(0.0))
        .collect()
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

/// Base-supply proficiencies (Avatar Making, Quality Stone Making, Fishing).
pub const BASE_SUPPLY_PROFICIENCIES: [u32; 3] = [7, 8, 9];

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

fn save(state: &ServerState, ch: &CharacterRecord) {
    let _ = state.db.save_character(ch);
}

/// Reset proficiency `pf` (`2384` item, `proficiencyinit` cheat): the value goes to 0 and a
/// learnable profession is unlearned with its life skill and the recipes learned through it.
pub fn reset_proficiency(
    state: &ServerState,
    ch: &mut CharacterRecord,
    pf: i32,
) -> BTreeMap<u16, LearnedSkill> {
    if (0..10).contains(&pf) {
        let mut v = proficiency_values_for_char(ch);
        v[pf as usize] = 0.0;
        ch.proficiencies = v;
    }
    if !BASE_SUPPLY_PROFICIENCIES.contains(&(pf as u32)) {
        ch.learned_proficiencies = learned_proficiencies_for_char(ch)
            .into_iter()
            .filter(|&p| p as i32 != pf)
            .collect();
        if let Some(sid) = crate::handlers::life::proficiency_to_life_skill(pf) {
            ch.skills.remove(&sid);
            let ls = &state.game_data.life_skills;
            for ((recipe, _), entry) in &ls.recipes {
                if entry
                    .demand_skill
                    .iter()
                    .any(|d| ls.skill_level_by_id(d).is_some_and(|(s, _)| s == sid))
                {
                    ch.skills.remove(recipe);
                }
            }
        }
    }
    learned_skill_map(ch)
}

/// Charge SP/AR (`DemandPoint`/`DemandAr`) for raising each `(skill, level)` from its stored
/// level; `false` and nothing charged when the character cannot pay.
fn charge_skills(state: &ServerState, ch: &mut CharacterRecord, wanted: &[(u16, u16)]) -> bool {
    let mut running = ch.skills.clone();
    let (mut sp, mut ar) = (0i64, 0i64);
    for &(idx, lv) in wanted {
        let cur = running.get(&idx).copied().unwrap_or(0);
        if lv > cur {
            let (s, a) = state.game_data.skills.learn_cost(idx, cur, lv);
            sp += i64::from(s);
            ar += a;
            running.insert(idx, lv);
        }
    }
    if sp > i64::from(ch.sp) || ar > ch.gold {
        return false;
    }
    ch.sp -= sp as i32;
    ch.gold -= ar;
    true
}

/// Whether a profession (`9000`-`9009`, level and proficiency) or recipe skill (level and
/// profession levels) cannot be learned up to `level`. Combat skills have no entry here.
fn life_skill_refusal(state: &ServerState, ch: &CharacterRecord, skill: u16, level: u16) -> bool {
    let ls = &state.game_data.life_skills;
    let cur = ch.skills.get(&skill).copied().unwrap_or(0);
    let profs = proficiency_values_for_char(ch);
    for lv in cur + 1..=level {
        if let Some(p) = ls.skills.iter().find(|s| s.skill == skill && s.level == lv)
            && (ch.level < p.demand_lv
                || profs
                    .get(p.proficiency_type as usize)
                    .copied()
                    .unwrap_or(0.0)
                    < p.demand_proficiency)
        {
            return true;
        }
        if let Some(r) = ls.recipes.get(&(skill, lv)) {
            if ch.level < r.demand_lv {
                return true;
            }
            for id in &r.demand_skill {
                if let Some((s, need)) = ls.skill_level_by_id(id)
                    && ch.skills.get(&s).copied().unwrap_or(0) < need
                {
                    return true;
                }
            }
        }
    }
    false
}

/// `2050 LearnSkillReq` -> `2051`; a chosen profession counts against the limit of two.
fn handle_learn_skill(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = LearnSkillReq::from_bytes(body).unwrap_or_default();
    let refuse = || LearnSkillAck {
        result: results::INVALID_STATE,
        ..Default::default()
    };
    let level = u16::from(req.level);
    let mut ack = LearnSkillAck {
        result: 0,
        skill_index: req.skill_index,
        level: req.level,
        remain_sp: 0,
        remain_gold: 0,
    };
    if let Some(mut ch) = current(state, sess) {
        if life_skill_refusal(state, &ch, req.skill_index, level) {
            return sess.reply(&refuse(), corr);
        }
        let mut learned = None;
        if let Some(pf) = life_skill_to_proficiency(req.skill_index)
            && !BASE_SUPPLY_PROFICIENCIES.contains(&pf)
        {
            let mut list = learned_proficiencies_for_char(&ch);
            if !list.contains(&pf) {
                if list.len() >= MAX_CHOSEN_PROFICIENCIES {
                    return sess.reply(&refuse(), corr);
                }
                list.push(pf);
            }
            learned = Some(list);
        }
        if !charge_skills(state, &mut ch, &[(req.skill_index, level)]) {
            return sess.reply(&refuse(), corr);
        }
        if let Some(list) = learned {
            ch.learned_proficiencies = list;
        }
        ch.skills.insert(req.skill_index, level);
        save(state, &ch);
        ack.remain_sp = ch.sp;
        ack.remain_gold = ch.gold;
    }
    sess.reply(&ack, corr);
}

fn bare_skill_map(skills: &BTreeMap<u16, u16>) -> BTreeMap<u16, LearnedSkill> {
    skills
        .iter()
        .map(|(&idx, &lv)| {
            (
                idx,
                LearnedSkill {
                    skill_index: idx,
                    level: lv.min(255) as u8,
                    ..Default::default()
                },
            )
        })
        .collect()
}

/// `2697 LearnSkillListReq` (skill tree, one entry per level step) -> `2698`.
fn handle_learn_skill_list(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = LearnSkillListReq::from_bytes(body).unwrap_or_default();
    let wanted: Vec<(u16, u16)> = req
        .skills
        .iter()
        .map(|s| (s.skill_index, u16::from(s.level)))
        .collect();
    let Some(mut ch) = current(state, sess) else {
        return sess.reply(
            &LearnSkillListAck {
                result: 0,
                skills: bare_skill_map(&wanted.iter().copied().collect()),
                remain_sp: 0,
                remain_gold: 0,
            },
            corr,
        );
    };
    if wanted
        .iter()
        .any(|&(i, l)| life_skill_refusal(state, &ch, i, l))
        || !charge_skills(state, &mut ch, &wanted)
    {
        return sess.reply(
            &LearnSkillListAck {
                result: results::INVALID_STATE,
                ..Default::default()
            },
            corr,
        );
    }
    let mut learned = BTreeMap::new();
    for &(idx, lv) in &wanted {
        let new = ch.skills.get(&idx).copied().unwrap_or(0).max(lv);
        ch.skills.insert(idx, new);
        learned.insert(idx, new);
    }
    save(state, &ch);
    sess.reply(
        &LearnSkillListAck {
            result: 0,
            skills: bare_skill_map(&learned),
            remain_sp: ch.sp,
            remain_gold: ch.gold,
        },
        corr,
    );
}

/// `2111 UseLearnSkillItemReq` -> `2112`: a skill book raises the skill by one level.
fn handle_use_learn_skill_item(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = UseLearnSkillItemReq::from_bytes(body).unwrap_or_default();
    let Some(mut ch) = current(state, sess) else {
        return sess.reply(
            &UseLearnSkillItemAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
    };
    let id = req.skill_id as u16;
    let new_lv = ch.skills.get(&id).copied().unwrap_or(0) + 1;
    ch.skills.insert(id, new_lv);
    let mut items = Vec::new();
    let mut item_code = 0;
    if let Some(code) = ch
        .items
        .iter()
        .find(|i| i.uid == req.item_uid)
        .map(|i| i.code.clone())
    {
        item_code = jhash(&code) as i32;
        items.extend(take_from_stack(state, &mut ch, req.item_uid, 1));
    }
    save(state, &ch);
    sess.reply(
        &UseLearnSkillItemAck {
            result: 0,
            skill_id: req.skill_id as i16,
            skill_level: new_lv.min(255) as u8,
            item_code,
            count: 1,
            items,
            sp: ch.sp,
        },
        corr,
    );
}

/// `2579 DualSkillChangeIndexReq` -> `2580`: save the active combat set and load (or start) the
/// other one; life skills stay.
fn handle_dual_skill_change(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let idx = DualSkillChangeIndexReq::from_bytes(body).map_or(0, |r| r.dual_skill_index);
    let Some(mut ch) = current(state, sess) else {
        return sess.reply(
            &DualSkillChangeIndexAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
    };
    let is_life = |k: &u16| life_skill_to_proficiency(*k).is_some();
    let combat: BTreeMap<u16, u16> = ch
        .skills
        .iter()
        .filter(|(k, _)| !is_life(k))
        .map(|(&k, &v)| (k, v))
        .collect();
    let life: BTreeMap<u16, u16> = ch
        .skills
        .iter()
        .filter(|(k, _)| is_life(k))
        .map(|(&k, &v)| (k, v))
        .collect();
    let old = ch.dual_skill_index;
    let saved = darkblood_database::DualSkillSet {
        skills: combat,
        quickslots: ch.quickslots.clone(),
        sp: ch.sp,
    };
    ch.dual_skill_sets.insert(old, saved);
    match ch.dual_skill_sets.get(&idx).cloned() {
        Some(set) => {
            let mut merged: BTreeMap<u16, u16> = set
                .skills
                .into_iter()
                .filter(|(k, _)| !is_life(k))
                .collect();
            merged.extend(life);
            ch.skills = merged;
            ch.quickslots = set.quickslots;
            ch.sp = set.sp;
        }
        None => {
            ch.skills = life;
            ch.quickslots.clear();
            ch.sp = total_ap(&state.game_data, &ch);
        }
    }
    ch.dual_skill_index = idx;
    save(state, &ch);
    sess.reply(
        &DualSkillChangeIndexAck {
            result: 0,
            skills: learned_skill_map(&ch),
            quickslots: quickslots(&ch),
            remain_sp: ch.sp,
            dual_skill_index: idx,
        },
        corr,
    );
}

fn not_found_quality() -> ReadjustQualityAck {
    ReadjustQualityAck {
        result: results::INVEN_ITEM_NOT_FOUND,
        items: Vec::new(),
    }
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        LearnSkillReq::OPCODE => handle_learn_skill(state, sess, corr, body),
        LearnSkillListReq::OPCODE => handle_learn_skill_list(state, sess, corr, body),
        ModifySkillSpeechReq::OPCODE => {
            let req = ModifySkillSpeechReq::from_bytes(body).unwrap_or_default();
            if let Some(mut ch) = current(state, sess) {
                ch.skill_speeches
                    .insert(req.skill_index, req.speech.clone());
                save(state, &ch);
            }
            sess.reply(
                &ModifySkillSpeechAck {
                    result: 0,
                    skill_index: req.skill_index,
                    speech: req.speech,
                },
                corr,
            );
        }
        DeleteSkillSpeechReq::OPCODE => {
            let idx = DeleteSkillSpeechReq::from_bytes(body).map_or(0, |r| r.skill_index);
            if let Some(mut ch) = current(state, sess) {
                ch.skill_speeches.remove(&idx);
                save(state, &ch);
            }
            sess.reply(
                &DeleteSkillSpeechAck {
                    result: 0,
                    skill_index: idx,
                },
                corr,
            );
        }
        UpdateSkillLockedReq::OPCODE => {
            let req = UpdateSkillLockedReq::from_bytes(body).unwrap_or_default();
            if let Some(mut ch) = current(state, sess) {
                let idx = req.skill_index as u16;
                ch.locked_skills.retain(|&s| s != idx);
                if req.locked {
                    ch.locked_skills.push(idx);
                }
                ch.locked_skills.sort_unstable();
                save(state, &ch);
            }
            sess.reply(
                &UpdateSkillLockedAck {
                    result: 0,
                    skill_index: req.skill_index,
                    locked: req.locked,
                },
                corr,
            );
        }
        UseLearnSkillItemReq::OPCODE => handle_use_learn_skill_item(state, sess, corr, body),
        SkillUpdateShowCoolTimeReq::OPCODE => {
            let req = SkillUpdateShowCoolTimeReq::from_bytes(body).unwrap_or_default();
            if let Some(mut ch) = current(state, sess) {
                ch.skill_show_cooltime.retain(|&s| s != req.skill_index);
                if req.show_cooltime {
                    ch.skill_show_cooltime.push(req.skill_index);
                }
                ch.skill_show_cooltime.sort_unstable();
                save(state, &ch);
            }
        }
        ReadjustQualityReq::OPCODE => {
            let req = ReadjustQualityReq::from_bytes(body).unwrap_or_default();
            let Some(mut ch) = current(state, sess) else {
                sess.reply(&not_found_quality(), corr);
                return true;
            };
            let Some(target) = ch
                .items
                .iter()
                .find(|i| i.uid == req.target_item_uid)
                .cloned()
            else {
                sess.reply(&not_found_quality(), corr);
                return true;
            };
            let mut items = vec![target.to_wire(&state.game_data, UPDATE_OWNER)];
            if req.material_item_uid != target.uid
                && ch.items.iter().any(|i| i.uid == req.material_item_uid)
            {
                items.extend(take_from_stack(state, &mut ch, req.material_item_uid, 1));
                save(state, &ch);
            }
            sess.reply(&ReadjustQualityAck { result: 0, items }, corr);
        }
        InitProficiencyReq::OPCODE => {
            let req = InitProficiencyReq::from_bytes(body).unwrap_or_default();
            let Some(mut ch) = current(state, sess) else {
                sess.reply(
                    &InitProficiencyAck {
                        result: results::NO_EXIST_CHAR,
                        ..Default::default()
                    },
                    corr,
                );
                return true;
            };
            let items = take_from_stack(state, &mut ch, req.item_uid, 1)
                .into_iter()
                .collect();
            let skills = reset_proficiency(state, &mut ch, req.pf_index);
            save(state, &ch);
            sess.reply(
                &InitProficiencyAck {
                    result: 0,
                    item_uid: req.item_uid,
                    items,
                    pf_index: req.pf_index,
                    skills,
                },
                corr,
            );
        }
        DualSkillChangeIndexReq::OPCODE => handle_dual_skill_change(state, sess, corr, body),
        _ => return false,
    }
    true
}
