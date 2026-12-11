// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

pub(super) fn handle_quests(
    state: &ServerState,
    sess: &GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        CheatQuestCompleteReq::OPCODE => {
            let quest_id = jhash(
                &CheatQuestCompleteReq::from_bytes(body)
                    .map(|r| r.quest_code)
                    .unwrap_or_default(),
            );
            let total = with_char(state, sess, |ch| {
                ch.active_quests.remove(&quest_id);
                if !ch.completed_quests.contains(&quest_id) {
                    ch.completed_quests.push(quest_id);
                }
                ch.gold
            })
            .unwrap_or(0);
            sess.reply(
                &QuestCompleteAck {
                    result: 0,
                    quest_id,
                    total,
                    ..Default::default()
                },
                corr,
            );
        }
        CheatQuestResetReq::OPCODE => {
            let quest_id = jhash(
                &CheatQuestResetReq::from_bytes(body)
                    .map(|r| r.quest_code)
                    .unwrap_or_default(),
            );
            with_char(state, sess, |ch| {
                ch.active_quests.remove(&quest_id);
                ch.completed_quests.retain(|&q| q != quest_id);
            });
            sess.reply(
                &CheatQuestResetAck {
                    result: 0,
                    quest_id,
                },
                corr,
            );
        }
        CheatQuestStartReq::OPCODE => {
            let quest_id = CheatQuestStartReq::from_bytes(body).map_or(0, |r| r.quest_id);
            let uid = with_char(state, sess, |ch| {
                crate::handlers::quests::activate_quest(state, ch, quest_id)
            })
            .unwrap_or(1);
            sess.reply(
                &QuestStartAck {
                    result: 0,
                    quest_id,
                    quest_uid: uid,
                    ..Default::default()
                },
                corr,
            );
        }
        CheatMissionCompleteReq::OPCODE => {
            let mission = CheatMissionCompleteReq::from_bytes(body)
                .map(|r| r.mission_code)
                .unwrap_or_default();
            let q = &state.game_data.quests;
            let updates = with_char(state, sess, |ch| {
                let mut updates = Vec::new();
                for (qid, idx, mid) in &q.chain_entries {
                    if *mid != mission {
                        continue;
                    }
                    let target = q.missions.get(mid).map_or(1, |m| m.target_value) as i32;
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
                updates
            })
            .unwrap_or_default();
            if !updates.is_empty() {
                sess.send(&QuestUpdateNot { updates });
            }
        }
        CheatDungeonCountClearReq::OPCODE => {
            with_char(state, sess, |ch| {
                ch.daily_dun_enter_counts.clear();
                ch.daily_dun_clear_counts.clear();
            });
        }
        CheatDungeonMasterReq::OPCODE => {
            let maps = &state.game_data.world.dungeon_maps;
            let mut best: BTreeMap<&str, (&str, u8)> = BTreeMap::new();
            for m in maps.values().filter(|m| m.quest_link.is_empty()) {
                let e = best
                    .entry(&m.dungeon_id)
                    .or_insert((&m.map_id, m.difficulty));
                if m.difficulty > e.1 {
                    *e = (&m.map_id, m.difficulty);
                }
            }
            with_char(state, sess, |ch| {
                for (dungeon, (map, diff)) in best {
                    ch.dungeon_history.insert(
                        dungeon.to_owned(),
                        darkblood_database::DungeonClearRecord {
                            map: map.to_owned(),
                            diff,
                        },
                    );
                }
            });
        }
        // Achievements and titles are not tracked by these cheats.
        CheatAchieveCompleteReq::OPCODE
        | CheatTitleGetAllReq::OPCODE
        | CheatTitleChangeReq::OPCODE => {}
        _ => return false,
    }
    true
}
