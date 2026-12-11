// SPDX-License-Identifier: AGPL-3.0-only
//! Party invites and joins (the client's party is a dungeon room), teaching, guides and summons.

use darkblood_protocol::messages::dungeon::{CreateRoomAck, RoomInfo};
use darkblood_protocol::messages::events::{
    AcceptRequestTeachingAck, AcceptRequestTeachingReq, RequestTeachingAck, RequestTeachingReq,
};
use darkblood_protocol::messages::party::{
    GuideDonelistUpdateAck, GuideDonelistUpdateReq, GuideWaitlistUpdateAck, GuideWaitlistUpdateReq,
    InviteUseNickReq, PartyAcceptInviteAck, PartyAcceptInviteNot, PartyAcceptInviteReq,
    PartyInviteAck, PartyInviteNot, PartyInviteReq, SummonAcknowledgeAck, SummonAcknowledgeReq,
    TeachingDeleteAck, TeachingDeleteReq, TeachingGraduationRewardAck, TeachingGraduationRewardReq,
    TeachingStressRewardAck, TeachingStressRewardReq, TeachingSummonAcceptAck,
    TeachingSummonAcceptReq, TeachingSummonRequestAck, TeachingSummonRequestReq,
};
use darkblood_protocol::proudnet::{relay_address, square_uid};
use darkblood_protocol::results;
use darkblood_protocol::types::default_layer_net_id;

use crate::game::party::MemberInfo;
use crate::handlers::char_id_from_uid;
use crate::handlers::dungeon::{
    join_room, room_id_of, rooms::create_room, session_room, with_room,
};
use crate::state::ServerState;
use crate::transport::GameSession;

fn load(state: &ServerState, id: i64) -> Option<darkblood_database::CharacterRecord> {
    state.db.get_character(id).ok().flatten()
}

fn member_info(ch: Option<&darkblood_database::CharacterRecord>, fallback: &str) -> MemberInfo {
    MemberInfo {
        name: ch.map_or_else(|| fallback.to_owned(), |c| c.name.clone()),
        char_class: ch.map_or(0, |c| c.char_class),
        level: ch.map_or(1, |c| c.level),
    }
}

/// Shared invite path of `5049` (by uid) and `5092` (by name).
fn invite_to_party(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    target_uid: i64,
    target_name: &str,
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let mut target_id = char_id_from_uid(target_uid);
    if target_id == 0 && !target_name.is_empty() {
        target_id = state
            .db
            .find_character_by_name(target_name)
            .ok()
            .flatten()
            .map_or(0, |c| c.id);
    }
    // The host accepting a 5047 join request sends 5049 for the requester: it joins at once and
    // gets 5004 for its pending 5047 (no 5050 on success: the client prints any 5050 as an error).
    if let Some(room) = session_room(state, sess).filter(|r| r.host == char_id) {
        let pending = with_room(state, room.info.room_id, |r| {
            r.join_requests.remove(&target_id)
        })
        .flatten();
        if let Some((host_id, req_corr)) = pending {
            if let Some(p) = state
                .online_player(target_id)
                .filter(|p| p.handle.host_id == host_id)
                && room_id_of(state, target_id).is_none()
            {
                join_room(
                    state,
                    target_id,
                    &p.handle,
                    Some(room.info.room_id),
                    req_corr,
                );
            }
            return;
        }
    }
    let ch = load(state, char_id);
    let info = member_info(ch.as_ref(), "Leader");
    let (res, _) = state
        .parties
        .lock()
        .invite_player(char_id, target_id, &info);
    if res != 0 {
        sess.reply(&PartyInviteAck { result: res }, corr);
        return;
    }
    if target_id == 0 {
        return;
    }
    let Some(_target) = state.online_player(target_id) else {
        return;
    };
    let inviter_square = state.online_player(char_id).map_or(1, |p| p.square_id);
    let mut notice = PartyInviteNot {
        inviter_uid: char_id,
        inviter_name: info.name.clone(),
        inviter_square_uid: square_uid(u64::from(inviter_square)) as i64,
        inviter_class: ch.as_ref().map_or(0, |c| c.char_class),
        inviter_stress: ch.as_ref().map_or(0, |c| c.stress),
        inviter_level: ch.as_ref().map_or(1, |c| c.level.min(255) as u8),
        ..Default::default()
    };
    // With a room UID > 0 the invitee's Accept sends 5003 for this room.
    if let Some(room) = session_room(state, sess).filter(|r| !r.is_solo()) {
        notice.room_uid = room.info.room_id;
        notice.room_name = room.info.name.clone();
        notice.gate_id = room.info.gate_id;
        notice.map_id = room.info.map_id;
        notice.diff = room.info.diff;
    }
    state.send_msg_to(target_id, &notice);
}

/// `5054 PartyAcceptInviteReq`: join the host's room (creating it on the host when missing).
/// The client has no handlers for `5055`/`5056`; its party is the room (`5004` + `5035`).
pub fn handle_party_accept_invite(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = PartyAcceptInviteReq::from_bytes(body).unwrap_or_default();
    let Some(char_id) = sess.char_id else {
        return;
    };
    let host_id = char_id_from_uid(req.host_uid);
    let host = state.online_player(host_id);
    let host_room = host.as_ref().and_then(|_| room_id_of(state, host_id));
    if let Some(room_id) = host_room
        && room_id_of(state, char_id) != Some(room_id)
    {
        join_room(state, char_id, &sess.handle, Some(room_id), corr);
        return;
    }
    let ch = load(state, char_id);
    let info = member_info(ch.as_ref(), "Member");
    let (res, party_id) = {
        let mut pm = state.parties.lock();
        let pid = pm
            .get_player_party(host_id)
            .filter(|p| p.leader_id == host_id)
            .map(|p| p.party_id);
        match pid {
            Some(pid) => (pm.accept_invite(char_id, pid, &info), pid),
            None => (1, 0),
        }
    };
    sess.reply(&PartyAcceptInviteAck { result: res }, corr);
    if res != 0 {
        return;
    }
    let members = state
        .parties
        .lock()
        .parties
        .get(&party_id)
        .map(|p| p.member_ids())
        .unwrap_or_default();
    let not = PartyAcceptInviteNot {
        party_id: party_id as i32,
        member_uid: char_id,
        member_name: info.name.clone(),
        ..Default::default()
    };
    for m in members.into_iter().filter(|&m| m != char_id) {
        state.send_msg_to(m, &not);
    }
    if let Some(host) = host
        && host_room.is_none()
    {
        let host_name = load(state, host_id).map_or_else(|| "Party".to_owned(), |c| c.name);
        let info = RoomInfo {
            room_id: state.alloc_room_id(),
            name: format!("{host_name}'s Party"),
            gate_id: -1,
            map_id: -1,
            diff: -1,
            max_users: 4,
            cur_users: 1,
            host_uid: host_id,
            ..Default::default()
        };
        create_room(state, host_id, info.clone());
        host.handle.send(&CreateRoomAck {
            result: 0,
            room: info.clone(),
            relay: relay_address(state.relay_port),
            ..Default::default()
        });
        join_room(state, char_id, &sess.handle, Some(info.room_id), corr);
    }
}

fn set_guides(state: &ServerState, sess: &GameSession, ids: &[i32], done: bool) {
    if let Some(mut ch) = sess.char_id.and_then(|id| load(state, id)) {
        let list: Vec<u32> = ids.iter().map(|&v| v as u32).collect();
        if done {
            ch.guide_donelist = list;
        } else {
            ch.guide_waitlist = list;
        }
        let _ = state.db.save_character(&ch);
    }
}

/// `6032 TeachingSummonRequestReq`: forward `6033` with the summoner's layer to the target.
pub fn handle_teaching_summon_request(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = TeachingSummonRequestReq::from_bytes(body).unwrap_or_default();
    let Some(target) = state.find_player_by_name(&req.target_nick) else {
        sess.reply(
            &TeachingSummonRequestAck {
                result: results::ROUTER_NO_CHAR,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let me = sess.char_id.and_then(|id| state.online_player(id));
    let ack = TeachingSummonRequestAck {
        result: 0,
        nick: sess
            .char_id
            .and_then(|id| load(state, id))
            .map(|c| c.name)
            .unwrap_or_default(),
        pos_x: req.pos_x,
        pos_y: req.pos_y,
        layer_net_id: me
            .as_ref()
            .map_or_else(default_layer_net_id, |p| p.layer_id) as i64,
        channel: i64::from(sess.square_id.max(1)),
    };
    target.handle.send(&ack);
    sess.reply(&ack, corr);
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        PartyInviteReq::OPCODE => {
            let uid = PartyInviteReq::from_bytes(body).map_or(0, |r| r.target_uid);
            invite_to_party(state, sess, corr, uid, "");
        }
        InviteUseNickReq::OPCODE => {
            if let Ok(r) = InviteUseNickReq::from_bytes(body) {
                invite_to_party(state, sess, corr, 0, &r.name);
            }
        }
        PartyAcceptInviteReq::OPCODE => handle_party_accept_invite(state, sess, corr, body),
        GuideWaitlistUpdateReq::OPCODE => {
            let ids = GuideWaitlistUpdateReq::from_bytes(body)
                .map(|r| r.guide_ids)
                .unwrap_or_default();
            set_guides(state, sess, &ids, false);
            sess.reply(&GuideWaitlistUpdateAck { result: 0 }, corr);
        }
        GuideDonelistUpdateReq::OPCODE => {
            let ids = GuideDonelistUpdateReq::from_bytes(body)
                .map(|r| r.guide_ids)
                .unwrap_or_default();
            set_guides(state, sess, &ids, true);
            sess.reply(&GuideDonelistUpdateAck { result: 0 }, corr);
        }
        RequestTeachingReq::OPCODE => {
            let target_uid = RequestTeachingReq::from_bytes(body).map_or(0, |r| r.target_uid);
            let target = load(state, char_id_from_uid(target_uid));
            sess.reply(
                &RequestTeachingAck {
                    result: 0,
                    target_uid,
                    target_name: target.as_ref().map(|c| c.name.clone()).unwrap_or_default(),
                    level: target.as_ref().map_or(1, |c| c.level.min(255) as u8),
                    job: target.as_ref().map_or(0, |c| c.char_class),
                    ..Default::default()
                },
                corr,
            );
        }
        AcceptRequestTeachingReq::OPCODE => {
            let mentor_uid = AcceptRequestTeachingReq::from_bytes(body).map_or(0, |r| r.mentor_uid);
            sess.reply(
                &AcceptRequestTeachingAck {
                    result: 0,
                    accepted: true,
                    mentor_uid,
                    mentor_name: "Master".to_owned(),
                },
                corr,
            );
        }
        // Not implemented: refused rather than a success that changes nothing.
        TeachingStressRewardReq::OPCODE => sess.reply(
            &TeachingStressRewardAck {
                result: results::INVALID_STATE,
            },
            corr,
        ),
        TeachingGraduationRewardReq::OPCODE => sess.reply(
            &TeachingGraduationRewardAck {
                result: results::INVALID_STATE,
            },
            corr,
        ),
        SummonAcknowledgeReq::OPCODE => sess.reply(&SummonAcknowledgeAck { result: 0 }, corr),
        TeachingSummonAcceptReq::OPCODE => {
            let accept = TeachingSummonAcceptReq::from_bytes(body).is_ok_and(|r| r.accept);
            let nick = sess
                .char_id
                .and_then(|id| load(state, id))
                .map(|c| c.name)
                .unwrap_or_default();
            sess.reply(
                &TeachingSummonAcceptAck {
                    result: 0,
                    answer: accept,
                    nick,
                },
                corr,
            );
        }
        TeachingDeleteReq::OPCODE => {
            let uid = TeachingDeleteReq::from_bytes(body).map_or(0, |r| r.target_uid);
            let nick = load(state, char_id_from_uid(uid))
                .map(|c| c.name)
                .unwrap_or_default();
            sess.reply(
                &TeachingDeleteAck {
                    result: 0,
                    nick,
                    is_request: false,
                },
                corr,
            );
        }
        TeachingSummonRequestReq::OPCODE => handle_teaching_summon_request(state, sess, corr, body),
        _ => return false,
    }
    true
}
