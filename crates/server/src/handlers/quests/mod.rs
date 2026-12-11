// SPDX-License-Identifier: AGPL-3.0-only
//! Quests: start (`2073`/`2346`), complete (`2076`), the journal (give up, fail, discard, tracker,
//! tag), NPC missions (`2113`), NPC seals and quest item drops, and promotion trials.

use darkblood_database::{ActiveQuestRecord, CharacterRecord, TempSkillsRecord};
use darkblood_protocol::messages::commerce::RoulettePointInsertNot;
use darkblood_protocol::messages::inventory::{AssignQuickslotAck, DragItemAck};
use darkblood_protocol::messages::quests::{
    GetQuestTagAck, GetQuestTagReq, NpcSealItemAck, NpcSealItemReq, QuestAlimiChangeNot,
    QuestCompleteAck, QuestCompleteReq, QuestDiscardAck, QuestDiscardReq, QuestFailAck,
    QuestFailReq, QuestGiveupAck, QuestGiveupReq, QuestItemDropAck, QuestItemDropReq,
    QuestObjective, QuestSpecialInfo, QuestStartAck, QuestStartReq, QuestStartSpecial,
    QuestUpdateMissionAck, QuestUpdateMissionReq, QuestUpdateNot, TutorialQuestStartAck,
    TutorialQuestStartReq,
};
use darkblood_protocol::messages::skills::LearnSkillAck;
use darkblood_protocol::messages::system::PromotionNot;
use darkblood_protocol::results;
use darkblood_protocol::types::UPDATE_OWNER;

use crate::game::inventory::{add_reward_items, free_cells, slots_needed};
use crate::game::progression::{add_roulette_points, total_ap};
use crate::game::quests::{check_quest_item_objectives, grant_exp, take_quest_items};
use crate::handlers::lobby::select::learned_skill_map;
use crate::state::ServerState;
use crate::transport::GameSession;

/// Tutorial quest `Q0882S01` (two hog objectives).
const TUTORIAL_QUEST_ID: u32 = 0x34c5_8e7c;
/// The client tracks at most 5 quests at a time.
const MAX_TRACKED: usize = 5;
/// Share of quest gold that feeds the roulette jackpot (`DictRoulette:LoadSavingAr`).
const ROULETTE_SAVING_AR_RATE: f64 = 0.2;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

fn save(state: &ServerState, ch: &CharacterRecord) {
    let _ = state.db.save_character(ch);
}

fn mission_count(state: &ServerState, quest_id: u32) -> usize {
    state
        .game_data
        .quests
        .chain_entries
        .iter()
        .filter(|(q, _, _)| *q == quest_id)
        .count()
}

/// `(exp, gold, gp, items)` of a completed quest; `select` picks one `SelectItemG` reward.
pub fn quest_rewards(
    state: &ServerState,
    quest_id: u32,
    select: i32,
) -> (i64, i64, i32, Vec<(String, u32)>) {
    let q = &state.game_data.quests;
    let Some(def) = q.quests.get(&quest_id) else {
        return (0, 0, 0, Vec::new());
    };
    let mut items: Vec<(String, u32)> = q
        .item_groups
        .get(&def.reward_group)
        .map(|g| {
            g.iter()
                .map(|e| (e.item_code.clone(), u32::from(e.count)))
                .collect()
        })
        .unwrap_or_default();
    if let Some(choice) = q
        .item_groups
        .get(&def.select_group)
        .and_then(|g| usize::try_from(select).ok().and_then(|i| g.get(i)))
    {
        items.push((choice.item_code.clone(), u32::from(choice.count)));
    }
    (def.exp, def.gold, def.gp, items)
}

/// Add an active quest (counters per mission); returns its uid.
pub fn activate_quest(state: &ServerState, ch: &mut CharacterRecord, quest_id: u32) -> i64 {
    if let Some(q) = ch.active_quests.get(&quest_id) {
        return q.uid;
    }
    let uid = ch.active_quests.values().map(|q| q.uid).max().unwrap_or(0) + 1;
    let tracked = ch.active_quests.values().filter(|q| q.tracked).count() < MAX_TRACKED;
    let missions = match mission_count(state, quest_id) {
        0 if quest_id == TUTORIAL_QUEST_ID => 2,
        n => n,
    };
    ch.active_quests.insert(
        quest_id,
        ActiveQuestRecord {
            quest_id,
            uid,
            tracked,
            counters: vec![0; missions],
            start_time: 0,
        },
    );
    uid
}

/// Grant the two temporary skills chosen for a promotion trial (`PromotionLv=1`) at level 1;
/// `2051` per skill and the `QuestSpecialInfo` that activates the HUD `TempSkillSet`.
fn grant_temp_skills(
    state: &ServerState,
    sess: &GameSession,
    ch: &mut CharacterRecord,
    quest_id: u32,
    target_class: u16,
    hashes: &[u32],
) -> QuestSpecialInfo {
    let indices: Vec<u16> = hashes
        .iter()
        .filter_map(|h| state.game_data.quests.temp_skills_by_hash.get(h).copied())
        .take(2)
        .collect();
    if indices.is_empty() {
        return QuestSpecialInfo::default();
    }
    let mut granted = ch
        .temp_skills
        .as_ref()
        .filter(|t| t.quest_id == quest_id)
        .map(|t| t.granted.clone())
        .unwrap_or_default();
    for &idx in &indices {
        if let std::collections::btree_map::Entry::Vacant(e) = ch.skills.entry(idx) {
            e.insert(1);
            if !granted.contains(&idx) {
                granted.push(idx);
            }
        }
    }
    ch.temp_skills = Some(TempSkillsRecord {
        quest_id,
        target_class,
        skills: indices.clone(),
        granted,
    });
    for &idx in &indices {
        sess.send(&LearnSkillAck {
            result: 0,
            skill_index: idx,
            level: ch.skills.get(&idx).copied().unwrap_or(1).min(255) as u8,
            remain_sp: ch.sp,
            remain_gold: ch.gold,
        });
    }
    QuestSpecialInfo {
        action_type: 1,
        skill_1_index: target_class,
        skill_1_value: i32::from(indices[0]),
        skill_2_index: indices.get(1).map_or(-1, |&v| i32::from(v)),
        skill_2_value: quest_id as i32,
    }
}

/// Remove skill quickslots matching `remove`; returns the cleared `(type, slot)` pairs.
fn drop_skill_quickslots(ch: &mut CharacterRecord, remove: impl Fn(i32) -> bool) -> Vec<(u8, u8)> {
    let mut cleared = Vec::new();
    ch.quickslots.retain(|q| {
        if q.kind == 1 && remove(q.ref_id) {
            cleared.push((1, q.slot));
            false
        } else {
            true
        }
    });
    cleared.sort_by_key(|c| c.1);
    cleared
}

fn send_cleared_quickslots(sess: &GameSession, cleared: &[(u8, u8)]) {
    for &(slot_type, slot_num) in cleared {
        sess.send(&AssignQuickslotAck {
            result: 0,
            slot_type,
            slot_num,
            ref_id: -1,
            ref_uid: -1,
        });
    }
    if !cleared.is_empty() {
        sess.send(&DragItemAck::default());
    }
}

/// Undo a promotion trial's temporary skills when `quest_id` owns them (action type 3).
fn clear_temp_skills(ch: &mut CharacterRecord, quest_id: u32) -> (QuestSpecialInfo, Vec<(u8, u8)>) {
    let Some(ts) = ch.temp_skills.clone().filter(|t| t.quest_id == quest_id) else {
        return (QuestSpecialInfo::default(), Vec::new());
    };
    let removed = if ts.granted.is_empty() {
        ts.skills.clone()
    } else {
        ts.granted.clone()
    };
    for idx in &removed {
        ch.skills.remove(idx);
    }
    let cleared = drop_skill_quickslots(ch, |r| removed.iter().any(|&s| i32::from(s) == r));
    let info = QuestSpecialInfo {
        action_type: 3,
        skill_1_index: ts.target_class,
        skill_1_value: ts.skills.first().map_or(-1, |&v| i32::from(v)),
        skill_2_index: ts.skills.get(1).map_or(-1, |&v| i32::from(v)),
        skill_2_value: quest_id as i32,
    };
    ch.temp_skills = None;
    (info, cleared)
}

/// Final class-promotion quests switch the class, reset combat skills and refund AP (`2283`);
/// professions are kept.
fn promote_after_quest(
    state: &ServerState,
    sess: &GameSession,
    ch: &mut CharacterRecord,
    quest_id: u32,
) {
    let Some(&new_class) = state.game_data.quests.promotions.get(&quest_id) else {
        return;
    };
    let cur = ch.char_class;
    if cur & 0x0f != new_class & 0x0f || cur == new_class {
        return;
    }
    let sp = total_ap(&state.game_data, ch);
    let life: std::collections::BTreeMap<u16, u16> = ch
        .skills
        .iter()
        .filter(|(k, _)| crate::handlers::skills::life_skill_to_proficiency(**k).is_some())
        .map(|(&k, &v)| (k, v))
        .collect();
    ch.char_class = new_class;
    ch.sp = sp;
    ch.total_ap = sp;
    ch.skills = life.clone();
    ch.locked_skills.clear();
    ch.skill_show_cooltime.clear();
    ch.dual_skill_sets.clear();
    ch.temp_skills = None;
    let cleared = drop_skill_quickslots(ch, |r| {
        u16::try_from(r).map_or(true, |k| !life.contains_key(&k))
    });
    save(state, ch);
    let mut only_life = ch.clone();
    only_life.skill_speeches.clear();
    sess.send(&PromotionNot {
        result: 0,
        new_class,
        sp,
        skills: learned_skill_map(&only_life),
    });
    send_cleared_quickslots(sess, &cleared);
}

/// `2073 QuestStartReq` -> `2074`: activate the quest, hand over its offered items (`2037`) and
/// grant promotion-trial skills.
fn handle_quest_start(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = QuestStartReq::from_bytes(body).ok();
    let quest_id = req.as_ref().map_or(0, |r| r.quest_id);
    let special = req
        .as_ref()
        .filter(|r| r.special.len() >= 18)
        .and_then(|r| QuestStartSpecial::from_bytes(&r.special).ok());
    let (target_class, hashes) = special.map_or((0xffff, Vec::new()), |s| {
        (s.target_class, vec![s.skill_1, s.skill_2])
    });
    let gd = &state.game_data;
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &QuestStartAck {
                quest_id,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let mut offered = Vec::new();
    if !ch.active_quests.contains_key(&quest_id) {
        let group = gd
            .quests
            .quests
            .get(&quest_id)
            .map(|q| q.offer_group.clone())
            .unwrap_or_default();
        offered = gd
            .quests
            .item_groups
            .get(&group)
            .map(|g| {
                g.iter()
                    .map(|e| (e.item_code.clone(), u32::from(e.count)))
                    .collect()
            })
            .unwrap_or_default();
        if !offered.is_empty() && free_cells(&ch).len() < slots_needed(gd, Some(&ch), &offered) {
            sess.reply(
                &QuestStartAck {
                    result: results::INVEN_FULL as _,
                    quest_id,
                    ..Default::default()
                },
                corr,
            );
            return;
        }
    }
    let uid = activate_quest(state, &mut ch, quest_id);
    let info = grant_temp_skills(state, sess, &mut ch, quest_id, target_class, &hashes);
    save(state, &ch);
    sess.reply(
        &QuestStartAck {
            result: 0,
            quest_id,
            quest_uid: uid,
            info,
            items: Vec::new(),
        },
        corr,
    );
    if !offered.is_empty() {
        let stored = add_reward_items(gd, &mut ch, &offered);
        sess.send(&DragItemAck {
            result: 0,
            items: stored
                .iter()
                .map(|&i| ch.items[i].to_wire(gd, UPDATE_OWNER))
                .collect(),
        });
    }
    check_quest_item_objectives(state, &mut ch);
    save(state, &ch);
}

/// `2346 TutorialQuestStartReq` -> `2347`, then `2074` so the client lists the quest.
fn handle_tutorial_quest_start(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let quest_id = TutorialQuestStartReq::from_bytes(body).map_or(0, |r| r.quest_id);
    let mut uid = 0;
    if let Some(mut ch) = current(state, sess) {
        uid = activate_quest(state, &mut ch, quest_id);
        if let Some(q) = ch.active_quests.get_mut(&quest_id) {
            q.counters.iter_mut().for_each(|c| *c = 0);
        }
        save(state, &ch);
    }
    sess.reply(&TutorialQuestStartAck { result: 0 }, corr);
    sess.send(&QuestStartAck {
        result: 0,
        quest_id,
        quest_uid: uid,
        ..Default::default()
    });
}

/// `2076 QuestCompleteReq` -> `2077`: rewards once (EXP, AR, GP, items), roulette points and
/// class promotion. Collected quest items are taken; full bags refuse.
fn handle_quest_complete(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let gd = &state.game_data;
    let req = QuestCompleteReq::from_bytes(body).ok();
    let (quest_id, select) = req.map_or((0, -1), |r| (r.quest_id, r.select_index));
    let (mut exp, mut gold, mut gp, items) = quest_rewards(state, quest_id, select);
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &QuestCompleteAck {
                quest_id,
                total: gold,
                exp: exp as i32,
                gp,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let already = ch.completed_quests.contains(&quest_id);
    if already {
        (exp, gold, gp) = (0, 0, 0);
    } else {
        let mut probe = ch.clone();
        take_quest_items(state, &mut probe, quest_id);
        if slots_needed(gd, Some(&probe), &items) > free_cells(&probe).len() {
            sess.reply(
                &QuestCompleteAck {
                    result: results::INVEN_FULL as _,
                    quest_id,
                    total: ch.gold,
                    ..Default::default()
                },
                corr,
            );
            return;
        }
        ch.items = probe.items;
    }
    ch.active_quests.remove(&quest_id);
    if !ch.completed_quests.contains(&quest_id) {
        ch.completed_quests.push(quest_id);
    }
    ch.gold += gold;
    let stored = if already {
        Vec::new()
    } else {
        add_reward_items(gd, &mut ch, &items)
    };
    let wire_items = stored
        .iter()
        .map(|&i| ch.items[i].to_wire(gd, UPDATE_OWNER))
        .collect();
    grant_exp(state, &mut ch, exp);
    save(state, &ch);
    sess.reply(
        &QuestCompleteAck {
            result: 0,
            quest_id,
            total: ch.gold,
            exp: exp as i32,
            gp,
            items: wire_items,
            ..Default::default()
        },
        corr,
    );
    if !already {
        let pts = add_roulette_points(&mut ch, 2);
        if gold > 0 {
            let add = ((gold as f64 * ROULETTE_SAVING_AR_RATE) as i64).max(1);
            state
                .roulette_jackpot
                .fetch_add(add, std::sync::atomic::Ordering::Relaxed);
        }
        save(state, &ch);
        sess.send(&RoulettePointInsertNot {
            roulette_points: pts,
        });
        promote_after_quest(state, sess, &mut ch, quest_id);
    }
}

/// Drop an active quest and undo its trial skills: `(special info, cleared quickslots)`.
fn drop_active_quest(
    state: &ServerState,
    sess: &GameSession,
    quest_id: u32,
) -> (QuestSpecialInfo, Vec<(u8, u8)>) {
    let Some(mut ch) = current(state, sess) else {
        return (QuestSpecialInfo::default(), Vec::new());
    };
    if ch.active_quests.remove(&quest_id).is_none() {
        return (QuestSpecialInfo::default(), Vec::new());
    }
    let out = clear_temp_skills(&mut ch, quest_id);
    save(state, &ch);
    out
}

/// `2113 QuestUpdateMissionReq` (NPC missions, type 5): completes the mission's objectives.
fn handle_update_mission(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let mission = QuestUpdateMissionReq::from_bytes(body)
        .map(|r| r.mission_id)
        .unwrap_or_default();
    if let Some(mut ch) = current(state, sess) {
        let mut updates = Vec::new();
        for (qid, idx, mid) in &state.game_data.quests.chain_entries {
            if *mid != mission {
                continue;
            }
            let target = state
                .game_data
                .quests
                .missions
                .get(mid)
                .map_or(1, |m| m.target_value) as i32;
            if let Some(rec) = ch.active_quests.get_mut(qid) {
                if rec.counters.len() <= *idx {
                    rec.counters.resize(idx + 1, 0);
                }
                rec.counters[*idx] = target;
                updates.push(QuestObjective {
                    quest_id: *qid,
                    objective_index: *idx as i32,
                    count: target,
                });
            }
        }
        if !updates.is_empty() {
            save(state, &ch);
            sess.send(&QuestUpdateNot { updates });
        }
    }
    sess.reply(&QuestUpdateMissionAck { result: 0 }, corr);
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        QuestStartReq::OPCODE => handle_quest_start(state, sess, corr, body),
        TutorialQuestStartReq::OPCODE => handle_tutorial_quest_start(state, sess, corr, body),
        QuestCompleteReq::OPCODE => handle_quest_complete(state, sess, corr, body),
        QuestGiveupReq::OPCODE | QuestFailReq::OPCODE | QuestDiscardReq::OPCODE => {
            let quest_id = match opcode {
                QuestGiveupReq::OPCODE => {
                    QuestGiveupReq::from_bytes(body).map_or(0, |r| r.quest_id)
                }
                QuestFailReq::OPCODE => QuestFailReq::from_bytes(body).map_or(0, |r| r.quest_id),
                _ => QuestDiscardReq::from_bytes(body).map_or(0, |r| r.quest_id),
            };
            let (info, cleared) = drop_active_quest(state, sess, quest_id);
            let quest_ids = if quest_id != 0 {
                vec![quest_id]
            } else {
                Vec::new()
            };
            match opcode {
                QuestGiveupReq::OPCODE => sess.reply(
                    &QuestGiveupAck {
                        result: 0,
                        quest_ids,
                        info,
                        ..Default::default()
                    },
                    corr,
                ),
                QuestFailReq::OPCODE => sess.reply(
                    &QuestFailAck {
                        result: 0,
                        quest_ids,
                        info,
                        ..Default::default()
                    },
                    corr,
                ),
                _ => sess.reply(
                    &QuestDiscardAck {
                        result: 0,
                        quest_ids,
                        info,
                        ..Default::default()
                    },
                    corr,
                ),
            }
            send_cleared_quickslots(sess, &cleared);
        }
        QuestAlimiChangeNot::OPCODE => {
            if let (Some(mut ch), Ok(req)) =
                (current(state, sess), QuestAlimiChangeNot::from_bytes(body))
                && let Some(q) = ch.active_quests.get_mut(&req.quest_id)
            {
                q.tracked = req.tracked;
                save(state, &ch);
            }
        }
        GetQuestTagReq::OPCODE => sess.reply(
            &GetQuestTagAck {
                result: 0,
                tag: String::new(),
            },
            corr,
        ),
        QuestUpdateMissionReq::OPCODE => handle_update_mission(state, sess, corr, body),
        NpcSealItemReq::OPCODE => {
            let uid = NpcSealItemReq::from_bytes(body).map_or(0, |r| r.item_uid);
            let ch = current(state, sess);
            let item = ch
                .as_ref()
                .and_then(|c| c.items.iter().find(|i| i.uid == uid));
            let ack = match (&ch, item) {
                (Some(c), Some(i)) => NpcSealItemAck {
                    result: 0,
                    items: vec![i.to_wire(&state.game_data, UPDATE_OWNER)],
                    remain_gold: c.gold,
                },
                _ => NpcSealItemAck {
                    result: results::INVEN_ITEM_NOT_FOUND,
                    ..Default::default()
                },
            };
            sess.reply(&ack, corr);
        }
        QuestItemDropReq::OPCODE => {
            let r = QuestItemDropReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &QuestItemDropAck {
                    result: 0,
                    mission_id: r.mission_id,
                    layer_id: r.layer_id,
                    pos_x: r.pos_x,
                    pos_y: r.pos_y,
                    jump: r.jump,
                    drops: Vec::new(),
                },
                corr,
            );
        }
        _ => return false,
    }
    true
}
