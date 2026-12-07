// SPDX-License-Identifier: AGPL-3.0-only
//! Arena squares, rooms, duels (`5100`..`5113`), League Elo ladder (`2550`..`2553`, `5180` -> `5179`), and GBB minigame.

use std::sync::Arc;

use darkblood_protocol::messages::arena::{
    ArenaChangeRoomHostAck, ArenaChangeRoomHostReq, ArenaCreateRoomAck, ArenaCreateRoomReq,
    ArenaFinishGameNot, ArenaGetRoomListAck, ArenaJoinLayerAck, ArenaJoinLayerNot,
    ArenaJoinLayerReq, ArenaJoinRoomAck, ArenaJoinRoomReq, ArenaJoinSquareAck, ArenaJoinSquareReq,
    ArenaLeaveRoomAck, ArenaLeaveSquareAck, ArenaRoomInfo, ArenaSquare,
    ArenaSquareChangeRelayAddressNot, ArenaSquareListAck, DuelRefuseAck, DuelRefuseReq,
    DuelRequestAck, DuelRequestReq, DuelResultAck, DuelResultInfo, DuelResultReq, LeagueRankEntry,
    LeagueSeasonArenaGetMyRankAck, LeagueSeasonArenaGetRankAck, MinigameGbbStartAck,
};
use darkblood_protocol::proudnet::{relay_address, square_uid};

use crate::state::{ActiveDuel, ArenaRoom, ServerState};
use crate::transport::GameSession;

/// `5100 DuelRequestReq` -> `5101 DuelRequestAck`.
pub fn handle_duel_request(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DuelRequestReq::from_bytes(body)) else {
        return;
    };
    let duel_uid = state.alloc_uid();
    state.duels.lock().insert(
        duel_uid,
        ActiveDuel {
            duel_uid,
            challenger_id: char_id,
            target_id: req.target_uid,
            accepted: false,
            finished: false,
        },
    );
    let ack = DuelRequestAck {
        result: 0,
        target_uid: req.target_uid,
        ..Default::default()
    };
    sess.handle
        .send_event(DuelRequestAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5112 DuelRefuseReq` -> `5113 DuelRefuseAck`.
pub fn handle_duel_refuse(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DuelRefuseReq::from_bytes(body)) else {
        return;
    };
    state
        .duels
        .lock()
        .retain(|_, d| !(d.target_id == char_id && d.challenger_id == req.challenger_uid));
    let ack = DuelRefuseAck {
        result: 0,
        target_uid: req.challenger_uid,
        ..Default::default()
    };
    sess.handle
        .send_event(DuelRefuseAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5105 DuelResultReq` -> `5106 DuelResultAck` (fills `loser_uid` and `duel_uid`, broadcasts to both).
pub fn handle_duel_result(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DuelResultReq::from_bytes(body)) else {
        return;
    };
    let mut duels = state.duels.lock();
    let matched = duels
        .values_mut()
        .find(|d| !d.finished && (d.challenger_id == char_id || d.target_id == char_id));
    let Some(duel) = matched else {
        return;
    };
    duel.finished = true;
    let winner_uid = if req.duel_result.winner_uid == duel.challenger_id
        || req.duel_result.winner_uid == duel.target_id
    {
        req.duel_result.winner_uid
    } else if req.duel_result.winner_uid <= 0 {
        char_id
    } else {
        // Reject spoofed winner UID outside the active duel participants (PR #155)
        return;
    };
    let loser_uid = if winner_uid == duel.challenger_id {
        duel.target_id
    } else {
        duel.challenger_id
    };
    let ack = DuelResultAck {
        result: 0,
        duel_result: DuelResultInfo {
            winner_uid,
            loser_uid,
            end_type: req.duel_result.end_type,
            duel_uid: duel.duel_uid as i32,
        },
    };
    let bytes = ack.to_bytes();
    let p1 = duel.challenger_id;
    let p2 = duel.target_id;
    drop(duels);

    sess.handle.send_event(DuelResultAck::OPCODE, &bytes, corr);
    let peer = if char_id == p1 { p2 } else { p1 };
    state.send_to_char(peer, DuelResultAck::OPCODE, &bytes);
}

/// `2304 ArenaSquareListReq` -> `2305 ArenaSquareListAck`.
pub fn handle_arena_square_list(sess: &mut GameSession, corr: u64) {
    let ack = ArenaSquareListAck {
        result: 0,
        squares: vec![ArenaSquare {
            square_id: square_uid(102),
            name: "Arena 1".to_owned(),
            ..Default::default()
        }],
    };
    sess.handle
        .send_event(ArenaSquareListAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5137 ArenaJoinSquareReq` -> `5135 ArenaSquareChangeRelayAddressNot` + `5138 ArenaJoinSquareAck`.
pub fn handle_arena_join_square(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let sq = ArenaJoinSquareReq::from_bytes(body)
        .map(|r| r.channel_uid)
        .unwrap_or(102);
    let relay_not = ArenaSquareChangeRelayAddressNot {
        p2p_address: relay_address(state.relay_port),
    };
    sess.handle.send_event(
        ArenaSquareChangeRelayAddressNot::OPCODE,
        &relay_not.to_bytes(),
        0,
    );
    let ack = ArenaJoinSquareAck {
        result: 0,
        square_id: sq,
    };
    sess.handle
        .send_event(ArenaJoinSquareAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5139 ArenaLeaveSquareReq` -> `5140 ArenaLeaveSquareAck`.
pub fn handle_arena_leave_square(sess: &mut GameSession, corr: u64) {
    let ack = ArenaLeaveSquareAck { result: 0 };
    sess.handle
        .send_event(ArenaLeaveSquareAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5142 ArenaJoinLayerReq` -> `5143 ArenaJoinLayerAck` + `5144 ArenaJoinLayerNot`.
pub fn handle_arena_join_layer(sess: &mut GameSession, corr: u64, body: &[u8]) {
    let layer_net_id = ArenaJoinLayerReq::from_bytes(body)
        .map(|r| r.layer_net_id)
        .unwrap_or(0);
    let ack = ArenaJoinLayerAck {
        result: 0,
        join_layer_net_id: layer_net_id,
        ..Default::default()
    };
    sess.handle
        .send_event(ArenaJoinLayerAck::OPCODE, &ack.to_bytes(), corr);
    let not = ArenaJoinLayerNot::default();
    sess.handle
        .send_event(ArenaJoinLayerNot::OPCODE, &not.to_bytes(), 0);
}

/// `2306 ArenaGetRoomListReq` -> `2307 ArenaGetRoomListAck`.
pub fn handle_arena_room_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let rooms: Vec<ArenaRoomInfo> = state
        .arena_rooms
        .lock()
        .values()
        .map(|r| ArenaRoomInfo {
            room_id: r.id as u64,
            room_name: r.title.clone(),
            max_players: u32::from(r.max_users),
            host_uid: r.host_id as u64,
            ..Default::default()
        })
        .collect();
    let ack = ArenaGetRoomListAck {
        result: 0,
        flag: false,
        room_count: rooms.len() as i32,
        rooms,
    };
    sess.handle
        .send_event(ArenaGetRoomListAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5153 ArenaCreateRoomReq` -> `5154 ArenaCreateRoomAck`.
pub fn handle_arena_create_room(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let req = ArenaCreateRoomReq::from_bytes(body).unwrap_or_default();
    let room_id = state.alloc_uid();
    let room = ArenaRoom {
        id: room_id,
        host_id: char_id,
        title: req.room.room_name.clone(),
        mode: req.room.game_mode as u8,
        max_users: req.room.max_players.clamp(2, 8) as u8,
        members: vec![char_id],
        ready: Default::default(),
        playing: false,
    };
    state.arena_rooms.lock().insert(room_id, room);
    state.char_arena_room.lock().insert(char_id, room_id);

    let mut info = req.room;
    info.room_id = room_id as u64;
    info.host_uid = char_id as u64;
    let ack = ArenaCreateRoomAck {
        result: 0,
        room: info,
        ..Default::default()
    };
    sess.handle
        .send_event(ArenaCreateRoomAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5145 ArenaJoinRoomReq` -> `5146 ArenaJoinRoomAck`.
pub fn handle_arena_join_room(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, ArenaJoinRoomReq::from_bytes(body)) else {
        return;
    };
    let mut rooms = state.arena_rooms.lock();
    let Some(room) = rooms.get_mut(&(req.room_id as i64)) else {
        let ack = ArenaJoinRoomAck {
            result: 8, // JERI_ARENA_ROOM_NOT_EXISTS
            ..Default::default()
        };
        sess.handle
            .send_event(ArenaJoinRoomAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    if !room.members.contains(&char_id) {
        room.members.push(char_id);
    }
    state.char_arena_room.lock().insert(char_id, room.id);
    let ack = ArenaJoinRoomAck {
        result: 0,
        room: ArenaRoomInfo {
            room_id: room.id as u64,
            room_name: room.title.clone(),
            max_players: u32::from(room.max_users),
            host_uid: room.host_id as u64,
            ..Default::default()
        },
        ..Default::default()
    };
    sess.handle
        .send_event(ArenaJoinRoomAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5148 ArenaLeaveRoomReq` -> `5149 ArenaLeaveRoomAck`.
pub fn handle_arena_leave_room(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    if let Some(char_id) = sess.char_id
        && let Some(rid) = state.char_arena_room.lock().remove(&char_id)
    {
        let mut rooms = state.arena_rooms.lock();
        if let Some(room) = rooms.get_mut(&rid) {
            room.members.retain(|&m| m != char_id);
            room.ready.remove(&char_id);
            if room.members.is_empty() {
                rooms.remove(&rid);
            } else if room.host_id == char_id {
                room.host_id = room.members[0];
            }
        }
    }
    let ack = ArenaLeaveRoomAck {
        result: 0,
        ..Default::default()
    };
    sess.handle
        .send_event(ArenaLeaveRoomAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5168 ArenaChangeRoomHostReq` -> `5169 ArenaChangeRoomHostAck`.
pub fn handle_arena_change_host(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, ArenaChangeRoomHostReq::from_bytes(body)) else {
        return;
    };
    let Some(&rid) = state.char_arena_room.lock().get(&char_id) else {
        return;
    };
    let mut rooms = state.arena_rooms.lock();
    let Some(room) = rooms.get_mut(&rid) else {
        return;
    };
    if room.host_id != char_id || !room.members.contains(&req.new_host_uid) {
        let ack = ArenaChangeRoomHostAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(ArenaChangeRoomHostAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    room.host_id = req.new_host_uid;
    let ack = ArenaChangeRoomHostAck {
        result: 0,
        new_host_uid: req.new_host_uid,
    };
    let bytes = ack.to_bytes();
    for &m in &room.members {
        if m == char_id {
            sess.handle
                .send_event(ArenaChangeRoomHostAck::OPCODE, &bytes, corr);
        } else {
            state.send_to_char(m, ArenaChangeRoomHostAck::OPCODE, &bytes);
        }
    }
}

/// `5180 ArenaFinishGameReq` -> `5179 ArenaFinishGameNot` + Elo persistence (`K=32`, settled once per match).
pub fn handle_arena_finish_game(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    // If inside an active Arena room, settle each started match at most once (PR #190).
    let should_settle = if let Some(&rid) = state.char_arena_room.lock().get(&char_id) {
        let mut rooms = state.arena_rooms.lock();
        if let Some(room) = rooms.get_mut(&rid) {
            if room.playing {
                room.playing = false;
                true
            } else {
                false
            }
        } else {
            true
        }
    } else {
        true
    };
    if should_settle && let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        ch.league_arena.wins += 1;
        ch.league_arena.win_streak += 1;
        ch.league_arena.rating += 16; // K=32 against equal opponent
        ch.league_arena.league_points += 10;
        let _ = state.db.save_character(&ch);
    }
    let not = ArenaFinishGameNot {
        result: 0,
        ..Default::default()
    };
    sess.handle
        .send_event(ArenaFinishGameNot::OPCODE, &not.to_bytes(), corr);
}

/// `2550 LeagueSeasonArenaGetRankReq` -> `2551 LeagueSeasonArenaGetRankAck`.
pub fn handle_league_rank(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let mut chars = state.db.all_characters().unwrap_or_default();
    chars.sort_by_key(|c| std::cmp::Reverse(c.league_arena.rating));
    let ranks: Vec<LeagueRankEntry> = chars
        .into_iter()
        .take(50)
        .enumerate()
        .map(|(idx, ch)| LeagueRankEntry {
            rank: (idx + 1) as u32,
            char_uid: ch.id as u64,
            char_name: ch.name,
            char_class: ch.char_class,
            char_level: ch.level as u8,
            wins: ch.league_arena.wins as u32,
            losses: ch.league_arena.losses as u32,
            draws: ch.league_arena.draws as u32,
            rating: ch.league_arena.rating as u32,
            win_streak: ch.league_arena.win_streak as u32,
            ..Default::default()
        })
        .collect();
    let ack = LeagueSeasonArenaGetRankAck {
        result: 0,
        ranks,
        ..Default::default()
    };
    sess.handle
        .send_event(LeagueSeasonArenaGetRankAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2552 LeagueSeasonArenaGetMyRankReq` -> `2553 LeagueSeasonArenaGetMyRankAck`.
pub fn handle_league_my_rank(sess: &mut GameSession, corr: u64) {
    let ack = LeagueSeasonArenaGetMyRankAck {
        result: 0,
        ..Default::default()
    };
    sess.handle
        .send_event(LeagueSeasonArenaGetMyRankAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2715 MinigameGbbStartReq` -> `2716 MinigameGbbStartAck`.
pub fn handle_gbb_start(sess: &mut GameSession, corr: u64) {
    let ack = MinigameGbbStartAck { result: 0 };
    sess.handle
        .send_event(MinigameGbbStartAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5097 DuelStartReq` -> `5098 DuelStartAck` (to both duelists) + `5099 DuelStartNot` (spectators).
pub fn handle_duel_start(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::arena::{DuelInfo, DuelStartAck, DuelStartNot, DuelStartReq};
    let (Some(champion_id), Ok(req)) = (sess.char_id, DuelStartReq::from_bytes(body)) else {
        return;
    };
    let challenger_id = req.opponent_uid;
    let same_layer = {
        let online = state.online.read();
        match (online.get(&champion_id), online.get(&challenger_id)) {
            (Some(champ), Some(chal)) => {
                champ.char_id != chal.char_id
                    && champ.square == chal.square
                    && champ.layer == chal.layer
            }
            _ => false,
        }
    };
    if !same_layer {
        let ack = DuelStartAck {
            result: 1, // NO_EXIST_CHAR
            ..Default::default()
        };
        sess.handle
            .send_event(DuelStartAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    let (Some(champ_ch), Some(chal_ch)) = (
        state.db.get_character(champion_id).ok().flatten(),
        state.db.get_character(challenger_id).ok().flatten(),
    ) else {
        let ack = DuelStartAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(DuelStartAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    let duel_uid = state.alloc_uid();
    state.duels.lock().insert(
        duel_uid,
        ActiveDuel {
            duel_uid,
            challenger_id,
            target_id: champion_id,
            accepted: true,
            finished: false,
        },
    );
    let duel = DuelInfo {
        duel_uid: duel_uid as i32,
        challenger_uid: challenger_id,
        champion_uid: champion_id,
        center_x: req.center_x,
        center_y: req.center_y,
        ..Default::default()
    };
    let ack = DuelStartAck {
        result: 0,
        duel: duel.clone(),
        challenger_skills: crate::handlers::build_learned_skills(&chal_ch),
        champion_skills: crate::handlers::build_learned_skills(&champ_ch),
        challenger_proficiency: chal_ch.proficiencies.clone(),
        champion_proficiency: champ_ch.proficiencies.clone(),
        challenger_level: chal_ch.level.min(255) as u8,
        champion_level: champ_ch.level.min(255) as u8,
        relay: relay_address(state.relay_port),
    };
    let ack_bytes = ack.to_bytes();
    sess.handle
        .send_event(DuelStartAck::OPCODE, &ack_bytes, corr);
    state.send_to_char(challenger_id, DuelStartAck::OPCODE, &ack_bytes);

    let spectators: Vec<i64> = {
        let online = state.online.read();
        if let Some(champ) = online.get(&champion_id) {
            online
                .values()
                .filter(|p| {
                    p.square == champ.square
                        && p.layer == champ.layer
                        && p.char_id != champion_id
                        && p.char_id != challenger_id
                })
                .map(|p| p.char_id)
                .collect()
        } else {
            Vec::new()
        }
    };
    if !spectators.is_empty() {
        let not_bytes = DuelStartNot { duel }.to_bytes();
        for sid in spectators {
            state.send_to_char(sid, DuelStartNot::OPCODE, &not_bytes);
        }
    }
}

/// `5269 ArenaTeamCreateReq` -> `5270 ArenaTeamCreateAck`.
pub fn handle_arena_team_create(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use crate::state::ArenaTeam;
    use darkblood_protocol::messages::arena::{ArenaTeamCreateAck, ArenaTeamCreateReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, ArenaTeamCreateReq::from_bytes(body)) else {
        return;
    };
    let leader_name = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .map(|c| c.name)
        .unwrap_or_default();
    let team_id = state.alloc_uid();
    let team = ArenaTeam {
        team_id,
        team_type: req.team_type,
        score: 1000,
        member_count: 1,
        team_name: req.team_name.clone(),
        leader_name: leader_name.clone(),
        leader_uid: char_id,
        notice: "Ready for Arena combat".to_owned(),
    };
    state.arena_teams.lock().insert(team_id, team.clone());
    state.char_arena_team.lock().insert(char_id, team_id);
    let ack = ArenaTeamCreateAck {
        result: 0,
        team_id: team.team_id,
        team_type: team.team_type,
        score: team.score,
        member_count: team.member_count,
        team_name: team.team_name,
        leader_name: team.leader_name,
        notice: team.notice,
    };
    sess.handle
        .send_event(ArenaTeamCreateAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5271 ArenaTeamJoinReq` -> `5272 ArenaTeamJoinAck`.
pub fn handle_arena_team_join(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use crate::state::ArenaTeam;
    use darkblood_protocol::messages::arena::{ArenaTeamJoinAck, ArenaTeamJoinReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, ArenaTeamJoinReq::from_bytes(body)) else {
        return;
    };
    let prev_team = state.char_arena_team.lock().get(&char_id).copied();
    let team = {
        let mut teams = state.arena_teams.lock();
        if let Some(prev_id) = prev_team
            && prev_id != req.team_id
            && let Some(prev) = teams.get_mut(&prev_id)
        {
            prev.member_count = (prev.member_count - 1).max(0);
        }
        let entry = teams.entry(req.team_id).or_insert_with(|| ArenaTeam {
            team_id: req.team_id,
            team_type: 1,
            score: 1000,
            member_count: 1,
            team_name: "Gladiators".to_owned(),
            leader_name: "Leader".to_owned(),
            leader_uid: 0,
            notice: "Welcome to Arena Team".to_owned(),
        });
        if prev_team != Some(req.team_id) {
            entry.member_count += 1;
        }
        entry.clone()
    };
    state.char_arena_team.lock().insert(char_id, team.team_id);
    let ack = ArenaTeamJoinAck {
        result: 0,
        team_id: team.team_id,
        team_type: team.team_type,
        score: team.score,
        member_count: team.member_count,
        team_name: team.team_name,
        leader_name: team.leader_name,
        notice: team.notice,
    };
    sess.handle
        .send_event(ArenaTeamJoinAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5274 ArenaTeamLeaveReq` -> `5275 ArenaTeamLeaveAck`.
pub fn handle_arena_team_leave(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::arena::ArenaTeamLeaveAck;
    if let Some(char_id) = sess.char_id
        && let Some(team_id) = state.char_arena_team.lock().remove(&char_id)
        && let Some(team) = state.arena_teams.lock().get_mut(&team_id)
    {
        team.member_count = (team.member_count - 1).max(0);
    }
    let ack = ArenaTeamLeaveAck {
        result: 0,
        ..Default::default()
    };
    sess.handle
        .send_event(ArenaTeamLeaveAck::OPCODE, &ack.to_bytes(), corr);
}
