// SPDX-License-Identifier: AGPL-3.0-only
//! Dungeon layers, monster kills, death and revive, rebirth coins and minor combat events.

use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::commerce::RoulettePointInsertNot;
use darkblood_protocol::messages::dungeon::{
    ChangeDungeonLayerNot, DailyRebirthCoinUseAck, DailyRebirthCoinUseReq, GameplayDieCharAck,
    GameplayDieCharReq, MonsterDeadReq, MonsterRegenAck, MonsterRegenReq, TreasureFindAck,
    TreasureFindReq,
};
use darkblood_protocol::messages::events::{
    GoldGoblinAttackAck, GoldGoblinAttackReq, GoldGoblinDeadAck, GoldGoblinDeadReq,
};
use darkblood_protocol::messages::inventory::{DropItemNot, ItemDropEntry};
use darkblood_protocol::messages::system::RebirthCoinChangeNot;
use darkblood_protocol::results;
use rand::Rng;

use super::entry::consume_member_stress;
use super::{load, loot_holder, run_members, shared_run};
use crate::game::progression::{
    STRESS_PER_DUNGEON_ROOM, add_roulette_points, now, refresh_daily_rebirth,
};
use crate::game::{loot, quests};
use crate::state::ServerState;
use crate::transport::GameSession;

pub const DAILY_REBIRTH_COINS: u16 = 3;
pub const OPCODE_MONSTER_LAYER_MOVE_NOT: u32 = 2509;

/// `5059 ChangeDungeonLayerNot`: entering a new layer after the first costs stress.
pub fn handle_change_dungeon_layer(state: &ServerState, sess: &GameSession, body: &[u8]) {
    let (Some(char_id), Ok(msg)) = (sess.char_id, ChangeDungeonLayerNot::from_bytes(body)) else {
        return;
    };
    let layer = (msg.layer_net_id as u64 & 0xffff_ffff) as u32;
    let map_hash = (msg.layer_net_id as u64 >> 32) as u32;
    let costly = state.with_run(char_id, |r| {
        r.current_layer = layer;
        r.current_map_hash = map_hash;
        r.visited_layers.insert(layer) && r.visited_layers.len() > 1
    });
    if costly {
        consume_member_stress(state, char_id, STRESS_PER_DUNGEON_ROOM);
    }
}

/// `5063 MonsterDeadReq`: credit the kill once per run (EXP, pet EXP, roulette points, quest
/// kills for every run member) and roll the killer's drops (`5064`).
pub fn handle_monster_dead(state: &ServerState, sess: &GameSession, body: &[u8]) {
    let (Some(char_id), Ok(msg)) = (sess.char_id, MonsterDeadReq::from_bytes(body)) else {
        return;
    };
    if let Some(room) = shared_run(state, char_id) {
        let fresh = super::with_room(state, room.info.room_id, |r| {
            r.dead.insert((msg.monster_id, msg.param))
        });
        if fresh == Some(false) {
            return; // already credited from another member's report
        }
    }
    let gd = &state.game_data;
    let info = gd.world.monsters.get(&msg.monster_id).cloned();
    let exp = info
        .as_ref()
        .map_or(0, |m| f64::from(m.exp).round_ties_even() as i64);
    let target = info
        .as_ref()
        .map_or_else(|| msg.monster_id.to_string(), |m| m.monster_id.clone());
    let members = run_members(state, char_id);
    let mut chars = Vec::new();
    for &m in &members {
        let Some(mut ch) = load(state, m) else {
            continue;
        };
        state.with_run(m, |r| {
            r.kill_count += 1;
            if info.is_some() {
                r.score += (exp.max(1) * 10) as u32;
            }
            if exp > 0 {
                r.exp += exp;
            }
        });
        if exp > 0 {
            quests::grant_exp(state, &mut ch, exp);
            crate::handlers::pets::grant_pet_exp(state, &mut ch, exp);
        }
        let pts = add_roulette_points(&mut ch, 0);
        state.send_msg_to(
            m,
            &RoulettePointInsertNot {
                roulette_points: pts,
            },
        );
        quests::update_quest_monsters(state, &mut ch, &target);
        chars.push(ch);
    }
    if !chars.is_empty() {
        let refs: Vec<_> = chars.iter().collect();
        let _ = state.db.save_characters_atomic(&refs);
    }
    if let (Some(killer), Some(info)) = (chars.iter().find(|c| c.id == char_id), info.as_ref()) {
        drop_loot(state, sess, msg.param, info, killer.char_class);
    }
}

/// Roll `itemlooting.lua` drops for a kill and announce them with `5064` to the run.
/// `source_id` is the `5063` instance the client spawns the drops at.
fn drop_loot(
    state: &ServerState,
    sess: &GameSession,
    source_id: u32,
    monster: &darkblood_assets::world::MonsterDef,
    char_class: u8,
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let gd = &state.game_data;
    let map_code = state.with_run(char_id, |r| r.map_code.clone());
    let codes = loot::roll_drops(gd, &map_code, monster, char_class, sess.gm_all_drop);
    if codes.is_empty() {
        return;
    }
    let holder = loot_holder(state, char_id);
    let mut rng = rand::thread_rng();
    let entries: Vec<ItemDropEntry> = holder
        .with(state, |drops, gold, next| {
            codes
                .iter()
                .map(|code| {
                    *next += 1;
                    let uid = *next;
                    drops.insert(uid, code.clone());
                    let mut count = 1u16;
                    if let Some(&(lo, hi)) = gd.world.money_drops.get(code) {
                        let lo = lo as i64;
                        let amount = rng.gen_range(lo..=lo.max(hi as i64)).min(0xffff);
                        gold.insert(uid, amount);
                        count = amount as u16;
                    }
                    ItemDropEntry {
                        drop_uid: uid,
                        item_id: jhash(code),
                        count,
                        ..Default::default()
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let not = DropItemNot {
        source_id,
        drops: entries,
    };
    for m in run_members(state, char_id) {
        state.send_msg_to(m, &not);
    }
}

/// `5093 GameplayDieCharReq` -> `5094` (also to the run): death, or a revive with a coin
/// (`char_uid` is the revived teammate when it is not the caller).
pub fn handle_gameplay_die_char(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Ok(req) = GameplayDieCharReq::from_bytes(body) else {
        return;
    };
    let char_id = sess.char_id.unwrap_or(0);
    let ch = sess.char_id.and_then(|id| load(state, id));
    let target = req.char_uid;
    let char_uid = if !req.bDie && ch.is_some() && target != 0 && target != char_id {
        char_id
    } else {
        target
    };
    let mut coins = 0u16;
    if let Some(mut ch) = ch {
        coins = ch.rebirth_coins;
        if !req.bDie && coins > 0 {
            coins -= 1;
            ch.rebirth_coins = coins;
            let _ = state.db.save_character(&ch);
        }
    }
    let die_count = state.with_run(char_id, |r| {
        if req.bDie {
            r.die_count += 1;
        }
        r.die_count
    });
    let ack = GameplayDieCharAck {
        result: 0,
        char_uid,
        other_uid: if req.bDie { 0 } else { target },
        bDie: req.bDie,
        layer_id: req.layer_id,
        x: req.x,
        y: req.y,
        party_rebirth_limit: die_count as u16,
        rebirth_coin: coins,
    };
    sess.reply(&ack, corr);
    for m in run_members(state, char_id)
        .into_iter()
        .filter(|&m| m != char_id)
    {
        state.send_msg_to(m, &ack);
    }
    if !req.bDie {
        sess.send(&RebirthCoinChangeNot {
            result: 0,
            coins: coins as i16,
        });
    }
}

/// `5097 DailyRebirthCoinUseReq`: refill the free rebirth coins up to 3 a day.
pub fn handle_daily_rebirth_coin_use(state: &ServerState, sess: &GameSession, corr: u64) {
    let Some(mut ch) = sess.char_id.and_then(|id| load(state, id)) else {
        sess.reply(
            &DailyRebirthCoinUseAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    refresh_daily_rebirth(&mut ch, now());
    let granted = DAILY_REBIRTH_COINS
        .saturating_sub(ch.rebirth_coins)
        .min(DAILY_REBIRTH_COINS.saturating_sub(ch.daily_rebirth_recv));
    ch.rebirth_coins += granted;
    ch.daily_rebirth_recv += granted;
    let _ = state.db.save_character(&ch);
    sess.reply(
        &DailyRebirthCoinUseAck {
            result: 0,
            daily_recv_cnt: ch.daily_rebirth_recv,
            pcbang_coin_remain: 0,
        },
        corr,
    );
    sess.send(&RebirthCoinChangeNot {
        result: 0,
        coins: ch.rebirth_coins as i16,
    });
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        ChangeDungeonLayerNot::OPCODE => handle_change_dungeon_layer(state, sess, body),
        OPCODE_MONSTER_LAYER_MOVE_NOT => {} // monster layer move: notification only
        MonsterDeadReq::OPCODE => handle_monster_dead(state, sess, body),
        GameplayDieCharReq::OPCODE => handle_gameplay_die_char(state, sess, corr, body),
        DailyRebirthCoinUseReq::OPCODE => handle_daily_rebirth_coin_use(state, sess, corr),
        GoldGoblinAttackReq::OPCODE => sess.reply(&GoldGoblinAttackAck { result: 0 }, corr),
        GoldGoblinDeadReq::OPCODE => {
            let goblin_id = GoldGoblinDeadReq::from_bytes(body).map_or(0, |r| r.goblin_id);
            sess.reply(
                &GoldGoblinDeadAck {
                    result: 0,
                    goblin_id,
                    items: Vec::new(),
                    ..Default::default()
                },
                corr,
            );
        }
        MonsterRegenReq::OPCODE => sess.reply(&MonsterRegenAck { result: 0 }, corr),
        TreasureFindReq::OPCODE => sess.reply(
            &TreasureFindAck {
                result: 0,
                items: Vec::new(),
                success: true,
            },
            corr,
        ),
        _ => return false,
    }
    true
}
