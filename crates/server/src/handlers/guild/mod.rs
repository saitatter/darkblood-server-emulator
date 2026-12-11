// SPDX-License-Identifier: AGPL-3.0-only
//! Guilds: founding, membership, roster and history, funds, notice, grades, skills and siege.

use std::collections::BTreeMap;

use darkblood_database::{CharacterRecord, GuildRecord, GuildSkillRecord};
use darkblood_protocol::messages::guild::GuildMember;
use darkblood_protocol::messages::guild::{
    CitadelRoundClearAck, CitadelRoundClearReq, CurrentGuildSkillNot, GuildAllSkillInitAck,
    GuildAllSkillInitReq, GuildBrokerBidAck, GuildBrokerBidReq, GuildBrokerListAck,
    GuildBrokerListReq, GuildBrokerReturnPointAck, GuildBrokerReturnPointReq, GuildCreateAck,
    GuildCreateCompleteNot, GuildCreateProposalAck, GuildCreateProposalReq, GuildCreateReq,
    GuildDismissalStartAck, GuildDismissalStartReq, GuildDismissalStopAck, GuildDismissalStopReq,
    GuildFalloutStartAck, GuildFalloutStartReq, GuildFalloutStopAck, GuildFalloutStopReq,
    GuildGradeDelegationAck, GuildGradeDelegationReq, GuildInfoNot, GuildInviteAck, GuildInviteNot,
    GuildInviteReq, GuildLearnSkillAck, GuildLearnSkillReq, GuildLevelUpAck, GuildLevelUpReq,
    GuildMoneyInAck, GuildMoneyInReq, GuildMoneyOutAck, GuildMoneyOutReq, GuildNameChangeAck,
    GuildNameChangeReq, GuildNoticeDeleteAck, GuildNoticeDeleteReq, GuildNoticeModifyAck,
    GuildNoticeModifyReq, GuildPersonArenaGradeModifyAck, GuildPersonArenaGradeModifyReq,
    GuildPersonExpulsionAck, GuildPersonExpulsionCompleteNot, GuildPersonExpulsionReq,
    GuildPersonGradeModifyAck, GuildPersonGradeModifyReq, GuildPersonIntroductionAck,
    GuildPersonIntroductionReq, GuildPersonJoinAck, GuildPersonJoinReq, GuildPersonLeaveAck,
    GuildPersonLeaveReq, GuildPersonListNot, GuildPersonSiegeTeamIdxModifyAck,
    GuildPersonSiegeTeamIdxModifyReq, GuildSiegeChangeOfficerAck, GuildSiegeChangeOfficerReq,
    GuildSkillChangeUseStateAck, GuildSkillChangeUseStateReq, GuildSkillEntry, GuildSkillNot,
    GuildSupplyGetRewardAck, GuildSupplyGetRewardReq, GuildViewedNoticeNot,
    RefuseGuildInviteForwardNot, RefuseGuildInviteNot, SiegeTeamMembers,
};
use darkblood_protocol::results;

use crate::game::character::update_char_info_not;
use crate::game::guilds::{self as g, GRADE_ASSISTANT, GRADE_LEADER, GRADE_MASTER, GRADE_MEMBER};
use crate::game::progression::now_secs;
use crate::handlers::char_id_from_uid;
use crate::state::ServerState;
use crate::transport::GameSession;

fn load(state: &ServerState, id: i64) -> Option<CharacterRecord> {
    state.db.get_character(id).ok().flatten()
}

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    load(state, sess.char_id?)
}

fn guild_of(state: &ServerState, ch: &CharacterRecord) -> Option<GuildRecord> {
    ch.guild_id
        .filter(|&id| id > 0)
        .and_then(|id| state.db.get_guild(id).ok().flatten())
}

fn roster(state: &ServerState, guild: &GuildRecord) -> Vec<GuildMember> {
    guild
        .members
        .iter()
        .filter_map(|(&cid, rec)| {
            let ch = load(state, cid)?;
            let square = state.online_player(cid).map(|p| p.square_id);
            Some(g::roster_entry(&ch, rec, square))
        })
        .collect()
}

fn send_to_members<M: darkblood_protocol::Message>(
    state: &ServerState,
    guild: &GuildRecord,
    msg: &M,
    exclude: Option<i64>,
) {
    for &cid in guild.members.keys() {
        if Some(cid) != exclude {
            state.send_msg_to(cid, msg);
        }
    }
}

fn send_history(
    state: &ServerState,
    guild: &GuildRecord,
    entries: Vec<darkblood_protocol::messages::guild::GuildHistoryEntry>,
    exclude: Option<i64>,
) {
    send_to_members(
        state,
        guild,
        &darkblood_protocol::messages::guild::GuildHistoryNot {
            full_history: false,
            entries,
        },
        exclude,
    );
}

/// `5096` with the new guild name to the players on the member's town layer.
fn refresh_peer_view(state: &ServerState, char_id: i64) {
    let Some(p) = state.online_player(char_id).filter(|p| !p.loading) else {
        return;
    };
    if let Some(ch) = load(state, char_id) {
        state.broadcast_square_msg(
            p.square_id,
            Some(p.layer_id),
            &update_char_info_not(state, &ch, p.layer_id),
            Some(char_id),
        );
    }
}

fn master_name(state: &ServerState, guild: &GuildRecord) -> String {
    load(state, guild.master_id)
        .map(|c| c.name)
        .unwrap_or_default()
}

/// The departing member's offline roster entry to the other members.
pub fn send_guild_departure(state: &ServerState, char_id: i64) {
    let Some(ch) = load(state, char_id) else {
        return;
    };
    let Some(guild) = guild_of(state, &ch) else {
        return;
    };
    let Some(rec) = guild.members.get(&char_id) else {
        return;
    };
    let entry = g::roster_entry(&ch, rec, None);
    send_to_members(
        state,
        &guild,
        &GuildPersonListNot {
            members: vec![entry],
        },
        Some(char_id),
    );
}

/// Guild information, roster and history after a town load (`5124`), and the online entry to
/// the other members. A guild deleted (or a member removed) while offline is cleared.
pub fn send_guild_state(state: &ServerState, sess: &GameSession) {
    let Some(mut ch) = current(state, sess) else {
        return;
    };
    if !g::in_guild(&ch) {
        return;
    }
    let Some(guild) = guild_of(state, &ch).filter(|gd| gd.members.contains_key(&ch.id)) else {
        g::remove_member(None, &mut ch);
        let _ = state.db.save_character(&ch);
        return;
    };
    sess.send(&GuildInfoNot {
        guild: g::guild_info(&guild),
    });
    let list = roster(state, &guild);
    sess.send(&GuildPersonListNot {
        members: list.clone(),
    });
    sess.send(&g::full_history(&guild, &master_name(state, &guild)));
    let mine: Vec<GuildMember> = list.into_iter().filter(|e| e.char_uid == ch.id).collect();
    if !mine.is_empty() {
        send_to_members(
            state,
            &guild,
            &GuildPersonListNot { members: mine },
            Some(ch.id),
        );
    }
}

/// The client's party (the room, merged with the party manager's party): `(leader, members)`.
fn town_party(state: &ServerState, sess: &GameSession) -> Option<(i64, Vec<i64>)> {
    let char_id = sess.char_id?;
    let mut leader = 0;
    let mut ids = std::collections::BTreeSet::new();
    if let Some(room) = crate::handlers::dungeon::session_room(state, sess).filter(|r| !r.is_solo())
    {
        leader = room.host;
        ids.extend(room.members.iter().copied());
    }
    let pm = state.parties.lock();
    if let Some(p) = pm.get_player_party(if leader != 0 { leader } else { char_id })
        && (leader == 0 || p.leader_id == leader)
    {
        leader = p.leader_id;
        ids.extend(p.member_ids());
    }
    if leader == 0 {
        return None;
    }
    ids.insert(leader);
    Some((leader, ids.into_iter().collect()))
}

/// Found a guild: the master pays `cost`, every founder joins, everyone gets the state.
fn found_guild(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    name: &str,
    mut master: CharacterRecord,
    mut others: Vec<CharacterRecord>,
    cost: i64,
) -> i32 {
    let Ok(Some(mut guild)) = state.db.create_guild(g::new_guild_record(name, &master)) else {
        return results::GUILD_NAME_IN_USE;
    };
    if cost > 0 {
        crate::game::inventory::spend_gold(&mut master, cost);
    }
    g::add_member(&mut guild, &mut master, GRADE_MASTER);
    let created = guild.created;
    g::append_history(
        &mut guild,
        g::HISTORY_FOUND,
        &master.name,
        0,
        0,
        Some(created),
    );
    for o in &mut others {
        g::add_member(&mut guild, o, GRADE_MEMBER);
        g::append_history(&mut guild, g::HISTORY_JOIN, &o.name.clone(), 0, 0, None);
    }
    let mut all: Vec<&CharacterRecord> = vec![&master];
    all.extend(others.iter());
    let _ = state.db.save_characters_with_guild(&all, &guild);
    sess.reply(
        &GuildCreateAck {
            result: 0,
            guild_uid: guild.id,
            guild_name: name.to_owned(),
            remain_gold: master.gold,
        },
        corr,
    );
    let done = GuildCreateCompleteNot {
        new_guild_uid: guild.id,
        guild_name: name.to_owned(),
    };
    for o in &others {
        state.send_msg_to(o.id, &done);
    }
    send_to_members(
        state,
        &guild,
        &GuildInfoNot {
            guild: g::guild_info(&guild),
        },
        None,
    );
    send_to_members(
        state,
        &guild,
        &GuildPersonListNot {
            members: roster(state, &guild),
        },
        None,
    );
    send_to_members(state, &guild, &g::full_history(&guild, &master.name), None);
    for &cid in guild.members.keys() {
        refresh_peer_view(state, cid);
    }
    0
}

/// `5121 GuildCreateProposalReq` (founding window): refusals answer `5122`, success `2151`/`5123`.
fn handle_create_proposal(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let name = GuildCreateProposalReq::from_bytes(body)
        .map(|r| r.guild_name.trim().to_owned())
        .unwrap_or_default();
    let result = (|| {
        let ch = current(state, sess).ok_or(results::NO_EXIST_CHAR)?;
        let (leader, ids) = town_party(state, sess).ok_or(results::INVALID_STATE)?;
        if leader != ch.id || ids.len() < g::FOUND_PARTY_SIZE {
            return Err(results::INVALID_STATE);
        }
        let mut others = Vec::new();
        for cid in ids.into_iter().filter(|&c| c != ch.id) {
            if state.online_player(cid).is_none() {
                return Err(results::NO_EXIST_CHAR);
            }
            others.push(load(state, cid).ok_or(results::NO_EXIST_CHAR)?);
        }
        let taken = state.db.guild_name_taken(&name).unwrap_or(false);
        match g::found_refusal(&ch, &others, &name, taken) {
            0 => Ok((ch, others)),
            code => Err(code),
        }
    })();
    let code = match result {
        Ok((ch, others)) => found_guild(state, sess, corr, &name, ch, others, g::FOUND_COST),
        Err(code) => code,
    };
    if code != 0 {
        sess.reply(&GuildCreateProposalAck { result: code }, corr);
    }
}

/// `2150 GuildCreateReq` (not used by the founding window): a solo, free founding.
fn handle_create(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let name = GuildCreateReq::from_bytes(body)
        .map(|r| r.guild_name.trim_matches(char::from(0)).trim().to_owned())
        .unwrap_or_default();
    let code = match current(state, sess) {
        None => results::NO_EXIST_CHAR,
        Some(_) if name.is_empty() || name.chars().count() > g::NAME_MAX_LEN => {
            results::NICK_INVALID
        }
        Some(ch) if g::in_guild(&ch) => results::GUILD_ALREADY_IN_GUILD,
        Some(ch) => found_guild(state, sess, corr, &name, ch, Vec::new(), 0),
    };
    if code != 0 {
        sess.reply(
            &GuildCreateAck {
                result: code,
                ..Default::default()
            },
            corr,
        );
    }
}

/// `2155 GuildPersonJoinReq` -> `2156`.
fn handle_join(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let gid = GuildPersonJoinReq::from_bytes(body).map_or(0, |r| r.guild_uid);
    let ch = current(state, sess);
    let guild = (gid > 0)
        .then(|| state.db.get_guild(gid).ok().flatten())
        .flatten();
    let (mut ch, mut guild) = match (ch, guild) {
        (None, _) => {
            return sess.reply(
                &GuildPersonJoinAck {
                    result: results::NO_EXIST_CHAR,
                },
                corr,
            );
        }
        (Some(c), _) if g::in_guild(&c) => {
            return sess.reply(
                &GuildPersonJoinAck {
                    result: results::GUILD_MEMBER_IN_GUILD,
                },
                corr,
            );
        }
        (Some(_), None) => {
            return sess.reply(
                &GuildPersonJoinAck {
                    result: results::INVALID_STATE,
                },
                corr,
            );
        }
        (Some(c), Some(gd)) => (c, gd),
    };
    g::add_member(&mut guild, &mut ch, GRADE_MEMBER);
    let entry = g::append_history(&mut guild, g::HISTORY_JOIN, &ch.name.clone(), 0, 0, None);
    let _ = state.db.save_characters_with_guild(&[&ch], &guild);
    sess.reply(&GuildPersonJoinAck { result: 0 }, corr);
    send_guild_state(state, sess);
    send_history(state, &guild, vec![entry], Some(ch.id));
    refresh_peer_view(state, ch.id);
}

/// `2160 GuildInviteReq` -> `2161` + `GuildInviteNot` to the online target.
fn handle_invite(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let name = GuildInviteReq::from_bytes(body)
        .map(|r| r.char_name.trim_matches(char::from(0)).trim().to_owned())
        .unwrap_or_default();
    let ch = current(state, sess);
    let guild = ch.as_ref().and_then(|c| guild_of(state, c));
    let target = state.find_player_by_name(&name);
    let target_ch = target.as_ref().and_then(|t| load(state, t.char_id));
    let result = match (&guild, &target_ch) {
        (None, _) => results::INVALID_STATE,
        (_, None) => results::NO_EXIST_CHAR,
        (_, Some(t)) if g::in_guild(t) => results::GUILD_MEMBER_IN_GUILD,
        _ => 0,
    };
    if result != 0 {
        sess.reply(&GuildInviteAck { result }, corr);
        return;
    }
    let (guild, t, ch) = (
        guild.expect("checked"),
        target_ch.expect("checked"),
        ch.expect("has guild"),
    );
    state.send_msg_to(
        t.id,
        &GuildInviteNot {
            recv_char_nick: t.name.clone(),
            guild_uid: guild.id,
            guild_name: guild.name.clone(),
            invite_name: ch.name.clone(),
            master_name: master_name(state, &guild),
            guild_lv: guild.level as i16,
            member_count: guild.members.len() as i16,
        },
    );
    sess.reply(&GuildInviteAck { result: 0 }, corr);
}

/// `2162 GuildPersonLeaveReq` -> `2163` (the master cannot leave).
fn handle_leave(state: &ServerState, sess: &GameSession, corr: u64) {
    let Some(mut ch) = current(state, sess) else {
        return sess.reply(
            &GuildPersonLeaveAck {
                result: results::INVALID_STATE,
            },
            corr,
        );
    };
    let Some(mut guild) = guild_of(state, &ch) else {
        return sess.reply(
            &GuildPersonLeaveAck {
                result: results::INVALID_STATE,
            },
            corr,
        );
    };
    if guild.master_id == ch.id {
        return sess.reply(
            &GuildPersonLeaveAck {
                result: results::GUILD_MASTER_LOCKED,
            },
            corr,
        );
    }
    g::remove_member(Some(&mut guild), &mut ch);
    let entry = g::append_history(&mut guild, g::HISTORY_LEAVE, &ch.name.clone(), 0, 0, None);
    let _ = state.db.save_characters_with_guild(&[&ch], &guild);
    sess.reply(&GuildPersonLeaveAck { result: 0 }, corr);
    send_to_members(
        state,
        &guild,
        &GuildPersonListNot {
            members: vec![g::removed_entry(ch.id)],
        },
        None,
    );
    send_history(state, &guild, vec![entry], None);
    refresh_peer_view(state, ch.id);
}

/// `2175 GuildPersonExpulsionReq` (master) -> `2176`; expelled members get `2177`-style notices.
fn handle_expulsion(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let uids = GuildPersonExpulsionReq::from_bytes(body)
        .map(|r| r.member_uids)
        .unwrap_or_default();
    let ch = current(state, sess);
    let Some(mut guild) = ch
        .as_ref()
        .and_then(|c| guild_of(state, c))
        .filter(|gd| Some(gd.master_id) == sess.char_id)
    else {
        return sess.reply(
            &GuildPersonExpulsionAck {
                result: results::INVALID_STATE,
            },
            corr,
        );
    };
    let mut removed = Vec::new();
    let mut changed = Vec::new();
    let mut history = Vec::new();
    for uid in &uids {
        let cid = char_id_from_uid(*uid);
        if cid == guild.master_id || !guild.members.contains_key(&cid) {
            continue;
        }
        guild.members.remove(&cid);
        removed.push(g::removed_entry(cid));
        if let Some(mut m) = load(state, cid) {
            g::remove_member(None, &mut m);
            history.push(g::append_history(
                &mut guild,
                g::HISTORY_EXPULSION,
                &m.name.clone(),
                0,
                0,
                None,
            ));
            changed.push(m);
        }
    }
    let refs: Vec<&CharacterRecord> = changed.iter().collect();
    let _ = state.db.save_characters_with_guild(&refs, &guild);
    for m in &changed {
        if state.send_msg_to(m.id, &GuildPersonExpulsionCompleteNot::default()) {
            refresh_peer_view(state, m.id);
        }
    }
    if !removed.is_empty() {
        send_to_members(
            state,
            &guild,
            &GuildPersonListNot { members: removed },
            None,
        );
    }
    if !history.is_empty() {
        send_history(state, &guild, history, None);
    }
    sess.reply(&GuildPersonExpulsionAck { result: 0 }, corr);
}

/// `2179`/`2181` guild funds deposit / withdrawal.
fn handle_money(state: &ServerState, sess: &GameSession, amount: i64, deposit: bool) -> (i32, i64) {
    let ch = current(state, sess);
    let guild = ch.as_ref().and_then(|c| guild_of(state, c));
    let (Some(mut ch), Some(mut guild)) = (ch, guild) else {
        return (results::INVALID_STATE, 0);
    };
    if amount <= 0 {
        return (results::INVALID_STATE, 0);
    }
    if deposit {
        if guild.money.checked_add(amount).is_none() {
            return (results::INVALID_STATE, 0);
        }
        if !crate::game::inventory::spend_gold(&mut ch, amount) {
            return (results::NOT_ENOUGH_AR, 0);
        }
        guild.money += amount;
    } else {
        if ch.gold.checked_add(amount).is_none() {
            return (results::INVALID_STATE, 0);
        }
        if amount > guild.money {
            return (results::GUILD_FUNDS_EXCEEDED, 0);
        }
        guild.money -= amount;
        crate::game::inventory::add_gold(&mut ch, amount);
    }
    let kind = if deposit {
        g::HISTORY_DEPOSIT
    } else {
        g::HISTORY_WITHDRAW
    };
    let entry = g::append_history(&mut guild, kind, &ch.name.clone(), amount, 0, None);
    let _ = state.db.save_characters_with_guild(&[&ch], &guild);
    send_to_members(
        state,
        &guild,
        &GuildInfoNot {
            guild: g::guild_info(&guild),
        },
        None,
    );
    send_history(state, &guild, vec![entry], None);
    (0, ch.gold)
}

/// `2164 GuildPersonGradeModifyReq` (master): grade capacity is 1 assistant and
/// `min(7, guild level)` leaders.
fn handle_grade_modify(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = GuildPersonGradeModifyReq::from_bytes(body).unwrap_or_default();
    let refuse = |result| GuildPersonGradeModifyAck {
        result,
        ..Default::default()
    };
    let me = sess.char_id.unwrap_or(0);
    let mut ids: Vec<i64> = Vec::new();
    for uid in &req.member_uids {
        let cid = char_id_from_uid(*uid);
        if !ids.contains(&cid) {
            ids.push(cid);
        }
    }
    let grade = req.new_grade as u16;
    let guild = current(state, sess).and_then(|c| guild_of(state, &c));
    let Some(mut guild) = guild.filter(|gd| {
        gd.master_id == me
            && !ids.is_empty()
            && !ids.contains(&me)
            && [GRADE_MEMBER, GRADE_LEADER, GRADE_ASSISTANT].contains(&grade)
    }) else {
        return sess.reply(&refuse(results::INVALID_STATE), corr);
    };
    let members: Vec<CharacterRecord> = ids
        .iter()
        .filter(|c| guild.members.contains_key(c))
        .filter_map(|&c| load(state, c))
        .collect();
    if members.len() != ids.len() {
        return sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
    }
    let limit = if grade == GRADE_ASSISTANT {
        1
    } else {
        usize::from(guild.level.min(7))
    };
    let others = guild
        .members
        .iter()
        .filter(|(c, r)| !ids.contains(c) && r.grade == grade)
        .count();
    if grade != GRADE_MEMBER && ids.len() + others > limit {
        return sess.reply(&refuse(results::INVALID_STATE), corr);
    }
    let mut changed = Vec::new();
    let mut entries = Vec::new();
    for mut m in members {
        let previous = guild.members[&m.id].grade;
        if previous != grade {
            guild.members.get_mut(&m.id).expect("member").grade = grade;
            m.guild_grade = grade;
            entries.push(g::append_history(
                &mut guild,
                g::HISTORY_GRADE,
                &m.name.clone(),
                i64::from(previous),
                i64::from(grade),
                None,
            ));
            changed.push(m);
        }
    }
    let refs: Vec<&CharacterRecord> = changed.iter().collect();
    let _ = state.db.save_characters_with_guild(&refs, &guild);
    sess.reply(
        &GuildPersonGradeModifyAck {
            result: 0,
            member_uid: ids[0],
            new_grade: req.new_grade,
        },
        corr,
    );
    if !changed.is_empty() {
        let list = roster(state, &guild)
            .into_iter()
            .filter(|e| ids.contains(&e.char_uid))
            .collect();
        send_to_members(state, &guild, &GuildPersonListNot { members: list }, None);
        send_history(state, &guild, entries, None);
    }
}

/// `2173 GuildGradeDelegationReq`: the master hands the guild to a member (old master -> member).
fn handle_delegation(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let target_id =
        char_id_from_uid(GuildGradeDelegationReq::from_bytes(body).map_or(0, |r| r.target_uid));
    let ch = current(state, sess);
    let guild = ch.as_ref().and_then(|c| guild_of(state, c));
    let (Some(mut ch), Some(mut guild)) = (ch, guild) else {
        return sess.reply(
            &GuildGradeDelegationAck {
                result: results::INVALID_STATE,
            },
            corr,
        );
    };
    if guild.master_id != ch.id || target_id == ch.id || !guild.members.contains_key(&target_id) {
        return sess.reply(
            &GuildGradeDelegationAck {
                result: results::INVALID_STATE,
            },
            corr,
        );
    }
    let Some(mut target) = load(state, target_id) else {
        return sess.reply(
            &GuildGradeDelegationAck {
                result: results::NO_EXIST_CHAR,
            },
            corr,
        );
    };
    let prev = guild.members[&target_id].grade;
    guild.master_id = target_id;
    guild.members.get_mut(&ch.id).expect("master").grade = GRADE_MEMBER;
    ch.guild_grade = GRADE_MEMBER;
    guild.members.get_mut(&target_id).expect("target").grade = GRADE_MASTER;
    target.guild_grade = GRADE_MASTER;
    let entries = vec![
        g::append_history(
            &mut guild,
            g::HISTORY_GRADE,
            &target.name.clone(),
            i64::from(prev),
            i64::from(GRADE_MASTER),
            None,
        ),
        g::append_history(
            &mut guild,
            g::HISTORY_GRADE,
            &ch.name.clone(),
            i64::from(GRADE_MASTER),
            i64::from(GRADE_MEMBER),
            None,
        ),
    ];
    let _ = state.db.save_characters_with_guild(&[&ch, &target], &guild);
    sess.reply(&GuildGradeDelegationAck { result: 0 }, corr);
    send_to_members(
        state,
        &guild,
        &GuildInfoNot {
            guild: g::guild_info(&guild),
        },
        None,
    );
    let list = roster(state, &guild)
        .into_iter()
        .filter(|e| e.char_uid == ch.id || e.char_uid == target_id)
        .collect();
    send_to_members(state, &guild, &GuildPersonListNot { members: list }, None);
    send_history(state, &guild, entries, None);
}

fn skill_entries(ch: &CharacterRecord, used_only: bool) -> Vec<GuildSkillEntry> {
    ch.guild_skills
        .iter()
        .filter(|(_, s)| !used_only || s.is_used)
        .map(|(&id, s)| GuildSkillEntry {
            skill_id: id,
            skill_level: s.level,
            is_used: used_only || s.is_used,
            ..Default::default()
        })
        .collect()
}

fn with_char(state: &ServerState, sess: &GameSession, f: impl FnOnce(&mut CharacterRecord)) {
    if let Some(mut ch) = current(state, sess) {
        f(&mut ch);
        let _ = state.db.save_character(&ch);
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
        GuildCreateProposalReq::OPCODE => handle_create_proposal(state, sess, corr, body),
        GuildCreateReq::OPCODE => handle_create(state, sess, corr, body),
        GuildPersonJoinReq::OPCODE => handle_join(state, sess, corr, body),
        GuildInviteReq::OPCODE => handle_invite(state, sess, corr, body),
        GuildPersonLeaveReq::OPCODE => handle_leave(state, sess, corr),
        GuildPersonExpulsionReq::OPCODE => handle_expulsion(state, sess, corr, body),
        RefuseGuildInviteNot::OPCODE => {
            let inviter = RefuseGuildInviteNot::from_bytes(body)
                .map(|r| r.inviter_name)
                .unwrap_or_default();
            let me = current(state, sess).map(|c| c.name).unwrap_or_default();
            if let Some(p) = state.find_player_by_name(&inviter) {
                p.handle.send(&RefuseGuildInviteForwardNot {
                    my_nick: inviter,
                    refuser_nick: me,
                });
            }
        }
        GuildMoneyInReq::OPCODE => {
            let amount = GuildMoneyInReq::from_bytes(body).map_or(0, |r| r.amount);
            let (result, remain_gold) = handle_money(state, sess, amount, true);
            sess.reply(
                &GuildMoneyInAck {
                    result,
                    remain_gold,
                },
                corr,
            );
        }
        GuildMoneyOutReq::OPCODE => {
            let amount = GuildMoneyOutReq::from_bytes(body).map_or(0, |r| r.amount);
            let (result, remain_gold) = handle_money(state, sess, amount, false);
            sess.reply(
                &GuildMoneyOutAck {
                    result,
                    remain_gold,
                },
                corr,
            );
        }
        GuildLevelUpReq::OPCODE => {
            let mut level = 1;
            if let Some(mut guild) = current(state, sess).and_then(|c| guild_of(state, &c)) {
                guild.level += 1;
                level = guild.level;
                let _ = state.db.save_guild(&guild);
            }
            sess.reply(
                &GuildLevelUpAck {
                    result: 0,
                    new_level: level as i16,
                },
                corr,
            );
        }
        GuildNoticeModifyReq::OPCODE | GuildNoticeDeleteReq::OPCODE => {
            let notice = (opcode == GuildNoticeModifyReq::OPCODE).then(|| {
                GuildNoticeModifyReq::from_bytes(body)
                    .map(|r| r.notice)
                    .unwrap_or_default()
            });
            let guild = current(state, sess)
                .and_then(|c| guild_of(state, &c))
                .map(|mut gd| {
                    gd.notice_time = if notice.is_some() { now_secs() } else { 0 };
                    gd.notice = notice.clone().unwrap_or_default();
                    let _ = state.db.save_guild(&gd);
                    gd
                });
            if notice.is_some() {
                sess.reply(&GuildNoticeModifyAck { result: 0 }, corr);
            } else {
                sess.reply(&GuildNoticeDeleteAck { result: 0 }, corr);
            }
            if let Some(gd) = guild {
                send_to_members(
                    state,
                    &gd,
                    &GuildInfoNot {
                        guild: g::guild_info(&gd),
                    },
                    None,
                );
            }
        }
        GuildViewedNoticeNot::OPCODE => {}
        GuildNameChangeReq::OPCODE => {
            let new_name = GuildNameChangeReq::from_bytes(body)
                .map(|r| r.new_name.trim().to_owned())
                .unwrap_or_default();
            match current(state, sess) {
                None => sess.reply(
                    &GuildNameChangeAck {
                        result: results::NO_EXIST_CHAR,
                        ..Default::default()
                    },
                    corr,
                ),
                Some(_) if new_name.is_empty() => {
                    sess.reply(
                        &GuildNameChangeAck {
                            result: results::INVALID_STATE,
                            ..Default::default()
                        },
                        corr,
                    );
                }
                Some(mut ch) => {
                    ch.guild_name = new_name.clone();
                    let _ = state.db.save_character(&ch);
                    sess.reply(
                        &GuildNameChangeAck {
                            result: 0,
                            items: Vec::new(),
                            new_name,
                        },
                        corr,
                    );
                }
            }
        }
        GuildPersonGradeModifyReq::OPCODE => handle_grade_modify(state, sess, corr, body),
        GuildGradeDelegationReq::OPCODE => handle_delegation(state, sess, corr, body),
        GuildPersonIntroductionReq::OPCODE => {
            let req = GuildPersonIntroductionReq::from_bytes(body).unwrap_or_default();
            with_char(state, sess, |c| {
                c.guild_greeting = req.greeting.clone();
                c.guild_memo = req.memo.clone();
            });
            sess.reply(
                &GuildPersonIntroductionAck {
                    result: 0,
                    greeting: req.greeting,
                    memo: req.memo,
                },
                corr,
            );
        }
        GuildFalloutStartReq::OPCODE => {
            with_char(state, sess, |c| c.guild_fallout = true);
            sess.reply(&GuildFalloutStartAck { result: 0 }, corr);
        }
        GuildFalloutStopReq::OPCODE => {
            with_char(state, sess, |c| c.guild_fallout = false);
            sess.reply(&GuildFalloutStopAck { result: 0 }, corr);
        }
        GuildDismissalStartReq::OPCODE => {
            with_char(state, sess, |c| c.guild_dismissal = true);
            sess.reply(&GuildDismissalStartAck { result: 0 }, corr);
        }
        GuildDismissalStopReq::OPCODE => {
            with_char(state, sess, |c| c.guild_dismissal = false);
            sess.reply(&GuildDismissalStopAck { result: 0 }, corr);
        }
        GuildAllSkillInitReq::OPCODE => {
            with_char(state, sess, |c| c.guild_skills.clear());
            sess.reply(
                &GuildAllSkillInitAck {
                    result: 0,
                    param: 0,
                },
                corr,
            );
        }
        GuildLearnSkillReq::OPCODE => {
            let req = GuildLearnSkillReq::from_bytes(body).unwrap_or_default();
            let mut skills = Vec::new();
            with_char(state, sess, |c| {
                c.guild_skills.insert(
                    req.skill_id as u16,
                    GuildSkillRecord {
                        level: req.skill_level,
                        ..Default::default()
                    },
                );
                skills = skill_entries(c, false);
            });
            sess.reply(&GuildLearnSkillAck { result: 0 }, corr);
            sess.send(&GuildSkillNot { flag: true, skills });
        }
        GuildSkillChangeUseStateReq::OPCODE => {
            let id = GuildSkillChangeUseStateReq::from_bytes(body).map_or(0, |r| r.skill_id) as u16;
            let mut active = Vec::new();
            let mut guild_uid = 0;
            with_char(state, sess, |c| {
                guild_uid = c.guild_id.unwrap_or(-1);
                let s = c.guild_skills.entry(id).or_insert(GuildSkillRecord {
                    level: 1,
                    ..Default::default()
                });
                s.is_used = !s.is_used;
                active = skill_entries(c, true);
            });
            sess.reply(&GuildSkillChangeUseStateAck { result: 0 }, corr);
            sess.send(&CurrentGuildSkillNot {
                guild_uid,
                send_char_uid: sess.char_id.unwrap_or(0),
                use_skills: active,
            });
        }
        GuildPersonSiegeTeamIdxModifyReq::OPCODE => {
            let req = GuildPersonSiegeTeamIdxModifyReq::from_bytes(body).unwrap_or_default();
            let mut teams: BTreeMap<i16, SiegeTeamMembers> = BTreeMap::new();
            for (&uid, &idx) in &req.team_changes {
                teams.entry(idx).or_default().member_uids.push(uid);
            }
            sess.reply(
                &GuildPersonSiegeTeamIdxModifyAck {
                    result: 0,
                    team_char_list: teams,
                },
                corr,
            );
        }
        GuildPersonArenaGradeModifyReq::OPCODE => {
            let req = GuildPersonArenaGradeModifyReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &GuildPersonArenaGradeModifyAck {
                    result: 0,
                    char_uids: req.char_uids,
                    arena_permission: req.arena_permission,
                },
                corr,
            );
        }
        GuildSiegeChangeOfficerReq::OPCODE => {
            let uid = GuildSiegeChangeOfficerReq::from_bytes(body).map_or(0, |r| r.change_char_uid);
            sess.reply(
                &GuildSiegeChangeOfficerAck {
                    result: 0,
                    change_char_uid: uid,
                    changed_chars: BTreeMap::new(),
                },
                corr,
            );
        }
        // Citadel (time-ranked 10-round dungeons): the client sends this after each cleared
        // round and only loads the next one on success, so a refusal leaves the run stuck
        // after round 1. Round rewards (5346) are still not sent.
        CitadelRoundClearReq::OPCODE => {
            let round = CitadelRoundClearReq::from_bytes(body).map_or(0, |r| r.cur_round);
            sess.reply(
                &CitadelRoundClearAck {
                    result: 0,
                    next_round: round + 1,
                },
                corr,
            );
        }
        GuildBrokerListReq::OPCODE => sess.reply(
            &GuildBrokerListAck {
                result: 0,
                brokers: BTreeMap::new(),
                remain_second: 3600,
            },
            corr,
        ),
        GuildBrokerBidReq::OPCODE => {
            let r = GuildBrokerBidReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &GuildBrokerBidAck {
                    result: 0,
                    broker_id: r.broker_id,
                    bid_point: r.bid_point,
                },
                corr,
            );
        }
        GuildBrokerReturnPointReq::OPCODE => {
            let id = GuildBrokerReturnPointReq::from_bytes(body).map_or(0, |r| r.broker_id);
            sess.reply(
                &GuildBrokerReturnPointAck {
                    result: 0,
                    broker_id: id,
                    return_point: 0,
                },
                corr,
            );
        }
        GuildSupplyGetRewardReq::OPCODE => {
            let uid = GuildSupplyGetRewardReq::from_bytes(body).map_or(0, |r| r.supply_reward_uid);
            sess.reply(
                &GuildSupplyGetRewardAck {
                    result: 0,
                    supply_reward_uid: uid,
                    items: Vec::new(),
                },
                corr,
            );
        }
        _ => return false,
    }
    true
}
