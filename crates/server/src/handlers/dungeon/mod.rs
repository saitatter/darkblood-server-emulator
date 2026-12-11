// SPDX-License-Identifier: AGPL-3.0-only
//! Dungeon domain: rooms (the client's party), gate, entry, combat, rewards and events.

pub mod citadel;
pub mod combat;
pub mod entry;
pub mod events;
pub mod gate;
pub mod rewards;
pub mod rooms;

pub use rooms::{back_to_square_members, join_room, leave_room};

use darkblood_database::CharacterRecord;
use darkblood_protocol::messages::dungeon::RoomInfo;

use crate::state::{DungeonRoom, ServerState};
use crate::transport::GameSession;

/// The room the character is in.
pub fn room_id_of(state: &ServerState, char_id: i64) -> Option<i64> {
    state.char_room.lock().get(&char_id).copied()
}

/// Run `f` on a room.
pub fn with_room<R>(
    state: &ServerState,
    room_id: i64,
    f: impl FnOnce(&mut DungeonRoom) -> R,
) -> Option<R> {
    state.dungeon_rooms.lock().get_mut(&room_id).map(f)
}

/// A copy of the session's room.
pub fn session_room(state: &ServerState, sess: &GameSession) -> Option<DungeonRoom> {
    let id = room_id_of(state, sess.char_id?)?;
    state.dungeon_rooms.lock().get(&id).cloned()
}

/// `jRoomInfo` with the live member count and state: 8 = joinable waiting room
/// (View party info enables Join only then), 1 = playing, 0 = full.
pub fn room_info(room: &DungeonRoom) -> RoomInfo {
    let mut info = room.info.clone();
    info.cur_users = room.members.len() as i16;
    info.state = if room.started {
        1
    } else if room.members.len() < room.info.max_users.max(0) as usize {
        8
    } else {
        0
    };
    info
}

fn load(state: &ServerState, char_id: i64) -> Option<CharacterRecord> {
    state.db.get_character(char_id).ok().flatten()
}

/// Send to the peers that are still in `room_id`.
pub fn notify_room<M: darkblood_protocol::Message>(
    state: &ServerState,
    room_id: i64,
    peers: &[i64],
    msg: &M,
) {
    for &p in peers {
        if room_id_of(state, p) == Some(room_id) {
            state.send_msg_to(p, msg);
        }
    }
}

/// Answer the requester, then (when `sync`) the other members of its room.
pub fn reply_and_sync<M: darkblood_protocol::Message>(
    state: &ServerState,
    sess: &GameSession,
    msg: &M,
    corr: u64,
    sync: bool,
) {
    sess.reply(msg, corr);
    if !sync {
        return;
    }
    if let (Some(char_id), Some(room)) = (sess.char_id, session_room(state, sess)) {
        let peers: Vec<i64> = room
            .members
            .iter()
            .copied()
            .filter(|&m| m != char_id)
            .collect();
        notify_room(state, room.info.room_id, &peers, msg);
    }
}

/// The party room this character plays a dungeon in with others (the host's client runs the
/// monsters, so kills, drops and the result are shared through the room).
pub fn shared_run(state: &ServerState, char_id: i64) -> Option<DungeonRoom> {
    if !state.in_dungeon(char_id) {
        return None;
    }
    let room_id = room_id_of(state, char_id)?;
    state
        .dungeon_rooms
        .lock()
        .get(&room_id)
        .filter(|r| r.started && !r.is_solo())
        .cloned()
}

/// Every character in this character's run: the shared room's members on the same map, else itself.
pub fn run_members(state: &ServerState, char_id: i64) -> Vec<i64> {
    let Some(room) = shared_run(state, char_id) else {
        return vec![char_id];
    };
    let code = state.with_run(char_id, |r| r.map_code.clone());
    room.members
        .iter()
        .copied()
        .filter(|&m| {
            room_id_of(state, m) == Some(room.info.room_id)
                && state.with_run(m, |r| r.in_dungeon && r.map_code == code)
        })
        .collect()
}

/// Where the floor drops of a run live: the shared room, or the character's own run.
pub enum LootHolder {
    Room(i64),
    Solo(i64),
}

pub fn loot_holder(state: &ServerState, char_id: i64) -> LootHolder {
    match shared_run(state, char_id) {
        Some(r) => LootHolder::Room(r.info.room_id),
        None => LootHolder::Solo(char_id),
    }
}

impl LootHolder {
    /// Run `f` on `(floor_drops, floor_gold, next_drop_uid)`.
    pub fn with<R>(
        &self,
        state: &ServerState,
        f: impl FnOnce(
            &mut std::collections::HashMap<u32, String>,
            &mut std::collections::HashMap<u32, i64>,
            &mut u32,
        ) -> R,
    ) -> Option<R> {
        match *self {
            LootHolder::Room(id) => with_room(state, id, |r| {
                f(&mut r.floor_drops, &mut r.floor_gold, &mut r.next_drop_uid)
            }),
            LootHolder::Solo(c) => Some(state.with_run(c, |r| {
                f(&mut r.floor_drops, &mut r.floor_gold, &mut r.next_drop_uid)
            })),
        }
    }
}

/// Route dungeon opcodes; returns `false` for other domains.
pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    rooms::route(state, sess, opcode, corr, body)
        || gate::route(state, sess, opcode, corr, body)
        || entry::route(state, sess, opcode, corr, body)
        || combat::route(state, sess, opcode, corr, body)
        || rewards::route(state, sess, opcode, corr, body)
        || events::route(state, sess, opcode, corr, body)
        || citadel::route(state, sess, opcode, corr, body)
}
