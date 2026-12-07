// SPDX-License-Identifier: AGPL-3.0-only
//! Active party, dungeon room, arena room, and duel state registries.

use std::collections::{HashMap, HashSet};

/// Active party state.
#[derive(Clone, Debug)]
pub struct Party {
    pub id: i64,
    pub host_id: i64,
    pub members: Vec<i64>,
    pub looting_mode: u8,
    pub pending_invites: HashSet<i64>,
}

/// Active dungeon room instance.
#[derive(Debug, Clone)]
pub struct DungeonRoom {
    pub id: i64,
    pub host_id: i64,
    pub name: String,
    pub gate_id: String,
    pub map_id: String,
    pub difficulty: u8,
    pub max_users: u8,
    pub state: u8, // 0 = waiting, 1 = playing, 2 = finished
    pub members: Vec<i64>,
    pub rand_seed: u32,
    pub claimed_rewards: HashSet<(i64, i32)>,
    pub extra_box_cost: i32,
    pub extra_boxes: i32,
    pub dead_monsters: HashSet<(u32, u32)>,
    pub kill_count: u32,
    pub score: u32,
    pub visited_layers: HashSet<u32>,
    pub next_drop_uid: u32,
    /// `drop_uid -> (item_code, optional gold_amount)`
    pub floor_drops: HashMap<u32, (String, Option<i64>)>,
}

/// Active town duel.
#[derive(Clone, Debug)]
pub struct ActiveDuel {
    pub duel_uid: i64,
    pub challenger_id: i64,
    pub target_id: i64,
    pub accepted: bool,
    pub finished: bool,
}

/// Active Arena room.
#[derive(Clone, Debug)]
pub struct ArenaRoom {
    pub id: i64,
    pub host_id: i64,
    pub title: String,
    pub mode: u8,
    pub max_users: u8,
    pub members: Vec<i64>,
    pub ready: HashSet<i64>,
    pub playing: bool,
}

/// Active Arena PvP team (`5269..5275`).
#[derive(Clone, Debug)]
pub struct ArenaTeam {
    pub team_id: i64,
    pub team_type: i16,
    pub score: i32,
    pub member_count: i32,
    pub team_name: String,
    pub leader_name: String,
    pub leader_uid: i64,
    pub notice: String,
}
