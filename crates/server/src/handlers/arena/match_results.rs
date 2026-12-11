// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

pub(super) fn route_league(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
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
        _ => return false,
    }
    true
}

/// `5112 DuelResultReq` -> `5113` to the sender and everyone in the duel's layer.
pub(super) fn handle_duel_result(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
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
pub(super) fn handle_finish_game(state: &ServerState, sess: &GameSession) {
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
