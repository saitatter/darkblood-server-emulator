// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/character.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Character records.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::messages::inventory::DyeBlock;

/// jInfo, 0x4A raw bytes read. A client routine copies it to the player
/// (+0x260..): +0x04 EXP, +0x10 level, +0x12 - +0x1A = current PvP points (+0x268).
/// JAppPageArenaResult::AdjustResult logs the field names.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaGradeInfo {
    // +0x00 m_nTotalPvPExp, a client routine
    pub total_pvp_exp: u32,
    pub exp: u32,
    pub level: i16,
    pub pvp_point_total: i64,
    pub pvp_point_used: i64,
    // +0x22 m_nWinCount
    pub win_count: u32,
    // +0x26 m_nLoseCount
    pub lose_count: u32,
    // +0x2A m_nDrawCount
    pub draw_count: u32,
    // +0x2E m_nWinStreak
    pub win_streak: u32,
    // +0x36 m_nRank, a client routine
    pub rank: i64,
}

impl Default for ArenaGradeInfo {
    fn default() -> Self {
        Self {
            total_pvp_exp: 0,
            exp: 0,
            level: 0,
            pvp_point_total: 0,
            pvp_point_used: 0,
            win_count: 0,
            lose_count: 0,
            draw_count: 0,
            win_streak: 0,
            rank: 0,
        }
    }
}

impl ArenaGradeInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.total_pvp_exp);
        w.write_u32(self.exp);
        w.write_bytes(&[0u8; 8]);
        w.write_i16(self.level);
        w.write_i64(self.pvp_point_total);
        w.write_i64(self.pvp_point_used);
        w.write_u32(self.win_count);
        w.write_u32(self.lose_count);
        w.write_u32(self.draw_count);
        w.write_u32(self.win_streak);
        w.write_bytes(&[0u8; 4]);
        w.write_i64(self.rank);
        w.write_bytes(&[0u8; 12]);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.total_pvp_exp = r.read_u32()?;
        out.exp = r.read_u32()?;
        let _ = r.read_array::<8>()?;
        out.level = r.read_i16()?;
        out.pvp_point_total = r.read_i64()?;
        out.pvp_point_used = r.read_i64()?;
        out.win_count = r.read_u32()?;
        out.lose_count = r.read_u32()?;
        out.draw_count = r.read_u32()?;
        out.win_streak = r.read_u32()?;
        let _ = r.read_array::<4>()?;
        out.rank = r.read_i64()?;
        let _ = r.read_array::<12>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Character select entry, reader.
#[derive(Debug, Clone, PartialEq)]
pub struct LobbyCharacterEntry {
    // up to 5 slider values
    pub body_sliders: Vec<u8>,
    pub char_id: u64,
    pub level: u8,
    pub char_class: u8,
    pub name: String,
    pub face: u32,
    pub hair: u32,
    // cosmetic parameter (+0x2E)
    pub u2e: u32,
    pub join_layer_net_id: u64,
    // +0x49 block, meaning unknown
    pub s49_a: u16,
    pub s49_b: u32,
    pub s49_c: u32,
    // +0x53 block, meaning unknown
    pub s53_a: u16,
    pub s53_b: u32,
    pub s53_c: u32,
    // +0x5D: "Deleted in %s" (UI_1531)
    pub pending_delete: bool,
    // +0x5E
    pub delete_seconds_left: u32,
    // +0x3F (-1 = none)
    pub guild_uid: i64,
    // +0x47; 4 = master (delete check)
    pub guild_grade: u16,
    // +0x62: shown as (rate - 1.0) when bonus > 0
    pub bonus_rate: f32,
    // +0x66
    pub bonus: i64,
    // meaning unknown
    pub u6e: u32,
    // meaning unknown
    pub b72: bool,
    // meaning unknown
    pub b73: bool,
    pub blocked: bool,
}

impl Default for LobbyCharacterEntry {
    fn default() -> Self {
        Self {
            body_sliders: Vec::new(),
            char_id: 0,
            level: 0,
            char_class: 0,
            name: String::new(),
            face: 0,
            hair: 0,
            u2e: 0,
            join_layer_net_id: 0,
            s49_a: 0,
            s49_b: 0,
            s49_c: 0,
            s53_a: 0,
            s53_b: 0,
            s53_c: 0,
            pending_delete: false,
            delete_seconds_left: 0,
            guild_uid: -1,
            guild_grade: 0,
            bonus_rate: 0.0,
            bonus: 0,
            u6e: 0,
            b72: false,
            b73: false,
            blocked: false,
        }
    }
}

impl LobbyCharacterEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_varuint(self.body_sliders.len() as u32);
        for item in &self.body_sliders {
            w.write_u8(*item);
        }
        w.write_u64(self.char_id);
        w.write_u8(self.level);
        w.write_u8(self.char_class);
        w.write_wstring(&self.name);
        w.write_u32(self.face);
        w.write_u32(self.hair);
        w.write_u32(self.u2e);
        w.write_u64(self.join_layer_net_id);
        w.write_u16(self.s49_a);
        w.write_u32(self.s49_b);
        w.write_u32(self.s49_c);
        w.write_u16(self.s53_a);
        w.write_u32(self.s53_b);
        w.write_u32(self.s53_c);
        w.write_bool(self.pending_delete);
        w.write_u32(self.delete_seconds_left);
        w.write_i64(self.guild_uid);
        w.write_u16(self.guild_grade);
        w.write_f32(self.bonus_rate);
        w.write_i64(self.bonus);
        w.write_u32(self.u6e);
        w.write_bool(self.b72);
        w.write_bool(self.b73);
        w.write_bool(self.blocked);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.body_sliders = r.read_vector(|r| Ok(r.read_u8()?))?;
        out.char_id = r.read_u64()?;
        out.level = r.read_u8()?;
        out.char_class = r.read_u8()?;
        out.name = r.read_wstring()?;
        out.face = r.read_u32()?;
        out.hair = r.read_u32()?;
        out.u2e = r.read_u32()?;
        out.join_layer_net_id = r.read_u64()?;
        out.s49_a = r.read_u16()?;
        out.s49_b = r.read_u32()?;
        out.s49_c = r.read_u32()?;
        out.s53_a = r.read_u16()?;
        out.s53_b = r.read_u32()?;
        out.s53_c = r.read_u32()?;
        out.pending_delete = r.read_bool()?;
        out.delete_seconds_left = r.read_u32()?;
        out.guild_uid = r.read_i64()?;
        out.guild_grade = r.read_u16()?;
        out.bonus_rate = r.read_f32()?;
        out.bonus = r.read_i64()?;
        out.u6e = r.read_u32()?;
        out.b72 = r.read_bool()?;
        out.b73 = r.read_bool()?;
        out.blocked = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Character details, reader (2007 SelectCharacterAck, 5096, 2058).
/// A client routine copies them into the player object.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterWorldDetails {
    // A client routine
    pub body_sliders: Vec<u8>,
    // A client routine, max 2; both carry SP (player +0x8C)
    pub sp_values: Vec<u32>,
    pub name: String,
    // +0x1C -> player UID (+0x10)
    pub char_id: u64,
    // +0x24 -> player +0x210 (-1 = none; founding check)
    pub guild_uid: i64,
    // +0x2C, the character id as before
    pub char_id_2c: u64,
    pub char_class: u8,
    // +0x35
    pub face: u32,
    // +0x39
    pub hair: u32,
    // +0x3D cosmetic parameter
    pub u2e: u32,
    pub level: u8,
    // +0x41 -> player +0x78
    pub exp: u32,
    // +0x45 -> player +0x70
    pub gold: u64,
    // +0x4D
    pub total_ap: u32,
    // +0x7C
    pub stress: i16,
    // +0x7E
    pub stress_week: i16,
    // +0x80
    pub stress_pcb: i16,
    // +0x82 -> player +0x32C daily post send count
    pub daily_post_send_count: i16,
    // A client routine GameOption block, copied
    pub play_option: [u8; 24],
    // +0x5F -> player +0xF0 (CanEnter)
    pub join_layer_net_id: u64,
    // +0x9C -> player +0x80: 0 = tutorial
    pub tutorial_cleared: bool,
    // +0x59 -> player +0x7C
    pub rebirth_coins: u16,
    // +0x5B -> player +0x7E
    pub daily_rebirth_recv: u16,
    // +0xA2 -> player +0x2EA (JDictDunPenalty type 1)
    pub dun_leave_penalty_count: u16,
    // +0xA4 -> player +0x2E8 (JDictDunPenalty type 0)
    pub dun_wipeout_penalty_count: u16,
    // +0xA6 -> a client routine -> player +0x2EB
    pub dun_leave_penalty_remain_sec: i32,
    // +0xAA -> a client routine -> player +0x2E9
    pub dun_wipeout_penalty_remain_sec: i32,
    // +0xAE -> user_mgr +0xB0 (same consumer as 2301)
    pub dun_bonus_exp_rate: f32,
    // +0xB2 -> a client routine (same consumer as 2301)
    pub dun_bonus_exp_remain_sec: u64,
    // +0xBA -> player +0x110 (same 8 bonus stats as 2110 IncreasingStatusNot)
    pub bonus_stat_0: i16,
    // +0xBC -> player +0x112
    pub bonus_stat_1: i16,
    // +0xBE -> player +0x114
    pub bonus_stat_2: i16,
    // +0xC0 -> player +0x116
    pub bonus_stat_3: i16,
    // +0xC2 -> player +0x118
    pub bonus_stat_4: i16,
    // +0xC4 -> player +0x11C (float)
    pub bonus_stat_5: i16,
    // +0xC6 -> player +0x124 (float)
    pub bonus_stat_6: i16,
    // +0xC8 -> player +0x120 (float)
    pub bonus_stat_7: i16,
    // +0x67 (alpha 0 = undyed)
    pub hair_dye: DyeBlock,
    // +0x71
    pub skin_dye: DyeBlock,
    // +0xCB -> a client routine (74 bytes) -> a client routine
    pub arena_grade: ArenaGradeInfo,
    // +0x139 (-> JGuideManager)
    pub guide_donelist: Vec<u32>,
    // +0x149 (-> JGuideManager)
    pub guide_waitlist: Vec<u32>,
    // +0x169 (4 bytes -> player +0x328, same as 2391)
    pub roulette_points: f32,
    // +0x18A -> skill_mgr +0x18
    pub dual_skill_index: u16,
    // +0x194 -> a client routine
    pub dual_skill_remain_sec: u64,
    // +0x1A4 -> a client routine (as in 2623)
    pub cash_paint_remain_sec: i64,
    // +0x1AC -> player +0x134 (nMainSpiritStoneItemID, same as 2582)
    pub main_spirit_stone_item_id: u32,
    // +0x1B0 (-> AppPage(0x93) -> player +0x358)
    pub monster_card_deck: Vec<u64>,
    // +0x1C0 bActiveMark
    pub active_mark: bool,
    // +0x1C1 sBaseCnt (open Type 1 slots - 2)
    pub mark_base_count: u16,
    // +0x1C3 sBonusCnt
    pub mark_bonus_count: u16,
    // +0x1C5, party UI a client routine treats values below 1.0 as a reduction
    pub stress_revenue_factor: f32,
    // +0x1CF, logged as "인사말: " ("Greeting: ")
    pub greeting: String,
}

impl Default for CharacterWorldDetails {
    fn default() -> Self {
        Self {
            body_sliders: Vec::new(),
            sp_values: Vec::new(),
            name: String::new(),
            char_id: 0,
            guild_uid: -1,
            char_id_2c: 0,
            char_class: 0,
            face: 0,
            hair: 0,
            u2e: 0,
            level: 0,
            exp: 0,
            gold: 0,
            total_ap: 0,
            stress: 0,
            stress_week: 0,
            stress_pcb: 0,
            daily_post_send_count: 0,
            play_option: [0u8; 24],
            join_layer_net_id: 0,
            tutorial_cleared: false,
            rebirth_coins: 0,
            daily_rebirth_recv: 0,
            dun_leave_penalty_count: 0,
            dun_wipeout_penalty_count: 0,
            dun_leave_penalty_remain_sec: -1,
            dun_wipeout_penalty_remain_sec: -1,
            dun_bonus_exp_rate: 0.0,
            dun_bonus_exp_remain_sec: 0,
            bonus_stat_0: 0,
            bonus_stat_1: 0,
            bonus_stat_2: 0,
            bonus_stat_3: 0,
            bonus_stat_4: 0,
            bonus_stat_5: 0,
            bonus_stat_6: 0,
            bonus_stat_7: 0,
            hair_dye: DyeBlock { part: 0, color: 0, effect: 0 },
            skin_dye: DyeBlock { part: 0, color: 0, effect: 0 },
            arena_grade: ArenaGradeInfo::default(),
            guide_donelist: Vec::new(),
            guide_waitlist: Vec::new(),
            roulette_points: 0.0,
            dual_skill_index: 0,
            dual_skill_remain_sec: 0,
            cash_paint_remain_sec: 0,
            main_spirit_stone_item_id: 0,
            monster_card_deck: Vec::new(),
            active_mark: false,
            mark_base_count: 0,
            mark_bonus_count: 0,
            stress_revenue_factor: 1.0,
            greeting: String::new(),
        }
    }
}

impl CharacterWorldDetails {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_varuint(self.body_sliders.len() as u32);
        for item in &self.body_sliders {
            w.write_u8(*item);
        }
        w.write_varuint(self.sp_values.len() as u32);
        for item in &self.sp_values {
            w.write_u32(*item);
        }
        w.write_wstring(&self.name);
        w.write_u64(self.char_id);
        w.write_i64(self.guild_uid);
        w.write_u64(self.char_id_2c);
        w.write_u8(self.char_class);
        w.write_u32(self.face);
        w.write_u32(self.hair);
        w.write_u32(self.u2e);
        w.write_u8(self.level);
        w.write_u32(self.exp);
        w.write_u64(self.gold);
        w.write_u32(self.total_ap);
        w.write_i16(self.stress);
        w.write_i16(self.stress_week);
        w.write_i16(self.stress_pcb);
        w.write_i16(self.daily_post_send_count);
        w.write_bytes(&self.play_option);
        w.write_u64(self.join_layer_net_id);
        w.write_bool(self.tutorial_cleared);
        w.write_u16(self.rebirth_coins);
        w.write_u16(self.daily_rebirth_recv);
        w.write_u16(self.dun_leave_penalty_count);
        w.write_u16(self.dun_wipeout_penalty_count);
        w.write_i32(self.dun_leave_penalty_remain_sec);
        w.write_i32(self.dun_wipeout_penalty_remain_sec);
        w.write_f32(self.dun_bonus_exp_rate);
        w.write_u64(self.dun_bonus_exp_remain_sec);
        w.write_i16(self.bonus_stat_0);
        w.write_i16(self.bonus_stat_1);
        w.write_i16(self.bonus_stat_2);
        w.write_i16(self.bonus_stat_3);
        w.write_i16(self.bonus_stat_4);
        w.write_i16(self.bonus_stat_5);
        w.write_i16(self.bonus_stat_6);
        w.write_i16(self.bonus_stat_7);
        self.hair_dye.encode(w);
        self.skin_dye.encode(w);
        w.write_bool(false);
        self.arena_grade.encode(w);
        w.write_u32(0);
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.guide_donelist.len() as u32);
        for item in &self.guide_donelist {
            w.write_u32(*item);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.guide_waitlist.len() as u32);
        for item in &self.guide_waitlist {
            w.write_u32(*item);
        }
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_f32(self.roulette_points);
        w.write_u16(0);
        w.write_bool(false);
        w.write_u16(0);
        w.write_u16(0);
        w.write_empty_container(Some(crate::jser::TAG_MAP));
        w.write_empty_container(Some(crate::jser::TAG_MAP));
        w.write_u16(self.dual_skill_index);
        w.write_u64(0);
        w.write_u64(self.dual_skill_remain_sec);
        w.write_u64(0);
        w.write_i64(self.cash_paint_remain_sec);
        w.write_u32(self.main_spirit_stone_item_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.monster_card_deck.len() as u32);
        for item in &self.monster_card_deck {
            w.write_u64(*item);
        }
        w.write_bool(self.active_mark);
        w.write_u16(self.mark_base_count);
        w.write_u16(self.mark_bonus_count);
        w.write_f32(self.stress_revenue_factor);
        w.write_bool(false);
        w.write_u8(0);
        w.write_u16(0);
        w.write_bool(false);
        w.write_bool(false);
        w.write_wstring(&self.greeting);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.body_sliders = r.read_vector(|r| Ok(r.read_u8()?))?;
        out.sp_values = r.read_vector(|r| Ok(r.read_u32()?))?;
        out.name = r.read_wstring()?;
        out.char_id = r.read_u64()?;
        out.guild_uid = r.read_i64()?;
        out.char_id_2c = r.read_u64()?;
        out.char_class = r.read_u8()?;
        out.face = r.read_u32()?;
        out.hair = r.read_u32()?;
        out.u2e = r.read_u32()?;
        out.level = r.read_u8()?;
        out.exp = r.read_u32()?;
        out.gold = r.read_u64()?;
        out.total_ap = r.read_u32()?;
        out.stress = r.read_i16()?;
        out.stress_week = r.read_i16()?;
        out.stress_pcb = r.read_i16()?;
        out.daily_post_send_count = r.read_i16()?;
        out.play_option = r.read_array::<24>()?;
        out.join_layer_net_id = r.read_u64()?;
        out.tutorial_cleared = r.read_bool()?;
        out.rebirth_coins = r.read_u16()?;
        out.daily_rebirth_recv = r.read_u16()?;
        out.dun_leave_penalty_count = r.read_u16()?;
        out.dun_wipeout_penalty_count = r.read_u16()?;
        out.dun_leave_penalty_remain_sec = r.read_i32()?;
        out.dun_wipeout_penalty_remain_sec = r.read_i32()?;
        out.dun_bonus_exp_rate = r.read_f32()?;
        out.dun_bonus_exp_remain_sec = r.read_u64()?;
        out.bonus_stat_0 = r.read_i16()?;
        out.bonus_stat_1 = r.read_i16()?;
        out.bonus_stat_2 = r.read_i16()?;
        out.bonus_stat_3 = r.read_i16()?;
        out.bonus_stat_4 = r.read_i16()?;
        out.bonus_stat_5 = r.read_i16()?;
        out.bonus_stat_6 = r.read_i16()?;
        out.bonus_stat_7 = r.read_i16()?;
        out.hair_dye = DyeBlock::decode(r)?;
        out.skin_dye = DyeBlock::decode(r)?;
        let _ = r.read_bool()?;
        out.arena_grade = ArenaGradeInfo::decode(r)?;
        let _ = r.read_u32()?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        out.guide_donelist = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.guide_waitlist = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        out.roulette_points = r.read_f32()?;
        let _ = r.read_u16()?;
        let _ = r.read_bool()?;
        let _ = r.read_u16()?;
        let _ = r.read_u16()?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_MAP))?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_MAP))?;
        out.dual_skill_index = r.read_u16()?;
        let _ = r.read_u64()?;
        out.dual_skill_remain_sec = r.read_u64()?;
        let _ = r.read_u64()?;
        out.cash_paint_remain_sec = r.read_i64()?;
        out.main_spirit_stone_item_id = r.read_u32()?;
        out.monster_card_deck = r.read_tagged_vector(|r| Ok(r.read_u64()?))?;
        out.active_mark = r.read_bool()?;
        out.mark_base_count = r.read_u16()?;
        out.mark_bonus_count = r.read_u16()?;
        out.stress_revenue_factor = r.read_f32()?;
        let _ = r.read_bool()?;
        let _ = r.read_u8()?;
        let _ = r.read_u16()?;
        let _ = r.read_bool()?;
        let _ = r.read_bool()?;
        out.greeting = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

