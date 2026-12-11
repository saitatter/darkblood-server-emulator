// SPDX-License-Identifier: AGPL-3.0-only
//! Dungeon gate: gate selection (`5043`/`5044`), map code (`5009`/`5010`), reselection
//! (`5052`/`5053`) and the clear history.

use std::collections::{BTreeMap, HashSet};

use darkblood_database::CharacterRecord;
use darkblood_protocol::jser::{JSerReader, REQUEST_HEADER_BYTES};
use darkblood_protocol::messages::dungeon::{
    AgainSelectDungeonAck, AgainSelectDungeonReq, ChangeMapCodeAck, DungeonHistory,
    SelectDungeonAck,
};

use super::{load, reply_and_sync, session_room};
use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_SELECT_DUNGEON_REQ: u32 = 5043;
pub const OPCODE_CHANGE_MAP_CODE_REQ: u32 = 5009;
const DEFAULT_GATE: &str = "Act1_G1";

/// `i32` request prefix (optional) then a wide string; returns it and the rest.
fn read_prefixed_wstring(body: &[u8]) -> Option<(String, Vec<u8>)> {
    let mut r = JSerReader::new(body);
    if r.peek(4) == REQUEST_HEADER_BYTES {
        r.read_u32().ok()?;
    }
    let s = r.read_wstring().ok()?;
    Some((s, r.read_rest().to_vec()))
}

/// `dungeon id -> history` of cleared dungeons (optionally only `dungeons`).
pub fn dungeon_history(
    ch: &CharacterRecord,
    dungeons: Option<&HashSet<String>>,
) -> BTreeMap<String, DungeonHistory> {
    ch.dungeon_history
        .iter()
        .filter(|(d, _)| dungeons.is_none_or(|set| set.contains(*d)))
        .map(|(d, rec)| {
            (
                d.clone(),
                DungeonHistory {
                    map_id: rec.map.clone(),
                    max_diff: rec.diff,
                    cleared: 1,
                },
            )
        })
        .collect()
}

/// Sorted unique ids of the active quests.
pub fn active_quest_ids(ch: &CharacterRecord) -> Vec<u32> {
    ch.active_quests.keys().copied().collect()
}

fn select_dungeon_ack(
    state: &ServerState,
    gate: &str,
    ch: Option<&CharacterRecord>,
) -> SelectDungeonAck {
    let dungeons: HashSet<String> = state
        .game_data
        .world
        .map_gates
        .get(gate)
        .map(|d| d.iter().cloned().collect())
        .unwrap_or_default();
    SelectDungeonAck {
        result: 0,
        dun_history: ch
            .map(|c| dungeon_history(c, Some(&dungeons)))
            .unwrap_or_default(),
        cleared_maps: Vec::new(),
        gate_id: gate.to_owned(),
        quest_ids: ch.map(active_quest_ids).unwrap_or_default(),
    }
}

/// Remember the highest cleared difficulty per dungeon (`5044` history). Quest maps that copy
/// a regular map count as that map; quest maps with their own content are not recorded.
pub fn record_dungeon_clear(state: &ServerState, ch: &mut CharacterRecord, map_code: &str) {
    let w = &state.game_data.world;
    let map_code = w.map_copy_of(map_code).to_owned();
    let Some(info) = w.dungeon_maps.get(&map_code) else {
        return;
    };
    if !info.quest_link.is_empty() {
        return;
    }
    let better = ch
        .dungeon_history
        .get(&info.dungeon_id)
        .is_none_or(|r| info.difficulty >= r.diff);
    if better {
        ch.dungeon_history.insert(
            info.dungeon_id.clone(),
            darkblood_database::DungeonClearRecord {
                map: map_code.clone(),
                diff: info.difficulty,
            },
        );
    }
}

/// `5043` (gate opened) -> `5044` with the gate's clear history; a party host opens it for all.
pub fn handle_select_dungeon(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let gate = read_prefixed_wstring(body)
        .map(|(s, _)| s)
        .unwrap_or_default();
    let Some(char_id) = sess.char_id else {
        sess.reply(&select_dungeon_ack(state, &gate, None), corr);
        return;
    };
    state.with_run(char_id, |r| r.gate_id = gate.clone());
    sess.reply(
        &select_dungeon_ack(state, &gate, load(state, char_id).as_ref()),
        corr,
    );
    if let Some(room) = session_room(state, sess)
        && room.host == char_id
        && !room.is_solo()
    {
        for &m in room.members.iter().filter(|&&m| m != char_id) {
            state.with_run(m, |r| r.gate_id = gate.clone());
            state.send_msg_to(
                m,
                &select_dungeon_ack(state, &gate, load(state, m).as_ref()),
            );
        }
    }
}

/// `5009` (map picked at the gate) -> `5010`, synced to a party from its host.
pub fn handle_change_map_code(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let (code, flag) = read_prefixed_wstring(body)
        .map(|(s, rest)| (s, rest.first() == Some(&1)))
        .unwrap_or_default();
    if let Some(char_id) = sess.char_id {
        state.with_run(char_id, |r| {
            if !r.in_dungeon {
                r.map_code = code.clone();
            }
        });
    }
    let sync =
        session_room(state, sess).is_some_and(|r| Some(r.host) == sess.char_id && !r.is_solo());
    reply_and_sync(
        state,
        sess,
        &ChangeMapCodeAck {
            result: 0,
            map_code: code,
            flag,
        },
        corr,
        sync,
    );
}

/// `5052 AgainSelectDungeonReq` -> `5053` (reopen the last gate), for the whole party from its host.
pub fn handle_again_select_dungeon(state: &ServerState, sess: &GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let gate = state.with_run(char_id, |r| r.gate_id.clone());
    let gate = if gate.is_empty() {
        DEFAULT_GATE.to_owned()
    } else {
        gate
    };
    let ack = |ch: Option<&CharacterRecord>, gate: &str| AgainSelectDungeonAck {
        result: 0,
        history: ch.map(|c| dungeon_history(c, None)).unwrap_or_default(),
        min_citadel_history: Vec::new(),
        gate_id: gate.to_owned(),
        active_quests: ch.map(active_quest_ids).unwrap_or_default(),
    };
    sess.reply(&ack(load(state, char_id).as_ref(), &gate), corr);
    if let Some(room) = session_room(state, sess)
        && room.host == char_id
        && !room.is_solo()
    {
        for &m in room.members.iter().filter(|&&m| m != char_id) {
            let own = state.with_run(m, |r| r.gate_id.clone());
            let member_gate = if own.is_empty() { gate.clone() } else { own };
            state.send_msg_to(m, &ack(load(state, m).as_ref(), &member_gate));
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
        OPCODE_SELECT_DUNGEON_REQ => handle_select_dungeon(state, sess, corr, body),
        OPCODE_CHANGE_MAP_CODE_REQ => handle_change_map_code(state, sess, corr, body),
        AgainSelectDungeonReq::OPCODE => handle_again_select_dungeon(state, sess, corr),
        _ => return false,
    }
    true
}
