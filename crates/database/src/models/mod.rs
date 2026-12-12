// SPDX-License-Identifier: AGPL-3.0-only
//! Persisted domain records for accounts, characters, inventory, quests, social, guilds, and arena.

pub mod social;

pub use social::{
    BrokerListingRecord, FriendRecord, GuildHistoryRecord, GuildMemberRecord, GuildRecord,
    LeagueArenaRecord, PetRecord,
};

use std::collections::BTreeMap;

use darkblood_assets::GameData;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::types::{ActiveQuest, Bag, Item, ItemDye, default_layer_net_id};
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
    /// Monster card book capacity (60 base slots plus extensions).
    #[serde(default = "default_card_slots")]
    pub monster_card_max_slots: u16,
    /// Account-shared monster card book.
    #[serde(default)]
    pub monster_cards: Vec<MonsterCardRecord>,
    /// Card codes ever collected (album).
    #[serde(default)]
    pub monster_card_album: Vec<String>,
}

/// A monster card in the account book (`owner_uid` = character whose deck holds it, or 0).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MonsterCardRecord {
    pub uid: i64,
    pub code: String,
    pub level: u8,
    pub owner_uid: i64,
}

fn default_card_slots() -> u16 {
    60
}

impl AccountRecord {
    pub fn new(uid: i64, name: String) -> Self {
        Self {
            uid,
            name,
            cash: 0,
            depot_ar: 0,
            depot_slots: 30,
            depot_items: Vec::new(),
            cash_items: Vec::new(),
            monster_card_max_slots: 60,
            monster_cards: Vec::new(),
            monster_card_album: Vec::new(),
        }
    }
}

/// Per-item rune options (`MarkAdvanID`/`MarkPenalID` sources and rates).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuneRoll {
    #[serde(default)]
    pub adv: String,
    #[serde(default = "default_rate")]
    pub adv_rate: f32,
    #[serde(default)]
    pub pnt: String,
    #[serde(default = "default_rate")]
    pub pnt_rate: f32,
}

fn default_rate() -> f32 {
    1.0
}

impl Default for RuneRoll {
    fn default() -> Self {
        Self {
            adv: String::new(),
            adv_rate: 1.0,
            pnt: String::new(),
            pnt_rate: 1.0,
        }
    }
}

/// Undyed block (`part 0xFFFF`, `color`/`effect` all ones).
pub const NO_DYE: (u16, u32, u32) = (0xffff, 0xffff_ffff, 0xffff_ffff);
/// Dye positions on an item: `0` Dyeing_out, `1` Dyeing_in.
pub const ITEM_DYE_POSITIONS: u8 = 2;

/// Persisted item instance inside equipment, bag, depot, or mail.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemRecord {
    pub uid: i64,
    pub code: String,
    pub container: i64,
    pub slot: u8,
    #[serde(default = "default_count")]
    pub count: u16,
    /// Current durability; `None` means the table maximum.
    #[serde(default)]
    pub durability: Option<f32>,
    /// Upgrade step; `0xFFFF` = un-upgraded.
    #[serde(default = "default_upgrade")]
    pub upgrade: u16,
    #[serde(default)]
    pub quality: u16,
    #[serde(default)]
    pub rand_attrs: Vec<u32>,
    /// `None` = never dyed (empty array); `Some` (even empty) sends both positions.
    #[serde(default)]
    pub dyes: Option<BTreeMap<u8, (u16, u32, u32)>>,
    #[serde(default)]
    pub mark: Option<RuneRoll>,
    /// Magic enchant slots / gem sockets; `None` = the item's default ([`default_magic_slots`]).
    #[serde(default)]
    pub magic_slots: Option<u16>,
    /// Filled magic enchant slots: `(enchant id hash, value)`.
    #[serde(default)]
    pub enchants: Vec<(u32, f32)>,
    /// Gems inserted in a costume (item code hashes).
    #[serde(default)]
    pub zams: Vec<u32>,
}

/// Magic enchant slots of equipment without a stored count. The tester's reference screenshot of a
/// level-44 weapon shows two empty enchant slots; the client allows expanding up to
/// [`MAX_MAGIC_SLOTS`]. The base count itself is not in the client data (hypothesis).
pub const DEFAULT_EQUIP_MAGIC_SLOTS: u16 = 2;
/// The client refuses to expand an item with this many magic slots.
pub const MAX_MAGIC_SLOTS: u16 = 4;

/// Default `MagicSlotNum`: a costume's `ZamSlotNum`, [`DEFAULT_EQUIP_MAGIC_SLOTS`] for equipment,
/// else `0xFFFF` (no slots).
pub fn default_magic_slots(gd: &GameData, code: &str) -> u16 {
    if let Some(&n) = gd.items.zam_slots.get(code) {
        n
    } else if gd.items.equip_index.contains_key(code) {
        DEFAULT_EQUIP_MAGIC_SLOTS
    } else {
        0xffff
    }
}

fn default_count() -> u16 {
    1
}

fn default_upgrade() -> u16 {
    0xffff
}

impl ItemRecord {
    /// A new stack of `count` with default state.
    pub fn new(uid: i64, code: &str, container: i64, slot: u8, count: u16) -> Self {
        Self {
            uid,
            code: code.to_owned(),
            container,
            slot,
            count: count.max(1),
            durability: None,
            upgrade: 0xffff,
            quality: 0,
            rand_attrs: Vec::new(),
            dyes: None,
            mark: None,
            magic_slots: None,
            enchants: Vec::new(),
            zams: Vec::new(),
        }
    }

    /// Current magic enchant slot / gem socket count.
    pub fn magic_slot_count(&self, gd: &GameData) -> u16 {
        self.magic_slots
            .unwrap_or_else(|| default_magic_slots(gd, &self.code))
    }

    /// Wire record; durability is capped by the table maximum and rune options resolved.
    pub fn to_wire(&self, gd: &GameData, owner: i64) -> Item {
        let max = gd.items.durability(&self.code).map(|m| m.trunc());
        let durability = match (self.durability, max) {
            (Some(v), Some(m)) => v.min(m),
            (Some(v), None) => v,
            (None, Some(m)) => m,
            (None, None) => 100.0,
        };
        let dyes = self
            .dyes
            .as_ref()
            .map(|d| {
                (0..ITEM_DYE_POSITIONS)
                    .map(|pos| {
                        let (part, color, effect) = d.get(&pos).copied().unwrap_or(NO_DYE);
                        ItemDye {
                            part,
                            color,
                            effect,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        let (adv_id, adv_rate, pnt_id, pnt_rate) = self.rune_options(gd);
        Item {
            code: self.code.clone(),
            code_hash: None,
            uid: self.uid,
            owner,
            container: self.container,
            slot: self.slot,
            count: self.count,
            durability,
            upgrade: self.upgrade,
            quality: self.quality,
            dyes,
            magic_slots: self.magic_slot_count(gd),
            magic_opts: self.enchants.clone(),
            rand_attrs: self.rand_attrs.clone(),
            avatar_zams: self.zams.clone(),
            mark_advan_id: adv_id,
            mark_advan_rate: adv_rate,
            mark_penal_id: pnt_id,
            mark_penal_rate: pnt_rate,
        }
    }

    /// `(MarkAdvanID, MarkAdvanRate, MarkPenalID, MarkPenalRate)` of a rune, else the `-1` defaults.
    ///
    /// The advantage is the item's `AdjValue`; without a stored roll the penalty is picked by
    /// uid (hypothesis, as in the reference server). Rates are unrecovered and sent as `1.0`.
    pub fn rune_options(&self, gd: &GameData) -> (u32, f32, u32, f32) {
        let Some(info) = gd.items.mark_items.get(&self.code) else {
            return (u32::MAX, -1.0, u32::MAX, -1.0);
        };
        let stored = self.mark.clone().unwrap_or_default();
        let adv = if stored.adv.is_empty() {
            info.adj_value.clone()
        } else {
            stored.adv
        };
        let pnt = if !stored.pnt.is_empty() {
            stored.pnt
        } else if gd.items.mark_penalties.is_empty() {
            String::new()
        } else {
            let n = gd.items.mark_penalties.len() as i64;
            gd.items.mark_penalties[self.uid.rem_euclid(n) as usize].clone()
        };
        (
            if adv.is_empty() {
                u32::MAX
            } else {
                jhash(&adv)
            },
            stored.adv_rate,
            if pnt.is_empty() {
                u32::MAX
            } else {
                jhash(&pnt)
            },
            stored.pnt_rate,
        )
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

/// One dual skill set: combat skills, quickslots and remaining AP.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DualSkillSet {
    pub skills: BTreeMap<u16, u16>,
    pub quickslots: Vec<QuickSlotRecord>,
    pub sp: i32,
}

/// A fishing permit: the permit item and its absolute expiry (unix seconds).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FishingLicense {
    pub item: String,
    pub expires_at: f64,
}

/// A learned guild skill.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GuildSkillRecord {
    pub level: u8,
    pub is_used: bool,
    pub remain_time: u32,
    pub cool_time: u32,
    pub param: u32,
}

/// Cleared dungeon: the regular map and its difficulty.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DungeonClearRecord {
    pub map: String,
    pub diff: u8,
}

/// Persisted dungeon leave/wipeout penalty (`DungeonPenalty.lua`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct DungeonPenaltyRecord {
    pub count: i32,
    pub started_at: f64,
    pub step: i32,
}

fn default_depot_extend_remain() -> Vec<i64> {
    vec![0, 0]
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
    false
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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Attendance {
    pub day: String,
    pub streak: u16,
    pub daily_claim: String,
    pub milestones: Vec<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Expedition {
    pub hours: i16,
    pub due: i64,
    pub notified: bool,
    pub rewards: BTreeMap<i64, (String, u32)>,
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
    /// Remaining (unspent) skill AP.
    pub sp: i32,
    /// AP earned so far (levels, GM grants); the client shows it beside `sp`.
    pub total_ap: i32,
    #[serde(default)]
    pub max_hp: i32,
    #[serde(default)]
    pub max_mp: i32,
    pub tutorial_cleared: bool,
    /// Last town layer (`5030`): high dword `jhash(SquareID)`, low dword layer id.
    #[serde(default = "default_layer_net_id")]
    pub join_layer_net_id: u64,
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
    /// Local day (`YYYY-MM-DD`) of the last stress reset.
    #[serde(default)]
    pub stress_date: String,
    /// Unix time (seconds) of the last stress recovery step.
    #[serde(default)]
    pub stress_updated_at: Option<f64>,
    #[serde(default)]
    pub attendance: Attendance,
    #[serde(default)]
    pub expedition: Option<Expedition>,
    #[serde(default)]
    pub today_cronos_stress: i32,
    /// Dungeon leave (`[0]`) and wipeout (`[1]`) penalties.
    #[serde(default)]
    pub penalties: [DungeonPenaltyRecord; 2],
    /// Depot rental deadlines (unix seconds, `0` = none) and remaining seconds.
    #[serde(default)]
    pub depot_extend_expires: Vec<i64>,
    #[serde(default = "default_depot_extend_remain")]
    pub depot_extend_remain: Vec<i64>,
    #[serde(default)]
    pub dun_enter_day: String,
    #[serde(default)]
    pub daily_dun_enter_counts: BTreeMap<String, i32>,
    #[serde(default)]
    pub daily_dun_clear_counts: BTreeMap<String, i32>,
    #[serde(default)]
    pub citadel_week: String,
    #[serde(default)]
    pub citadel_last_day: String,
    /// Best citadel clear per map: `(clear time in ms, unix time of the clear)`.
    #[serde(default)]
    pub citadel_best: BTreeMap<String, (u32, i64)>,
    /// Comment shown on the citadel ranking (`5380`).
    #[serde(default)]
    pub citadel_comment: String,
    /// Ranking season (ISO week) of `citadel_best`.
    #[serde(default)]
    pub citadel_season: String,
    /// The last settled season this character was ranked in: week, rank and best times.
    #[serde(default)]
    pub citadel_last_season: String,
    #[serde(default)]
    pub citadel_last_rank: i32,
    #[serde(default)]
    pub citadel_last_best: BTreeMap<String, (u32, i64)>,
    #[serde(default)]
    pub dual_skill_index: u16,
    #[serde(default)]
    pub dual_skill_expire: i64,
    /// Saved combat skill sets by dual skill index.
    #[serde(default)]
    pub dual_skill_sets: BTreeMap<u16, DualSkillSet>,
    #[serde(default)]
    pub main_spirit_stone_item_id: u32,
    #[serde(default)]
    pub summoned_pet: Option<i64>,
    /// Mounts by ride code.
    #[serde(default)]
    pub ridings: BTreeMap<String, RidingRecord>,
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
    pub mark_active: bool,
    #[serde(default)]
    pub mark_base_count: u16,
    #[serde(default)]
    pub mark_bonus_count: u16,
    #[serde(default)]
    pub guild_grade: u16,
    pub greeting: String,
    #[serde(default)]
    pub guild_memo: String,
    /// Guild name shown above the character (`5027`/`5096`).
    #[serde(default)]
    pub guild_name: String,
    #[serde(default)]
    pub guild_greeting: String,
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
    /// Highest cleared map and difficulty per dungeon id (`5044` history).
    #[serde(default)]
    pub dungeon_history: BTreeMap<String, DungeonClearRecord>,
    pub friends: Vec<FriendRecord>,
    pub blocked: Vec<FriendRecord>,
    pub pets: Vec<PetRecord>,
    #[serde(default)]
    pub tamed_monsters: Vec<(i32, i32)>,
    #[serde(default)]
    pub selected_title: i32,
    /// Completed achievements: id -> completion time (unix seconds).
    #[serde(default)]
    pub achievements: BTreeMap<String, i64>,
    /// Summed `2446` division reports.
    #[serde(default)]
    pub achieve_divisions: BTreeMap<i32, i64>,
    /// Best single `2446` report per division.
    #[serde(default)]
    pub achieve_best: BTreeMap<i32, i64>,
    #[serde(default)]
    pub skill_speeches: BTreeMap<u16, String>,
    #[serde(default)]
    pub locked_skills: Vec<u16>,
    #[serde(default)]
    pub skill_show_cooltime: Vec<u16>,
    #[serde(default)]
    pub depot_gold: i64,
    #[serde(default)]
    pub share_depot_expire: i64,
    #[serde(default)]
    pub personal_store_expire_at: Option<i64>,
    #[serde(default)]
    pub monster_card_deck: Vec<i64>,
    #[serde(default)]
    pub pet_cash_food_uid: Option<i64>,
    /// Pet depot rental seconds left per slot, and absolute deadlines by slot.
    #[serde(default = "default_pet_depot_extend")]
    pub pet_depot_extend: Vec<i64>,
    #[serde(default)]
    pub pet_depot_extend_expires: BTreeMap<u8, i64>,
    #[serde(default)]
    pub league_stat_exp: i64,
    #[serde(default)]
    pub pvp_points: i64,
    #[serde(default)]
    pub league_points: i64,
    #[serde(default)]
    pub arena_exp: i64,
    #[serde(default)]
    pub arena_level: i64,
    #[serde(default)]
    pub gm_hidden: bool,
    /// Learned guild skills (per character).
    #[serde(default)]
    pub guild_skills: BTreeMap<u16, GuildSkillRecord>,
    pub league_arena: LeagueArenaRecord,
    /// Type 47 fishing permits by special hole id.
    #[serde(default)]
    pub fishing_licenses: BTreeMap<String, FishingLicense>,
    pub play_options: Vec<u8>,
    /// Beauty shop style slots (last care request).
    #[serde(default)]
    pub beauty_style_slots: Vec<u8>,
    /// Sell-all equipment grade switches (`2586`).
    #[serde(default)]
    pub sale_by_bulk_options: BTreeMap<i16, bool>,
    /// Sell-all custom item list (`2588`).
    #[serde(default)]
    pub sale_by_bulk_custom: Vec<i32>,
    /// League season stat allocation (`2574`).
    #[serde(default)]
    pub league_season_stat: BTreeMap<String, i16>,
    /// GM-granted guild points (`2324`).
    #[serde(default)]
    pub guild_points: i64,
    /// Teaching flags set by GM `5364`: novice / accepting requests.
    #[serde(default)]
    pub teach_novice: bool,
    #[serde(default)]
    pub teach_request: bool,
}

fn default_pet_depot_extend() -> Vec<i64> {
    vec![0; 4]
}

/// A mount: absolute expiry (unix seconds, `0` = 30 days from now) and dye colours (hex).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RidingRecord {
    #[serde(default)]
    pub expire_ts: i64,
    #[serde(default)]
    pub dye_colors: Vec<String>,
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
            sp: 0,
            total_ap: 0,
            max_hp: 0,
            max_mp: 0,
            tutorial_cleared: false,
            join_layer_net_id: default_layer_net_id(),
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
            citadel_best: BTreeMap::new(),
            citadel_comment: String::new(),
            citadel_season: String::new(),
            citadel_last_season: String::new(),
            citadel_last_rank: 0,
            citadel_last_best: BTreeMap::new(),
            stress: 0,
            stress_week: 0,
            stress_pcb: 0,
            stress_date: String::new(),
            stress_updated_at: None,
            attendance: Attendance::default(),
            expedition: None,
            today_cronos_stress: 0,
            penalties: [DungeonPenaltyRecord::default(); 2],
            depot_extend_expires: Vec::new(),
            depot_extend_remain: vec![0, 0],
            dun_enter_day: String::new(),
            daily_dun_enter_counts: BTreeMap::new(),
            daily_dun_clear_counts: BTreeMap::new(),
            citadel_week: String::new(),
            citadel_last_day: String::new(),
            dual_skill_index: 0,
            dual_skill_expire: 0,
            dual_skill_sets: BTreeMap::new(),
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
            mark_active: false,
            mark_base_count: 0,
            mark_bonus_count: 0,
            guild_grade: 0,
            greeting: String::new(),
            guild_memo: String::new(),
            guild_name: String::new(),
            guild_greeting: String::new(),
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
                    sell_enabled: false,
                },
                BagRecord {
                    bag_id: 3,
                    code: "Ibaga0004".to_owned(),
                    slot: 0,
                    b28: 0,
                    capacity: 5,
                    name: String::new(),
                    sell_enabled: false,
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
            pets: Vec::new(),
            tamed_monsters: Vec::new(),
            achievements: BTreeMap::new(),
            selected_title: 0,
            achieve_divisions: BTreeMap::new(),
            achieve_best: BTreeMap::new(),
            skill_speeches: BTreeMap::new(),
            locked_skills: Vec::new(),
            skill_show_cooltime: Vec::new(),
            depot_gold: 0,
            share_depot_expire: 0,
            personal_store_expire_at: None,
            monster_card_deck: Vec::new(),
            pet_cash_food_uid: None,
            pet_depot_extend: vec![0; 4],
            pet_depot_extend_expires: BTreeMap::new(),
            league_stat_exp: 0,
            pvp_points: 0,
            league_points: 0,
            arena_exp: 0,
            arena_level: 0,
            gm_hidden: false,
            guild_skills: BTreeMap::new(),
            league_arena: LeagueArenaRecord::default(),
            fishing_licenses: BTreeMap::new(),
            play_options: Vec::new(),
            beauty_style_slots: Vec::new(),
            sale_by_bulk_options: BTreeMap::new(),
            sale_by_bulk_custom: Vec::new(),
            league_season_stat: BTreeMap::new(),
            guild_points: 0,
            teach_novice: false,
            teach_request: false,
        }
    }

    pub fn alloc_item_uid(&mut self) -> i64 {
        let uid = self.next_item_uid.max(100);
        self.next_item_uid = uid + 1;
        uid
    }
}
