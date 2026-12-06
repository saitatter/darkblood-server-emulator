// SPDX-License-Identifier: AGPL-3.0-only
//! Dungeons & shared party rooms (`2010`, `5001`, `5003`, `5043`, `5009`, `5013`, `5017`, `5090`, `5093`, `5052`, `2448`).

use std::collections::HashSet;
use std::sync::Arc;

use darkblood_protocol::messages::dungeon::{
    AgainSelectDungeonAck, ChangeItemObtainAck, ChangeItemObtainReq, ChangeMapCodeAck,
    ChoiceRewardPartyRankAck, ChoiceRewardPartyRankReq, CreateRoomAck, CreateRoomReq,
    DailyRebirthCoinUseAck, FinishGameAck, GameplayDieCharAck, GameplayDieCharReq, JoinRoomAck,
    JoinRoomReq, RoomInfo, RoomInfoListAck, RoomMemInfoAck, SelectDungeonAck, StartGameAck,
    StartGameReq,
};
use darkblood_protocol::messages::system::RebirthCoinChangeNot;
use darkblood_protocol::proudnet::relay_address;

use crate::state::{DungeonRoom, ServerState};
use crate::transport::GameSession;

pub const OPCODE_SELECT_DUNGEON_REQ: u32 = 5043;
pub const OPCODE_CHANGE_MAP_CODE_REQ: u32 = 5009;

fn build_room_info(r: &DungeonRoom) -> RoomInfo {
    RoomInfo {
        room_id: r.id,
        name: r.name.clone(),
        max_users: i16::from(r.max_users),
        cur_users: r.members.len() as i16,
        state: i32::from(r.state),
        host_uid: r.host_id,
        gate_id: 0,
        map_id: 0,
        diff: i16::from(r.difficulty),
    }
}

/// `2010 RoomInfoListReq` -> `2011 RoomInfoListAck`.
pub fn handle_room_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let rooms: Vec<RoomInfo> = state
        .dungeon_rooms
        .lock()
        .values()
        .map(build_room_info)
        .collect();
    let ack = RoomInfoListAck {
        result: 0,
        rooms,
        ..Default::default()
    };
    sess.handle
        .send_event(RoomInfoListAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5001 CreateRoomReq` -> `5002 CreateRoomAck`.
pub fn handle_create_room(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let req = CreateRoomReq::from_bytes(body).unwrap_or_default();
    let room_id = state.alloc_uid();
    let room = DungeonRoom {
        id: room_id,
        host_id: char_id,
        name: req.name.clone(),
        gate_id: String::new(),
        map_id: String::new(),
        difficulty: req.diff.max(0) as u8,
        max_users: req.max_users.clamp(1, 4) as u8,
        state: 0,
        members: vec![char_id],
        rand_seed: rand::random(),
        claimed_rewards: HashSet::new(),
    };
    let info = build_room_info(&room);
    state.dungeon_rooms.lock().insert(room_id, room);
    state.char_room.lock().insert(char_id, room_id);

    let ack = CreateRoomAck {
        result: 0,
        room: info,
        team_id: room_id as u32,
        relay: relay_address(state.relay_port),
    };
    sess.handle
        .send_event(CreateRoomAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5003 JoinRoomReq` -> `5004 JoinRoomAck`.
pub fn handle_join_room(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, JoinRoomReq::from_bytes(body)) else {
        return;
    };
    let mut rooms = state.dungeon_rooms.lock();
    let Some(room) = rooms.get_mut(&req.room_id) else {
        let ack = JoinRoomAck {
            result: 7, // JERI_ROOM_NOT_EXISTS
            ..Default::default()
        };
        sess.handle
            .send_event(JoinRoomAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    if room.members.len() >= room.max_users as usize && !room.members.contains(&char_id) {
        let ack = JoinRoomAck {
            result: 3, // JERI_JOIN_FAIL_ROOM_FULL
            ..Default::default()
        };
        sess.handle
            .send_event(JoinRoomAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    if !room.members.contains(&char_id) {
        room.members.push(char_id);
    }
    state.char_room.lock().insert(char_id, room.id);

    let ack = JoinRoomAck {
        result: 0,
        room: build_room_info(room),
        host_uid: room.host_id,
        relay: relay_address(state.relay_port),
        ..Default::default()
    };
    sess.handle
        .send_event(JoinRoomAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5043` Select dungeon gate -> `5044 SelectDungeonAck`.
pub fn handle_select_dungeon(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let gate_id = parse_first_wstring(body).unwrap_or_default();
    if let Some(&room_id) = state.char_room.lock().get(&char_id)
        && let Some(room) = state.dungeon_rooms.lock().get_mut(&room_id)
    {
        room.gate_id = gate_id.clone();
    }
    let quest_ids: Vec<u32> = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .map(|ch| ch.active_quests.keys().copied().collect())
        .unwrap_or_default();
    let ack = SelectDungeonAck {
        result: 0,
        gate_id,
        quest_ids,
        ..Default::default()
    };
    sess.handle
        .send_event(SelectDungeonAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5009` Change map code -> `5010 ChangeMapCodeAck`.
pub fn handle_change_map_code(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let map_code = parse_first_wstring(body).unwrap_or_default();
    if let Some(&room_id) = state.char_room.lock().get(&char_id)
        && let Some(room) = state.dungeon_rooms.lock().get_mut(&room_id)
    {
        room.map_id = map_code.clone();
    }
    let ack = ChangeMapCodeAck {
        result: 0,
        map_code,
        ..Default::default()
    };
    sess.handle
        .send_event(ChangeMapCodeAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5013 StartGameReq` -> `5014 StartGameAck` (broadcast to all room members).
pub fn handle_start_game(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let req = StartGameReq::from_bytes(body).unwrap_or_default();
    let (map_code, members, rand_seed) = {
        let room_id = state.char_room.lock().get(&char_id).copied();
        if let Some(rid) = room_id
            && let Some(room) = state.dungeon_rooms.lock().get_mut(&rid)
        {
            if !req.map_code.is_empty() {
                room.map_id = req.map_code.clone();
            }
            room.state = 1;
            room.claimed_rewards.clear();
            (room.map_id.clone(), room.members.clone(), room.rand_seed)
        } else {
            (req.map_code.clone(), vec![char_id], rand::random())
        }
    };

    if map_code.is_empty() {
        let ack = StartGameAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(StartGameAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    let ack = StartGameAck {
        result: 0,
        map_code,
        rand_seed,
        player_count: members.len() as u16,
        ..Default::default()
    };
    let bytes = ack.to_bytes();
    for m in members {
        if m == char_id {
            sess.handle.send_event(StartGameAck::OPCODE, &bytes, corr);
        } else {
            state.send_to_char(m, StartGameAck::OPCODE, &bytes);
        }
    }
}

/// `5017 FinishGameReq` -> `5018 FinishGameAck`.
pub fn handle_finish_game(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let members = {
        let room_id = state.char_room.lock().get(&char_id).copied();
        if let Some(rid) = room_id
            && let Some(room) = state.dungeon_rooms.lock().get_mut(&rid)
        {
            room.state = 2;
            room.members.clone()
        } else {
            vec![char_id]
        }
    };
    let ack = FinishGameAck {
        result: 0,
        ..Default::default()
    };
    let bytes = ack.to_bytes();
    for m in members {
        if m == char_id {
            sess.handle.send_event(FinishGameAck::OPCODE, &bytes, corr);
        } else {
            state.send_to_char(m, FinishGameAck::OPCODE, &bytes);
        }
    }
}

/// `5090 ChoiceRewardPartyRankReq` -> `5091 ChoiceRewardPartyRankAck` (one claim per char, broadcast to peers).
pub fn handle_choice_reward(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let req = ChoiceRewardPartyRankReq::from_bytes(body).unwrap_or_default();
    let (already_claimed, peers) = {
        let room_id = state.char_room.lock().get(&char_id).copied();
        if let Some(rid) = room_id
            && let Some(room) = state.dungeon_rooms.lock().get_mut(&rid)
        {
            let inserted = room.claimed_rewards.insert(char_id);
            (!inserted, room.members.clone())
        } else {
            (false, vec![char_id])
        }
    };
    if already_claimed {
        let ack = ChoiceRewardPartyRankAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(ChoiceRewardPartyRankAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    let ack = ChoiceRewardPartyRankAck {
        result: 0,
        char_uid: char_id,
        box_type: req.card_index,
        ..Default::default()
    };
    let bytes = ack.to_bytes();
    sess.handle
        .send_event(ChoiceRewardPartyRankAck::OPCODE, &bytes, corr);
    for m in peers {
        if m != char_id {
            state.send_to_char(m, ChoiceRewardPartyRankAck::OPCODE, &bytes);
        }
    }
}

/// `5093 GameplayDieCharReq` -> `5094 GameplayDieCharAck` (supports teammate revive + party broadcast).
pub fn handle_die_char(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let req = GameplayDieCharReq::from_bytes(body).unwrap_or_default();
    let mut remaining_coins = 3u16;
    if !req.bDie
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        if ch.rebirth_coins > 0 {
            ch.rebirth_coins -= 1;
            let _ = state.db.save_character(&ch);
        }
        remaining_coins = ch.rebirth_coins;
    }

    let ack = GameplayDieCharAck {
        result: 0,
        char_uid: if req.char_uid != 0 {
            req.char_uid
        } else {
            char_id
        },
        other_uid: char_id,
        bDie: req.bDie,
        layer_id: req.layer_id,
        x: req.x,
        y: req.y,
        rebirth_coin: remaining_coins,
        ..Default::default()
    };
    let bytes = ack.to_bytes();
    sess.handle
        .send_event(GameplayDieCharAck::OPCODE, &bytes, corr);

    if let Some(&rid) = state.char_room.lock().get(&char_id)
        && let Some(room) = state.dungeon_rooms.lock().get(&rid)
    {
        for &m in &room.members {
            if m != char_id {
                state.send_to_char(m, GameplayDieCharAck::OPCODE, &bytes);
            }
        }
    }
}

/// `5052 AgainSelectDungeonReq` -> `5053 AgainSelectDungeonAck` (broadcast to party members).
pub fn handle_again_select_dungeon(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let ack = AgainSelectDungeonAck {
        result: 0,
        ..Default::default()
    };
    let bytes = ack.to_bytes();
    sess.handle
        .send_event(AgainSelectDungeonAck::OPCODE, &bytes, corr);
    if let Some(&rid) = state.char_room.lock().get(&char_id)
        && let Some(room) = state.dungeon_rooms.lock().get(&rid)
    {
        for &m in &room.members {
            if m != char_id {
                state.send_to_char(m, AgainSelectDungeonAck::OPCODE, &bytes);
            }
        }
    }
}

/// `2448 DailyRebirthCoinUseReq` -> `2449 DailyRebirthCoinUseAck` + `2286 RebirthCoinChangeNot`.
pub fn handle_daily_rebirth_coins(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    if ch.daily_rebirth_recv < 3 && ch.rebirth_coins < 3 {
        let grant = (3 - ch.rebirth_coins).min(3 - ch.daily_rebirth_recv);
        ch.rebirth_coins += grant;
        ch.daily_rebirth_recv += grant;
        let _ = state.db.save_character(&ch);
    }
    let ack = DailyRebirthCoinUseAck {
        result: 0,
        daily_recv_cnt: ch.daily_rebirth_recv,
        pcbang_coin_remain: 0,
    };
    sess.handle
        .send_event(DailyRebirthCoinUseAck::OPCODE, &ack.to_bytes(), corr);

    let not = RebirthCoinChangeNot {
        result: 0,
        coins: ch.rebirth_coins as i16,
    };
    sess.handle
        .send_event(RebirthCoinChangeNot::OPCODE, &not.to_bytes(), 0);
}

/// `5060 RoomMemInfoReq` -> `5061 RoomMemInfoAck`.
pub fn handle_room_mem_info(sess: &mut GameSession, corr: u64) {
    let ack = RoomMemInfoAck {
        result: 0,
        ..Default::default()
    };
    sess.handle
        .send_event(RoomMemInfoAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5088 ChangeItemObtainReq` -> `5089 ChangeItemObtainAck`.
pub fn handle_change_looting_mode(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let mode = ChangeItemObtainReq::from_bytes(body)
        .map(|r| r.mode)
        .unwrap_or(false);
    if let Some(char_id) = sess.char_id
        && let Some(&pid) = state.char_party.lock().get(&char_id)
        && let Some(party) = state.parties.lock().get_mut(&pid)
    {
        party.looting_mode = u8::from(mode);
    }
    let ack = ChangeItemObtainAck { result: 0, mode };
    sess.handle
        .send_event(ChangeItemObtainAck::OPCODE, &ack.to_bytes(), corr);
}

fn parse_first_wstring(body: &[u8]) -> Option<String> {
    let mut r = darkblood_protocol::jser::JSerReader::new(body);
    if r.peek(4) == darkblood_protocol::jser::REQUEST_HEADER_BYTES {
        let _ = r.read_u32();
    }
    r.read_wstring().ok()
}
