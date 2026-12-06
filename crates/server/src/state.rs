// SPDX-License-Identifier: AGPL-3.0-only
//! Shared server state, world presence, party/dungeon/arena/trade/stall registries.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, AtomicU32, Ordering};

use darkblood_assets::{GameData, ServerOptions};
use darkblood_crypto::RsaKey;
use darkblood_database::Database;
use darkblood_protocol::jser::event;
use darkblood_protocol::proudnet::frame;
use parking_lot::{Mutex, RwLock};
use tokio::sync::mpsc;

/// Handle for sending frames to an active game session from another task.
#[derive(Clone, Debug)]
pub struct SessionHandle {
    pub host_id: u32,
    pub tx: mpsc::UnboundedSender<Vec<u8>>,
}

impl SessionHandle {
    /// Send a raw ProudNet payload (framed automatically).
    pub fn send_payload(&self, payload: &[u8]) {
        if let Ok(wire) = frame(payload) {
            let _ = self.tx.send(wire);
        }
    }

    /// Send a `JEvent` wrapped in ProudNet user message type `0x02`.
    pub fn send_event(&self, opcode: u32, body: &[u8], correlation: u64) {
        let ev = event(opcode, body, correlation, false);
        let mut payload = Vec::with_capacity(1 + ev.len());
        payload.push(0x02);
        payload.extend_from_slice(&ev);
        self.send_payload(&payload);
    }
}

/// Active player presence in town (`(square, layer)`).
#[derive(Clone, Debug)]
pub struct OnlinePlayer {
    pub char_id: i64,
    pub account: String,
    pub name: String,
    pub char_class: u8,
    pub level: u16,
    pub square: String,
    pub layer: u32,
    pub channel_id: u32,
    pub client_port: u16,
    pub handle: SessionHandle,
}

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
    pub claimed_rewards: HashSet<i64>,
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

/// Active personal stall in town.
#[derive(Clone, Debug)]
pub struct PersonalStall {
    pub owner_id: i64,
    pub owner_name: String,
    pub title: String,
    pub square: String,
    pub layer: u32,
    pub items: Vec<(i64, i64)>, // (item_uid, price)
}

/// Active two-player trade session.
#[derive(Clone, Debug)]
pub struct TradeSession {
    pub id: i64,
    pub initiator_id: i64,
    pub target_id: i64,
    pub initiator_gold: i64,
    pub target_gold: i64,
    pub initiator_items: Vec<i64>,
    pub target_items: Vec<i64>,
    pub initiator_locked: bool,
    pub target_locked: bool,
    pub initiator_confirmed: bool,
    pub target_confirmed: bool,
}

/// Process-wide shared state for a `darkblood-server` instance.
pub struct ServerState {
    pub db: Database,
    pub game_data: Arc<GameData>,
    pub options: RwLock<ServerOptions>,
    pub rsa: RsaKey,
    pub guid: [u8; 16],
    pub relay_port: u16,
    next_host_id: AtomicU32,
    next_uid: AtomicI64,
    pub online: RwLock<HashMap<i64, OnlinePlayer>>,
    pub parties: Mutex<HashMap<i64, Party>>,
    pub char_party: Mutex<HashMap<i64, i64>>,
    pub dungeon_rooms: Mutex<HashMap<i64, DungeonRoom>>,
    pub char_room: Mutex<HashMap<i64, i64>>,
    pub duels: Mutex<HashMap<i64, ActiveDuel>>,
    pub arena_rooms: Mutex<HashMap<i64, ArenaRoom>>,
    pub char_arena_room: Mutex<HashMap<i64, i64>>,
    pub stalls: Mutex<HashMap<i64, PersonalStall>>,
    pub trades: Mutex<HashMap<i64, TradeSession>>,
}

impl ServerState {
    pub fn new(
        db: Database,
        game_data: Arc<GameData>,
        options: ServerOptions,
        rsa: RsaKey,
        relay_port: u16,
    ) -> Arc<Self> {
        let mut guid = [0u8; 16];
        rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut guid);
        Arc::new(Self {
            db,
            game_data,
            options: RwLock::new(options),
            rsa,
            guid,
            relay_port,
            next_host_id: AtomicU32::new(10),
            next_uid: AtomicI64::new(1000),
            online: RwLock::new(HashMap::new()),
            parties: Mutex::new(HashMap::new()),
            char_party: Mutex::new(HashMap::new()),
            dungeon_rooms: Mutex::new(HashMap::new()),
            char_room: Mutex::new(HashMap::new()),
            duels: Mutex::new(HashMap::new()),
            arena_rooms: Mutex::new(HashMap::new()),
            char_arena_room: Mutex::new(HashMap::new()),
            stalls: Mutex::new(HashMap::new()),
            trades: Mutex::new(HashMap::new()),
        })
    }

    pub fn alloc_host_id(&self) -> u32 {
        self.next_host_id.fetch_add(1, Ordering::Relaxed)
    }

    pub fn alloc_uid(&self) -> i64 {
        self.next_uid.fetch_add(1, Ordering::Relaxed)
    }

    /// Return all online players currently in `(square, layer)`.
    pub fn players_in_layer(&self, square: &str, layer: u32) -> Vec<OnlinePlayer> {
        self.online
            .read()
            .values()
            .filter(|p| p.square == square && p.layer == layer)
            .cloned()
            .collect()
    }

    /// Send an event to a specific online character by ID.
    pub fn send_to_char(&self, char_id: i64, opcode: u32, body: &[u8]) -> bool {
        if let Some(p) = self.online.read().get(&char_id) {
            p.handle.send_event(opcode, body, 0);
            true
        } else {
            false
        }
    }

    /// Broadcast an event to all online players in `(square, layer)`, optionally excluding `skip_char_id`.
    pub fn broadcast_layer(
        &self,
        square: &str,
        layer: u32,
        opcode: u32,
        body: &[u8],
        skip_char_id: Option<i64>,
    ) {
        let targets = self.players_in_layer(square, layer);
        for p in targets {
            if Some(p.char_id) != skip_char_id {
                p.handle.send_event(opcode, body, 0);
            }
        }
    }

    /// Resolve a character's square ID for the relay server (`1` for Act1, etc.).
    pub fn square_id_for_char(&self, char_id: i64) -> i64 {
        if let Some(p) = self.online.read().get(&char_id) {
            match p.square.as_str() {
                "Act1" => 1,
                "Act2" => 2,
                "ArenaLobby" => 3,
                "Act4" => 4,
                _ => 1,
            }
        } else {
            1
        }
    }
}
