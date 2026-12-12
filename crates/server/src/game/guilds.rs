// SPDX-License-Identifier: AGPL-3.0-only
//! Guild records shared by every member. Each member's character keeps its guild id, name and
//! grade, which the character details, the lobby entry and `5027`/`5096` carry.
//!
//! Founding mirrors the client's own check (`TryCreateGuild`) and `DictGuild:LoadLvData` level 1:
//! a party of 4, everyone level >= 20 and in no guild; the leader pays 1,000,000 AR.

use darkblood_database::{CharacterRecord, GuildHistoryRecord, GuildMemberRecord, GuildRecord};
use darkblood_protocol::messages::guild::{
    GuildHistoryEntry, GuildHistoryNot, GuildInfo, GuildMember,
};
use darkblood_protocol::proudnet::SQUARE_UID_MASK;
use darkblood_protocol::results;

use super::progression::now_secs;

/// Grades: 4 master, 3 assistant master (one), 2 leader, 1 member (inferred).
pub const GRADE_MASTER: u16 = 4;
pub const GRADE_ASSISTANT: u16 = 3;
pub const GRADE_LEADER: u16 = 2;
pub const GRADE_MEMBER: u16 = 1;
/// The client removes a roster entry whose grade is -1.
pub const GRADE_REMOVED: u16 = 0xffff;

pub const FOUND_PARTY_SIZE: usize = 4;
pub const FOUND_MIN_LEVEL: u16 = 20;
pub const FOUND_COST: i64 = 1_000_000;
pub const NAME_MAX_LEN: usize = 12;
pub const HISTORY_LIMIT: usize = 100;

pub const HISTORY_GRADE: i16 = 0;
pub const HISTORY_JOIN: i16 = 1;
pub const HISTORY_LEAVE: i16 = 2;
pub const HISTORY_DEPOSIT: i16 = 4;
pub const HISTORY_WITHDRAW: i16 = 5;
pub const HISTORY_FOUND: i16 = 9;
pub const HISTORY_EXPULSION: i16 = 11;

pub fn in_guild(ch: &CharacterRecord) -> bool {
    ch.guild_id.is_some_and(|g| g > 0)
}

/// Result code refusing a founding request, or 0 when it is allowed.
pub fn found_refusal(
    leader: &CharacterRecord,
    members: &[CharacterRecord],
    name: &str,
    name_taken: bool,
) -> i32 {
    if name.is_empty()
        || name.chars().count() > NAME_MAX_LEN
        || !name.chars().all(char::is_alphanumeric)
    {
        return results::NICK_INVALID;
    }
    if in_guild(leader) {
        return results::GUILD_ALREADY_IN_GUILD;
    }
    if members.iter().any(in_guild) {
        return results::GUILD_MEMBER_IN_GUILD;
    }
    if std::iter::once(leader)
        .chain(members)
        .any(|m| m.level < FOUND_MIN_LEVEL)
    {
        return results::LEVEL_NOT_MET;
    }
    if leader.gold < FOUND_COST {
        return results::NOT_ENOUGH_AR;
    }
    if name_taken {
        return results::GUILD_NAME_IN_USE;
    }
    0
}

pub fn new_guild_record(name: &str, master: &CharacterRecord) -> GuildRecord {
    GuildRecord {
        name: name.to_owned(),
        master_id: master.id,
        level: 1,
        created: now_secs(),
        ..Default::default()
    }
}

pub fn add_member(g: &mut GuildRecord, ch: &mut CharacterRecord, grade: u16) {
    g.members.insert(
        ch.id,
        GuildMemberRecord {
            grade,
            join_time: now_secs(),
        },
    );
    ch.guild_id = Some(g.id);
    ch.guild_name = g.name.clone();
    ch.guild_grade = grade;
}

pub fn remove_member(g: Option<&mut GuildRecord>, ch: &mut CharacterRecord) {
    if let Some(g) = g {
        g.members.remove(&ch.id);
        g.siege_teams.remove(&ch.id);
        if g.siege_officer == Some(ch.id) {
            g.siege_officer = None;
        }
    }
    ch.guild_skills.clear();
    ch.guild_id = None;
    ch.guild_name.clear();
    ch.guild_grade = 0;
}

/// `jGuild` (state 1 keeps the leader uid).
pub fn guild_info(g: &GuildRecord) -> GuildInfo {
    GuildInfo {
        guild_uid: g.id,
        name: g.name.clone(),
        guild_state: 1,
        level: g.level,
        funds: g.money,
        notice: g.notice.clone(),
        notice_time: g.notice_time.max(0) as u64,
        leader_uid: g.master_id,
    }
}

/// Roster row; `online_square` is the channel advertised in `2022` (offline = -1).
pub fn roster_entry(
    ch: &CharacterRecord,
    rec: &GuildMemberRecord,
    online_square: Option<u32>,
) -> GuildMember {
    GuildMember {
        char_uid: ch.id,
        name: ch.name.clone(),
        grade: rec.grade,
        char_class: ch.char_class,
        level: ch.level.min(255) as u8,
        join_time: rec.join_time.max(0) as u64,
        square_uid: online_square.map_or(-1, |s| (u64::from(s) & SQUARE_UID_MASK) as i64),
        memo: ch.guild_memo.clone(),
        ..Default::default()
    }
}

pub fn removed_entry(char_id: i64) -> GuildMember {
    GuildMember {
        char_uid: char_id,
        grade: GRADE_REMOVED,
        ..Default::default()
    }
}

fn wire(g: &GuildRecord, h: &GuildHistoryRecord) -> GuildHistoryEntry {
    GuildHistoryEntry {
        history_uid: h.history_uid,
        guild_uid: g.id,
        history_type: h.history_type,
        actor_uid: h.actor_uid,
        target_uid: h.target_uid,
        actor_name: h.actor_name.clone(),
        timestamp: h.timestamp,
        ..Default::default()
    }
}

/// Append a history row (keeping the last 100); `value`/`target` are the entry's two numbers.
pub fn append_history(
    g: &mut GuildRecord,
    kind: i16,
    name: &str,
    value: i64,
    target: i64,
    when: Option<i64>,
) -> GuildHistoryEntry {
    let uid = g
        .history
        .last()
        .map_or(if kind == HISTORY_FOUND { 1 } else { 2 }, |h| {
            h.history_uid + 1
        });
    let row = GuildHistoryRecord {
        history_uid: uid,
        history_type: kind,
        actor_uid: value,
        target_uid: target,
        actor_name: name.to_owned(),
        timestamp: when.unwrap_or_else(now_secs),
    };
    g.history.push(row.clone());
    if g.history.len() > HISTORY_LIMIT {
        let excess = g.history.len() - HISTORY_LIMIT;
        g.history.drain(..excess);
    }
    wire(g, &row)
}

/// The whole history; records without a founding row get one from the master and creation date.
pub fn full_history(g: &GuildRecord, master_name: &str) -> GuildHistoryNot {
    let mut rows: Vec<GuildHistoryEntry> = g.history.iter().map(|h| wire(g, h)).collect();
    if !master_name.is_empty()
        && rows.len() < HISTORY_LIMIT
        && rows.first().is_none_or(|r| r.history_uid == 2)
    {
        rows.insert(
            0,
            GuildHistoryEntry {
                history_uid: 1,
                guild_uid: g.id,
                history_type: HISTORY_FOUND,
                actor_name: master_name.to_owned(),
                timestamp: g.created,
                ..Default::default()
            },
        );
    }
    GuildHistoryNot {
        full_history: true,
        entries: rows,
    }
}
