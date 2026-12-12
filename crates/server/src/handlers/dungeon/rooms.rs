// SPDX-License-Identifier: AGPL-3.0-only
//! Dungeon rooms: list, create, join, join requests, host handover, leave, room info and looting.

use std::collections::{HashMap, HashSet};

use darkblood_protocol::messages::dungeon::{
    ChangeItemObtainAck, ChangeItemObtainReq, ChangeRoomHostAck, ChangeRoomHostReq,
    ChangeRoomInfoAck, ChangeRoomInfoReq, CreateRoomAck, CreateRoomReq, JoinRoomAck, JoinRoomReq,
    LeaveRoomAck, LeaveRoomReq, RequestJoinRoomAck, RequestJoinRoomReq, RoomInfo, RoomInfoListAck,
    RoomInfoListReq, RoomMemInfoAck, RoomMemInfoReq, RoomMember, RoomMemberInfo,
    RoomMemberJoinedNot, RoomMemberLeftNot, TrainingJoinRoomAck, TrainingJoinRoomReq,
    TrainingLeaveRoomAck, TrainingLeaveRoomReq,
};
use darkblood_protocol::messages::lobby::BackToSquareAck;
use darkblood_protocol::messages::social::{ChangeTeamAck, ChangeTeamReq};
use darkblood_protocol::proudnet::{relay_address, square_uid};
use darkblood_protocol::results;

use super::{load, notify_room, reply_and_sync, room_id_of, room_info, session_room, with_room};
use crate::game::character::world_details;
use crate::game::progression::{apply_dungeon_penalty, now};
use crate::handlers::lobby::square::{sync_passive_stress, town_layer};
use crate::state::{DungeonRoom, ServerState, SessionHandle};
use crate::transport::GameSession;

/// Member row of `5061`/`5048`.
pub fn member_info(state: &ServerState, char_id: i64) -> RoomMemberInfo {
    let square = state.online_player(char_id).map_or(1, |p| p.square_id);
    let ch = load(state, char_id);
    RoomMemberInfo {
        square_uid: square_uid(u64::from(square)) as i64,
        char_uid: char_id,
        name: ch.as_ref().map(|c| c.name.clone()).unwrap_or_default(),
        char_class: ch.as_ref().map_or(0, |c| c.char_class),
        stress: ch.as_ref().map_or(0, |c| c.stress),
        level: ch.as_ref().map_or(1, |c| c.level.min(255) as u8),
        ..Default::default()
    }
}

fn room_member(state: &ServerState, char_id: i64) -> RoomMember {
    let details = load(state, char_id)
        .map(|c| world_details(state, &c, c.join_layer_net_id))
        .unwrap_or_default();
    RoomMember {
        character: details,
        ..Default::default()
    }
}

/// `2010 RoomInfoListReq` -> `2011`: the open party rooms (one page).
pub fn handle_room_info_list(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = RoomInfoListReq::from_bytes(body).unwrap_or_default();
    let rooms: Vec<RoomInfo> = state
        .dungeon_rooms
        .lock()
        .values()
        .filter(|r| !r.is_solo() && !r.members.is_empty())
        .filter(|r| !(req.wait_only && r.started))
        .filter(|r| req.gate_id == -1 || r.info.gate_id == req.gate_id)
        .filter(|r| req.map_id == -1 || r.info.map_id == req.map_id)
        .map(room_info)
        .collect();
    sess.reply(
        &RoomInfoListAck {
            result: 0,
            show_only_wait: req.wait_only,
            page: 0,
            rooms,
            pages: 0,
        },
        corr,
    );
}

/// `5060 RoomMemInfoReq` (Find party row) -> `5061`.
pub fn handle_room_member_info(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let room_uid = RoomMemInfoReq::from_bytes(body).map_or(-1, |r| r.room_uid);
    let members = state
        .dungeon_rooms
        .lock()
        .get(&room_uid)
        .map(|r| r.members.clone())
        .unwrap_or_default();
    sess.reply(
        &RoomMemInfoAck {
            result: if members.is_empty() {
                results::ROOM_NOT_EXISTS
            } else {
                results::OK
            } as _,
            room_uid,
            members: members.iter().map(|&m| member_info(state, m)).collect(),
        },
        corr,
    );
}

/// `5011 ChangeRoomInfoReq` (party info OK) -> `5012` to the host and members.
pub fn handle_change_room_info(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let refuse = || ChangeRoomInfoAck {
        result: results::INVALID_STATE as _,
        ..Default::default()
    };
    let Ok(req) = ChangeRoomInfoReq::from_bytes(body).map(|r| r.room) else {
        sess.reply(&refuse(), corr);
        return;
    };
    let Some(char_id) = sess.char_id else {
        sess.reply(&refuse(), corr);
        return;
    };
    let updated = room_id_of(state, char_id).and_then(|id| {
        with_room(state, id, |room| {
            if room.host != char_id {
                return None;
            }
            room.info.name = req.name.clone();
            if (room.members.len() as i16) <= req.max_users && req.max_users <= 4 {
                room.info.max_users = req.max_users;
            }
            // The host's client applies gate/map/diff itself; keep them for 2011 and later joiners.
            room.info.gate_id = req.gate_id;
            room.info.map_id = req.map_id;
            room.info.diff = req.diff;
            Some(room_info(room))
        })
        .flatten()
    });
    match updated {
        Some(room) => reply_and_sync(
            state,
            sess,
            &ChangeRoomInfoAck { result: 0, room },
            corr,
            true,
        ),
        None => sess.reply(&refuse(), corr),
    }
}

/// `5088 ChangeItemObtainReq` (looting mode button) -> `5089` to the host and members.
pub fn handle_change_item_obtain(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Ok(mode) = ChangeItemObtainReq::from_bytes(body).map(|r| r.mode) else {
        return;
    };
    if let Some(char_id) = sess.char_id
        && let Some(id) = room_id_of(state, char_id)
    {
        let host = with_room(state, id, |room| {
            if room.host == char_id {
                room.loot_mode = i32::from(mode);
                true
            } else {
                false
            }
        });
        if host == Some(false) {
            return;
        }
    }
    reply_and_sync(
        state,
        sess,
        &ChangeItemObtainAck { result: 0, mode },
        corr,
        true,
    );
}

/// `5047 RequestJoinRoomReq` (View party info "Join") -> `5048` to the host; the host's Accept
/// sends `5049` for the requester, which then joins at once.
pub fn handle_request_join_room(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Ok(room_uid) = RequestJoinRoomReq::from_bytes(body).map(|r| r.room_uid) else {
        return;
    };
    let Some(char_id) = sess.char_id else {
        return;
    };
    let host = with_room(state, room_uid, |room| {
        if room.members.is_empty() {
            return None;
        }
        room.join_requests
            .insert(char_id, (sess.handle.host_id, corr));
        Some(room.host)
    })
    .flatten();
    if let Some(host) = host {
        state.send_msg_to(
            host,
            &RequestJoinRoomAck {
                result: 0,
                room_uid,
                requester: member_info(state, char_id),
            },
        );
    }
}

/// `5001 CreateRoomReq` -> `5002` (leaving any previous room).
pub fn handle_create_room(state: &ServerState, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let Some(char_id) = sess.char_id else {
        sess.reply(
            &CreateRoomAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let Ok(req) = CreateRoomReq::from_bytes(body) else {
        sess.reply(
            &CreateRoomAck {
                result: results::INVALID_STATE as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    leave_room(state, sess);
    let info = RoomInfo {
        room_id: state.alloc_room_id(),
        name: req.name,
        gate_id: req.gate_id,
        map_id: req.map_id,
        diff: req.diff,
        max_users: if (1..=4).contains(&req.max_users) {
            req.max_users
        } else {
            4
        },
        cur_users: 1,
        host_uid: char_id,
        ..Default::default()
    };
    create_room(state, char_id, info.clone());
    sess.reply(
        &CreateRoomAck {
            result: 0,
            room: info,
            relay: relay_address(state.relay_port),
            ..Default::default()
        },
        corr,
    );
}

/// Register a new room hosted by `host`.
pub fn create_room(state: &ServerState, host: i64, info: RoomInfo) {
    let id = info.room_id;
    state.dungeon_rooms.lock().insert(
        id,
        DungeonRoom {
            info,
            host,
            members: vec![host],
            started: false,
            dead: HashSet::new(),
            pickup: Default::default(),
            floor_drops: HashMap::new(),
            floor_gold: HashMap::new(),
            next_drop_uid: 0,
            join_requests: HashMap::new(),
            loot_mode: 0,
        },
    );
    state.char_room.lock().insert(host, id);
}

/// `5003 JoinRoomReq` -> `5004`.
pub fn handle_join_room(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let room_id = JoinRoomReq::from_bytes(body).ok().map(|r| r.room_id);
    if let Some(char_id) = sess.char_id {
        join_room(state, char_id, &sess.handle, room_id, corr);
    } else {
        sess.reply(
            &JoinRoomAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
    }
}

/// Join a room and answer with `5004` (shared by `5003`, the `5054` invite accept and the
/// host's acceptance of a `5047` join request); the others get `5035`.
pub fn join_room(
    state: &ServerState,
    char_id: i64,
    reply: &SessionHandle,
    room_id: Option<i64>,
    corr: u64,
) {
    let current = room_id_of(state, char_id);
    let room = room_id.and_then(|id| state.dungeon_rooms.lock().get(&id).cloned());
    let result = match &room {
        None => results::ROOM_NOT_EXISTS,
        Some(r) if r.is_solo() => results::ROOM_NOT_EXISTS,
        Some(r) if current != Some(r.info.room_id) => {
            if current.is_some() || r.members.contains(&char_id) {
                results::INVALID_STATE
            } else if r.started {
                results::ALREADY_PLAY_GAME
            } else if r.members.len() >= r.info.max_users.max(0) as usize {
                results::JOIN_FAIL_ROOM_FULL
            } else {
                results::OK
            }
        }
        Some(_) => results::OK,
    };
    let (Some(room), true) = (room, result == results::OK) else {
        reply.reply(
            &JoinRoomAck {
                result: result as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let id = room.info.room_id;
    let is_new = current != Some(id);
    let peers: Vec<i64> = room
        .members
        .iter()
        .copied()
        .filter(|&m| m != char_id)
        .collect();
    let room = with_room(state, id, |r| {
        if !r.members.contains(&char_id) {
            r.members.push(char_id);
        }
        r.clone()
    })
    .unwrap_or(room);
    state.char_room.lock().insert(char_id, id);
    reply.reply(
        &JoinRoomAck {
            result: 0,
            room: room_info(&room),
            host_uid: room.info.host_uid,
            members: room
                .members
                .iter()
                .map(|&m| room_member(state, m))
                .collect(),
            relay: relay_address(state.relay_port),
            free_item_obtain: room.loot_mode == 1,
            all_char_same_rate: true,
        },
        corr,
    );
    if is_new {
        notify_room(
            state,
            id,
            &peers,
            &RoomMemberJoinedNot {
                member: room_member(state, char_id),
                all_char_same_rate: true,
            },
        );
    }
}

/// `5021 ChangeRoomHostReq` -> `5022` to every member (host of a room that has not started).
pub fn handle_change_room_host(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Ok(new_host) = ChangeRoomHostReq::from_bytes(body).map(|r| r.new_host_uid) else {
        sess.reply(
            &ChangeRoomHostAck {
                result: results::INVALID_STATE as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let char_id = sess.char_id.unwrap_or(0);
    let result = match room_id_of(state, char_id) {
        None => results::ROOM_NOT_EXISTS,
        Some(id) => with_room(state, id, |room| {
            if room.host != char_id || room.started {
                results::INVALID_STATE
            } else if !room.members.contains(&new_host) {
                results::NO_EXIST_CHAR
            } else {
                room.host = new_host;
                room.info.host_uid = new_host;
                results::OK
            }
        })
        .unwrap_or(results::ROOM_NOT_EXISTS),
    };
    if result != results::OK {
        sess.reply(
            &ChangeRoomHostAck {
                result: result as _,
                ..Default::default()
            },
            corr,
        );
        return;
    }
    reply_and_sync(
        state,
        sess,
        &ChangeRoomHostAck {
            result: 0,
            new_host_uid: new_host,
        },
        corr,
        true,
    );
}

/// Release the session's room membership (`5036` to the rest; a departing host hands over with `5022`).
pub fn leave_room(state: &ServerState, sess: &GameSession) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(room_id) = state.char_room.lock().remove(&char_id) else {
        return;
    };
    let (peers, promoted) = {
        let mut rooms = state.dungeon_rooms.lock();
        let Some(room) = rooms.get_mut(&room_id) else {
            return;
        };
        room.members.retain(|&m| m != char_id);
        if room.members.is_empty() {
            rooms.remove(&room_id);
            return;
        }
        let promoted = (room.host == char_id).then(|| {
            room.host = room.members[0];
            room.info.host_uid = room.host;
            room.host
        });
        (room.members.clone(), promoted)
    };
    notify_room(
        state,
        room_id,
        &peers,
        &RoomMemberLeftNot {
            char_uid: char_id,
            ..Default::default()
        },
    );
    if let Some(host) = promoted {
        notify_room(
            state,
            room_id,
            &peers,
            &ChangeRoomHostAck {
                result: 0,
                new_host_uid: host,
            },
        );
    }
}

/// `5045` side effects on the room: a solo room ends; a host returning brings back the members
/// still in the run (or every member while it has not started). Returns those members.
pub fn back_to_square_members(state: &ServerState, sess: &GameSession) -> Vec<i64> {
    let (Some(char_id), Some(room)) = (sess.char_id, session_room(state, sess)) else {
        return Vec::new();
    };
    if room.is_solo() {
        leave_room(state, sess);
        return Vec::new();
    }
    if room.host != char_id {
        return Vec::new();
    }
    let members: Vec<i64> = room
        .members
        .iter()
        .copied()
        .filter(|&m| m != char_id && (!room.started || state.in_dungeon(m)))
        .collect();
    with_room(state, room.info.room_id, |r| r.started = false);
    for &m in &members {
        state.with_run(m, |r| {
            r.in_dungeon = false;
            r.dungeon_cleared = false;
        });
    }
    members
}

fn back_to_town(state: &ServerState, sess: &GameSession) {
    let ch = sess.char_id.and_then(|id| load(state, id));
    sess.send(&BackToSquareAck {
        result: 0,
        square_uid: square_uid(u64::from(sess.square_id)),
        layer_net_id: town_layer(ch.as_ref()),
        cur_ar: ch.as_ref().map_or(0, |c| c.gold),
        ..Default::default()
    });
}

/// `5005 LeaveRoomReq` -> `5006`. Inside a dungeon (exit button) the client relies on `5046`
/// to return to town, plus a leave penalty (`2085`) when abandoning before the clear.
pub fn handle_leave_room(state: &ServerState, sess: &GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        sess.reply(&LeaveRoomAck { result: 0 }, corr);
        return;
    };
    let (was_in, was_cleared) = state.with_run(char_id, |r| {
        let prev = (r.in_dungeon, r.dungeon_cleared);
        r.in_dungeon = false;
        r.dungeon_cleared = false;
        prev
    });
    leave_room(state, sess);
    sess.reply(&LeaveRoomAck { result: 0 }, corr);
    if !was_in {
        return;
    }
    back_to_town(state, sess);
    sync_passive_stress(state, char_id);
    if !was_cleared && let Some(mut ch) = load(state, char_id) {
        let pen = apply_dungeon_penalty(&mut ch, 0, now());
        let _ = state.db.save_character(&ch);
        sess.send(&pen);
    }
}

/// `5015 ChangeTeamReq` -> `5016`.
pub fn handle_change_team(sess: &GameSession, corr: u64, body: &[u8]) {
    let team_id = ChangeTeamReq::from_bytes(body).map_or(0, |r| r.team_id);
    sess.reply(&ChangeTeamAck { result: 0, team_id }, corr);
}

/// `5238 TrainingLeaveRoomReq` -> `5239`, then `5046` (the ack alone does not return to town).
pub fn handle_training_leave_room(state: &ServerState, sess: &GameSession, corr: u64) {
    sess.reply(&TrainingLeaveRoomAck { result: 0 }, corr);
    back_to_town(state, sess);
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        RoomInfoListReq::OPCODE => handle_room_info_list(state, sess, corr, body),
        RoomMemInfoReq::OPCODE => handle_room_member_info(state, sess, corr, body),
        ChangeRoomInfoReq::OPCODE => handle_change_room_info(state, sess, corr, body),
        ChangeItemObtainReq::OPCODE => handle_change_item_obtain(state, sess, corr, body),
        RequestJoinRoomReq::OPCODE => handle_request_join_room(state, sess, corr, body),
        CreateRoomReq::OPCODE => handle_create_room(state, sess, corr, body),
        JoinRoomReq::OPCODE => handle_join_room(state, sess, corr, body),
        ChangeRoomHostReq::OPCODE => handle_change_room_host(state, sess, corr, body),
        LeaveRoomReq::OPCODE => handle_leave_room(state, sess, corr),
        ChangeTeamReq::OPCODE => handle_change_team(sess, corr, body),
        TrainingJoinRoomReq::OPCODE => sess.reply(&TrainingJoinRoomAck { result: 0 }, corr),
        TrainingLeaveRoomReq::OPCODE => handle_training_leave_room(state, sess, corr),
        _ => return false,
    }
    true
}
