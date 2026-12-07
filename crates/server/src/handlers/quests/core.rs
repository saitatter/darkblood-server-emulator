// SPDX-License-Identifier: AGPL-3.0-only
//! Quests: NPC first meet (`2094`), accept (`2073`), complete (`2076`), abandon (`2078`).

use std::sync::Arc;

use darkblood_database::{ActiveQuestRecord, CharacterRecord, ItemRecord};
use darkblood_protocol::messages::events::NpcFirstMeetAck;
use darkblood_protocol::messages::inventory::DragItemAck;
use darkblood_protocol::messages::quests::{
    NpcFirstMeetReq, QuestCompleteAck, QuestCompleteReq, QuestGiveupAck, QuestGiveupReq,
    QuestObjective, QuestStartAck, QuestStartReq, QuestUpdateNot,
};
use darkblood_protocol::messages::system::{ChangeExpNot, LevelUpNot};
use darkblood_protocol::types::{Item, UPDATE_OWNER};

use crate::state::ServerState;
use crate::transport::GameSession;

/// Collect free `(container, slot)` cells across all equipped non-equipment bags in UI order.
fn free_bag_cells(ch: &CharacterRecord) -> Vec<(i64, u8)> {
    let mut inv_bags: Vec<_> = ch.bags.iter().filter(|b| b.bag_id != 1).collect();
    inv_bags.sort_by_key(|b| b.slot);
    let mut cells = Vec::new();
    for b in &inv_bags {
        let cap = b.capacity.max(5);
        for s in 0..cap {
            if !ch
                .items
                .iter()
                .any(|i| i.container == b.bag_id && i.slot == s)
            {
                cells.push((b.bag_id, s));
            }
        }
    }
    cells
}

/// Insert `(item_code, count)` entries into free bag cells, returning their wire records.
fn grant_items_to_bags(
    state: &ServerState,
    ch: &mut CharacterRecord,
    items: &[(String, u16)],
) -> Option<Vec<Item>> {
    if items.is_empty() {
        return Some(Vec::new());
    }
    let cells = free_bag_cells(ch);
    if cells.len() < items.len() {
        return None;
    }
    let mut out = Vec::with_capacity(items.len());
    for ((code, count), (container, slot)) in items.iter().zip(cells) {
        let uid = ch.alloc_item_uid();
        let rec = ItemRecord {
            uid,
            code: code.clone(),
            container,
            slot,
            count: (*count).max(1),
            durability: state.game_data.items.max_durability(code),
            upgrade: 0xffff,
            quality: 0,
            rand_attrs: Vec::new(),
            dyes: Vec::new(),
        };
        out.push(rec.to_wire(UPDATE_OWNER));
        ch.items.push(rec);
    }
    Some(out)
}

/// Update item-collection objectives for active quests based on current inventory counts.
fn check_quest_item_objectives(
    state: &ServerState,
    ch: &mut CharacterRecord,
) -> Vec<QuestObjective> {
    let mut updates = Vec::new();
    let active_ids: Vec<u32> = ch.active_quests.keys().copied().collect();
    for qid in active_ids {
        let Some(chain) = state.game_data.quests.chains.get(&qid) else {
            continue;
        };
        for (idx, mid) in chain.iter().enumerate() {
            let Some(m) = state.game_data.quests.missions.get(mid) else {
                continue;
            };
            // Count matching items in non-equipment bags
            let owned: u32 = ch
                .items
                .iter()
                .filter(|i| i.container != 1 && i.code == m.target_id)
                .map(|i| u32::from(i.count))
                .sum();
            if owned == 0 {
                continue;
            }
            let capped = owned.min(m.target_value.max(1)) as i32;
            if let Some(rec) = ch.active_quests.get_mut(&qid) {
                if rec.counters.len() <= idx {
                    rec.counters.resize(idx + 1, 0);
                }
                if rec.counters[idx] != capped {
                    rec.counters[idx] = capped;
                    updates.push(QuestObjective {
                        quest_id: qid,
                        objective_index: idx as i32,
                        count: capped,
                    });
                }
            }
        }
    }
    updates
}

/// `2094 NpcFirstMeetReq` -> `2095 NpcFirstMeetAck`.
pub fn handle_npc_first_meet(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, NpcFirstMeetReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && !ch.met_npcs.contains(&req.npc_id)
    {
        ch.met_npcs.push(req.npc_id);
        let _ = state.db.save_character(&ch);
    }
    let ack = NpcFirstMeetAck {
        result: 0,
        npc_id: req.npc_id,
    };
    sess.handle
        .send_event(NpcFirstMeetAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2073 QuestStartReq` -> `2074 QuestStartAck` (+ unsolicited `2037 DragItemAck` for offer items).
pub fn handle_quest_start(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, QuestStartReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };

    let already_active = ch.active_quests.contains_key(&req.quest_id);
    let offered: Vec<(String, u16)> = if !already_active {
        state
            .game_data
            .quests
            .quests
            .get(&req.quest_id)
            .filter(|q| !q.offer_group.is_empty())
            .and_then(|q| state.game_data.quests.item_groups.get(&q.offer_group))
            .map(|entries| {
                entries
                    .iter()
                    .map(|e| (e.item_code.clone(), e.count.max(1)))
                    .collect()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let Some(offered_wire) = grant_items_to_bags(state, &mut ch, &offered) else {
        let ack = QuestStartAck {
            result: 52, // INVEN_FULL
            quest_id: req.quest_id,
            ..Default::default()
        };
        sess.handle
            .send_event(QuestStartAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    let uid = if let Some(existing) = ch.active_quests.get(&req.quest_id) {
        existing.uid
    } else {
        let new_uid = state.alloc_uid();
        let mission_count = state
            .game_data
            .quests
            .chains
            .get(&req.quest_id)
            .map(|c| c.len())
            .unwrap_or(0);
        ch.active_quests.insert(
            req.quest_id,
            ActiveQuestRecord {
                quest_id: req.quest_id,
                uid: new_uid,
                tracked: true,
                counters: vec![0; mission_count],
                start_time: 0,
            },
        );
        new_uid
    };

    let obj_updates = check_quest_item_objectives(state, &mut ch);
    let _ = state.db.save_character(&ch);

    let ack = QuestStartAck {
        result: 0,
        quest_uid: uid,
        quest_id: req.quest_id,
        ..Default::default()
    };
    sess.handle
        .send_event(QuestStartAck::OPCODE, &ack.to_bytes(), corr);

    if !offered_wire.is_empty() {
        let offer_ack = DragItemAck {
            result: 0,
            items: offered_wire,
        };
        sess.handle
            .send_event(DragItemAck::OPCODE, &offer_ack.to_bytes(), 0);
    }
    if !obj_updates.is_empty() {
        let up = QuestUpdateNot {
            updates: obj_updates,
        };
        sess.handle
            .send_event(QuestUpdateNot::OPCODE, &up.to_bytes(), 0);
    }
}

/// `2076 QuestCompleteReq` -> `2077 QuestCompleteAck` + `5096 LevelUpNot` + `5086 ChangeExpNot`.
pub fn handle_quest_complete(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, QuestCompleteReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };

    let already_done = ch.completed_quests.contains(&req.quest_id);
    let opts = state.options.read().clone();
    let qdef = state.game_data.quests.quests.get(&req.quest_id);

    let (gain_exp, gain_gold, gain_gp) = if !already_done {
        qdef.map(|q| {
            (
                (q.exp as f64 * opts.exp_multiplier) as i64,
                (q.gold as f64 * opts.gold_multiplier) as i64,
                (q.gp as f64 * opts.gp_multiplier) as i32,
            )
        })
        .unwrap_or((0, 0, 0))
    } else {
        (0, 0, 0)
    };

    let mut reward_specs: Vec<(String, u16)> = Vec::new();
    if !already_done && let Some(q) = qdef {
        if !q.reward_group.is_empty()
            && let Some(entries) = state.game_data.quests.item_groups.get(&q.reward_group)
        {
            for e in entries {
                reward_specs.push((e.item_code.clone(), e.count.max(1)));
            }
        }
        if req.select_index >= 0
            && !q.select_group.is_empty()
            && let Some(entries) = state.game_data.quests.item_groups.get(&q.select_group)
            && let Some(chosen) = entries.get(req.select_index as usize)
        {
            reward_specs.push((chosen.item_code.clone(), chosen.count.max(1)));
        }
    }

    // Consume quest offer items (e.g. delivery letters) when turning in the quest.
    let mut vacated_wire: Vec<Item> = Vec::new();
    if !already_done
        && let Some(q) = qdef
        && !q.offer_group.is_empty()
        && let Some(entries) = state.game_data.quests.item_groups.get(&q.offer_group)
    {
        for e in entries {
            let mut need = e.count.max(1);
            let mut idx = 0;
            while need > 0 && idx < ch.items.len() {
                if ch.items[idx].container != 1 && ch.items[idx].code == e.item_code {
                    if ch.items[idx].count <= need {
                        need -= ch.items[idx].count;
                        let rem = ch.items.remove(idx);
                        vacated_wire.push(Item::vacated_slot(
                            rem.container,
                            rem.slot,
                            UPDATE_OWNER,
                        ));
                        continue;
                    } else {
                        ch.items[idx].count -= need;
                        need = 0;
                        vacated_wire.push(ch.items[idx].to_wire(UPDATE_OWNER));
                    }
                }
                idx += 1;
            }
        }
    }

    let Some(mut reward_wire) = grant_items_to_bags(state, &mut ch, &reward_specs) else {
        let ack = QuestCompleteAck {
            result: 52, // INVEN_FULL
            quest_id: req.quest_id,
            total: ch.gold,
            ..Default::default()
        };
        sess.handle
            .send_event(QuestCompleteAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    vacated_wire.append(&mut reward_wire);

    ch.active_quests.remove(&req.quest_id);
    if !already_done {
        ch.completed_quests.push(req.quest_id);
    }

    ch.gold += gain_gold;
    ch.gp += gain_gp;

    // Carry EXP across level-ups and emit 5096 LevelUpNot on each level gained.
    let mut level_nots = Vec::new();
    if gain_exp > 0 {
        ch.exp += gain_exp;
        let base_class = ch.char_class & 0x0f;
        while ch.level < 60 {
            let req_exp = state
                .game_data
                .character
                .char_stats
                .get(&(base_class, ch.level))
                .map(|r| r.up_exp)
                .unwrap_or(0);
            if req_exp <= 0 || ch.exp < req_exp {
                break;
            }
            ch.exp -= req_exp;
            ch.level += 1;
            let total_ap = state.game_data.character.total_ap(ch.level).max(0) as u32;
            let remaining_ap = total_ap.saturating_sub(ch.sp_spent.max(0) as u32);
            level_nots.push(LevelUpNot {
                ap_slots: vec![remaining_ap, remaining_ap],
                char_uid: ch.id,
                new_level: ch.level as u8,
                exp: ch.exp as u32,
                total_ap,
                flag: false,
            });
        }
        if let Some(p) = state.online.write().get_mut(&ch.id) {
            p.level = ch.level;
        }
    }

    if !already_done {
        ch.roulette_points = (ch.roulette_points + 6.0).min(100.0);
    }

    let promoted = if let Some(&promo_class) = state.game_data.quests.promotions.get(&req.quest_id)
    {
        ch.char_class = promo_class;
        if let Some(p) = state.online.write().get_mut(&ch.id) {
            p.char_class = promo_class;
        }
        Some(promo_class)
    } else {
        None
    };
    let _ = state.db.save_character(&ch);

    if let Some(new_class) = promoted {
        let total_ap = state.game_data.character.total_ap(ch.level).max(0) as u32;
        let remaining_ap = total_ap.saturating_sub(ch.sp_spent.max(0) as u32);
        let promo_not = darkblood_protocol::messages::system::PromotionNot {
            result: 0,
            new_class,
            sp: remaining_ap as i32,
            skills: crate::handlers::build_learned_skills(&ch),
        };
        sess.handle.send_event(
            darkblood_protocol::messages::system::PromotionNot::OPCODE,
            &promo_not.to_bytes(),
            0,
        );
    }

    for lvl_not in level_nots {
        sess.handle
            .send_event(LevelUpNot::OPCODE, &lvl_not.to_bytes(), 0);
    }
    if gain_exp > 0 {
        let exp_not = ChangeExpNot {
            exp_total: ch.exp as i32,
            basic_exp: gain_exp as i32,
            total_gain_exp: gain_exp as i32,
            ..Default::default()
        };
        sess.handle
            .send_event(ChangeExpNot::OPCODE, &exp_not.to_bytes(), 0);
    }

    let ack = QuestCompleteAck {
        result: 0,
        quest_id: req.quest_id,
        select_index: req.select_index,
        total: ch.gold,
        items: vacated_wire,
        exp: gain_exp as i32,
        gp: gain_gp,
        ..Default::default()
    };
    sess.handle
        .send_event(QuestCompleteAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2078 QuestGiveupReq` -> `2079 QuestGiveupAck`.
pub fn handle_quest_giveup(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, QuestGiveupReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        ch.active_quests.remove(&req.quest_id);
        let _ = state.db.save_character(&ch);
    }
    let ack = QuestGiveupAck {
        result: 0,
        quest_ids: vec![req.quest_id],
        ..Default::default()
    };
    sess.handle
        .send_event(QuestGiveupAck::OPCODE, &ack.to_bytes(), corr);
}
