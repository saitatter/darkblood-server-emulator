// SPDX-License-Identifier: AGPL-3.0-only
//! Arena: channels and rooms (`2304`..`2307`, `5137`..`5180`), teams (`5269`..`5275`), 1v1 town
//! duels (`5097`..`5113`), league season rankings (`2550`/`2552`) and the GBB minigame
//! (`2715`..`2720`).

use std::sync::atomic::Ordering;

use darkblood_database::CharacterRecord;
use darkblood_protocol::messages::arena::{
    ArenaBanishUserAck, ArenaBanishUserReq, ArenaChangeRoomCharInfoAck, ArenaChangeRoomCharInfoReq,
    ArenaChangeRoomHostAck, ArenaChangeRoomHostReq, ArenaChangeSlotCharInfoAck,
    ArenaChangeSlotCharInfoReq, ArenaChangeTeamInfoAck, ArenaChangeTeamInfoReq, ArenaCreateRoomAck,
    ArenaCreateRoomReq, ArenaFinishGameNot, ArenaFinishGameReq, ArenaGetInviteListAck,
    ArenaGetInviteListReq, ArenaGetRoomListAck, ArenaGetRoomListReq, ArenaJoinLayerAck,
    ArenaJoinLayerNot, ArenaJoinLayerReq, ArenaJoinRoomAck, ArenaJoinRoomReq, ArenaJoinSquareAck,
    ArenaJoinSquareReq, ArenaLeaveRoomAck, ArenaLeaveRoomReq, ArenaLeaveSquareAck,
    ArenaLeaveSquareReq, ArenaRandomMatchingRequestAck, ArenaRandomMatchingRequestReq,
    ArenaReadyGameAck, ArenaReadyGameReq, ArenaSquare, ArenaSquareChangeRelayAddressNot,
    ArenaSquareListAck, ArenaSquareListReq, ArenaStartGameAck, ArenaStartGameReq,
    ArenaTeamBanishAck, ArenaTeamBanishReq, ArenaTeamChangeHostAck, ArenaTeamChangeHostReq,
    ArenaTeamCreateAck, ArenaTeamCreateReq, ArenaTeamInfo, ArenaTeamJoinAck, ArenaTeamJoinReq,
    ArenaTeamLeaveAck, ArenaTeamLeaveReq, DuelInfo, DuelP2pDirectConnectResultNot, DuelRefuseAck,
    DuelRefuseReq, DuelRequestAck, DuelRequestReq, DuelResultAck, DuelResultInfo, DuelResultReq,
    DuelStartAck, DuelStartNot, DuelStartReq, GbbChallengeAck, GbbChallengeReq, GbbGiveupAck,
    GbbGiveupReq, LeagueSeasonArenaCharStatInitAck, LeagueSeasonArenaCharStatInitReq,
    LeagueSeasonArenaCharStatUpdateAck, LeagueSeasonArenaCharStatUpdateReq,
    LeagueSeasonArenaGetMyRankAck, LeagueSeasonArenaGetMyRankReq, LeagueSeasonArenaGetRankAck,
    LeagueSeasonArenaGetRankReq, MinigameGbbStartAck, MinigameGbbStartReq,
};
use darkblood_protocol::messages::character::ArenaGradeInfo;
use darkblood_protocol::proudnet::relay_address;
use darkblood_protocol::results;
use rand::Rng;

use crate::game::league::{
    league_arena_info, league_ladder, league_rank, record_league_match_result,
};
use crate::handlers::char_id_from_uid;
use crate::handlers::lobby::select::learned_skill_map;
use crate::handlers::skills::proficiency_values_for_char;
use crate::state::{ActiveDuel, ArenaRoom, OnlinePlayer, ServerState};
use crate::transport::GameSession;

/// Arena channels: `(uid, name, load)`.
const ARENA_CHANNELS: [(i64, &str, u32); 2] = [
    (101, "Colosseum Channel 1", 45),
    (102, "Gladiator Channel 2", 20),
];
const DEFAULT_ARENA_SQUARE: i64 = 101;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

fn next_id(state: &ServerState) -> i64 {
    state.arena_ids.fetch_add(1, Ordering::Relaxed)
}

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

fn room_peers(state: &ServerState, room_id: Option<i64>, exclude: i64) -> Vec<i64> {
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

fn handle_create_room(state: &ServerState, sess: &mut GameSession, corr: u64, body: &[u8]) {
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

fn handle_join_room(state: &ServerState, sess: &mut GameSession, corr: u64, body: &[u8]) {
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

fn team_ack_fields(t: &ArenaTeamInfo) -> (i64, i16, i32, i32, String, String, String) {
    (
        t.team_id,
        t.team_type,
        t.score,
        t.member_count,
        t.team_name.clone(),
        t.leader_name.clone(),
        t.notice.clone(),
    )
}

fn handle_team(state: &ServerState, sess: &mut GameSession, opcode: u32, corr: u64, body: &[u8]) {
    match opcode {
        ArenaTeamCreateReq::OPCODE => {
            let req = ArenaTeamCreateReq::from_bytes(body).unwrap_or_default();
            let ch = current(state, sess);
            let team = ArenaTeamInfo {
                team_id: next_id(state),
                team_type: req.team_type,
                score: 1000,
                member_count: 1,
                team_name: req.team_name,
                leader_name: ch.as_ref().map(|c| c.name.clone()).unwrap_or_default(),
                leader_uid: ch.as_ref().map_or(0, |c| c.id),
                notice: "Ready for Arena combat".into(),
                ..Default::default()
            };
            state.arena_teams.lock().insert(team.team_id, team.clone());
            sess.arena.team_id = Some(team.team_id);
            let (team_id, team_type, score, member_count, team_name, leader_name, notice) =
                team_ack_fields(&team);
            sess.reply(
                &ArenaTeamCreateAck {
                    result: 0,
                    team_id,
                    team_type,
                    score,
                    member_count,
                    team_name,
                    leader_name,
                    notice,
                },
                corr,
            );
        }
        ArenaTeamJoinReq::OPCODE => {
            let id = ArenaTeamJoinReq::from_bytes(body).map_or(0, |r| r.team_id);
            let team = {
                let mut teams = state.arena_teams.lock();
                teams.entry(id).or_insert_with(|| ArenaTeamInfo {
                    team_id: id,
                    team_type: 1,
                    score: 1000,
                    member_count: 1,
                    team_name: "Gladiators".into(),
                    leader_name: "Leader".into(),
                    notice: "Welcome to Arena Team".into(),
                    ..Default::default()
                });
                if sess.arena.team_id != Some(id) {
                    if let Some(prev) = sess.arena.team_id.and_then(|p| teams.get_mut(&p)) {
                        prev.member_count = (prev.member_count - 1).max(0);
                    }
                    if let Some(t) = teams.get_mut(&id) {
                        t.member_count += 1;
                    }
                    sess.arena.team_id = Some(id);
                }
                teams[&id].clone()
            };
            let (team_id, team_type, score, member_count, team_name, leader_name, notice) =
                team_ack_fields(&team);
            sess.reply(
                &ArenaTeamJoinAck {
                    result: 0,
                    team_id,
                    team_type,
                    score,
                    member_count,
                    team_name,
                    leader_name,
                    notice,
                },
                corr,
            );
        }
        ArenaTeamLeaveReq::OPCODE => {
            if let Some(id) = sess.arena.team_id.take()
                && let Some(t) = state.arena_teams.lock().get_mut(&id)
            {
                t.member_count = (t.member_count - 1).max(0);
            }
            sess.reply(&ArenaTeamLeaveAck::default(), corr);
        }
        _ => {
            let req = ArenaChangeTeamInfoReq::from_bytes(body).unwrap_or_default();
            let char_id = sess.char_id.unwrap_or(0);
            let mut teams = state.arena_teams.lock();
            let team = sess
                .arena
                .team_id
                .and_then(|t| teams.get_mut(&t))
                .filter(|t| char_id != 0 && t.leader_uid == char_id);
            let ack = match team {
                None => ArenaChangeTeamInfoAck {
                    result: results::INVALID_STATE as _,
                    ..Default::default()
                },
                Some(t) => {
                    t.team_type = req.team_type as i16;
                    t.team_name = req.team_name.clone();
                    ArenaChangeTeamInfoAck {
                        result: 0,
                        team_type: req.team_type,
                        team_name: req.team_name,
                    }
                }
            };
            drop(teams);
            sess.reply(&ack, corr);
        }
    }
}

/// Both players online in the same town layer, outside dungeons.
fn same_town_duelists(
    state: &ServerState,
    a: Option<&OnlinePlayer>,
    b: Option<&OnlinePlayer>,
) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => {
            a.char_id != b.char_id
                && (a.square_id, a.layer_id) == (b.square_id, b.layer_id)
                && !state.in_dungeon(a.char_id)
                && !state.in_dungeon(b.char_id)
        }
        _ => false,
    }
}

/// `5097`/`5111`: open the challenge (or refusal) dialog in the other player's client.
fn deliver_duel_dialog(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    target_uid: i64,
    refusal: bool,
) {
    let me = sess.char_id.and_then(|c| state.online_player(c));
    let target = state.online_player(char_id_from_uid(target_uid));
    if !same_town_duelists(state, me.as_ref(), target.as_ref()) {
        if refusal {
            sess.reply(
                &DuelRefuseAck {
                    result: results::NO_EXIST_CHAR as _,
                    target_uid,
                    ..Default::default()
                },
                corr,
            );
        } else {
            sess.reply(
                &DuelRequestAck {
                    result: results::NO_EXIST_CHAR as _,
                    target_uid,
                    ..Default::default()
                },
                corr,
            );
        }
        return;
    }
    let (Some(me), Some(target)) = (me, target) else {
        return;
    };
    let ch = state.db.get_character(me.char_id).ok().flatten();
    let name = ch.as_ref().map_or(me.name.clone(), |c| c.name.clone());
    let class = ch.as_ref().map_or(me.char_class, |c| c.char_class);
    let level = ch.as_ref().map_or(me.level, |c| c.level).min(255) as u8;
    if refusal {
        state.send_msg_to(
            target.char_id,
            &DuelRefuseAck {
                result: 0,
                target_uid: me.char_id,
                target_name: name,
                level,
                char_class: class,
            },
        );
    } else {
        state.send_msg_to(
            target.char_id,
            &DuelRequestAck {
                result: 0,
                target_uid: me.char_id,
                target_name: name,
                level,
                char_class: class,
            },
        );
    }
}

/// `5099 DuelStartReq` (sent by the champion who accepted) -> `5098` to both, `5100` to spectators.
fn handle_duel_start(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = DuelStartReq::from_bytes(body).unwrap_or_default();
    let champion = sess.char_id.and_then(|c| state.online_player(c));
    let challenger = state.online_player(char_id_from_uid(req.opponent_uid));
    if !same_town_duelists(state, champion.as_ref(), challenger.as_ref()) {
        return sess.reply(
            &DuelStartAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
    }
    let (Some(champion), Some(challenger)) = (champion, challenger) else {
        return;
    };
    let (Ok(Some(cha)), Ok(Some(chp))) = (
        state.db.get_character(challenger.char_id),
        state.db.get_character(champion.char_id),
    ) else {
        return sess.reply(
            &DuelStartAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
    };
    let duel_uid = next_id(state);
    state.duels.lock().insert(
        duel_uid,
        ActiveDuel {
            duel_uid,
            challenger_id: challenger.char_id,
            champion_id: champion.char_id,
            square_id: champion.square_id,
            layer_id: champion.layer_id,
        },
    );
    let duel = DuelInfo {
        duel_uid: duel_uid as i32,
        challenger_uid: challenger.char_id,
        champion_uid: champion.char_id,
        center_x: req.center_x,
        center_y: req.center_y,
        ..Default::default()
    };
    let ack = DuelStartAck {
        result: 0,
        duel: duel.clone(),
        challenger_skills: learned_skill_map(&cha),
        champion_skills: learned_skill_map(&chp),
        challenger_proficiency: proficiency_values_for_char(&cha),
        champion_proficiency: proficiency_values_for_char(&chp),
        challenger_level: cha.level.min(255) as u8,
        champion_level: chp.level.min(255) as u8,
        relay: relay_address(state.relay_port),
    };
    sess.reply(&ack, corr);
    state.send_msg_to(challenger.char_id, &ack);
    let not = DuelStartNot { duel };
    for p in state.players_in_square(champion.square_id, Some(champion.layer_id)) {
        if p.char_id != challenger.char_id && p.char_id != champion.char_id && !p.loading {
            p.handle
                .send_event(DuelStartNot::OPCODE, &not.to_bytes(), 0);
        }
    }
}

/// `5112 DuelResultReq` -> `5113` to the sender and everyone in the duel's layer.
fn handle_duel_result(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let incoming = DuelResultReq::from_bytes(body)
        .unwrap_or_default()
        .duel_result;
    let me = sess.char_id.unwrap_or(0);
    let winner = if incoming.winner_uid >= 0 {
        char_id_from_uid(incoming.winner_uid)
    } else {
        -1
    };
    let mut loser = if incoming.loser_uid >= 0 {
        char_id_from_uid(incoming.loser_uid)
    } else {
        -1
    };
    let active = {
        let mut duels = state.duels.lock();
        let key = duels
            .get(&i64::from(incoming.duel_uid))
            .map(|d| d.duel_uid)
            .or_else(|| {
                duels
                    .values()
                    .find(|d| {
                        [d.challenger_id, d.champion_id].contains(&me)
                            || [d.challenger_id, d.champion_id].contains(&winner)
                    })
                    .map(|d| d.duel_uid)
            });
        key.and_then(|k| duels.remove(&k))
    };
    let mut duel_uid = incoming.duel_uid;
    if let Some(d) = &active {
        duel_uid = d.duel_uid as i32;
        if loser < 0 && (winner == d.challenger_id || winner == d.champion_id) {
            loser = if winner == d.challenger_id {
                d.champion_id
            } else {
                d.challenger_id
            };
        }
    }
    let ack = DuelResultAck {
        result: 0,
        duel_result: DuelResultInfo {
            winner_uid: winner,
            loser_uid: loser,
            end_type: incoming.end_type,
            duel_uid,
        },
    };
    sess.reply(&ack, corr);
    if let Some(d) = active {
        state.broadcast_square_msg(d.square_id, Some(d.layer_id), &ack, Some(me));
    }
}

/// `5180 ArenaFinishGameReq` -> `5179` to the room: the sender wins against the other members.
fn handle_finish_game(state: &ServerState, sess: &GameSession) {
    let Some(caller) = current(state, sess) else {
        return sess.send(&ArenaFinishGameNot {
            result: results::NO_EXIST_CHAR as _,
            ..Default::default()
        });
    };
    let room = sess
        .arena
        .room_id
        .and_then(|r| state.arena_rooms.lock().get(&r).cloned());
    let mut participants: Vec<CharacterRecord> = room
        .as_ref()
        .map(|r| {
            r.members
                .iter()
                .filter_map(|&m| state.db.get_character(m).ok().flatten())
                .collect()
        })
        .unwrap_or_default();
    if participants.is_empty() {
        participants.push(caller.clone());
    }
    let (mut winners, mut losers): (Vec<_>, Vec<_>) =
        participants.into_iter().partition(|c| c.id == caller.id);
    record_league_match_result(&mut winners, &mut losers, false);
    let all: Vec<CharacterRecord> = winners.into_iter().chain(losers).collect();
    let _ = state
        .db
        .save_characters_atomic(&all.iter().collect::<Vec<_>>());
    let streak = all
        .iter()
        .find(|c| c.id == caller.id)
        .map_or(0, |c| c.league_arena.win_streak);
    let not = ArenaFinishGameNot {
        result: 0,
        arena_info: all
            .iter()
            .map(|c| (c.id, ArenaGradeInfo::default()))
            .collect(),
        league_info: all.iter().map(|c| (c.id, league_arena_info(c))).collect(),
        arena_type: room.as_ref().map_or(1, |r| i32::from(r.info.game_mode)),
        arena_mode: room.as_ref().map_or(1, |r| i32::from(r.info.map_id)),
        streak_win: streak as i16,
    };
    for c in &all {
        if c.id == caller.id {
            sess.send(&not);
        } else {
            state.send_msg_to(c.id, &not);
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
        ArenaSquareListReq::OPCODE => sess.reply(
            &ArenaSquareListAck {
                result: 0,
                squares: ARENA_CHANNELS
                    .iter()
                    .map(|&(uid, name, load)| ArenaSquare {
                        square_id: uid as u64,
                        name: name.into(),
                        load,
                    })
                    .collect(),
            },
            corr,
        ),
        ArenaJoinSquareReq::OPCODE => {
            let uid = ArenaJoinSquareReq::from_bytes(body).map_or(0, |r| r.channel_uid);
            if sess.char_id.is_none() {
                sess.reply(
                    &ArenaJoinSquareAck {
                        result: results::NO_EXIST_CHAR as _,
                        square_id: 0,
                    },
                    corr,
                );
            } else if !ARENA_CHANNELS.iter().any(|c| c.0 == uid) {
                sess.reply(
                    &ArenaJoinSquareAck {
                        result: results::INVALID_STATE as _,
                        square_id: 0,
                    },
                    corr,
                );
            } else {
                sess.arena.square_id = Some(uid);
                sess.send(&ArenaSquareChangeRelayAddressNot {
                    p2p_address: relay_address(state.relay_port),
                });
                sess.reply(
                    &ArenaJoinSquareAck {
                        result: 0,
                        square_id: uid,
                    },
                    corr,
                );
            }
        }
        ArenaLeaveSquareReq::OPCODE => {
            leave_room(state, sess);
            sess.arena.square_id = None;
            sess.reply(&ArenaLeaveSquareAck { result: 0 }, corr);
        }
        ArenaGetRoomListReq::OPCODE => {
            let rooms: Vec<_> = state
                .arena_rooms
                .lock()
                .values()
                .map(|r| r.info.clone())
                .collect();
            sess.reply(
                &ArenaGetRoomListAck {
                    result: 0,
                    flag: true,
                    room_count: rooms.len() as i32,
                    rooms,
                },
                corr,
            );
        }
        ArenaCreateRoomReq::OPCODE => handle_create_room(state, sess, corr, body),
        ArenaJoinRoomReq::OPCODE => handle_join_room(state, sess, corr, body),
        ArenaLeaveRoomReq::OPCODE => {
            leave_room(state, sess);
            sess.reply(&ArenaLeaveRoomAck::default(), corr);
        }
        ArenaGetInviteListReq::OPCODE => sess.reply(&ArenaGetInviteListAck::default(), corr),
        ArenaTeamCreateReq::OPCODE
        | ArenaTeamJoinReq::OPCODE
        | ArenaTeamLeaveReq::OPCODE
        | ArenaChangeTeamInfoReq::OPCODE => handle_team(state, sess, opcode, corr, body),
        DuelRequestReq::OPCODE => {
            let target = DuelRequestReq::from_bytes(body).map_or(0, |r| r.target_uid);
            deliver_duel_dialog(state, sess, corr, target, false);
        }
        DuelRefuseReq::OPCODE => {
            let target = DuelRefuseReq::from_bytes(body).map_or(0, |r| r.challenger_uid);
            deliver_duel_dialog(state, sess, corr, target, true);
        }
        DuelStartReq::OPCODE => handle_duel_start(state, sess, corr, body),
        DuelP2pDirectConnectResultNot::OPCODE => {}
        DuelResultReq::OPCODE => handle_duel_result(state, sess, corr, body),
        ArenaJoinLayerReq::OPCODE => {
            let layer = ArenaJoinLayerReq::from_bytes(body).map_or(0, |r| r.layer_net_id);
            let square = sess.arena.square_id.unwrap_or(DEFAULT_ARENA_SQUARE);
            sess.reply(
                &ArenaJoinLayerAck {
                    result: 0,
                    arena_square_uid: square,
                    join_layer_net_id: layer,
                    join_square_uid: square,
                },
                corr,
            );
            sess.send(&ArenaJoinLayerNot {
                players: Vec::new(),
            });
        }
        ArenaBanishUserReq::OPCODE => sess.reply(&ArenaBanishUserAck::default(), corr),
        ArenaChangeRoomHostReq::OPCODE => {
            let new_host = char_id_from_uid(
                ArenaChangeRoomHostReq::from_bytes(body).map_or(0, |r| r.new_host_uid),
            );
            let me = sess.char_id.unwrap_or(0);
            let ok = sess.arena.room_id.is_some_and(|r| {
                let mut rooms = state.arena_rooms.lock();
                match rooms.get_mut(&r) {
                    Some(room)
                        if room.info.host_uid as i64 == me && room.members.contains(&new_host) =>
                    {
                        room.info.host_uid = new_host as u64;
                        true
                    }
                    _ => false,
                }
            });
            if ok {
                let ack = ArenaChangeRoomHostAck {
                    result: 0,
                    new_host_uid: new_host,
                };
                sess.reply(&ack, corr);
                for p in room_peers(state, sess.arena.room_id, me) {
                    state.send_msg_to(p, &ack);
                }
            } else {
                sess.reply(
                    &ArenaChangeRoomHostAck {
                        result: results::INVALID_STATE as _,
                        new_host_uid: 0,
                    },
                    corr,
                );
            }
        }
        ArenaStartGameReq::OPCODE => sess.reply(
            &ArenaStartGameAck {
                result: 0,
                rand_sync: 1,
                played_map_id: 1,
                ..Default::default()
            },
            corr,
        ),
        ArenaFinishGameReq::OPCODE => handle_finish_game(state, sess),
        ArenaReadyGameReq::OPCODE => {
            let ready = ArenaReadyGameReq::from_bytes(body).is_ok_and(|r| r.is_ready);
            let me = sess.char_id.unwrap_or(0);
            let in_room = sess.arena.room_id.is_some_and(|r| {
                state
                    .arena_rooms
                    .lock()
                    .get(&r)
                    .is_some_and(|room| room.members.contains(&me))
            });
            if !in_room {
                sess.reply(
                    &ArenaReadyGameAck {
                        result: results::INVALID_STATE as _,
                        ..Default::default()
                    },
                    corr,
                );
            } else {
                let ack = ArenaReadyGameAck {
                    result: 0,
                    char_uid: me,
                    is_ready: ready,
                };
                sess.reply(&ack, corr);
                for p in room_peers(state, sess.arena.room_id, me) {
                    state.send_msg_to(p, &ack);
                }
            }
        }
        ArenaRandomMatchingRequestReq::OPCODE => {
            sess.reply(&ArenaRandomMatchingRequestAck { result: 0 }, corr)
        }
        ArenaChangeRoomCharInfoReq::OPCODE => {
            let req = ArenaChangeRoomCharInfoReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &ArenaChangeRoomCharInfoAck {
                    result: 0,
                    char_uid: sess.char_id.unwrap_or(0),
                    team_id: req.team_id,
                    is_ready: req.is_ready,
                    ..Default::default()
                },
                corr,
            );
        }
        ArenaChangeSlotCharInfoReq::OPCODE => {
            sess.reply(&ArenaChangeSlotCharInfoAck::default(), corr)
        }
        ArenaTeamBanishReq::OPCODE => sess.reply(&ArenaTeamBanishAck::default(), corr),
        ArenaTeamChangeHostReq::OPCODE => {
            let new_host_uid =
                ArenaTeamChangeHostReq::from_bytes(body).map_or(0, |r| r.new_host_uid);
            sess.reply(
                &ArenaTeamChangeHostAck {
                    result: 0,
                    new_host_uid,
                },
                corr,
            );
        }
        LeagueSeasonArenaCharStatUpdateReq::OPCODE => {
            let stat = LeagueSeasonArenaCharStatUpdateReq::from_bytes(body)
                .unwrap_or_default()
                .season_stat;
            if let Some(mut ch) = current(state, sess) {
                ch.league_season_stat = stat.clone();
                let _ = state.db.save_character(&ch);
            }
            sess.reply(
                &LeagueSeasonArenaCharStatUpdateAck {
                    result: 0,
                    season_stat: stat,
                },
                corr,
            );
        }
        LeagueSeasonArenaCharStatInitReq::OPCODE => {
            let mut cur_ar = 0;
            if let Some(mut ch) = current(state, sess) {
                cur_ar = ch.gold;
                ch.league_season_stat.clear();
                let _ = state.db.save_character(&ch);
            }
            sess.reply(
                &LeagueSeasonArenaCharStatInitAck {
                    result: 0,
                    cur_ar,
                    season_init_stat_cnt: 1,
                },
                corr,
            );
        }
        LeagueSeasonArenaGetRankReq::OPCODE => {
            let season_id =
                LeagueSeasonArenaGetRankReq::from_bytes(body).map_or(0, |r| r.season_id);
            let ranks = league_ladder(&state.db.all_characters().unwrap_or_default());
            sess.reply(
                &LeagueSeasonArenaGetRankAck {
                    result: 0,
                    season_id,
                    ranks,
                    ..Default::default()
                },
                corr,
            );
        }
        LeagueSeasonArenaGetMyRankReq::OPCODE => {
            let ladder = league_ladder(&state.db.all_characters().unwrap_or_default());
            sess.reply(
                &LeagueSeasonArenaGetMyRankAck {
                    result: 0,
                    my_rank: league_rank(&ladder, sess.char_id.unwrap_or(0)),
                },
                corr,
            );
        }
        MinigameGbbStartReq::OPCODE => sess.reply(&MinigameGbbStartAck { result: 0 }, corr),
        GbbChallengeReq::OPCODE => {
            let choice = GbbChallengeReq::from_bytes(body).map_or(0, |r| r.choice);
            let server_choice = rand::thread_rng().gen_range(0..3i16);
            let outcome = if choice == server_choice {
                0
            } else if (choice - server_choice).rem_euclid(3) == 1 {
                1
            } else {
                2
            };
            sess.reply(
                &GbbChallengeAck {
                    result: 0,
                    server_choice,
                    outcome,
                },
                corr,
            );
        }
        GbbGiveupReq::OPCODE => sess.reply(&GbbGiveupAck { result: 0 }, corr),
        _ => return false,
    }
    true
}
