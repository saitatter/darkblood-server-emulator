// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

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

pub(super) fn handle_team(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) {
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
