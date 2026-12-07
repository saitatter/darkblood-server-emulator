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
pub fn handle_guild_join(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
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

/// `GuildLevelUpReq` -> increment guild level in DB, reply `GuildLevelUpAck`.
pub fn handle_guild_level_up(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::guild::GuildLevelUpAck;
    let Some(char_id) = sess.char_id else {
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
        let ack = GuildLevelUpAck {
            result: 1,
            new_level: 1,
        };
        sess.handle
            .send_event(GuildLevelUpAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    g.level = g.level.saturating_add(1).min(20);
    let _ = state.db.save_guild(&g);
    let ack = GuildLevelUpAck {
        result: 0,
        new_level: g.level as i16,
    };
    sess.handle
        .send_event(GuildLevelUpAck::OPCODE, &ack.to_bytes(), corr);
    broadcast_guild_state(state, &g);
}

pub fn handle_guild_notice_delete(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::guild::GuildNoticeDeleteAck;
    if let Some(char_id) = sess.char_id
        && let Some(mut g) = state
            .db
            .get_character(char_id)
            .ok()
            .flatten()
            .and_then(|c| c.guild_id)
            .and_then(|gid| state.db.get_guild(gid).ok().flatten())
    {
        g.notice.clear();
        let _ = state.db.save_guild(&g);
        broadcast_guild_state(state, &g);
    }
    let ack = GuildNoticeDeleteAck { result: 0 };
    sess.handle
        .send_event(GuildNoticeDeleteAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_guild_name_change(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::guild::{GuildNameChangeAck, GuildNameChangeReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, GuildNameChangeReq::from_bytes(body)) else {
        return;
    };
    if let Some(mut g) = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .and_then(|c| c.guild_id)
        .and_then(|gid| state.db.get_guild(gid).ok().flatten())
    {
        g.name = req.new_name.clone();
        let _ = state.db.save_guild(&g);
        broadcast_guild_state(state, &g);
    }
    let ack = GuildNameChangeAck {
        result: 0,
        items: Vec::new(),
        new_name: req.new_name,
    };
    sess.handle
        .send_event(GuildNameChangeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_guild_expulsion(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::guild::{GuildPersonExpulsionAck, GuildPersonExpulsionReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, GuildPersonExpulsionReq::from_bytes(body)) else {
        return;
    };
    if let Some(mut g) = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .and_then(|c| c.guild_id)
        .and_then(|gid| state.db.get_guild(gid).ok().flatten())
    {
        g.members.retain(|m| !req.member_uids.contains(&m.char_id));
        for &uid in &req.member_uids {
            if let Ok(Some(mut target)) = state.db.get_character(uid) {
                target.guild_id = None;
                let _ = state.db.save_character(&target);
            }
        }
        let _ = state.db.save_guild(&g);
        broadcast_guild_state(state, &g);
    }
    let ack = GuildPersonExpulsionAck { result: 0 };
    sess.handle
        .send_event(GuildPersonExpulsionAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_guild_grade_delegation(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::guild::{GuildGradeDelegationAck, GuildGradeDelegationReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, GuildGradeDelegationReq::from_bytes(body)) else {
        return;
    };
    if let Some(mut g) = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .and_then(|c| c.guild_id)
        .and_then(|gid| state.db.get_guild(gid).ok().flatten())
    {
        g.leader_id = req.target_uid;
        for m in &mut g.members {
            if m.char_id == req.target_uid {
                m.grade = 1;
            } else if m.char_id == char_id {
                m.grade = 2;
            }
        }
        let _ = state.db.save_guild(&g);
        broadcast_guild_state(state, &g);
    }
    let ack = GuildGradeDelegationAck { result: 0 };
    sess.handle
        .send_event(GuildGradeDelegationAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_guild_dismissal(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::guild::GuildDismissalStartAck;
    if let Some(char_id) = sess.char_id
        && let Some(g) = state
            .db
            .get_character(char_id)
            .ok()
            .flatten()
            .and_then(|c| c.guild_id)
            .and_then(|gid| state.db.get_guild(gid).ok().flatten())
    {
        for m in &g.members {
            if let Ok(Some(mut ch)) = state.db.get_character(m.char_id) {
                ch.guild_id = None;
                let _ = state.db.save_character(&ch);
            }
        }
        let _ = state.db.delete_guild(g.id);
    }
    let ack = GuildDismissalStartAck { result: 0 };
    sess.handle
        .send_event(GuildDismissalStartAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5121 GuildCreateProposalReq` -> `5122` on refusal, or `2151`/`2157`/`2158` on success.
pub fn handle_guild_create_proposal(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::guild::{GuildCreateProposalAck, GuildCreateProposalReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, GuildCreateProposalReq::from_bytes(body)) else {
        return;
    };
    let name = req.guild_name.trim();
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        let ack = GuildCreateProposalAck { result: 1 }; // NO_EXIST_CHAR
        sess.handle
            .send_event(GuildCreateProposalAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    if ch.guild_id.is_some() {
        let ack = GuildCreateProposalAck { result: 225 }; // GUILD_ALREADY_IN_GUILD
        sess.handle
            .send_event(GuildCreateProposalAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    if name.is_empty() {
        let ack = GuildCreateProposalAck { result: 15 }; // NICK_INVALID
        sess.handle
            .send_event(GuildCreateProposalAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    match state.db.create_guild(name, &ch) {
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
            let ack = GuildCreateProposalAck { result: 226 }; // GUILD_NAME_IN_USE
            sess.handle
                .send_event(GuildCreateProposalAck::OPCODE, &ack.to_bytes(), corr);
        }
    }
}

/// `2674 GuildPersonIntroductionReq` -> `2675 GuildPersonIntroductionAck`.
pub fn handle_guild_person_introduction(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::guild::{
        GuildPersonIntroductionAck, GuildPersonIntroductionReq,
    };
    let req = GuildPersonIntroductionReq::from_bytes(body).unwrap_or_default();
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.greeting = req.greeting.clone();
        ch.guild_memo = req.memo.clone();
        let _ = state.db.save_character(&ch);
    }
    let ack = GuildPersonIntroductionAck {
        result: 0,
        greeting: req.greeting,
        memo: req.memo,
    };
    sess.handle
        .send_event(GuildPersonIntroductionAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2166 GuildFalloutStartReq` -> `2167 GuildFalloutStartAck`.
pub fn handle_guild_fallout_start(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::guild::GuildFalloutStartAck;
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.guild_fallout = true;
        let _ = state.db.save_character(&ch);
    }
    let ack = GuildFalloutStartAck { result: 0 };
    sess.handle
        .send_event(GuildFalloutStartAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2168 GuildFalloutStopReq` -> `2169 GuildFalloutStopAck`.
pub fn handle_guild_fallout_stop(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::guild::GuildFalloutStopAck;
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.guild_fallout = false;
        let _ = state.db.save_character(&ch);
    }
    let ack = GuildFalloutStopAck { result: 0 };
    sess.handle
        .send_event(GuildFalloutStopAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2192 GuildDismissalStopReq` -> `2193 GuildDismissalStopAck`.
pub fn handle_guild_dismissal_stop(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::guild::GuildDismissalStopAck;
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.guild_dismissal = false;
        let _ = state.db.save_character(&ch);
    }
    let ack = GuildDismissalStopAck { result: 0 };
    sess.handle
        .send_event(GuildDismissalStopAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2214 GuildAllSkillInitReq` -> `2215 GuildAllSkillInitAck`.
pub fn handle_guild_all_skill_init(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::guild::GuildAllSkillInitAck;
    if let Some(char_id) = sess.char_id
        && let Some(mut g) = state
            .db
            .get_character(char_id)
            .ok()
            .flatten()
            .and_then(|c| c.guild_id)
            .and_then(|gid| state.db.get_guild(gid).ok().flatten())
    {
        g.skills.clear();
        g.active_skills.clear();
        let _ = state.db.save_guild(&g);
    }
    let ack = GuildAllSkillInitAck {
        result: 0,
        param: 0,
    };
    sess.handle
        .send_event(GuildAllSkillInitAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2206 GuildLearnSkillReq` -> `2207 GuildLearnSkillAck` + `GuildSkillNot`.
pub fn handle_guild_learn_skill(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::guild::{
        GuildLearnSkillAck, GuildLearnSkillReq, GuildSkillEntry, GuildSkillNot,
    };
    let req = GuildLearnSkillReq::from_bytes(body).unwrap_or_default();
    let mut entries = Vec::new();
    if let Some(char_id) = sess.char_id
        && let Some(mut g) = state
            .db
            .get_character(char_id)
            .ok()
            .flatten()
            .and_then(|c| c.guild_id)
            .and_then(|gid| state.db.get_guild(gid).ok().flatten())
    {
        let sid = req.skill_id as u16;
        g.skills.insert(u32::from(sid), u16::from(req.skill_level));
        let _ = state.db.save_guild(&g);
        entries = g
            .skills
            .iter()
            .map(|(&id, &lv)| GuildSkillEntry {
                skill_id: id as u16,
                skill_level: lv as u8,
                is_used: g.active_skills.contains(&(id as u16)),
                ..Default::default()
            })
            .collect();
    }
    let ack = GuildLearnSkillAck { result: 0 };
    sess.handle
        .send_event(GuildLearnSkillAck::OPCODE, &ack.to_bytes(), corr);
    let not = GuildSkillNot {
        flag: true,
        skills: entries,
    };
    sess.handle
        .send_event(GuildSkillNot::OPCODE, &not.to_bytes(), 0);
}

/// `2208 GuildSkillChangeUseStateReq` -> `2209 GuildSkillChangeUseStateAck` + `CurrentGuildSkillNot`.
pub fn handle_guild_skill_change_use_state(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::guild::{
        CurrentGuildSkillNot, GuildSkillChangeUseStateAck, GuildSkillChangeUseStateReq,
        GuildSkillEntry,
    };
    let req = GuildSkillChangeUseStateReq::from_bytes(body).unwrap_or_default();
    let mut active = Vec::new();
    let mut guild_uid = 0i64;
    if let Some(char_id) = sess.char_id
        && let Some(mut g) = state
            .db
            .get_character(char_id)
            .ok()
            .flatten()
            .and_then(|c| c.guild_id)
            .and_then(|gid| state.db.get_guild(gid).ok().flatten())
    {
        guild_uid = g.id;
        let sid = req.skill_id as u16;
        g.skills.entry(u32::from(sid)).or_insert(1);
        if g.active_skills.contains(&sid) {
            g.active_skills.retain(|&s| s != sid);
        } else {
            g.active_skills.push(sid);
        }
        let _ = state.db.save_guild(&g);
        active = g
            .skills
            .iter()
            .filter(|&(&id, _)| g.active_skills.contains(&(id as u16)))
            .map(|(&id, &lv)| GuildSkillEntry {
                skill_id: id as u16,
                skill_level: lv as u8,
                is_used: true,
                ..Default::default()
            })
            .collect();
    }
    let ack = GuildSkillChangeUseStateAck { result: 0 };
    sess.handle
        .send_event(GuildSkillChangeUseStateAck::OPCODE, &ack.to_bytes(), corr);
    let not = CurrentGuildSkillNot {
        guild_uid,
        send_char_uid: sess.char_id.unwrap_or(0),
        use_skills: active,
    };
    sess.handle
        .send_event(CurrentGuildSkillNot::OPCODE, &not.to_bytes(), 0);
}

/// `2453 GuildPersonSiegeTeamIdxModifyReq` -> `2454 GuildPersonSiegeTeamIdxModifyAck`.
pub fn handle_guild_person_siege_team_idx_modify(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::guild::{
        GuildPersonSiegeTeamIdxModifyAck, GuildPersonSiegeTeamIdxModifyReq, SiegeTeamMembers,
    };
    use std::collections::BTreeMap;
    let req = GuildPersonSiegeTeamIdxModifyReq::from_bytes(body).unwrap_or_default();
    let mut teams: BTreeMap<i16, Vec<i64>> = BTreeMap::new();
    for (&char_uid, &team_idx) in &req.team_changes {
        teams.entry(team_idx).or_default().push(char_uid);
    }
    let team_char_list = teams
        .into_iter()
        .map(|(idx, member_uids)| (idx, SiegeTeamMembers { member_uids }))
        .collect();
    let ack = GuildPersonSiegeTeamIdxModifyAck {
        result: 0,
        team_char_list,
    };
    sess.handle.send_event(
        GuildPersonSiegeTeamIdxModifyAck::OPCODE,
        &ack.to_bytes(),
        corr,
    );
}
