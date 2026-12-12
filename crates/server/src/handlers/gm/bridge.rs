// SPDX-License-Identifier: AGPL-3.0-only
//! Launcher GM commands (HTTP bridge `:9402`): live mutations on an online character plus quest
//! diagnostics answered in the launcher and in game chat.

use darkblood_database::CharacterRecord;
use darkblood_protocol::messages::gm::{
    CheatDeleteAllInvenItemAck, CheatDepotSizeIncreaseAck, CheatInsertArAck, CheatInsertCoinAck,
    CheatLevelUpAck, CheatQuestResetAck,
};
use darkblood_protocol::messages::inventory::DragItemAck;
use darkblood_protocol::messages::quests::QuestStartAck;
use darkblood_protocol::messages::skills::{InitSkillNot, InsertApNot, LearnSkillListAck};
use darkblood_protocol::messages::social::ChatAck;
use darkblood_protocol::messages::system::RebirthCoinChangeNot;
use darkblood_protocol::types::{EQUIPPED_CONTAINER, UPDATE_OWNER};

use crate::game::character::world_details;
use crate::game::gm::*;
use crate::game::progression::{level_up_not, rune_slate_notices};
use crate::game::quests::grant_exp;
use crate::handlers::lobby::select::learned_skill_map;
use crate::state::ServerState;

/// Commands run by the server (listed by `/api/status`); others are client console commands.
pub const LIVE_COMMANDS: &[&str] = &[
    "lv",
    "ar",
    "ap",
    "coin",
    "cash",
    "stress",
    "itemcall",
    "clearbag",
    "upgrade",
    "forceupgrade",
    "durability",
    "incdepot",
    "skill",
    "skillinit",
    "questcancel",
    "dualskill",
    "exp",
    "gp",
    "promotion",
    "info",
    "clear_tutorial",
    "questhistory",
    "questlist",
    "questinfo",
    "questenable",
    "queststart",
    "questdropinfo",
];

fn arg<T: std::str::FromStr>(tokens: &[&str], i: usize) -> Result<Option<T>, String> {
    tokens
        .get(i)
        .map(|s| s.parse::<T>().map_err(|_| format!("Invalid argument: {s}")))
        .transpose()
}

fn required<T: std::str::FromStr>(tokens: &[&str], i: usize, usage: &str) -> Result<T, String> {
    arg(tokens, i)?.ok_or_else(|| usage.to_owned())
}

/// Execute a GM command line on `target_name` (or the first online character when empty).
pub fn execute_gm_command(state: &ServerState, target_name: &str, cmd: &str) -> (bool, String) {
    if !state.options.read().gm_mode {
        return (
            false,
            "GM Mode is disabled in darkblood_options.ini.".to_owned(),
        );
    }
    let raw = cmd.trim().trim_start_matches(['%', '/', '!']).trim();
    let tokens: Vec<&str> = raw.split_whitespace().collect();
    let Some(first) = tokens.first() else {
        return (false, "Empty command.".to_owned());
    };
    let name = first.to_ascii_lowercase();
    let player = {
        let online = state.online.read();
        if target_name.is_empty() {
            online.values().min_by_key(|p| p.char_id).cloned()
        } else {
            online
                .values()
                .find(|p| p.name.eq_ignore_ascii_case(target_name))
                .cloned()
        }
    };
    let Some(player) = player else {
        return (
            false,
            "No character is currently online in the server.".to_owned(),
        );
    };
    let Some(mut ch) = state.db.get_character(player.char_id).ok().flatten() else {
        return (false, format!("Character not found: {}", player.name));
    };
    match run(state, &mut ch, &player.account, &name, &tokens) {
        Ok(Some(msg)) => (true, msg),
        Ok(None) => (
            false,
            format!(
                "\"{name}\" is a client-side command. Paste %{raw} in game chat or press Ctrl+Shift+C."
            ),
        ),
        Err(msg) => (false, msg),
    }
}

/// Run one command; `Ok(None)` when it is not a server command.
fn run(
    state: &ServerState,
    ch: &mut CharacterRecord,
    account: &str,
    name: &str,
    tokens: &[&str],
) -> Result<Option<String>, String> {
    let gd = &state.game_data;
    let save = |ch: &CharacterRecord| {
        let _ = state.db.save_character(ch);
    };
    let id = ch.id;
    let cname = ch.name.clone();
    let msg = match name {
        "siege" => {
            let [_, castle, action] = tokens else {
                return Err("Use siege <castle> <start|breach|capture|withdraw>".into());
            };
            if !gd.world.castles.contains_key(*castle) {
                return Err("Unknown castle".into());
            }
            let guild = ch
                .guild_id
                .and_then(|id| state.db.get_guild(id).ok().flatten())
                .filter(|g| {
                    g.members.contains_key(&ch.id)
                        && (g.master_id == ch.id || g.siege_officer == Some(ch.id))
                })
                .ok_or("Select a guild master or siege officer")?;
            if !state
                .db
                .siege_objective(castle, guild.id, action)
                .map_err(|e| e.to_string())?
            {
                return Err("Objective unavailable at this stage".into());
            }
            format!("{} completed {action} at {castle}", guild.name)
        }
        "lv" | "level" => {
            let target: i64 = required(tokens, 1, "Usage: lv <1..60>")?;
            let (lv, mark) = apply_level_up(gd, ch, target);
            save(ch);
            let layer = state.online_player(id).map_or(0, |p| p.layer_id);
            state.send_msg_to(
                id,
                &CheatLevelUpAck {
                    result: 0,
                    character: world_details(state, ch, layer),
                },
            );
            state.send_msg_to(id, &level_up_not(ch));
            if let Some(base) = mark {
                let (tab, item) = rune_slate_notices(ch, base);
                state.send_msg_to(id, &tab);
                state.send_msg_to(id, &item);
            }
            if let Some(p) = state.online.write().get_mut(&id) {
                p.level = lv;
            }
            format!("{cname}: level set to {lv}.")
        }
        "ar" | "gold" => {
            let delta: i64 = required(tokens, 1, "Usage: ar <amount>")?;
            let cur_ar = apply_ar_delta(ch, delta);
            save(ch);
            state.send_msg_to(id, &CheatInsertArAck { result: 0, cur_ar });
            format!("{cname}: AR is now {cur_ar}.")
        }
        "ap" => {
            let delta: i32 = required(tokens, 1, "Usage: ap <amount>")?;
            let (cur, total) = apply_ap_delta(gd, ch, delta);
            save(ch);
            state.send_msg_to(
                id,
                &InsertApNot {
                    current_ap: cur,
                    total_ap: total,
                },
            );
            format!("{cname}: +{delta} AP (SP={cur}, total={total}).")
        }
        "coin" => {
            let delta: i64 = required(tokens, 1, "Usage: coin <count>")?;
            let total = apply_rebirth_coins_delta(ch, delta);
            save(ch);
            let clamped = total.min(i64::from(i16::MAX)) as i16;
            state.send_msg_to(
                id,
                &CheatInsertCoinAck {
                    result: 0,
                    total_coins: clamped,
                },
            );
            state.send_msg_to(
                id,
                &RebirthCoinChangeNot {
                    result: 0,
                    coins: clamped,
                },
            );
            format!("{cname}: rebirth coins = {total}.")
        }
        "cash" => {
            let delta: i64 = arg(tokens, 1)?.unwrap_or(100_000);
            let mut acc = state
                .db
                .ensure_account(account)
                .map_err(|e| e.to_string())?;
            acc.cash = (acc.cash + delta).max(0);
            let _ = state.db.save_account(&acc);
            format!("{cname}: cash balance = {}.", acc.cash)
        }
        "stress" => {
            let daily: i32 = required(tokens, 1, "Usage: stress <daily> [pcbang] [weekly]")?;
            let not = apply_stress(ch, daily, arg(tokens, 2)?, arg(tokens, 3)?);
            save(ch);
            state.send_msg_to(id, &not);
            format!("{cname}: stress set to {}.", ch.stress)
        }
        "itemcall" | "item" => {
            let code = tokens.get(1).ok_or("Usage: itemcall <item_id> [count=1]")?;
            let count: u32 = arg(tokens, 2)?.unwrap_or(1).max(1);
            let items = apply_item_call(gd, ch, code, count, UPDATE_OWNER);
            save(ch);
            state.send_msg_to(id, &DragItemAck { result: 0, items });
            format!("{cname}: spawned {code} x{count}.")
        }
        "clearbag" => {
            let items = apply_clear_bag(ch);
            save(ch);
            let n = items.len();
            state.send_msg_to(id, &CheatDeleteAllInvenItemAck { result: 0, items });
            format!("{cname}: cleared {n} bag item(s).")
        }
        "upgrade" | "forceupgrade" => {
            let (weapon, lv) = if name == "upgrade" {
                (true, required::<i64>(tokens, 1, "Usage: upgrade <level>")?)
            } else {
                let usage = "Usage: forceupgrade <weapon|cloth> <level>";
                let kind = tokens.get(1).ok_or(usage)?;
                (
                    kind.eq_ignore_ascii_case("weapon"),
                    required::<i64>(tokens, 2, usage)?,
                )
            };
            let changed = apply_equip_upgrade(gd, ch, lv, |i| {
                i.container == EQUIPPED_CONTAINER && (i.slot == 0) == weapon
            });
            if changed.is_empty() {
                return Err(format!("{cname}: no matching equipped item found."));
            }
            save(ch);
            let n = changed.len();
            state.send_msg_to(
                id,
                &DragItemAck {
                    result: 0,
                    items: changed,
                },
            );
            format!(
                "{cname}: set {n} equipped item(s) to +{}.",
                lv.clamp(0, i64::from(MAX_UPGRADE))
            )
        }
        "durability" => {
            let v: i64 = required(tokens, 1, "Usage: durability <value>")?;
            let changed = apply_equip_durability(gd, ch, v);
            save(ch);
            let n = changed.len();
            if n > 0 {
                state.send_msg_to(
                    id,
                    &DragItemAck {
                        result: 0,
                        items: changed,
                    },
                );
            }
            format!(
                "{cname}: durability set to {} on {n} equipped item(s).",
                v.max(0)
            )
        }
        "incdepot" => {
            apply_depot_expand(ch, 30);
            save(ch);
            state.send_msg_to(id, &CheatDepotSizeIncreaseAck { result: 0 });
            format!("{cname}: depot expanded.")
        }
        "skill" => {
            let usage = "Usage: skill <skill_index> <level>";
            let (idx, lv) =
                apply_learn_skill(ch, required(tokens, 1, usage)?, required(tokens, 2, usage)?);
            save(ch);
            let mut one = ch.clone();
            one.skills = [(idx, lv)].into();
            state.send_msg_to(
                id,
                &LearnSkillListAck {
                    result: 0,
                    skills: learned_skill_map(&one),
                    remain_sp: ch.sp,
                    remain_gold: ch.gold,
                },
            );
            format!("{cname}: skill {idx} set to Lv.{lv}.")
        }
        "skillinit" => {
            let sp = apply_skill_reset(gd, ch);
            save(ch);
            state.send_msg_to(
                id,
                &InitSkillNot {
                    result: 0,
                    sp,
                    skills: Default::default(),
                },
            );
            format!("{cname}: skills reset, refunded {sp} AP.")
        }
        "questcancel" => {
            apply_quest_reset(ch);
            save(ch);
            state.send_msg_to(id, &CheatQuestResetAck::default());
            format!("{cname}: active quests cleared.")
        }
        "dualskill" => {
            let days: i64 = arg(tokens, 1)?.unwrap_or(30).max(1);
            let not = apply_dual_skill(ch, days);
            save(ch);
            state.send_msg_to(id, &not);
            format!("{cname}: Dual Skill activated for {days} day(s).")
        }
        "exp" => {
            let amount: i64 = arg(tokens, 1)?.unwrap_or(1000);
            grant_exp(state, ch, amount);
            save(ch);
            format!(
                "{cname} gained {amount} EXP (Lv {}, total {}).",
                ch.level, ch.exp
            )
        }
        "gp" => {
            let amount: i32 = arg(tokens, 1)?.unwrap_or(1000);
            ch.gp = ch.gp.saturating_add(amount).max(0);
            save(ch);
            format!("{cname} now has {} GP.", ch.gp)
        }
        "promotion" => {
            let class: u8 = required(tokens, 1, "Usage: promotion <class_id>")?;
            ch.char_class = class;
            save(ch);
            format!("{cname}: class set to {class} (relog to apply).")
        }
        "clear_tutorial" => {
            ch.tutorial_cleared = true;
            save(ch);
            format!("{cname}: tutorial cleared.")
        }
        "info" => format!(
            "{} (id={}, class={}, lv={}, exp={}, gold={}, items={})",
            ch.name,
            ch.id,
            ch.char_class,
            ch.level,
            ch.exp,
            ch.gold,
            ch.items.len()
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
            msg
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
            msg
        }
        "questinfo" => {
            let Some(raw) = tokens.get(1) else {
                return Err("Usage: questinfo <quest_id>".to_owned());
            };
            let qhash = darkblood_protocol::hashing::jhash(raw);
            let Some(qdef) = state.game_data.quests.quests.get(&qhash) else {
                let msg = format!("Unknown quest: {raw}");
                send_gm_chat(state, ch.id, &msg);
                return Err(msg);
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
            msg
        }
        "questenable" => {
            let Some(raw) = tokens.get(1) else {
                return Err("Usage: questenable <quest_id>".to_owned());
            };
            let qhash = darkblood_protocol::hashing::jhash(raw);
            let Some(qdef) = state.game_data.quests.quests.get(&qhash) else {
                let msg = format!("Quest not found: {raw}");
                send_gm_chat(state, ch.id, &msg);
                return Err(msg);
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
            msg
        }
        "queststart" => {
            let Some(raw) = tokens.get(1) else {
                return Err("Usage: queststart <quest_id>".to_owned());
            };
            let qhash = darkblood_protocol::hashing::jhash(raw);
            let Some(qdef) = state.game_data.quests.quests.get(&qhash) else {
                let msg = format!("Quest not found: {raw}");
                send_gm_chat(state, ch.id, &msg);
                return Err(msg);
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
            let uid = crate::handlers::quests::activate_quest(state, ch, qhash);
            save(ch);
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
            msg
        }
        "questdropinfo" => {
            let Some(mon_id) = tokens.get(1) else {
                return Err("Usage: questdropinfo <monster_id>".to_owned());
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
            msg
        }
        _ => return Ok(None),
    };
    Ok(Some(msg))
}

fn send_gm_chat(state: &ServerState, char_id: i64, message: &str) {
    state.send_msg_to(
        char_id,
        &ChatAck {
            result: 0,
            channel: 1,
            sender: "[GM]".to_owned(),
            message: message.to_owned(),
            ..Default::default()
        },
    );
}
