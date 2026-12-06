// SPDX-License-Identifier: AGPL-3.0-only
//! Persisted domain records for accounts, characters, inventory, quests, social, guilds, and arena.

use std::collections::{BTreeMap, HashMap};

use darkblood_protocol::types::{ActiveQuest, Bag, DEFAULT_LAYER, DEFAULT_SQUARE, Item, ItemDye};
use serde::{Deserialize, Serialize};

/// Persisted account record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountRecord {
    pub uid: i64,
    pub name: String,
    pub cash: i64,
    pub depot_ar: i64,
    pub depot_slots: u16,
    pub depot_items: Vec<ItemRecord>,
}

impl AccountRecord {
    pub fn new(uid: i64, name: String) -> Self {
        Self {
            uid,
            name,
            cash: 100_000,
            depot_ar: 0,
            depot_slots: 30,
            depot_items: Vec::new(),
        }
    }
}

/// Persisted item instance inside equipment, bag, depot, or mail.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemRecord {
    pub uid: i64,
    pub code: String,
    pub container: i64,
    pub slot: u8,
    pub count: u16,
    #[serde(default = "default_durability")]
    pub durability: f32,
    #[serde(default = "default_upgrade")]
    pub upgrade: u16,
    #[serde(default)]
    pub quality: u16,
    #[serde(default)]
    pub rand_attrs: Vec<u32>,
    #[serde(default)]
    pub dyes: Vec<(u16, u32, u32)>,
}

fn default_durability() -> f32 {
    100.0
}

fn default_upgrade() -> u16 {
    0xffff
}

impl ItemRecord {
    pub fn to_wire(&self, owner: i64) -> Item {
        Item {
            code: self.code.clone(),
            code_hash: None,
            uid: self.uid,
            owner,
            container: self.container,
            slot: self.slot,
            count: self.count,
            durability: self.durability,
            upgrade: self.upgrade,
            quality: self.quality,
            dyes: self
                .dyes
                .iter()
                .map(|&(part, color, effect)| ItemDye {
                    part,
                    color,
                    effect,
                })
                .collect(),
            rand_attrs: self.rand_attrs.clone(),
            ..Item::default()
        }
    }
}

/// Persisted equipped bag container.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BagRecord {
    pub bag_id: i64,
    pub code: String,
    pub slot: u16,
    #[serde(default)]
    pub name: String,
}

impl BagRecord {
    pub fn to_wire(&self) -> Bag {
        let mut b = Bag::with_code_str(self.bag_id, &self.code);
        b.w2a = self.slot;
        b.name = self.name.clone();
        b
    }
}

/// Persisted hotbar quickslot binding.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuickSlotRecord {
    pub kind: u8,
    pub slot: u8,
    pub ref_id: i32,
    pub ref_uid: i64,
}

/// Persisted active quest state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveQuestRecord {
    pub quest_id: u32,
    pub uid: i64,
    pub tracked: bool,
    pub counters: Vec<i32>,
    pub start_time: i64,
}

impl ActiveQuestRecord {
    pub fn to_wire(&self) -> ActiveQuest {
        ActiveQuest {
            quest_id: self.quest_id,
            uid: self.uid,
            tracked: self.tracked,
            counters: self.counters.clone(),
            start_time: self.start_time,
        }
    }
}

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

/// Persisted character record (all domains).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterRecord {
    pub id: i64,
    pub account: String,
    pub name: String,
    pub char_class: u8,
    pub level: u16,
    pub exp: i64,
    pub gold: i64,
    pub gp: i32,
    pub sp_spent: i32,
    pub tutorial_cleared: bool,
    pub square: String,
    pub layer: u32,
    pub appearance: [u8; 8],
    pub hair_dye: (u16, u32, u32),
    pub skin_dye: (u16, u32, u32),
    pub rebirth_coins: u16,
    pub daily_rebirth_recv: u16,
    pub greeting: String,
    pub guild_id: Option<i64>,
    pub delete_time: Option<i64>,
    pub next_item_uid: i64,
    pub bags: Vec<BagRecord>,
    pub items: Vec<ItemRecord>,
    pub skills: BTreeMap<u16, u16>,
    pub quickslots: Vec<QuickSlotRecord>,
    pub active_quests: BTreeMap<u32, ActiveQuestRecord>,
    pub completed_quests: Vec<u32>,
    pub met_npcs: Vec<u32>,
    pub dungeon_history: BTreeMap<u32, u8>,
    pub friends: Vec<FriendRecord>,
    pub blocked: Vec<FriendRecord>,
    pub inbox: Vec<MailRecord>,
    pub pets: Vec<PetRecord>,
    pub achievements: HashMap<i32, i64>,
    pub completed_achievements: Vec<u32>,
    pub league_arena: LeagueArenaRecord,
    pub fishing_licenses: HashMap<String, i64>,
    pub play_options: Vec<u8>,
}

impl CharacterRecord {
    pub fn new(id: i64, account: String, name: String, char_class: u8) -> Self {
        Self {
            id,
            account,
            name,
            char_class,
            level: 1,
            exp: 0,
            gold: 0,
            gp: 0,
            sp_spent: 0,
            tutorial_cleared: false,
            square: DEFAULT_SQUARE.to_owned(),
            layer: DEFAULT_LAYER,
            appearance: [0u8; 8],
            hair_dye: (0, 0, 0),
            skin_dye: (0, 0, 0),
            rebirth_coins: 3,
            daily_rebirth_recv: 0,
            greeting: String::new(),
            guild_id: None,
            delete_time: None,
            next_item_uid: 100,
            bags: vec![BagRecord {
                bag_id: 3,
                code: "Ibaga0004".to_owned(),
                slot: 0,
                name: String::new(),
            }],
            items: Vec::new(),
            skills: BTreeMap::new(),
            quickslots: Vec::new(),
            active_quests: BTreeMap::new(),
            completed_quests: Vec::new(),
            met_npcs: Vec::new(),
            dungeon_history: BTreeMap::new(),
            friends: Vec::new(),
            blocked: Vec::new(),
            inbox: Vec::new(),
            pets: Vec::new(),
            achievements: HashMap::new(),
            completed_achievements: Vec::new(),
            league_arena: LeagueArenaRecord::default(),
            fishing_licenses: HashMap::new(),
            play_options: Vec::new(),
        }
    }

    pub fn alloc_item_uid(&mut self) -> i64 {
        let uid = self.next_item_uid.max(100);
        self.next_item_uid = uid + 1;
        uid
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
