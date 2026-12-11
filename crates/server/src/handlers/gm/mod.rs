// SPDX-License-Identifier: AGPL-3.0-only
//! GM cheats (`eEGS_CHEAT_*`, enabled by `[server] gm_mode = 1`): the client's console commands
//! on the character, items, guilds, arena, other players, quests and dungeons. The launcher
//! bridge commands are in [`bridge`].

pub mod bridge;

pub use bridge::execute_gm_command;

use std::collections::BTreeMap;

use darkblood_database::CharacterRecord;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::character::ArenaGradeInfo;
use darkblood_protocol::messages::commerce::DepotShareExpireTimeAddNot;
use darkblood_protocol::messages::gm::*;
use darkblood_protocol::messages::inventory::ItemUpgradeAck;
use darkblood_protocol::messages::quests::{
    QuestCompleteAck, QuestObjective, QuestStartAck, QuestUpdateNot,
};
use darkblood_protocol::messages::skills::InitSkillNot;
use darkblood_protocol::messages::system::RebirthCoinChangeNot;
use darkblood_protocol::proudnet::square_uid;
use darkblood_protocol::results;
use darkblood_protocol::types::UPDATE_OWNER;

use crate::game::character::world_details;
use crate::game::gm::*;
use crate::game::progression::{level_up_not, now_secs, rune_slate_notices};
use crate::handlers::lobby::select::learned_skill_map;
use crate::handlers::pets::cards::{grant_monster_card, monster_card_code};
use crate::handlers::pets::rules::{consume_pet_energy, pet_for_feeding, pet_max_energy};
use crate::handlers::skills::reset_proficiency;
use crate::state::{OnlinePlayer, ServerState};
use crate::transport::GameSession;

/// Proficiency slots the client tracks.
const PROFICIENCY_SLOTS: usize = 10;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

fn save(state: &ServerState, ch: &CharacterRecord) {
    let _ = state.db.save_character(ch);
}

/// An online player by name (case-insensitive).
fn online_by_name(state: &ServerState, nick: &str) -> Option<OnlinePlayer> {
    let nick = nick.trim().to_lowercase();
    state
        .online
        .read()
        .values()
        .find(|p| p.name.to_lowercase() == nick)
        .cloned()
}

/// Run `f` on the session's character and save it; `None` without a character.
fn with_char<T>(
    state: &ServerState,
    sess: &GameSession,
    f: impl FnOnce(&mut CharacterRecord) -> T,
) -> Option<T> {
    let mut ch = current(state, sess)?;
    let out = f(&mut ch);
    save(state, &ch);
    Some(out)
}

fn handle_character(
    state: &ServerState,
    sess: &GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    let gd = &state.game_data;
    match opcode {
        CheatLevelUpReq::OPCODE => {
            let target = CheatLevelUpReq::from_bytes(body).map_or(1, |r| r.target_level);
            let Some(mut ch) = current(state, sess) else {
                sess.reply(
                    &CheatLevelUpAck {
                        result: results::NO_EXIST_CHAR as _,
                        ..Default::default()
                    },
                    corr,
                );
                return true;
            };
            let (_, mark) = apply_level_up(gd, &mut ch, i64::from(target));
            save(state, &ch);
            let layer = state.online_player(ch.id).map_or(0, |p| p.layer_id);
            sess.reply(
                &CheatLevelUpAck {
                    result: 0,
                    character: world_details(state, &ch, layer),
                },
                corr,
            );
            sess.send(&level_up_not(&ch));
            if let Some(base) = mark {
                let (tab, item) = rune_slate_notices(&ch, base);
                sess.send(&tab);
                sess.send(&item);
            }
        }
        CheatLearnAllSkillReq::OPCODE => sess.reply(&CheatLearnAllSkillAck::default(), corr),
        CheatLearnSkillReq::OPCODE => {
            let req = CheatLearnSkillReq::from_bytes(body).unwrap_or_default();
            let ch = with_char(state, sess, |ch| {
                apply_learn_skill(ch, i64::from(req.skill_id), i64::from(req.skill_level));
                ch.clone()
            });
            let skills = ch
                .map(|c| {
                    learned_skill_map(&c)
                        .into_iter()
                        .filter(|(k, _)| i32::from(*k) == i32::from(req.skill_id))
                        .map(|(_, v)| v)
                        .collect()
                })
                .unwrap_or_default();
            sess.reply(&CheatLearnSkillAck { result: 0, skills }, corr);
        }
        CheatPleaseReq::OPCODE => {
            let cheat = CheatPleaseReq::from_bytes(body).unwrap_or_default().cheat;
            sess.reply(&CheatPleaseAck { result: 0, cheat }, corr);
        }
        CheatInsertCoinReq::OPCODE => {
            let coins = CheatInsertCoinReq::from_bytes(body).map_or(0, |r| r.coins);
            let total = with_char(state, sess, |ch| {
                apply_rebirth_coins_delta(ch, i64::from(coins))
            })
            .unwrap_or(i64::from(coins.max(0)));
            let clamped = total.min(i64::from(i16::MAX)) as i16;
            sess.reply(
                &CheatInsertCoinAck {
                    result: 0,
                    total_coins: clamped,
                },
                corr,
            );
            sess.send(&RebirthCoinChangeNot {
                result: 0,
                coins: clamped,
            });
        }
        CheatInsertArReq::OPCODE => {
            let amount = CheatInsertArReq::from_bytes(body).map_or(0, |r| r.amount);
            let cur_ar = with_char(state, sess, |ch| apply_ar_delta(ch, amount)).unwrap_or(0);
            sess.reply(&CheatInsertArAck { result: 0, cur_ar }, corr);
        }
        CheatInsertApReq::OPCODE => {
            let amount = CheatInsertApReq::from_bytes(body).map_or(0, |r| r.amount);
            with_char(state, sess, |ch| apply_ap_delta(gd, ch, amount));
            sess.reply(&CheatInsertApAck::default(), corr);
        }
        CheatPromotionReq::OPCODE => {
            let job = CheatPromotionReq::from_bytes(body).map_or(0, |r| r.target_job);
            with_char(state, sess, |ch| ch.char_class = job);
            sess.reply(&CheatPromotionAck { result: 0, job }, corr);
        }
        CheatChangeStressReq::OPCODE => {
            let r = CheatChangeStressReq::from_bytes(body).unwrap_or_default();
            let not = with_char(state, sess, |ch| {
                apply_stress(ch, r.stress, Some(r.stress_pcb), Some(r.stress_week))
            })
            .unwrap_or(darkblood_protocol::messages::system::StressChangedNot {
                stress: r.stress as i16,
                stress_pcb: r.stress_pcb as i16,
                stress_week: r.stress_week as i16,
                ..Default::default()
            });
            sess.send(&not);
        }
        CheatProficiencyChangeReq::OPCODE => {
            let r = CheatProficiencyChangeReq::from_bytes(body).unwrap_or_default();
            if let Ok(idx) = usize::try_from(r.prof_type)
                && idx < PROFICIENCY_SLOTS
            {
                with_char(state, sess, |ch| {
                    if ch.proficiencies.len() < PROFICIENCY_SLOTS {
                        ch.proficiencies.resize(PROFICIENCY_SLOTS, 0.0);
                    }
                    ch.proficiencies[idx] = r.value;
                });
            }
            sess.reply(
                &CheatProficiencyChangeAck {
                    result: 0,
                    prof_type: r.prof_type,
                    value: r.value,
                },
                corr,
            );
        }
        CheatPetSatietyReq::OPCODE => {
            let r = CheatPetSatietyReq::from_bytes(body).unwrap_or_default();
            let satiety = i32::from(r.satiety).clamp(0, pet_max_energy(state));
            if let Some(mut ch) = current(state, sess) {
                let summoned = ch.summoned_pet;
                let mut drained = false;
                if let Some(pet) = pet_for_feeding(&mut ch) {
                    pet.satiety = satiety;
                    pet.is_cash_food = r.is_cash_food;
                    if summoned == Some(pet.uid) && satiety <= 0 {
                        pet.satiety = 1;
                        drained = true;
                    }
                }
                save(state, &ch);
                sess.reply(
                    &CheatPetSatietyAck {
                        result: 0,
                        satiety: satiety as i16,
                        is_cash_food: r.is_cash_food,
                    },
                    corr,
                );
                if drained {
                    consume_pet_energy(state, &mut ch, 1);
                    save(state, &ch);
                }
            } else {
                sess.reply(
                    &CheatPetSatietyAck {
                        result: 0,
                        satiety: satiety as i16,
                        is_cash_food: r.is_cash_food,
                    },
                    corr,
                );
            }
        }
        CheatPetEvolutionReq::OPCODE => {
            let pet_id = CheatPetEvolutionReq::from_bytes(body).map_or(0, |r| r.pet_id);
            sess.reply(
                &CheatPetEvolutionAck {
                    result: 0,
                    pet_uid: 1,
                    new_pet_id: pet_id,
                    skills: Vec::new(),
                },
                corr,
            );
        }
        CheatInitSkillReq::OPCODE => {
            let sp = with_char(state, sess, |ch| apply_skill_reset(gd, ch)).unwrap_or(0);
            sess.send(&InitSkillNot {
                result: 0,
                sp,
                skills: BTreeMap::new(),
            });
        }
        CheatInitProficiencyReq::OPCODE => {
            let pf = CheatInitProficiencyReq::from_bytes(body).map_or(0, |r| r.pf_index);
            let skills =
                with_char(state, sess, |ch| reset_proficiency(state, ch, pf)).unwrap_or_default();
            sess.reply(
                &CheatInitProficiencyAck {
                    result: 0,
                    pf_index: pf,
                    skills,
                },
                corr,
            );
        }
        CheatPetLevelReq::OPCODE => {
            let level = CheatPetLevelReq::from_bytes(body).map_or(1, |r| r.level);
            let done = with_char(state, sess, |ch| {
                let uid = ch.summoned_pet?;
                let pet = ch.pets.iter_mut().find(|p| p.uid == uid)?;
                pet.level = u16::from(level).clamp(1, gd.pets.max_level().max(1));
                pet.exp = 0;
                Some((pet.uid, pet.level))
            })
            .flatten();
            let ack = match done {
                Some((pet_uid, lv)) => CheatPetLevelAck {
                    result: 0,
                    pet_uid,
                    level: lv.min(255) as u8,
                    exp: 0,
                },
                None => CheatPetLevelAck {
                    result: results::INVALID_STATE as _,
                    ..Default::default()
                },
            };
            sess.reply(&ack, corr);
        }
        CheatLeagueSeasonArenaStatExpReq::OPCODE => {
            let exp = CheatLeagueSeasonArenaStatExpReq::from_bytes(body).map_or(0, |r| r.exp);
            with_char(state, sess, |ch| ch.league_stat_exp = i64::from(exp));
        }
        _ => return false,
    }
    true
}

fn handle_items(
    state: &ServerState,
    sess: &GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    let gd = &state.game_data;
    match opcode {
        CheatItemDropReq::OPCODE => sess.reply(
            &CheatItemDropAck {
                result: 0,
                drop_char_uid: sess.char_id.unwrap_or(0),
                drops: Vec::new(),
            },
            corr,
        ),
        CheatDeleteAllInvenItemReq::OPCODE => {
            let items = with_char(state, sess, apply_clear_bag).unwrap_or_default();
            sess.reply(&CheatDeleteAllInvenItemAck { result: 0, items }, corr);
        }
        CheatItemUpgradeReq::OPCODE => {
            let uid = CheatItemUpgradeReq::from_bytes(body).map_or(0, |r| r.upg_item_uid);
            with_char(state, sess, |ch| {
                if let Some(i) = ch.items.iter_mut().find(|i| i.uid == uid) {
                    i.upgrade = if i.upgrade == 0xffff {
                        1
                    } else {
                        i.upgrade + 1
                    };
                }
            });
            sess.reply(&ItemUpgradeAck::default(), corr);
        }
        CheatItemCallReq::OPCODE => {
            let r = CheatItemCallReq::from_bytes(body).unwrap_or_default();
            let Some(mut ch) = current(state, sess) else {
                sess.reply(
                    &CheatItemCallAck {
                        result: results::NO_EXIST_CHAR as _,
                        ..Default::default()
                    },
                    corr,
                );
                return true;
            };
            let code = resolve_item_code_by_hash(gd, r.item_id);
            let mut items = Vec::new();
            if let Some(c) = &code {
                let owner = ch.id;
                items = apply_item_call(gd, &mut ch, c, r.count.max(1) as u32, owner);
                save(state, &ch);
            }
            sess.reply(
                &CheatItemCallAck {
                    result: if code.is_some() {
                        results::OK
                    } else {
                        results::INVALID_STATE
                    } as _,
                    char_uid: ch.id,
                    items,
                },
                corr,
            );
        }
        CheatChangeItemQualityReq::OPCODE => {
            let r = CheatChangeItemQualityReq::from_bytes(body).unwrap_or_default();
            let items = with_char(state, sess, |ch| {
                let owner = ch.id;
                ch.items
                    .iter_mut()
                    .find(|i| i.uid == r.item_uid)
                    .map(|i| {
                        i.quality = r.quality.max(0) as u16;
                        vec![i.to_wire(gd, owner)]
                    })
                    .unwrap_or_default()
            })
            .unwrap_or_default();
            sess.reply(&CheatChangeItemQualityAck { result: 0, items }, corr);
        }
        CheatDepotSizeIncreaseReq::OPCODE => {
            with_char(state, sess, |ch| apply_depot_expand(ch, 30));
            sess.reply(&CheatDepotSizeIncreaseAck { result: 0 }, corr);
        }
        CheatDepotShareExpireTimeAddReq::OPCODE => {
            let days = CheatDepotShareExpireTimeAddReq::from_bytes(body).map_or(0, |r| r.days);
            if let Some(expire) = with_char(state, sess, |ch| {
                ch.share_depot_expire =
                    ch.share_depot_expire.max(now_secs()) + i64::from(days.max(0)) * 86_400;
                ch.share_depot_expire
            }) {
                sess.send(&DepotShareExpireTimeAddNot {
                    cur_expire_time: expire,
                    add_day: days,
                    share_expire_times: [(sess.char_id.unwrap_or(0), expire)].into(),
                });
            }
        }
        CheatPersonalShopExpireTimeUpdateReq::OPCODE => {
            let value =
                CheatPersonalShopExpireTimeUpdateReq::from_bytes(body).map_or(0, |r| r.value);
            with_char(state, sess, |ch| {
                let base = ch.personal_store_expire_at.unwrap_or(0).max(now_secs());
                ch.personal_store_expire_at = Some(base + i64::from(value.max(0)) * 86_400);
            });
        }
        CheatPersonalShopExpireTimeClearReq::OPCODE => {
            with_char(state, sess, |ch| ch.personal_store_expire_at = None);
        }
        CheatForceItemUpgradeReq::OPCODE => {
            let r = CheatForceItemUpgradeReq::from_bytes(body).unwrap_or_default();
            let items = with_char(state, sess, |ch| {
                ch.items.iter_mut().find(|i| i.uid == r.item_uid).map(|i| {
                    i.upgrade = r.level.clamp(0, MAX_UPGRADE as i16) as u16;
                    vec![i.to_wire(gd, UPDATE_OWNER)]
                })
            })
            .flatten();
            let ack = match items {
                Some(items) => CheatForceItemUpgradeAck { result: 0, items },
                None => CheatForceItemUpgradeAck {
                    result: results::INVEN_ITEM_NOT_FOUND as _,
                    items: Vec::new(),
                },
            };
            sess.reply(&ack, corr);
        }
        CheatMonsterCardClearReq::OPCODE => {
            with_char(state, sess, |ch| ch.monster_card_deck.clear());
            sess.reply(&CheatMonsterCardClearAck { result: 0 }, corr);
        }
        CheatMonsterCardInsertReq::OPCODE => {
            let card = CheatMonsterCardInsertReq::from_bytes(body).map_or(0, |r| r.card_id);
            if let Some(code) = monster_card_code(state, card) {
                grant_monster_card(state, sess, &code);
            }
        }
        // Drop-table viewers and the force-drop switch only steer the client.
        CheatForceItemDropNot::OPCODE
        | CheatFullItemDropNot::OPCODE
        | CheatViewItemDropNot::OPCODE => {}
        _ => return false,
    }
    true
}

fn handle_world(
    state: &ServerState,
    sess: &GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        CheatGuildFalloutFinishReq::OPCODE => {
            sess.reply(&CheatGuildFalloutFinishAck { result: 0 }, corr)
        }
        CheatGuildDismissalFinishReq::OPCODE => {
            sess.reply(&CheatGuildDismissalFinishAck { result: 0 }, corr)
        }
        CheatGuildBrokerExitReq::OPCODE => sess.reply(&CheatGuildBrokerExitAck { result: 0 }, corr),
        CheatGuildBrokerRewardReq::OPCODE => {
            sess.reply(&CheatGuildBrokerRewardAck { result: 0 }, corr)
        }
        CheatChangeValidGuildCountReq::OPCODE => {
            sess.reply(&CheatChangeValidGuildCountAck { result: 0 }, corr)
        }
        CheatSecondPassDeleteReq::OPCODE => {
            sess.reply(&CheatSecondPassDeleteAck { result: 0 }, corr)
        }
        CheatExploreCompleteReq::OPCODE => sess.reply(&CheatExploreCompleteAck { result: 0 }, corr),
        CheatGuildAddPointReq::OPCODE => {
            let points = CheatGuildAddPointReq::from_bytes(body).map_or(0, |r| r.points);
            with_char(state, sess, |ch| ch.guild_points += i64::from(points));
            sess.reply(&CheatGuildAddPointAck { result: 0 }, corr);
        }
        CheatGuildLevelReq::OPCODE => {
            let level = CheatGuildLevelReq::from_bytes(body).map_or(0, |r| r.level);
            if let Some(mut g) = current(state, sess)
                .and_then(|c| c.guild_id)
                .and_then(|id| state.db.get_guild(id).ok().flatten())
            {
                g.level = level.max(0) as _;
                let _ = state.db.save_guild(&g);
            }
            sess.reply(&CheatGuildLevelAck { result: 0, level }, corr);
        }
        CheatGuildAllSkillInitReq::OPCODE => {
            with_char(state, sess, |ch| ch.guild_skills.clear());
            sess.reply(&CheatGuildAllSkillInitAck { result: 0 }, corr);
        }
        CheatVisibleChangeReq::OPCODE => {
            let visible = CheatVisibleChangeReq::from_bytes(body).is_ok_and(|r| r.visible);
            with_char(state, sess, |ch| ch.gm_hidden = !visible);
            sess.reply(
                &CheatVisibleChangeAck {
                    result: 0,
                    is_hide: !visible,
                },
                corr,
            );
        }
        CheatRequestTeleportNot::OPCODE => {
            let nick = CheatRequestTeleportNot::from_bytes(body)
                .map(|r| r.target_nick)
                .unwrap_or_default();
            let not = match online_by_name(state, &nick) {
                None => AcknowledgeTeleportNot {
                    result: results::NO_EXIST_CHAR as _,
                    ..Default::default()
                },
                Some(t) => AcknowledgeTeleportNot {
                    result: 0,
                    char_uid: t.char_id,
                    pos_x: t.x,
                    pos_y: t.y,
                    layer_net_id: t.layer_id as i64,
                    square_uid: square_uid(u64::from(t.square_id)) as i64,
                },
            };
            sess.send(&not);
        }
        CheatKickCharReq::OPCODE => {
            let nick = CheatKickCharReq::from_bytes(body)
                .map(|r| r.target_nick)
                .unwrap_or_default();
            if let Some(t) = online_by_name(state, &nick) {
                t.handle.close();
            }
        }
        CheatArenaLevelUpReq::OPCODE => {
            let r = CheatArenaLevelUpReq::from_bytes(body).unwrap_or_default();
            let Some(info) = with_char(state, sess, |ch| {
                ch.arena_level = i64::from(r.level.max(0));
                ch.arena_exp = r.exp_percent.max(0.0) as i64;
                ArenaGradeInfo {
                    exp: ch.arena_exp as u32,
                    level: ch.arena_level as i16,
                    pvp_point_total: ch.pvp_points,
                    ..Default::default()
                }
            }) else {
                sess.reply(
                    &CheatArenaLevelUpAck {
                        result: results::NO_EXIST_CHAR as _,
                        ..Default::default()
                    },
                    corr,
                );
                return true;
            };
            sess.reply(&CheatArenaLevelUpAck { result: 0, info }, corr);
        }
        CheatInsertPvpPointReq::OPCODE => {
            let points = CheatInsertPvpPointReq::from_bytes(body).map_or(0, |r| r.points);
            let total = with_char(state, sess, |ch| {
                ch.pvp_points = (ch.pvp_points + points).max(0);
                ch.pvp_points
            })
            .unwrap_or(0);
            sess.reply(
                &CheatInsertPvpPointAck {
                    result: 0,
                    cur_pvp_point: total,
                },
                corr,
            );
        }
        CheatBillingCashChangeReq::OPCODE => {
            let amount = CheatBillingCashChangeReq::from_bytes(body).map_or(0, |r| r.amount);
            let account = sess.account.as_deref().unwrap_or("OfflinePlayer");
            let cash = state
                .db
                .ensure_account(account)
                .map(|mut a| {
                    a.cash = (a.cash + i64::from(amount)).max(0);
                    let _ = state.db.save_account(&a);
                    a.cash
                })
                .unwrap_or(0);
            sess.reply(
                &CheatBillingCashChangeAck {
                    result: 0,
                    cur_cash: cash,
                },
                corr,
            );
        }
        CheatTeachingChangeInfoReq::OPCODE => {
            let r = CheatTeachingChangeInfoReq::from_bytes(body).unwrap_or_default();
            let (novice, request) = with_char(state, sess, |ch| {
                if r.kind == 0 {
                    ch.teach_novice = r.on;
                } else {
                    ch.teach_request = r.on;
                }
                (ch.teach_novice, ch.teach_request)
            })
            .unwrap_or_default();
            sess.reply(
                &CheatTeachingChangeInfoAck {
                    result: 0,
                    novice,
                    request,
                },
                corr,
            );
        }
        // Summons and the indulgence timer have no recovered server reply.
        CheatSummonRequestNot::OPCODE | CheatIndulgenceTimeChangeReq::OPCODE => {}
        _ => return false,
    }
    true
}

fn handle_quests(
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

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    handle_character(state, sess, opcode, corr, body)
        || handle_items(state, sess, opcode, corr, body)
        || handle_world(state, sess, opcode, corr, body)
        || handle_quests(state, sess, opcode, corr, body)
}
