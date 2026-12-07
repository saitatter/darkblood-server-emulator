// SPDX-License-Identifier: AGPL-3.0-only
//! Shared server state, world presence, party/dungeon/arena/trade/stall registries.

pub mod economy;
pub mod rooms;

pub use economy::{PersonalStall, TradeSession};
pub use rooms::{ActiveDuel, ArenaRoom, ArenaTeam, DungeonRoom, Party};

use std::collections::HashMap;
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
    pub arena_teams: Mutex<HashMap<i64, ArenaTeam>>,
    pub char_arena_team: Mutex<HashMap<i64, i64>>,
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
            arena_teams: Mutex::new(HashMap::new()),
            char_arena_team: Mutex::new(HashMap::new()),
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
