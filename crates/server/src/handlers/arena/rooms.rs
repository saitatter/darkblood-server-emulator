// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// Leave the session's arena room: the room closes when empty, else the host passes on.
pub fn leave_room(state: &ServerState, sess: &mut GameSession) {
    let (Some(room_id), Some(char_id)) = (sess.arena.room_id.take(), sess.char_id) else {
        return;
    };
    let mut rooms = state.arena_rooms.lock();
    let Some(room) = rooms.get_mut(&room_id) else {
        return;
    };
    room.members.retain(|&m| m != char_id);
    if room.members.is_empty() {
        rooms.remove(&room_id);
    } else if room.info.host_uid as i64 == char_id {
        room.info.host_uid = room.members[0] as u64;
    }
}

pub(super) fn room_peers(state: &ServerState, room_id: Option<i64>, exclude: i64) -> Vec<i64> {
    room_id
        .and_then(|r| {
            state
                .arena_rooms
                .lock()
                .get(&r)
                .map(|room| room.members.clone())
        })
        .unwrap_or_default()
        .into_iter()
        .filter(|&m| m != exclude)
        .collect()
}

pub(super) fn handle_create_room(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(ch) = current(state, sess) else {
        return sess.reply(
            &ArenaCreateRoomAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
    };
    let mut room = ArenaCreateRoomReq::from_bytes(body)
        .unwrap_or_default()
        .room;
    leave_room(state, sess);
    let mut rooms = state.arena_rooms.lock();
    while room.room_id == 0 || rooms.contains_key(&(room.room_id as i64)) {
        room.room_id = next_id(state) as u64;
    }
    if room.room_name.is_empty() {
        room.room_name = format!("{}'s Colosseum", ch.name);
    }
    room.host_uid = ch.id as u64;
    room.team_id = sess.arena.team_id.unwrap_or(1) as u64;
    rooms.insert(
        room.room_id as i64,
        ArenaRoom {
            info: room.clone(),
            members: vec![ch.id],
        },
    );
    drop(rooms);
    sess.arena.room_id = Some(room.room_id as i64);
    sess.reply(
        &ArenaCreateRoomAck {
            result: 0,
            room,
            ..Default::default()
        },
        corr,
    );
}

pub(super) fn handle_join_room(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let room_id = ArenaJoinRoomReq::from_bytes(body).map_or(0, |r| r.room_id) as i64;
    let Some(char_id) = sess.char_id else { return };
    let refuse = |result: i32| ArenaJoinRoomAck {
        result: result as _,
        ..Default::default()
    };
    let check = {
        let rooms = state.arena_rooms.lock();
        match rooms.get(&room_id) {
            None => Err(results::ROOM_NOT_EXISTS),
            Some(r)
                if !r.members.contains(&char_id)
                    && r.info.max_players > 0
                    && r.members.len() >= r.info.max_players as usize =>
            {
                Err(results::JOIN_FAIL_ROOM_FULL)
            }
            Some(_) => Ok(()),
        }
    };
    if let Err(code) = check {
        return sess.reply(&refuse(code), corr);
    }
    if sess.arena.room_id != Some(room_id) {
        leave_room(state, sess);
    }
    let info = {
        let mut rooms = state.arena_rooms.lock();
        let Some(room) = rooms.get_mut(&room_id) else {
            drop(rooms);
            return sess.reply(&refuse(results::ROOM_NOT_EXISTS), corr);
        };
        if !room.members.contains(&char_id) {
            room.members.push(char_id);
        }
        room.info.clone()
    };
    sess.arena.room_id = Some(room_id);
    sess.reply(
        &ArenaJoinRoomAck {
            result: 0,
            host_uid: info.host_uid,
            room: info,
            relay: relay_address(state.relay_port),
        },
        corr,
    );
}
