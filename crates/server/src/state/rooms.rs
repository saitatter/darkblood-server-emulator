// SPDX-License-Identifier: AGPL-3.0-only
//! Active party, dungeon room, arena room, and duel state registries.

use std::collections::{HashMap, HashSet};

/// A party or solo dungeon room (`_singleplay` for solo runs). The client's party IS a room.
#[derive(Clone, Debug)]
pub struct DungeonRoom {
    pub info: darkblood_protocol::messages::dungeon::RoomInfo,
    /// Host character id (its client runs the monsters and sends `5063`/`5017`).
    pub host: i64,
    /// Member character ids in join order.
    pub members: Vec<i64>,
    pub started: bool,
    /// Monster kills already credited this run: `(monster id, instance)`.
    pub dead: HashSet<(u32, u32)>,
    /// Serialize pickup through persistence across the room's sessions.
    pub pickup: std::sync::Arc<parking_lot::Mutex<()>>,
    pub floor_drops: HashMap<u32, String>,
    pub floor_gold: HashMap<u32, i64>,
    pub next_drop_uid: u32,
    /// `5047` join requests waiting for the host: requester -> `(host id, correlation)`.
    pub join_requests: HashMap<i64, (u32, u64)>,
    /// `0` random looting (native default), `1` free for all.
    pub loot_mode: i32,
}

impl DungeonRoom {
    pub fn is_solo(&self) -> bool {
        self.info.name == "_singleplay"
    }
}

/// Active town duel.
#[derive(Clone, Debug)]
pub struct ActiveDuel {
    pub duel_uid: i64,
    pub challenger_id: i64,
    pub champion_id: i64,
    pub square_id: u32,
    pub layer_id: u64,
}

/// Active Arena room: the wire room info and its members in join order.
#[derive(Clone, Debug)]
pub struct ArenaRoom {
    pub info: darkblood_protocol::messages::arena::ArenaRoomInfo,
    pub members: Vec<i64>,
}

/// Per-character dungeon run state: gate, map, run flags, score and reward cards.
#[derive(Debug, Clone, Default)]
pub struct DungeonRun {
    /// Gate opened with `5043` (`5052` reopens it).
    pub gate_id: String,
    /// Map of the current or last run (`5009`/`5013`).
    pub map_code: String,
    pub in_dungeon: bool,
    pub dungeon_cleared: bool,
    pub die_count: i32,
    pub kill_count: u32,
    pub score: u32,
    pub exp: i64,
    pub visited_layers: HashSet<u32>,
    pub current_layer: u32,
    pub current_map_hash: u32,
    /// Chest card state after a clear: `(char id, map, extra boxes, extra box cost)`.
    pub reward_card: Option<(i64, String, i32, i32)>,
    pub reward_cards_claimed: HashSet<i32>,
    pub floor_drops: HashMap<u32, String>,
    pub floor_gold: HashMap<u32, i64>,
    pub next_drop_uid: u32,
    /// Cached `5018` reply so a repeated `5017` gets the same answer.
    pub finish_game_reply: Option<(i64, Vec<u8>)>,
    /// Last dungeon pet energy drain tick (unix seconds).
    pub pet_energy_last_tick: Option<f64>,
    /// Start of the current run (unix seconds), for citadel clear times.
    pub started_at: f64,
    /// Whether this run's citadel clear time was already recorded.
    pub citadel_recorded: bool,
    pub citadel_reward_round: i32,
}

impl DungeonRun {
    /// Reset the per-run score, kills, EXP, layers and reward cards.
    pub fn reset_stats(&mut self) {
        self.kill_count = 0;
        self.score = 0;
        self.exp = 0;
        self.visited_layers.clear();
        self.finish_game_reply = None;
        self.reward_card = None;
        self.reward_cards_claimed.clear();
        self.started_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64());
        self.citadel_recorded = false;
        self.citadel_reward_round = 0;
    }
}
