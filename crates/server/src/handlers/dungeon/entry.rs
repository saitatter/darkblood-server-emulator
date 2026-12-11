// SPDX-License-Identifier: AGPL-3.0-only
//! Dungeon start (`5013` -> `5014`): entry validation, Fortress and daily limits, entry items,
//! stress cost and the party fan-out.

use std::collections::BTreeMap;

use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::dungeon::{
    DailyDunEnterCountUpdateNot, FailDungeonEnterItemNot, FailDungeonEnterLimitNot, StartGameAck,
    StartGameReq,
};
use darkblood_protocol::messages::guild::CitadelPlayCountUpdateNot;
use darkblood_protocol::messages::inventory::DragItemAck;
use darkblood_protocol::results;
use darkblood_protocol::types::{DEPOT_CONTAINER, EQUIPPED_CONTAINER, Item, UPDATE_OWNER};

use super::{load, room_id_of, session_room, with_room};
use crate::game::progression::{
    STRESS_PER_DUNGEON_ROOM, consume_stress, now, refresh_dungeon_entry_limits, stress_changed_not,
};
use crate::handlers::lobby::select::learned_skill_map;
use crate::state::ServerState;
use crate::transport::GameSession;

/// Entry refusal: `5222 FailDungeonEnterLimitNot` or `5136 FailDungeonEnterItemNot`.
enum EntryFailure {
    Limit(i64),
    Item(i64),
}

/// `(refusal, participants)`: the host starts its party room; alone, only itself.
fn start_participants(state: &ServerState, char_id: i64) -> Result<Vec<i64>, i32> {
    let Some(room) =
        room_id_of(state, char_id).and_then(|id| state.dungeon_rooms.lock().get(&id).cloned())
    else {
        return Ok(vec![char_id]);
    };
    if room.is_solo() {
        return Ok(vec![char_id]);
    }
    if room.host != char_id {
        return Err(results::INVALID_STATE);
    }
    let finished = state.with_run(char_id, |r| r.finish_game_reply.is_some());
    if room.started && !finished {
        return Err(results::ALREADY_PLAY_GAME);
    }
    Ok(room
        .members
        .iter()
        .copied()
        .filter(|&m| room_id_of(state, m) == Some(room.info.room_id))
        .collect())
}

/// Fortress and daily limits and required entry items for every participant.
fn validate_entry(
    state: &ServerState,
    map_code: &str,
    participants: &[i64],
) -> Option<EntryFailure> {
    let rule = state.game_data.world.dungeon_entry_rules.get(map_code)?;
    for &m in participants {
        let Some(mut ch) = load(state, m) else {
            continue;
        };
        if refresh_dungeon_entry_limits(&mut ch, now()) {
            let _ = state.db.save_character(&ch);
        }
        if rule.is_citadel && ch.citadel_play_count == 0 {
            return Some(EntryFailure::Limit(m));
        }
        if rule.enter_limit > 0
            && ch
                .daily_dun_enter_counts
                .get(map_code)
                .copied()
                .unwrap_or(0)
                >= rule.enter_limit
        {
            return Some(EntryFailure::Limit(m));
        }
        if !rule.enter_item_id.is_empty() && rule.enter_item_amount > 0 {
            let owned: u32 = ch
                .items
                .iter()
                .filter(|i| {
                    i.code == rule.enter_item_id
                        && i.container != EQUIPPED_CONTAINER
                        && i.container != DEPOT_CONTAINER
                })
                .map(|i| u32::from(i.count))
                .sum();
            if owned < u32::from(rule.enter_item_amount) {
                return Some(EntryFailure::Item(m));
            }
        }
    }
    None
}

/// Charge the Fortress count, the daily count and the entry items.
fn consume_entry(state: &ServerState, map_code: &str, participants: &[i64]) {
    let Some(rule) = state.game_data.world.dungeon_entry_rules.get(map_code) else {
        return;
    };
    for &m in participants {
        let Some(mut ch) = load(state, m) else {
            continue;
        };
        let mut changed = false;
        if rule.is_citadel {
            ch.citadel_play_count = ch.citadel_play_count.saturating_sub(1);
            changed = true;
            state.send_msg_to(
                m,
                &CitadelPlayCountUpdateNot {
                    remain_play_count: ch.citadel_play_count as i16,
                },
            );
        }
        if rule.enter_limit > 0 {
            *ch.daily_dun_enter_counts
                .entry(map_code.to_owned())
                .or_default() += 1;
            changed = true;
            state.send_msg_to(
                m,
                &DailyDunEnterCountUpdateNot {
                    enter_counts: ch
                        .daily_dun_enter_counts
                        .iter()
                        .map(|(k, &v)| (jhash(k), v as _))
                        .collect(),
                },
            );
        }
        if !rule.enter_item_id.is_empty() && rule.enter_item_amount > 0 {
            let mut left = u32::from(rule.enter_item_amount);
            let mut updates = Vec::new();
            let mut i = 0;
            while i < ch.items.len() && left > 0 {
                let it = &ch.items[i];
                if it.code != rule.enter_item_id
                    || it.container == EQUIPPED_CONTAINER
                    || it.container == DEPOT_CONTAINER
                {
                    i += 1;
                    continue;
                }
                let stack = u32::from(it.count);
                if stack <= left {
                    left -= stack;
                    let gone = ch.items.remove(i);
                    updates.push(Item::vacated_slot(gone.container, gone.slot, UPDATE_OWNER));
                } else {
                    ch.items[i].count = (stack - left) as u16;
                    left = 0;
                    updates.push(ch.items[i].to_wire(&state.game_data, UPDATE_OWNER));
                    i += 1;
                }
            }
            if !updates.is_empty() {
                changed = true;
                state.send_msg_to(
                    m,
                    &DragItemAck {
                        result: 0,
                        items: updates,
                    },
                );
            }
        }
        if changed {
            let _ = state.db.save_character(&ch);
        }
    }
}

/// One `5014` for every participant (each client skips its own UID in `peer_skills`).
/// A solo run keeps the live-verified reply (zero count and seed, empty maps).
fn start_game_ack(state: &ServerState, map_code: &str, participants: &[i64]) -> StartGameAck {
    if participants.len() < 2 {
        return StartGameAck {
            map_code: map_code.to_owned(),
            ..Default::default()
        };
    }
    let peer_skills: BTreeMap<_, _> = participants
        .iter()
        .filter_map(|&m| load(state, m))
        .map(|c| (c.id, learned_skill_map(&c)))
        .collect();
    StartGameAck {
        map_code: map_code.to_owned(),
        player_count: participants.len() as u16,
        rand_seed: rand::random::<u32>() >> 1,
        peer_skills,
        ..Default::default()
    }
}

/// Dungeon fatigue for a character (`2023` on change).
pub fn consume_member_stress(state: &ServerState, char_id: i64, amount: i32) {
    let Some(mut ch) = load(state, char_id) else {
        return;
    };
    if consume_stress(&mut ch, amount, now()) {
        let _ = state.db.save_character(&ch);
        state.send_msg_to(char_id, &stress_changed_not(&ch));
    }
}

/// 1 energy on entering with a summoned pet, and arm the 30 s drain.
fn consume_pet_entry_energy(state: &ServerState, char_id: i64) {
    let Some(mut ch) = load(state, char_id) else {
        return;
    };
    if ch.summoned_pet.is_none() {
        return;
    }
    if crate::handlers::pets::consume_pet_energy(state, &mut ch, 1) {
        let _ = state.db.save_character(&ch);
    }
    let armed = ch.summoned_pet.is_some().then(now);
    state.with_run(char_id, |r| r.pet_energy_last_tick = armed);
}

/// `5013 StartGameReq` -> `5014`; a party host starts every member on its map.
pub fn handle_start_game(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let refuse = |result: i32| StartGameAck {
        result: result as _,
        ..Default::default()
    };
    let Some(char_id) = sess.char_id else {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    };
    let map_code = match StartGameReq::from_bytes(body) {
        Ok(r) if !r.map_code.is_empty() && !r.map_code.contains('\0') => r.map_code,
        _ => {
            sess.reply(&refuse(results::INVALID_STATE), corr);
            return;
        }
    };
    let participants = match start_participants(state, char_id) {
        Ok(p) => p,
        Err(code) => {
            sess.reply(&refuse(code), corr);
            return;
        }
    };
    if let Some(fail) = validate_entry(state, &map_code, &participants) {
        let result = match fail {
            EntryFailure::Item(uid) => {
                for &m in &participants {
                    state.send_msg_to(m, &FailDungeonEnterItemNot { fail_char_uid: uid });
                }
                results::ROOM_ITEM_MISSING
            }
            EntryFailure::Limit(uid) => {
                for &m in &participants {
                    state.send_msg_to(m, &FailDungeonEnterLimitNot { fail_char_uid: uid });
                }
                results::ROOM_ENTRY_LIMIT
            }
        };
        sess.reply(&refuse(result), corr);
        return;
    }
    consume_entry(state, &map_code, &participants);
    let ack = start_game_ack(state, &map_code, &participants);
    state.with_run(char_id, |r| {
        r.map_code = map_code.clone();
        r.reset_stats();
    });
    let room = session_room(state, sess);
    if let Some(room) = room.as_ref().filter(|r| r.host == char_id) {
        with_room(state, room.info.room_id, |r| {
            r.started = true;
            r.dead.clear();
            r.floor_drops.clear();
            r.floor_gold.clear();
        });
    }
    sess.reply(&ack, corr);
    state.with_run(char_id, |r| {
        r.in_dungeon = true;
        r.dungeon_cleared = false;
    });
    consume_member_stress(state, char_id, STRESS_PER_DUNGEON_ROOM);
    consume_pet_entry_energy(state, char_id);
    // Party members sit in the same gate; start them on the host's map (same relay group).
    if let Some(room) = room.filter(|r| r.host == char_id && !r.is_solo()) {
        for &m in room.members.iter().filter(|&&m| m != char_id) {
            if room_id_of(state, m) != Some(room.info.room_id) {
                continue;
            }
            state.with_run(m, |r| {
                r.map_code = map_code.clone();
                r.in_dungeon = true;
                r.dungeon_cleared = false;
                r.reset_stats();
            });
            state.send_msg_to(m, &ack);
            consume_member_stress(state, m, STRESS_PER_DUNGEON_ROOM);
            consume_pet_entry_energy(state, m);
        }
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
        StartGameReq::OPCODE => handle_start_game(state, sess, corr, body),
        _ => return false,
    }
    true
}
