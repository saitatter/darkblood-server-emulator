// SPDX-License-Identifier: AGPL-3.0-only
//! Persisted domain records for accounts, characters, inventory, quests, social, guilds, and arena.

pub mod social;

pub use social::{
    BrokerListingRecord, FriendRecord, GuildMemberRecord, GuildRecord, LeagueArenaRecord,
    MailRecord, PetRecord,
};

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
    #[serde(default)]
    pub cash_items: Vec<u32>,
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
            cash_items: Vec::new(),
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

/// Persisted character appearance parameters from `2012 CreateCharacterReq`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterAppearance {
    pub body_sliders: [u8; 5],
    pub face: u32,
    pub hair: u32,
    pub extra: u8,
}

impl Default for CharacterAppearance {
    fn default() -> Self {
        Self {
            body_sliders: [100, 100, 100, 100, 100],
            face: 0,
            hair: 0,
            extra: 0,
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
    pub b28: u8,
    #[serde(default = "default_bag_capacity")]
    pub capacity: u8,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_sell_enabled")]
    pub sell_enabled: bool,
}

fn default_bag_capacity() -> u8 {
    5
}

fn default_sell_enabled() -> bool {
    true
}

impl BagRecord {
    pub fn to_wire(&self) -> Bag {
        let mut b = if self.code.is_empty() {
            Bag {
                bag_id: self.bag_id,
                code: -1,
                ..Bag::default()
            }
        } else {
            Bag::with_code_str(self.bag_id, &self.code)
        };
        b.b28 = self.b28;
        b.b29 = self.capacity;
        b.w2a = self.slot;
        b.name = self.name.clone();
        b.f2e = self.sell_enabled;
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

/// Persisted promotion-trial temporary skills (`PromotionLv=1`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TempSkillsRecord {
    pub quest_id: u32,
    pub target_class: u16,
    pub skills: Vec<u16>,
    pub granted: Vec<u16>,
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
    pub appearance: CharacterAppearance,
    pub hair_dye: (u16, u32, u32),
    pub skin_dye: (u16, u32, u32),
    pub rebirth_coins: u16,
    pub daily_rebirth_recv: u16,
    #[serde(default)]
    pub daily_rebirth_day: String,
    #[serde(default = "default_roulette_points")]
    pub roulette_points: f32,
    #[serde(default)]
    pub custom_keys: String,
    #[serde(default)]
    pub waypoints: Vec<u64>,
    #[serde(default = "default_citadel_play_count")]
    pub citadel_play_count: u16,
    #[serde(default)]
    pub stress: i16,
    #[serde(default)]
    pub stress_week: i16,
    #[serde(default)]
    pub stress_pcb: i16,
    #[serde(default)]
    pub dual_skill_index: u16,
    #[serde(default)]
    pub dual_skill_expire: i64,
    #[serde(default)]
    pub main_spirit_stone_item_id: u32,
    #[serde(default)]
    pub summoned_pet: Option<i64>,
    #[serde(default)]
    pub ridings: BTreeMap<String, i64>,
    #[serde(default)]
    pub mounted_ride_id: u32,
    #[serde(default)]
    pub bulk_sell_options: BTreeMap<u32, bool>,
    #[serde(default)]
    pub bulk_sell_custom: Vec<u32>,
    #[serde(default = "default_proficiencies")]
    pub proficiencies: Vec<f32>,
    #[serde(default)]
    pub learned_proficiencies: Vec<u32>,
    #[serde(default)]
    pub guide_donelist: Vec<u32>,
    #[serde(default)]
    pub guide_waitlist: Vec<u32>,
    #[serde(default)]
    pub mark_bonus_count: u16,
    #[serde(default)]
    pub guild_grade: u16,
    pub greeting: String,
    #[serde(default)]
    pub guild_memo: String,
    #[serde(default)]
    pub guild_fallout: bool,
    #[serde(default)]
    pub guild_dismissal: bool,
    pub guild_id: Option<i64>,
    pub delete_time: Option<i64>,
    pub next_item_uid: i64,
    pub bags: Vec<BagRecord>,
    pub items: Vec<ItemRecord>,
    pub skills: BTreeMap<u16, u16>,
    pub quickslots: Vec<QuickSlotRecord>,
    pub active_quests: BTreeMap<u32, ActiveQuestRecord>,
    #[serde(default)]
    pub temp_skills: Option<TempSkillsRecord>,
    pub completed_quests: Vec<u32>,
    pub met_npcs: Vec<u32>,
    pub dungeon_history: BTreeMap<u32, u8>,
    pub friends: Vec<FriendRecord>,
    pub blocked: Vec<FriendRecord>,
    pub inbox: Vec<MailRecord>,
    pub pets: Vec<PetRecord>,
    #[serde(default)]
    pub tamed_monsters: Vec<(u32, u8)>,
    pub achievements: HashMap<i32, i64>,
    pub completed_achievements: Vec<u32>,
    pub league_arena: LeagueArenaRecord,
    pub fishing_licenses: HashMap<String, i64>,
    pub play_options: Vec<u8>,
}

fn default_roulette_points() -> f32 {
    100.0
}

fn default_citadel_play_count() -> u16 {
    3
}

fn default_proficiencies() -> Vec<f32> {
    vec![0.0; 10]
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
            appearance: CharacterAppearance::default(),
            hair_dye: (0, 0, 0),
            skin_dye: (0, 0, 0),
            rebirth_coins: 3,
            daily_rebirth_recv: 0,
            daily_rebirth_day: String::new(),
            roulette_points: 100.0,
            custom_keys: String::new(),
            waypoints: Vec::new(),
            citadel_play_count: 3,
            stress: 0,
            stress_week: 0,
            stress_pcb: 0,
            dual_skill_index: 0,
            dual_skill_expire: 0,
            main_spirit_stone_item_id: 0,
            summoned_pet: None,
            ridings: BTreeMap::new(),
            mounted_ride_id: 0,
            bulk_sell_options: BTreeMap::new(),
            bulk_sell_custom: Vec::new(),
            proficiencies: vec![0.0; 10],
            learned_proficiencies: Vec::new(),
            guide_donelist: Vec::new(),
            guide_waitlist: Vec::new(),
            mark_bonus_count: 0,
            guild_grade: 0,
            greeting: String::new(),
            guild_memo: String::new(),
            guild_fallout: false,
            guild_dismissal: false,
            guild_id: None,
            delete_time: None,
            next_item_uid: 100,
            bags: vec![
                BagRecord {
                    bag_id: 1,
                    code: String::new(),
                    slot: 0xffff,
                    b28: 0xff,
                    capacity: 0,
                    name: String::new(),
                    sell_enabled: true,
                },
                BagRecord {
                    bag_id: 3,
                    code: "Ibaga0004".to_owned(),
                    slot: 0,
                    b28: 0,
                    capacity: 5,
                    name: String::new(),
                    sell_enabled: true,
                },
            ],
            items: Vec::new(),
            skills: BTreeMap::new(),
            quickslots: Vec::new(),
            active_quests: BTreeMap::new(),
            temp_skills: None,
            completed_quests: Vec::new(),
            met_npcs: Vec::new(),
            dungeon_history: BTreeMap::new(),
            friends: Vec::new(),
            blocked: Vec::new(),
            inbox: Vec::new(),
            pets: Vec::new(),
            tamed_monsters: Vec::new(),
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
