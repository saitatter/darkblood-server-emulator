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
    #[serde(default)]
    pub is_cash_food: bool,
}

fn default_pet_slot() -> i16 {
    -1
}

/// Persisted Arena League record (Elo rating, results, league points, season stats).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LeagueArenaRecord {
    pub rating: i32,
    pub rating_float: f64,
    pub season_stat_exp: i32,
    pub used_league_point: i32,
    pub daily_league_point: i32,
    pub daily_league_point_bonus: i32,
    pub total_league_point: i32,
    pub stat_reset_count: i32,
    pub rank: i32,
    pub win_count: i32,
    pub lose_count: i32,
    pub draw_count: i32,
    pub win_streak: i32,
    pub season_stats: BTreeMap<i32, i32>,
}

impl Default for LeagueArenaRecord {
    fn default() -> Self {
        Self {
            rating: 1300,
            rating_float: 1300.0,
            season_stat_exp: 0,
            used_league_point: 0,
            daily_league_point: 0,
            daily_league_point_bonus: 0,
            total_league_point: 0,
            stat_reset_count: 0,
            rank: -1,
            win_count: 0,
            lose_count: 0,
            draw_count: 0,
            win_streak: 0,
            season_stats: BTreeMap::new(),
        }
    }
}

/// A guild member's grade and join time (name, class and level come from the character).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GuildMemberRecord {
    pub grade: u16,
    pub join_time: i64,
}

/// One guild history row (`GuildHistoryEntry`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GuildHistoryRecord {
    pub history_uid: i64,
    pub history_type: i16,
    pub actor_uid: i64,
    pub target_uid: i64,
    pub actor_name: String,
    pub timestamp: i64,
}

/// Guild record shared by every member.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GuildRecord {
    pub id: i64,
    pub name: String,
    pub master_id: i64,
    pub siege_officer: Option<i64>,
    pub siege_teams: BTreeMap<i64, i16>,
    pub level: u16,
    pub money: i64,
    pub notice: String,
    pub notice_time: i64,
    pub created: i64,
    /// Member character id -> grade and join time.
    pub members: BTreeMap<i64, GuildMemberRecord>,
    pub history: Vec<GuildHistoryRecord>,
}

/// Persisted broker (marketplace) listing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrokerListingRecord {
    pub id: i64,
    pub seller_id: i64,
    pub seller_name: String,
    /// Price of the whole listing (`item.count` units).
    pub price: i64,
    pub item: ItemRecord,
    pub created_at: i64,
    #[serde(default = "default_period_hours")]
    pub period_hours: i64,
}

fn default_period_hours() -> i64 {
    24
}

impl BrokerListingRecord {
    pub fn expires_at(&self) -> i64 {
        self.created_at + self.period_hours * 3600
    }
}
