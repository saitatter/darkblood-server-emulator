// SPDX-License-Identifier: AGPL-3.0-only
//! Guild creation, membership, ranks, bank funds, notice, and roster broadcasts.

use std::sync::Arc;

use darkblood_database::{GuildMemberRecord, GuildRecord};
use darkblood_protocol::messages::guild::{
    GuildCreateAck, GuildCreateReq, GuildInfo, GuildInfoNot, GuildInviteAck, GuildInviteReq,
    GuildMember, GuildMoneyInAck, GuildMoneyInReq, GuildMoneyOutAck, GuildMoneyOutReq,
    GuildNoticeModifyAck, GuildNoticeModifyReq, GuildPersonGradeModifyAck,
    GuildPersonGradeModifyReq, GuildPersonJoinAck, GuildPersonJoinReq, GuildPersonLeaveAck,
    GuildPersonListNot,
};

use crate::state::ServerState;
use crate::transport::GameSession;

fn broadcast_guild_state(state: &Arc<ServerState>, g: &GuildRecord) {
    let info = GuildInfoNot {
        guild: GuildInfo {
            guild_uid: g.id,
            name: g.name.clone(),
            guild_state: 1,
            level: g.level,
            funds: g.funds,
            notice: g.notice.clone(),
            ..Default::default()
        },
    };
    let info_bytes = info.to_bytes();

    let list = GuildPersonListNot {
        members: g
            .members
            .iter()
            .map(|m| GuildMember {
                char_uid: m.char_id,
                name: m.name.clone(),
                grade: u16::from(m.grade),
                char_class: m.char_class,
                level: m.level as u8,
                ..Default::default()
            })
            .collect(),
    };
    let list_bytes = list.to_bytes();

    for m in &g.members {
        state.send_to_char(m.char_id, GuildInfoNot::OPCODE, &info_bytes);
        state.send_to_char(m.char_id, GuildPersonListNot::OPCODE, &list_bytes);
    }
}

/// `2150 GuildCreateReq` -> `2151 GuildCreateAck` + `2157`/`2158`.
pub fn handle_create_guild(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, GuildCreateReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    if ch.guild_id.is_some() || req.guild_name.trim().is_empty() {
        let ack = GuildCreateAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(GuildCreateAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    match state.db.create_guild(req.guild_name.trim(), &ch) {
        Ok(g) => {
            ch.guild_id = Some(g.id);
            let _ = state.db.save_character(&ch);
            let ack = GuildCreateAck {
                result: 0,
                guild_uid: g.id,
                guild_name: g.name.clone(),
                remain_gold: ch.gold,
            };
            sess.handle
                .send_event(GuildCreateAck::OPCODE, &ack.to_bytes(), corr);
            broadcast_guild_state(state, &g);
        }
        Err(_) => {
            let ack = GuildCreateAck {
                result: 1,
                ..Default::default()
            };
            sess.handle
                .send_event(GuildCreateAck::OPCODE, &ack.to_bytes(), corr);
        }
    }
}

/// `2160 GuildInviteReq` -> `2161 GuildInviteAck`.
pub fn handle_guild_invite(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, GuildInviteReq::from_bytes(body)) else {
        return;
    };
    let ok = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .and_then(|c| c.guild_id)
        .is_some()
        && state
            .db
            .find_character_by_name(&req.char_name)
            .ok()
            .flatten()
            .is_some_and(|t| t.guild_id.is_none());
    let ack = GuildInviteAck {
        result: if ok { 0 } else { 1 },
    };
    sess.handle
        .send_event(GuildInviteAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2155 GuildPersonJoinReq` -> `2156 GuildPersonJoinAck` + roster broadcast.
pub fn handle_guild_join(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, GuildPersonJoinReq::from_bytes(body)) else {
        return;
    };
    let (Some(mut ch), Some(mut g)) = (
        state.db.get_character(char_id).ok().flatten(),
        state.db.get_guild(req.guild_uid).ok().flatten(),
    ) else {
        let ack = GuildPersonJoinAck { result: 1 };
        sess.handle
            .send_event(GuildPersonJoinAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    if ch.guild_id.is_some() {
        let ack = GuildPersonJoinAck { result: 1 };
        sess.handle
            .send_event(GuildPersonJoinAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    ch.guild_id = Some(g.id);
    g.members.push(GuildMemberRecord {
        char_id: ch.id,
        name: ch.name.clone(),
        grade: 4,
        char_class: ch.char_class,
        level: ch.level,
    });
    g.history.push(format!("{} joined the guild", ch.name));
    let _ = state.db.save_character(&ch);
    let _ = state.db.save_guild(&g);

    let ack = GuildPersonJoinAck { result: 0 };
    sess.handle
        .send_event(GuildPersonJoinAck::OPCODE, &ack.to_bytes(), corr);
    broadcast_guild_state(state, &g);
}

/// `2162 GuildPersonLeaveReq` -> `2163 GuildPersonLeaveAck`.
pub fn handle_guild_leave(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(gid) = ch.guild_id.take() else {
        let ack = GuildPersonLeaveAck { result: 1 };
        sess.handle
            .send_event(GuildPersonLeaveAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let _ = state.db.save_character(&ch);

    if let Ok(Some(mut g)) = state.db.get_guild(gid) {
        g.members.retain(|m| m.char_id != char_id);
        if g.members.is_empty() {
            let _ = state.db.delete_guild(gid);
        } else {
            if g.leader_id == char_id {
                g.leader_id = g.members[0].char_id;
                g.members[0].grade = 0;
            }
            let _ = state.db.save_guild(&g);
            broadcast_guild_state(state, &g);
        }
    }
    let ack = GuildPersonLeaveAck { result: 0 };
    sess.handle
        .send_event(GuildPersonLeaveAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2164 GuildPersonGradeModifyReq` -> `2165 GuildPersonGradeModifyAck`.
pub fn handle_guild_grade_modify(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, GuildPersonGradeModifyReq::from_bytes(body))
    else {
        return;
    };
    let Some(gid) = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .and_then(|c| c.guild_id)
    else {
        return;
    };
    let Some(mut g) = state.db.get_guild(gid).ok().flatten() else {
        return;
    };
    let first_target = req.member_uids.first().copied().unwrap_or(0);
    for &uid in &req.member_uids {
        if let Some(m) = g.members.iter_mut().find(|m| m.char_id == uid) {
            m.grade = req.new_grade.max(0) as u8;
        }
    }
    let _ = state.db.save_guild(&g);
    let ack = GuildPersonGradeModifyAck {
        result: 0,
        member_uid: first_target,
        new_grade: req.new_grade,
    };
    sess.handle
        .send_event(GuildPersonGradeModifyAck::OPCODE, &ack.to_bytes(), corr);
    broadcast_guild_state(state, &g);
}

/// `2179 GuildMoneyInReq` -> `2180 GuildMoneyInAck`.
pub fn handle_guild_money_in(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, GuildMoneyInReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(mut g) = ch
        .guild_id
        .and_then(|gid| state.db.get_guild(gid).ok().flatten())
    else {
        return;
    };
    if req.amount <= 0 || ch.gold < req.amount {
        let ack = GuildMoneyInAck {
            result: 1,
            remain_gold: ch.gold,
        };
        sess.handle
            .send_event(GuildMoneyInAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    ch.gold -= req.amount;
    g.funds += req.amount;
    g.history
        .push(format!("{} deposited {} AR", ch.name, req.amount));
    let _ = state.db.save_character(&ch);
    let _ = state.db.save_guild(&g);
    let ack = GuildMoneyInAck {
        result: 0,
        remain_gold: ch.gold,
    };
    sess.handle
        .send_event(GuildMoneyInAck::OPCODE, &ack.to_bytes(), corr);
    broadcast_guild_state(state, &g);
}

/// `2181 GuildMoneyOutReq` -> `2182 GuildMoneyOutAck`.
pub fn handle_guild_money_out(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, GuildMoneyOutReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(mut g) = ch
        .guild_id
        .and_then(|gid| state.db.get_guild(gid).ok().flatten())
    else {
        return;
    };
    if req.amount <= 0 || g.funds < req.amount {
        let ack = GuildMoneyOutAck {
            result: 1,
            remain_gold: ch.gold,
        };
        sess.handle
            .send_event(GuildMoneyOutAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    g.funds -= req.amount;
    ch.gold += req.amount;
    g.history
        .push(format!("{} withdrew {} AR", ch.name, req.amount));
    let _ = state.db.save_character(&ch);
    let _ = state.db.save_guild(&g);
    let ack = GuildMoneyOutAck {
        result: 0,
        remain_gold: ch.gold,
    };
    sess.handle
        .send_event(GuildMoneyOutAck::OPCODE, &ack.to_bytes(), corr);
    broadcast_guild_state(state, &g);
}

/// `2185 GuildNoticeModifyReq` -> `2186 GuildNoticeModifyAck`.
pub fn handle_guild_notice(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, GuildNoticeModifyReq::from_bytes(body)) else {
        return;
    };
    let Some(mut g) = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .and_then(|c| c.guild_id)
        .and_then(|gid| state.db.get_guild(gid).ok().flatten())
    else {
        return;
    };
    g.notice = req.notice;
    let _ = state.db.save_guild(&g);
    let ack = GuildNoticeModifyAck { result: 0 };
    sess.handle
        .send_event(GuildNoticeModifyAck::OPCODE, &ack.to_bytes(), corr);
    broadcast_guild_state(state, &g);
}
