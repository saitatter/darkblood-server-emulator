// SPDX-License-Identifier: AGPL-3.0-only
//! GM command processor shared by the TCP GM bridge (`:9402`) and in-game `/gm` chat.

use std::sync::Arc;

use darkblood_database::ItemRecord;
use darkblood_protocol::messages::inventory::DragItemAck;
use darkblood_protocol::types::UPDATE_OWNER;

use crate::state::ServerState;

/// Execute a GM command against `target_name` (or the sole online player if empty).
pub fn execute_gm_command(
    state: &Arc<ServerState>,
    target_name: &str,
    cmd: &str,
) -> (bool, String) {
    let tokens: Vec<&str> = cmd.split_whitespace().collect();
    if tokens.is_empty() {
        return (false, "Empty GM command".to_owned());
    }

    let resolved_name = if !target_name.is_empty() {
        target_name.to_owned()
    } else {
        let online = state.online.read();
        if let Some(p) = online.values().next() {
            p.name.clone()
        } else {
            return (false, "No online character targeted".to_owned());
        }
    };

    let Some(mut ch) = state
        .db
        .find_character_by_name(&resolved_name)
        .ok()
        .flatten()
    else {
        return (false, format!("Character not found: {resolved_name}"));
    };

    let cmd_name = tokens[0]
        .trim_start_matches(['%', '!', '/'])
        .to_ascii_lowercase();
    match cmd_name.as_str() {
        "gold" | "ar" | "addar" => {
            let amount: i64 = tokens.get(1).and_then(|s| s.parse().ok()).unwrap_or(10_000);
            ch.gold = (ch.gold + amount).max(0);
            let _ = state.db.save_character(&ch);
            (true, format!("{} now has {} AR", ch.name, ch.gold))
        }
        "gp" | "addgp" => {
            let amount: i32 = tokens.get(1).and_then(|s| s.parse().ok()).unwrap_or(1000);
            ch.gp = ch.gp.saturating_add(amount).max(0);
            let _ = state.db.save_character(&ch);
            (true, format!("{} now has {} GP", ch.name, ch.gp))
        }
        "exp" | "addexp" => {
            let amount: i64 = tokens.get(1).and_then(|s| s.parse().ok()).unwrap_or(1000);
            let handle = state.online.read().get(&ch.id).map(|p| p.handle.clone());
            if let Some(h) = handle {
                crate::handlers::dungeon::grant_exp_and_level_up(state, &mut ch, amount, &h);
            } else {
                ch.exp = (ch.exp + amount).max(0);
                let (lv, _, _, _) = state
                    .game_data
                    .character
                    .level_for_exp(ch.char_class, ch.exp);
                ch.level = lv;
            }
            let _ = state.db.save_character(&ch);
            (
                true,
                format!(
                    "{} gained {} EXP (Lv {}, total {})",
                    ch.name, amount, ch.level, ch.exp
                ),
            )
        }
        "level" | "lv" | "levelup" => {
            use darkblood_protocol::messages::system::LevelUpNot;
            let lv: u16 = tokens
                .get(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(ch.level + 1);
            ch.level = lv.clamp(1, 60);
            let _ = state.db.save_character(&ch);
            if let Some(p) = state.online.write().get_mut(&ch.id) {
                p.level = ch.level;
            }
            let ap = (state.game_data.character.total_ap(ch.level) - ch.sp_spent).max(0) as u32;
            let lvl_not = LevelUpNot {
                ap_slots: vec![ap, ap],
                char_uid: ch.id,
                new_level: ch.level as u8,
                exp: ch.exp as u32,
                total_ap: ap,
                flag: false,
            };
            state.send_to_char(ch.id, LevelUpNot::OPCODE, &lvl_not.to_bytes());
            (true, format!("{} set to Lv {}", ch.name, ch.level))
        }
        "item" | "give" | "itemcall" => {
            let Some(code) = tokens.get(1) else {
                return (false, "Usage: item <item_code> [count]".to_owned());
            };
            let count: u16 = tokens.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
            let slot = (0u8..30)
                .find(|&s| !ch.items.iter().any(|i| i.container == 3 && i.slot == s))
                .unwrap_or(0);
            let uid = ch.alloc_item_uid();
            let rec = ItemRecord {
                uid,
                code: (*code).to_owned(),
                container: 3,
                slot,
                count,
                durability: state.game_data.items.max_durability(code),
                upgrade: 0xffff,
                quality: 0,
                rand_attrs: Vec::new(),
                dyes: Vec::new(),
            };
            let wire = rec.to_wire(UPDATE_OWNER);
            ch.items.push(rec);
            let _ = state.db.save_character(&ch);
            let ack = DragItemAck {
                result: 0,
                items: vec![wire],
            };
            state.send_to_char(ch.id, DragItemAck::OPCODE, &ack.to_bytes());
            (true, format!("Granted {} x{} to {}", code, count, ch.name))
        }
        "skillinit" => {
            ch.skills.clear();
            ch.sp_spent = 0;
            let _ = state.db.save_character(&ch);
            (
                true,
                format!("Reset skills and refunded AP for {}", ch.name),
            )
        }
        "clearinven" => {
            ch.items.retain(|i| i.container != 3);
            let _ = state.db.save_character(&ch);
            (true, format!("Cleared bag inventory for {}", ch.name))
        }
        "promotion" | "class" => {
            let Some(cls) = tokens.get(1).and_then(|s| s.parse::<u8>().ok()) else {
                return (false, "Usage: promotion <class_id>".to_owned());
            };
            ch.char_class = cls;
            let _ = state.db.save_character(&ch);
            (true, format!("{} class set to {}", ch.name, cls))
        }
        "rebirth" | "coins" => {
            let coins: u16 = tokens.get(1).and_then(|s| s.parse().ok()).unwrap_or(10);
            ch.rebirth_coins = coins;
            let _ = state.db.save_character(&ch);
            (true, format!("{} rebirth coins set to {}", ch.name, coins))
        }
        "clear_tutorial" | "cleartutorial" => {
            ch.tutorial_cleared = true;
            let _ = state.db.save_character(&ch);
            (true, format!("Tutorial cleared for {}", ch.name))
        }
        "dualskill" => (true, format!("Dual skill activated for {}", ch.name)),
        "info" => (
            true,
            format!(
                "{} (id={}, class={}, lv={}, exp={}, gold={}, items={})",
                ch.name,
                ch.id,
                ch.char_class,
                ch.level,
                ch.exp,
                ch.gold,
                ch.items.len()
            ),
        ),
        "questhistory" => {
            let names: Vec<String> = ch
                .completed_quests
                .iter()
                .map(|qid| {
                    state
                        .game_data
                        .quests
                        .quests
                        .get(qid)
                        .map(|q| q.quest_id.clone())
                        .unwrap_or_else(|| format!("0x{qid:08x}"))
                })
                .collect();
            let msg = if names.is_empty() {
                format!("{} has no completed quests.", ch.name)
            } else {
                format!(
                    "{} completed quests ({}): {}",
                    ch.name,
                    names.len(),
                    names.join(", ")
                )
            };
            send_gm_chat(state, ch.id, &msg);
            (true, msg)
        }
        "questlist" => {
            let active: Vec<String> = ch
                .active_quests
                .iter()
                .map(|(qid, rec)| {
                    let code = state
                        .game_data
                        .quests
                        .quests
                        .get(qid)
                        .map(|q| q.quest_id.as_str())
                        .unwrap_or("?");
                    let progress: Vec<String> = state
                        .game_data
                        .quests
                        .chains
                        .get(qid)
                        .map(|chain| {
                            chain
                                .iter()
                                .enumerate()
                                .map(|(i, mid)| {
                                    let cur = rec.counters.get(i).copied().unwrap_or(0);
                                    let tgt = state
                                        .game_data
                                        .quests
                                        .missions
                                        .get(mid)
                                        .map(|m| m.target_value)
                                        .unwrap_or(1);
                                    format!("{cur}/{tgt}")
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    if progress.is_empty() {
                        code.to_owned()
                    } else {
                        format!("{code} [{}]", progress.join(", "))
                    }
                })
                .collect();
            let msg = if active.is_empty() {
                format!(
                    "{} has 0 active quests ({} completed).",
                    ch.name,
                    ch.completed_quests.len()
                )
            } else {
                format!(
                    "{} active quests ({}, {} completed): {}",
                    ch.name,
                    active.len(),
                    ch.completed_quests.len(),
                    active.join("; ")
                )
            };
            send_gm_chat(state, ch.id, &msg);
            (true, msg)
        }
        "questinfo" => {
            let Some(raw) = tokens.get(1) else {
                return (false, "Usage: questinfo <quest_id>".to_owned());
            };
            let qhash = darkblood_protocol::hashing::jhash(raw);
            let Some(qdef) = state.game_data.quests.quests.get(&qhash) else {
                let msg = format!("Unknown quest: {raw}");
                send_gm_chat(state, ch.id, &msg);
                return (false, msg);
            };
            let status = if ch.active_quests.contains_key(&qhash) {
                "active"
            } else if ch.completed_quests.contains(&qhash) {
                "completed"
            } else {
                "available"
            };
            let missions: Vec<String> = state
                .game_data
                .quests
                .chains
                .get(&qhash)
                .map(|chain| {
                    chain
                        .iter()
                        .filter_map(|mid| state.game_data.quests.missions.get(mid))
                        .map(|m| {
                            format!(
                                "{}(type={}, target={} x{})",
                                m.mission_id, m.mission_type, m.target_id, m.target_value
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
            let msg = format!(
                "{} [{}]: EXP={}, AR={}, GP={}, offer={}, reward={}, select={}, missions=[{}]",
                qdef.quest_id,
                status,
                qdef.exp,
                qdef.gold,
                qdef.gp,
                if qdef.offer_group.is_empty() {
                    "-"
                } else {
                    &qdef.offer_group
                },
                if qdef.reward_group.is_empty() {
                    "-"
                } else {
                    &qdef.reward_group
                },
                if qdef.select_group.is_empty() {
                    "-"
                } else {
                    &qdef.select_group
                },
                missions.join(", ")
            );
            send_gm_chat(state, ch.id, &msg);
            (true, msg)
        }
        "questenable" => {
            let Some(raw) = tokens.get(1) else {
                return (false, "Usage: questenable <quest_id>".to_owned());
            };
            let qhash = darkblood_protocol::hashing::jhash(raw);
            let Some(qdef) = state.game_data.quests.quests.get(&qhash) else {
                let msg = format!("Quest not found: {raw}");
                send_gm_chat(state, ch.id, &msg);
                return (false, msg);
            };
            let msg = if ch.active_quests.contains_key(&qhash) {
                format!("{}: already ACTIVE on {}.", qdef.quest_id, ch.name)
            } else if ch.completed_quests.contains(&qhash) {
                format!(
                    "{}: already COMPLETED on {} (use %questcancel to reset).",
                    qdef.quest_id, ch.name
                )
            } else {
                format!(
                    "{}: AVAILABLE for {} (EXP={}, AR={}).",
                    qdef.quest_id, ch.name, qdef.exp, qdef.gold
                )
            };
            send_gm_chat(state, ch.id, &msg);
            (true, msg)
        }
        "queststart" => {
            use darkblood_database::ActiveQuestRecord;
            use darkblood_protocol::messages::gm::CheatQuestResetAck;
            use darkblood_protocol::messages::quests::QuestStartAck;
            let Some(raw) = tokens.get(1) else {
                return (false, "Usage: queststart <quest_id>".to_owned());
            };
            let qhash = darkblood_protocol::hashing::jhash(raw);
            let Some(qdef) = state.game_data.quests.quests.get(&qhash) else {
                let msg = format!("Quest not found: {raw}");
                send_gm_chat(state, ch.id, &msg);
                return (false, msg);
            };
            let was_completed = ch.completed_quests.contains(&qhash);
            if was_completed {
                ch.completed_quests.retain(|&q| q != qhash);
                let reset_ack = CheatQuestResetAck {
                    result: 0,
                    quest_id: qhash,
                };
                state.send_to_char(ch.id, CheatQuestResetAck::OPCODE, &reset_ack.to_bytes());
            }
            let already_active = ch.active_quests.contains_key(&qhash);
            let mission_count = state
                .game_data
                .quests
                .chains
                .get(&qhash)
                .map(|c| c.len())
                .unwrap_or(0);
            let tracked = ch.active_quests.values().filter(|q| q.tracked).count() < 5;
            let uid = ch
                .active_quests
                .entry(qhash)
                .or_insert_with(|| ActiveQuestRecord {
                    quest_id: qhash,
                    uid: state.alloc_uid(),
                    tracked,
                    counters: vec![0; mission_count],
                    start_time: 0,
                })
                .uid;
            let _ = state.db.save_character(&ch);
            if !already_active {
                let start_ack = QuestStartAck {
                    result: 0,
                    quest_id: qhash,
                    quest_uid: uid,
                    ..Default::default()
                };
                state.send_to_char(ch.id, QuestStartAck::OPCODE, &start_ack.to_bytes());
            }
            let msg = if already_active {
                format!("Quest {} is already active on {}.", qdef.quest_id, ch.name)
            } else if was_completed {
                format!(
                    "Reset completed quest {} and started it on {} (uid={}).",
                    qdef.quest_id, ch.name, uid
                )
            } else {
                format!(
                    "Started quest {} on {} (uid={}).",
                    qdef.quest_id, ch.name, uid
                )
            };
            send_gm_chat(state, ch.id, &msg);
            (true, msg)
        }
        "questdropinfo" => {
            let Some(mon_id) = tokens.get(1) else {
                return (false, "Usage: questdropinfo <monster_id>".to_owned());
            };
            let mut hits: Vec<String> = Vec::new();
            for (qhash, chain) in &state.game_data.quests.chains {
                for mid in chain {
                    if let Some(m) = state.game_data.quests.missions.get(mid)
                        && m.target_id.eq_ignore_ascii_case(mon_id)
                        && let Some(q) = state.game_data.quests.quests.get(qhash)
                    {
                        hits.push(format!("{} ({} x{})", q.quest_id, mid, m.target_value));
                    }
                }
            }
            hits.sort();
            hits.dedup();
            let msg = if hits.is_empty() {
                format!("No quest objectives reference monster {mon_id}.")
            } else {
                format!(
                    "Quests targeting {} ({}): {}",
                    mon_id,
                    hits.len(),
                    hits.join(", ")
                )
            };
            send_gm_chat(state, ch.id, &msg);
            (true, msg)
        }
        other => (false, format!("Unknown GM command: {other}")),
    }
}

fn send_gm_chat(state: &Arc<ServerState>, char_id: i64, message: &str) {
    use darkblood_protocol::messages::social::ChatAck;
    let ack = ChatAck {
        result: 0,
        channel: 1,
        sender: "[GM]".to_owned(),
        message: message.to_owned(),
        ..Default::default()
    };
    state.send_to_char(char_id, ChatAck::OPCODE, &ack.to_bytes());
}

/// Native client GM opcode handlers (`%allskill`, `%skill`, `%coin`, `%cash`, `%pet`, `%dungeonmaster`, etc.).
pub fn handle_cheat_learn_all_skill(
    state: &Arc<ServerState>,
    sess: &mut crate::transport::GameSession,
    corr: u64,
) {
    use darkblood_protocol::messages::gm::CheatLearnAllSkillAck;
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    for &(sk_idx, lv) in state.game_data.skills.skills.keys() {
        let entry = ch.skills.entry(sk_idx).or_insert(0);
        if lv > *entry {
            *entry = lv;
        }
    }
    let _ = state.db.save_character(&ch);
    let skills = crate::handlers::build_learned_skills(&ch)
        .into_values()
        .collect();
    let ack = CheatLearnAllSkillAck { result: 0, skills };
    sess.handle
        .send_event(CheatLearnAllSkillAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_learn_skill(
    state: &Arc<ServerState>,
    sess: &mut crate::transport::GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::gm::{CheatLearnSkillAck, CheatLearnSkillReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, CheatLearnSkillReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    ch.skills
        .insert(req.skill_id as u16, u16::from(req.skill_level.max(1)));
    let _ = state.db.save_character(&ch);
    let skills = crate::handlers::build_learned_skills(&ch)
        .into_values()
        .collect();
    let ack = CheatLearnSkillAck { result: 0, skills };
    sess.handle
        .send_event(CheatLearnSkillAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_insert_coin(
    state: &Arc<ServerState>,
    sess: &mut crate::transport::GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::gm::{CheatInsertCoinAck, CheatInsertCoinReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, CheatInsertCoinReq::from_bytes(body)) else {
        return;
    };
    let mut total = 10i16;
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        ch.rebirth_coins =
            (i32::from(ch.rebirth_coins) + i32::from(req.coins)).clamp(0, 999) as u16;
        total = ch.rebirth_coins as i16;
        let _ = state.db.save_character(&ch);
    }
    let ack = CheatInsertCoinAck {
        result: 0,
        total_coins: total,
    };
    sess.handle
        .send_event(CheatInsertCoinAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_billing_cash_change(
    state: &Arc<ServerState>,
    sess: &mut crate::transport::GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::gm::{CheatBillingCashChangeAck, CheatBillingCashChangeReq};
    let req = CheatBillingCashChangeReq::from_bytes(body).unwrap_or_default();
    let mut cur_cash = 100_000i64;
    if let Some(account) = sess.account.as_deref()
        && let Ok(mut acc) = state.db.ensure_account(account)
    {
        acc.cash = (acc.cash + i64::from(req.amount)).max(0);
        cur_cash = acc.cash;
        let _ = state.db.save_account(&acc);
    }
    let ack = CheatBillingCashChangeAck {
        result: 0,
        cur_cash,
    };
    sess.handle
        .send_event(CheatBillingCashChangeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_guild_level(
    state: &Arc<ServerState>,
    sess: &mut crate::transport::GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::gm::{CheatGuildLevelAck, CheatGuildLevelReq};
    let req = CheatGuildLevelReq::from_bytes(body).unwrap_or_default();
    let mut level = req.level.clamp(1, 20);
    if let Some(char_id) = sess.char_id
        && let Ok(Some(ch)) = state.db.get_character(char_id)
        && let Some(gid) = ch.guild_id
        && let Ok(Some(mut g)) = state.db.get_guild(gid)
    {
        g.level = level as u16;
        level = g.level as i16;
        let _ = state.db.save_guild(&g);
    }
    let ack = CheatGuildLevelAck { result: 0, level };
    sess.handle
        .send_event(CheatGuildLevelAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_pet_satiety(
    state: &Arc<ServerState>,
    sess: &mut crate::transport::GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::gm::{CheatPetSatietyAck, CheatPetSatietyReq};
    let req = CheatPetSatietyReq::from_bytes(body).unwrap_or_default();
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(p) = ch.pets.first_mut()
    {
        p.satiety = i32::from(req.satiety).clamp(0, 100);
        let _ = state.db.save_character(&ch);
    }
    let ack = CheatPetSatietyAck {
        result: 0,
        satiety: req.satiety,
        is_cash_food: false,
    };
    sess.handle
        .send_event(CheatPetSatietyAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_pet_level(
    state: &Arc<ServerState>,
    sess: &mut crate::transport::GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::gm::{CheatPetLevelAck, CheatPetLevelReq};
    let req = CheatPetLevelReq::from_bytes(body).unwrap_or_default();
    let mut pet_uid = 0i64;
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(p) = ch.pets.first_mut()
    {
        p.level = u16::from(req.level.max(1));
        pet_uid = p.uid;
        let _ = state.db.save_character(&ch);
    }
    let ack = CheatPetLevelAck {
        result: 0,
        pet_uid,
        level: req.level.max(1),
        exp: 0,
    };
    sess.handle
        .send_event(CheatPetLevelAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_quest_reset(
    state: &Arc<ServerState>,
    sess: &mut crate::transport::GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::gm::{CheatQuestResetAck, CheatQuestResetReq};
    let req = CheatQuestResetReq::from_bytes(body).unwrap_or_default();
    let qhash = darkblood_protocol::hashing::jhash(&req.quest_code);
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.active_quests.remove(&qhash);
        ch.completed_quests.retain(|&q| q != qhash);
        let _ = state.db.save_character(&ch);
    }
    let ack = CheatQuestResetAck {
        result: 0,
        quest_id: qhash,
    };
    sess.handle
        .send_event(CheatQuestResetAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_dungeon_master(
    state: &Arc<ServerState>,
    sess: &mut crate::transport::GameSession,
    body: &[u8],
) {
    use darkblood_protocol::hashing::jhash;
    let _ = body;
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        for d in state.game_data.world.dungeon_maps.values() {
            ch.dungeon_history.insert(jhash(&d.dungeon_id), 4);
        }
        let _ = state.db.save_character(&ch);
    }
}

pub fn handle_cheat_visible_change(
    sess: &mut crate::transport::GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::gm::{CheatVisibleChangeAck, CheatVisibleChangeReq};
    let req = CheatVisibleChangeReq::from_bytes(body).unwrap_or_default();
    let ack = CheatVisibleChangeAck {
        result: 0,
        is_hide: !req.visible,
    };
    sess.handle
        .send_event(CheatVisibleChangeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_insert_pvp_point(
    state: &Arc<ServerState>,
    sess: &mut crate::transport::GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::gm::{CheatInsertPvpPointAck, CheatInsertPvpPointReq};
    let req = CheatInsertPvpPointReq::from_bytes(body).unwrap_or_default();
    let mut cur = req.points;
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.league_arena.league_points = ch
            .league_arena
            .league_points
            .saturating_add(req.points as i32);
        cur = i64::from(ch.league_arena.league_points);
        let _ = state.db.save_character(&ch);
    }
    let ack = CheatInsertPvpPointAck {
        result: 0,
        cur_pvp_point: cur,
    };
    sess.handle
        .send_event(CheatInsertPvpPointAck::OPCODE, &ack.to_bytes(), corr);
}
