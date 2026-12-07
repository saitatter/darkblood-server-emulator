// SPDX-License-Identifier: AGPL-3.0-only
//! Persisted social, guild, pet, arena league, and marketplace records.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::ItemRecord;

/// Persisted friend/block entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FriendRecord {
    pub uid: i64,
    pub name: String,
    pub memo: String,
}

/// Persisted mailbox entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailRecord {
    pub uid: i64,
    pub sender: String,
    pub title: String,
    pub body: String,
    pub gold: i64,
    pub items: Vec<ItemRecord>,
    pub read: bool,
    pub can_return: bool,
    pub sent_at: i64,
}

/// Persisted pet state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PetRecord {
    pub uid: i64,
    pub pet_code: String,
    pub name: String,
    pub level: u16,
    pub exp: i64,
    pub satiety: i32,
    pub active: bool,
    #[serde(default = "default_pet_slot")]
    pub slot: i16,
    #[serde(default)]
    pub skills: Vec<u16>,
}

fn default_pet_slot() -> i16 {
    -1
}

/// Persisted Arena League stats (Elo + win/lose/draw).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeagueArenaRecord {
    pub rating: i32,
    pub wins: i32,
    pub losses: i32,
    pub draws: i32,
    pub win_streak: i32,
    pub league_points: i32,
}

impl Default for LeagueArenaRecord {
    fn default() -> Self {
        Self {
            rating: 1000,
            wins: 0,
            losses: 0,
            draws: 0,
            win_streak: 0,
            league_points: 0,
        }
    }
}

/// Persisted guild member.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildMemberRecord {
    pub char_id: i64,
    pub name: String,
    pub grade: u8,
    pub char_class: u8,
    pub level: u16,
}

/// Persisted guild record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildRecord {
    pub id: i64,
    pub name: String,
    pub leader_id: i64,
    pub level: u16,
    pub exp: i64,
    pub funds: i64,
    pub notice: String,
    pub members: Vec<GuildMemberRecord>,
    pub skills: BTreeMap<u32, u16>,
    #[serde(default)]
    pub active_skills: Vec<u16>,
    pub history: Vec<String>,
}

/// Persisted broker (marketplace) listing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrokerListingRecord {
    pub id: i64,
    pub seller_id: i64,
    pub seller_name: String,
    pub price: i64,
    pub item: ItemRecord,
    pub created_at: i64,
}
