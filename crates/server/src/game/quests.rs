// SPDX-License-Identifier: AGPL-3.0-only
//! Quest progress shared by several domains: EXP and level-ups, objective counters.

use std::collections::HashMap;

use darkblood_database::CharacterRecord;
use darkblood_protocol::messages::quests::{QuestObjective, QuestUpdateNot};
use darkblood_protocol::messages::system::ChangeExpNot;
use darkblood_protocol::types::DEPOT_CONTAINER;

use super::progression::{
    MAX_LEVEL, advance_level, level_up_not, mark_base_count, rune_slate_notices,
};
use crate::state::ServerState;

/// Add EXP, carry the excess across levels (`charstat.lua` `upexp`) and publish the progress:
/// `5087` per level, the Rune Slate notices from Lv 30, then `2021 ChangeExpNot`.
pub fn grant_exp(state: &ServerState, ch: &mut CharacterRecord, exp: i64) {
    if exp <= 0 {
        return;
    }
    let gd = &state.game_data;
    let mut level = ch.level;
    let mut char_exp = ch.exp + exp;
    let mut level_ups = Vec::new();
    while level < MAX_LEVEL {
        let (req, _, _) = gd.character.level_stat(ch.char_class, level);
        if req <= 0 || char_exp < req {
            break;
        }
        char_exp -= req;
        level += 1;
        advance_level(gd, ch, level, char_exp);
        level_ups.push(level_up_not(ch));
    }
    ch.exp = char_exp;
    for n in &level_ups {
        state.send_msg_to(ch.id, n);
    }
    if !level_ups.is_empty() && level >= 30 {
        let base = ch.mark_base_count.max(mark_base_count(level));
        if !ch.mark_active || base > ch.mark_base_count {
            ch.mark_active = true;
            ch.mark_base_count = base;
            let (tab, item) = rune_slate_notices(ch, base);
            state.send_msg_to(ch.id, &tab);
            state.send_msg_to(ch.id, &item);
        }
    }
    state.send_msg_to(
        ch.id,
        &ChangeExpNot {
            exp_total: char_exp as i32,
            total_gain_exp: exp as i32,
            ..Default::default()
        },
    );
}

/// Quest objective counts of `quest_id` (missions in its chain).
fn mission_count(state: &ServerState, quest_id: u32) -> usize {
    state
        .game_data
        .quests
        .chain_entries
        .iter()
        .filter(|(q, _, _)| *q == quest_id)
        .count()
}

/// Item collection objectives (mission type 1) from the inventory (depot excluded); `2075` on change.
pub fn check_quest_item_objectives(state: &ServerState, ch: &mut CharacterRecord) -> bool {
    if ch.active_quests.is_empty() {
        return false;
    }
    let mut counts: HashMap<&str, i64> = HashMap::new();
    for it in ch.items.iter().filter(|i| i.container != DEPOT_CONTAINER) {
        *counts.entry(it.code.as_str()).or_default() += i64::from(it.count);
    }
    let counts: HashMap<String, i64> = counts.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
    let objectives = state.game_data.quests.item_objectives();
    let mut updates = Vec::new();
    let quest_ids: Vec<u32> = ch.active_quests.keys().copied().collect();
    for qid in quest_ids {
        let needed = mission_count(state, qid);
        let Some(rec) = ch.active_quests.get_mut(&qid) else {
            continue;
        };
        if rec.counters.len() < needed {
            rec.counters.resize(needed, 0);
        }
        for (code, list) in &objectives {
            let have = counts.get(code).copied().unwrap_or(0);
            for &(target_q, idx, target) in list {
                if target_q != qid {
                    continue;
                }
                if rec.counters.len() <= idx {
                    rec.counters.resize(idx + 1, 0);
                }
                let value = i64::from(target).min(have) as i32;
                if rec.counters[idx] != value {
                    rec.counters[idx] = value;
                    updates.push(QuestObjective {
                        quest_id: qid,
                        objective_index: idx as i32,
                        count: value,
                    });
                }
            }
        }
    }
    if updates.is_empty() {
        return false;
    }
    state.send_msg_to(ch.id, &QuestUpdateNot { updates });
    true
}

/// Advance kill objectives (mission type 0) of `monster_id`; one `2075` per counter change.
pub fn update_quest_monsters(
    state: &ServerState,
    ch: &mut CharacterRecord,
    monster_id: &str,
) -> bool {
    let mut changed = false;
    for (qid, idx, target) in state.game_data.quests.monster_objectives(monster_id) {
        let Some(rec) = ch.active_quests.get_mut(&qid) else {
            continue;
        };
        if rec.counters.len() <= idx {
            rec.counters.resize(idx + 1, 0);
        }
        if rec.counters[idx] < target as i32 {
            rec.counters[idx] += 1;
            changed = true;
            state.send_msg_to(
                ch.id,
                &QuestUpdateNot {
                    updates: vec![QuestObjective {
                        quest_id: qid,
                        objective_index: idx as i32,
                        count: rec.counters[idx],
                    }],
                },
            );
        }
    }
    changed
}

/// Remove the items a collection quest asked for (mission type 1 targets) from the inventory.
pub fn take_quest_items(state: &ServerState, ch: &mut CharacterRecord, quest_id: u32) {
    for (code, list) in state.game_data.quests.item_objectives() {
        for (qid, _, target) in list {
            if qid != quest_id {
                continue;
            }
            let mut remaining = target;
            ch.items.retain_mut(|item| {
                if item.code != code || remaining == 0 || item.container == DEPOT_CONTAINER {
                    return true;
                }
                let count = u32::from(item.count);
                if count <= remaining {
                    remaining -= count;
                    return false;
                }
                item.count = (count - remaining) as u16;
                remaining = 0;
                true
            });
        }
    }
}
