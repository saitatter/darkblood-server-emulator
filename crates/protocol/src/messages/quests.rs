// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/quests.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Quests domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::messages::inventory::AddedItemNotice;
use crate::messages::inventory::ItemDropEntry;
use crate::messages::skills::LearnedSkill;
use crate::types::Item;

/// Element of 2075. Its 0x1E check consumes no byte.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestObjective {
    // jhash, e.g. jhash('Q0882S01')
    pub quest_id: u32,
    // 0-based
    pub objective_index: i32,
    // current progress / kill count
    pub count: i32,
}

impl Default for QuestObjective {
    fn default() -> Self {
        Self {
            quest_id: 0,
            objective_index: 0,
            count: 0,
        }
    }
}

impl QuestObjective {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.quest_id);
        w.write_i32(self.objective_index);
        w.write_i32(self.count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.quest_id = r.read_u32()?;
        out.objective_index = r.read_i32()?;
        out.count = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// 18-byte jInfo block (raw copy) shared by 2074, 2077, 2079, 2081, 2091.
/// action_type: 1/2 = quest action (2 = class change), 3 = skill update.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestSpecialInfo {
    pub action_type: i32,
    pub skill_1_index: u16,
    pub skill_1_value: i32,
    pub skill_2_index: i32,
    pub skill_2_value: i32,
}

impl Default for QuestSpecialInfo {
    fn default() -> Self {
        Self {
            action_type: -1,
            skill_1_index: 0xFFFF,
            skill_1_value: -1,
            skill_2_index: -1,
            skill_2_value: -1,
        }
    }
}

impl QuestSpecialInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.action_type);
        w.write_u16(self.skill_1_index);
        w.write_i32(self.skill_1_value);
        w.write_i32(self.skill_2_index);
        w.write_i32(self.skill_2_value);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.action_type = r.read_i32()?;
        out.skill_1_index = r.read_u16()?;
        out.skill_1_value = r.read_i32()?;
        out.skill_2_index = r.read_i32()?;
        out.skill_2_value = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Reader, shared by 2178 (ActKairoAck) and 2497 (NpcMakingKairoAck).
#[derive(Debug, Clone, PartialEq)]
pub struct KairoResult {
    // DictKairo key
    pub kairo_id: String,
    // +0x1C: 2178 then sets +0x1E as the Kairo's ProficiencyType value
    pub proficiency_changed: bool,
    // +0x1D: gathering only, effect + UI_2830 "Your Collection Jackpot has been triggered."
    pub jackpot: bool,
    // +0x1E: new proficiency value (applied when +0x1C is set)
    pub proficiency: f32,
    // +0x22 (12-byte item notices)
    pub notices: Vec<AddedItemNotice>,
    // +0x32 (inventory delta)
    pub items: Vec<Item>,
}

impl Default for KairoResult {
    fn default() -> Self {
        Self {
            kairo_id: String::new(),
            proficiency_changed: false,
            jackpot: false,
            proficiency: 0.0,
            notices: Vec::new(),
            items: Vec::new(),
        }
    }
}

impl KairoResult {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.kairo_id);
        w.write_bool(self.proficiency_changed);
        w.write_bool(self.jackpot);
        w.write_f32(self.proficiency);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.notices.len() as u32);
        for item in &self.notices {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.kairo_id = r.read_wstring()?;
        out.proficiency_changed = r.read_bool()?;
        out.jackpot = r.read_bool()?;
        out.proficiency = r.read_f32()?;
        out.notices = r.read_tagged_vector(|r| Ok(AddedItemNotice::decode(r)?))?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2073: `eEGS_QUEST_START_REQ`.
/// Observed body: J-wstring tag (timestamp), then u32 quest id (jhash), then for
/// promotion trial quests (PromotionLv 1) an 18-byte QuestStartSpecial.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestStartReq {
    pub tag: String,
    pub quest_id: u32,
    // QuestStartSpecial when 18+ bytes, else empty
    pub special: Vec<u8>,
}

impl Default for QuestStartReq {
    fn default() -> Self {
        Self {
            tag: String::new(),
            quest_id: 0,
            special: Vec::new(),
        }
    }
}

impl QuestStartReq {
    pub const OPCODE: u32 = 2073;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_START_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.tag);
        w.write_u32(self.quest_id);
        w.write_bytes(&self.special);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.tag = r.read_wstring()?;
        out.quest_id = r.read_u32()?;
        out.special = r.read_rest().to_vec();
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestStartReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// QuestSpecialInfo tail of 2073: the chosen target class and the jhashes of the
/// two temp skills.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestStartSpecial {
    pub action_type: i32,
    pub target_class: u16,
    pub skill_1: u32,
    pub skill_2: u32,
    pub quest_id: u32,
}

impl Default for QuestStartSpecial {
    fn default() -> Self {
        Self {
            action_type: 0,
            target_class: 65535,
            skill_1: 0,
            skill_2: 0,
            quest_id: 0,
        }
    }
}

impl QuestStartSpecial {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.action_type);
        w.write_u16(self.target_class);
        w.write_u32(self.skill_1);
        w.write_u32(self.skill_2);
        w.write_u32(self.quest_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.action_type = r.read_i32()?;
        out.target_class = r.read_u16()?;
        out.skill_1 = r.read_u32()?;
        out.skill_2 = r.read_u32()?;
        out.quest_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2074: `eEGS_QUEST_START_ACK`.
/// JAppPageTalkBox, case. Field names from the read-failure
/// message "iQuestID >> iQuestUID >> jInfo >> vecItem". The quest UID is a local
/// counter. jInfo is 18 raw bytes, sent as the client's defaults.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestStartAck {
    pub result: u32,
    // jhash of the quest key, e.g. 'Q0001S01'
    pub quest_id: u32,
    pub quest_uid: i64,
    pub info: QuestSpecialInfo,
    // vecItem
    pub items: Vec<Item>,
}

impl Default for QuestStartAck {
    fn default() -> Self {
        Self {
            result: 0,
            quest_id: 0,
            quest_uid: 1,
            info: QuestSpecialInfo::default(),
            items: Vec::new(),
        }
    }
}

impl QuestStartAck {
    pub const OPCODE: u32 = 2074;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_START_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u32(self.quest_id);
        w.write_i64(self.quest_uid);
        self.info.encode(w);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.quest_id = r.read_u32()?;
        out.quest_uid = r.read_i64()?;
        out.info = QuestSpecialInfo::decode(r)?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestStartAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2075: `eEGS_QUEST_UPDATE_NOT`.
/// JAppPageQuestDlg::On_eEGS_QUEST_UPDATE_NOT.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestUpdateNot {
    pub updates: Vec<QuestObjective>,
}

impl Default for QuestUpdateNot {
    fn default() -> Self {
        Self {
            updates: Vec::new(),
        }
    }
}

impl QuestUpdateNot {
    pub const OPCODE: u32 = 2075;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_UPDATE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.updates.len() as u32);
        for item in &self.updates {
            item.encode(w);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.updates = r.read_tagged_vector(|r| Ok(QuestObjective::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestUpdateNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2410: `eEGS_QUEST_HISTORY_REFRESH_NOT`.
/// Handler; names from "setQuestHistory >> bWeekly".
#[derive(Debug, Clone, PartialEq)]
pub struct QuestHistoryNot {
    // jhash of 'Q....S..'
    pub quest_ids: Vec<u32>,
    pub weekly: bool,
}

impl Default for QuestHistoryNot {
    fn default() -> Self {
        Self {
            quest_ids: Vec::new(),
            weekly: false,
        }
    }
}

impl QuestHistoryNot {
    pub const OPCODE: u32 = 2410;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_HISTORY_REFRESH_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.quest_ids.len() as u32);
        for item in &self.quest_ids {
            w.write_u32(*item);
        }
        w.write_bool(self.weekly);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.quest_ids = r.read_tagged_set(|r| Ok(r.read_u32()?))?;
        out.weekly = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestHistoryNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2076: `eEGS_QUEST_COMPLETE_REQ`.
/// Observed body: J-wstring tag, u32 quest id, i32 selected reward index (-1 = none).
#[derive(Debug, Clone, PartialEq)]
pub struct QuestCompleteReq {
    pub tag: String,
    pub quest_id: u32,
    pub select_index: i32,
}

impl Default for QuestCompleteReq {
    fn default() -> Self {
        Self {
            tag: String::new(),
            quest_id: 0,
            select_index: -1,
        }
    }
}

impl QuestCompleteReq {
    pub const OPCODE: u32 = 2076;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_COMPLETE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.tag);
        w.write_u32(self.quest_id);
        w.write_i32(self.select_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.tag = r.read_wstring()?;
        out.quest_id = r.read_u32()?;
        out.select_index = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestCompleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2077: `eEGS_QUEST_COMPLETE_ACK`.
/// JAppPageTalkBox, case; implicit struct jAck (reader
/// A client routine). The consumer never writes the player's EXP; the server
/// persists it and the client sees it at the next selection.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestCompleteAck {
    pub result: u32,
    // +0x00, a client routine lookup
    pub quest_id: u32,
    // +0x04 index for a client routine (-1 skips its table; 0 observed safe)
    pub select_index: i32,
    // +0x08 jInfo (2 = class change)
    pub info: QuestSpecialInfo,
    // +0x1E new gold total, diff with player +0x70 is announced
    pub total: i64,
    // +0x26 -> inventory insert a client routine
    pub items: Vec<Item>,
    // +0x36, granted/updated skills
    pub skills: std::collections::BTreeMap<u16, LearnedSkill>,
    // +0x42 reward EXP (floating number type 0xC)
    pub exp: i32,
    // +0x46 reward GP (floating number type 0xE)
    pub gp: i32,
}

impl Default for QuestCompleteAck {
    fn default() -> Self {
        Self {
            result: 0,
            quest_id: 0,
            select_index: 0,
            info: QuestSpecialInfo::default(),
            total: 0,
            items: Vec::new(),
            skills: std::collections::BTreeMap::new(),
            exp: 0,
            gp: 0,
        }
    }
}

impl QuestCompleteAck {
    pub const OPCODE: u32 = 2077;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_COMPLETE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u32(self.quest_id);
        w.write_i32(self.select_index);
        self.info.encode(w);
        w.write_i32(0);
        w.write_i64(self.total);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.skills.len() as u32);
        for (k, v) in &self.skills {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u16(*k);
            v.encode(w);
        }
        w.write_i32(self.exp);
        w.write_i32(self.gp);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.quest_id = r.read_u32()?;
        out.select_index = r.read_i32()?;
        out.info = QuestSpecialInfo::decode(r)?;
        let _ = r.read_i32()?;
        out.total = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.skills = r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?;
        out.exp = r.read_i32()?;
        out.gp = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestCompleteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2346: `eEGS_TUTORIAL_QUEST_START_REQ`.
/// Sender: J-wstring tag + u32 quest id.
#[derive(Debug, Clone, PartialEq)]
pub struct TutorialQuestStartReq {
    pub tag: String,
    pub quest_id: u32,
}

impl Default for TutorialQuestStartReq {
    fn default() -> Self {
        Self {
            tag: String::new(),
            quest_id: 0,
        }
    }
}

impl TutorialQuestStartReq {
    pub const OPCODE: u32 = 2346;
    pub const CLIENT_NAME: &'static str = "eEGS_TUTORIAL_QUEST_START_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.tag);
        w.write_u32(self.quest_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.tag = r.read_wstring()?;
        out.quest_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TutorialQuestStartReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2347: `eEGS_TUTORIAL_QUEST_START_ACK`.
/// Reader.
#[derive(Debug, Clone, PartialEq)]
pub struct TutorialQuestStartAck {
    pub result: u32,
}

impl Default for TutorialQuestStartAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl TutorialQuestStartAck {
    pub const OPCODE: u32 = 2347;
    pub const CLIENT_NAME: &'static str = "eEGS_TUTORIAL_QUEST_START_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TutorialQuestStartAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2353: `eEGS_TUTORIAL_MONSTER_DEAD_NOT`.
/// Sender: u32 monster template hash.
#[derive(Debug, Clone, PartialEq)]
pub struct TutorialMonsterDeadNot {
    pub header: u32,
    pub monster_hash: u32,
}

impl Default for TutorialMonsterDeadNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            monster_hash: 0,
        }
    }
}

impl TutorialMonsterDeadNot {
    pub const OPCODE: u32 = 2353;
    pub const CLIENT_NAME: &'static str = "eEGS_TUTORIAL_MONSTER_DEAD_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.monster_hash);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.monster_hash = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TutorialMonsterDeadNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2078: `eEGS_QUEST_GIVEUP_REQ`.
/// Observed body: J-wstring then u32 quest id (jhash), same shape as 2073. No header.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestGiveupReq {
    // e.g. "2015-02-23 15:42:11, "
    pub timestamp: String,
    pub quest_id: u32,
}

impl Default for QuestGiveupReq {
    fn default() -> Self {
        Self {
            timestamp: String::new(),
            quest_id: 0,
        }
    }
}

impl QuestGiveupReq {
    pub const OPCODE: u32 = 2078;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_GIVEUP_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.timestamp);
        w.write_u32(self.quest_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.timestamp = r.read_wstring()?;
        out.quest_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestGiveupReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2079: `eEGS_QUEST_GIVEUP_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestGiveupAck {
    pub result: i32,
    pub quest_ids: Vec<u32>,
    pub info: QuestSpecialInfo,
    pub removed_quest_ids: Vec<u32>,
    pub items: Vec<Item>,
}

impl Default for QuestGiveupAck {
    fn default() -> Self {
        Self {
            result: 0,
            quest_ids: Vec::new(),
            info: QuestSpecialInfo::default(),
            removed_quest_ids: Vec::new(),
            items: Vec::new(),
        }
    }
}

impl QuestGiveupAck {
    pub const OPCODE: u32 = 2079;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_GIVEUP_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.quest_ids.len() as u32);
        for item in &self.quest_ids {
            w.write_u32(*item);
        }
        self.info.encode(w);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.removed_quest_ids.len() as u32);
        for item in &self.removed_quest_ids {
            w.write_u32(*item);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.quest_ids = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.info = QuestSpecialInfo::decode(r)?;
        out.removed_quest_ids = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestGiveupAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2080: `eEGS_QUEST_FAIL_REQ`.
/// Shares the 2078 shape.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestFailReq {
    pub timestamp: String,
    pub quest_id: u32,
}

impl Default for QuestFailReq {
    fn default() -> Self {
        Self {
            timestamp: String::new(),
            quest_id: 0,
        }
    }
}

impl QuestFailReq {
    pub const OPCODE: u32 = 2080;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_FAIL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.timestamp);
        w.write_u32(self.quest_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.timestamp = r.read_wstring()?;
        out.quest_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestFailReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2081: `eEGS_QUEST_FAIL_ACK`.
/// Handler (shared with 2079, reader).
#[derive(Debug, Clone, PartialEq)]
pub struct QuestFailAck {
    pub result: i32,
    pub quest_ids: Vec<u32>,
    pub info: QuestSpecialInfo,
    pub removed_quest_ids: Vec<u32>,
    pub items: Vec<Item>,
}

impl Default for QuestFailAck {
    fn default() -> Self {
        Self {
            result: 0,
            quest_ids: Vec::new(),
            info: QuestSpecialInfo::default(),
            removed_quest_ids: Vec::new(),
            items: Vec::new(),
        }
    }
}

impl QuestFailAck {
    pub const OPCODE: u32 = 2081;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_FAIL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.quest_ids.len() as u32);
        for item in &self.quest_ids {
            w.write_u32(*item);
        }
        self.info.encode(w);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.removed_quest_ids.len() as u32);
        for item in &self.removed_quest_ids {
            w.write_u32(*item);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.quest_ids = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.info = QuestSpecialInfo::decode(r)?;
        out.removed_quest_ids = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestFailAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2090: `eEGS_QUEST_DISCARD_REQ`.
/// Shares the 2078 shape.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestDiscardReq {
    pub timestamp: String,
    pub quest_id: u32,
}

impl Default for QuestDiscardReq {
    fn default() -> Self {
        Self {
            timestamp: String::new(),
            quest_id: 0,
        }
    }
}

impl QuestDiscardReq {
    pub const OPCODE: u32 = 2090;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_DISCARD_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.timestamp);
        w.write_u32(self.quest_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.timestamp = r.read_wstring()?;
        out.quest_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestDiscardReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2091: `eEGS_QUEST_DISCARD_ACK`.
/// Handler (case 0x82B, shared with 2079/2081, reader).
#[derive(Debug, Clone, PartialEq)]
pub struct QuestDiscardAck {
    pub result: i32,
    pub quest_ids: Vec<u32>,
    pub info: QuestSpecialInfo,
    pub removed_quest_ids: Vec<u32>,
    pub items: Vec<Item>,
}

impl Default for QuestDiscardAck {
    fn default() -> Self {
        Self {
            result: 0,
            quest_ids: Vec::new(),
            info: QuestSpecialInfo::default(),
            removed_quest_ids: Vec::new(),
            items: Vec::new(),
        }
    }
}

impl QuestDiscardAck {
    pub const OPCODE: u32 = 2091;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_DISCARD_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.quest_ids.len() as u32);
        for item in &self.quest_ids {
            w.write_u32(*item);
        }
        self.info.encode(w);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.removed_quest_ids.len() as u32);
        for item in &self.removed_quest_ids {
            w.write_u32(*item);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.quest_ids = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.info = QuestSpecialInfo::decode(r)?;
        out.removed_quest_ids = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestDiscardAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2098: `eEGS_QUEST_ALIMI_CHANGE_NOT`.
/// Sender (quest_id, tracked).
/// Fire-and-forget: persists quest tracker (Alimi) checkbox state.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestAlimiChangeNot {
    pub header: u32,
    pub quest_id: u32,
    pub tracked: bool,
}

impl Default for QuestAlimiChangeNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            quest_id: 0,
            tracked: false,
        }
    }
}

impl QuestAlimiChangeNot {
    pub const OPCODE: u32 = 2098;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_ALIMI_CHANGE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.quest_id);
        w.write_bool(self.tracked);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.quest_id = r.read_u32()?;
        out.tracked = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestAlimiChangeNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2082: `eEGS_CLEAR_TUTORIAL_REQ`.
/// Live: ffffff7f 00 (skip) or 01 (completed).
#[derive(Debug, Clone, PartialEq)]
pub struct ClearTutorialReq {
    pub header: u32,
    pub completed: bool,
}

impl Default for ClearTutorialReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            completed: false,
        }
    }
}

impl ClearTutorialReq {
    pub const OPCODE: u32 = 2082;
    pub const CLIENT_NAME: &'static str = "eEGS_CLEAR_TUTORIAL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_bool(self.completed);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.completed = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ClearTutorialReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2083: `eEGS_CLEAR_TUTORIAL_ACK`.
/// Reader. Moves the client to the town scene.
#[derive(Debug, Clone, PartialEq)]
pub struct ClearTutorialAck {
    pub result: u32,
    // applied; the server resends the inventory
    pub elements: Vec<Item>,
}

impl Default for ClearTutorialAck {
    fn default() -> Self {
        Self {
            result: 0,
            elements: Vec::new(),
        }
    }
}

impl ClearTutorialAck {
    pub const OPCODE: u32 = 2083;
    pub const CLIENT_NAME: &'static str = "eEGS_CLEAR_TUTORIAL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.elements.len() as u32);
        for item in &self.elements {
            item.encode(w);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.elements = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ClearTutorialAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2094: `eEGS_NPC_FIRST_MEET_REQ`.
/// Live: ffffff7f + u32 npc id.
#[derive(Debug, Clone, PartialEq)]
pub struct NpcFirstMeetReq {
    pub header: u32,
    pub npc_id: u32,
}

impl Default for NpcFirstMeetReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            npc_id: 0,
        }
    }
}

impl NpcFirstMeetReq {
    pub const OPCODE: u32 = 2094;
    pub const CLIENT_NAME: &'static str = "eEGS_NPC_FIRST_MEET_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.npc_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.npc_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for NpcFirstMeetReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2113: `eEGS_QUEST_UPDATE_MISSION_REQ`.
/// Live: ffffff7f + J-wstring mission id (e.g. "QM807").
#[derive(Debug, Clone, PartialEq)]
pub struct QuestUpdateMissionReq {
    pub header: u32,
    pub mission_id: String,
}

impl Default for QuestUpdateMissionReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            mission_id: String::new(),
        }
    }
}

impl QuestUpdateMissionReq {
    pub const OPCODE: u32 = 2113;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_UPDATE_MISSION_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.mission_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.mission_id = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestUpdateMissionReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2114: `eEGS_QUEST_UPDATE_MISSION_ACK`.
/// JAppPageTalkBox case 0x842 -> a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestUpdateMissionAck {
    pub result: u32,
}

impl Default for QuestUpdateMissionAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl QuestUpdateMissionAck {
    pub const OPCODE: u32 = 2114;
    pub const CLIENT_NAME: &'static str = "eEGS_QUEST_UPDATE_MISSION_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestUpdateMissionAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2126: `eEGS_GET_QUEST_TAG_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct GetQuestTagReq {
}

impl Default for GetQuestTagReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl GetQuestTagReq {
    pub const OPCODE: u32 = 2126;
    pub const CLIENT_NAME: &'static str = "eEGS_GET_QUEST_TAG_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GetQuestTagReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2127: `eEGS_GET_QUEST_TAG_ACK`.
/// JAppPageTalkBox::OneEGS_GET_QUEST_TAG_ACK.
#[derive(Debug, Clone, PartialEq)]
pub struct GetQuestTagAck {
    pub result: i32,
    pub tag: String,
}

impl Default for GetQuestTagAck {
    fn default() -> Self {
        Self {
            result: 0,
            tag: String::new(),
        }
    }
}

impl GetQuestTagAck {
    pub const OPCODE: u32 = 2127;
    pub const CLIENT_NAME: &'static str = "eEGS_GET_QUEST_TAG_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_wstring(&self.tag);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.tag = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GetQuestTagAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2177: `eEGS_ACT_KAIRO_REQ`.
/// Sender: J-wstring kairo id + i32 param (-1 default).
#[derive(Debug, Clone, PartialEq)]
pub struct ActKairoReq {
    pub header: u32,
    pub kairo_id: String,
    pub param: i32,
}

impl Default for ActKairoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            kairo_id: String::new(),
            param: -1,
        }
    }
}

impl ActKairoReq {
    pub const OPCODE: u32 = 2177;
    pub const CLIENT_NAME: &'static str = "eEGS_ACT_KAIRO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.kairo_id);
        w.write_i32(self.param);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.kairo_id = r.read_wstring()?;
        out.param = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ActKairoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2178: `eEGS_ACT_KAIRO_ACK`.
/// JMyUnitMgr::OneEGS_ACT_KAIRO_ACK.
#[derive(Debug, Clone, PartialEq)]
pub struct ActKairoAck {
    pub result: i32,
    pub kairo: KairoResult,
    pub remain_gold: i64,
}

impl Default for ActKairoAck {
    fn default() -> Self {
        Self {
            result: 0,
            kairo: KairoResult::default(),
            remain_gold: 0,
        }
    }
}

impl ActKairoAck {
    pub const OPCODE: u32 = 2178;
    pub const CLIENT_NAME: &'static str = "eEGS_ACT_KAIRO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        self.kairo.encode(w);
        w.write_i64(self.remain_gold);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.kairo = KairoResult::decode(r)?;
        out.remain_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ActKairoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Waypoint record a client routine (used by 2345 WaypointInsertAck and 2007).
/// JAppPageSquarePortal::UpdateList extracts high_dword(layer_net_id)
/// as the SquareID hash and displays `name`; OnTeleportOK uses (x, y).
#[derive(Debug, Clone, PartialEq)]
pub struct WaypointData {
    // +0x00 (high dword = jhash(SquareID), low dword = layer idx)
    pub layer_net_id: u64,
    // +0x08 (localization key or display name)
    pub name: String,
    // +0x24 (e.g. jhash("act1_01") for DictSquarePortal::GetCost)
    pub waypoint_id: u32,
    // +0x28 (destination X)
    pub x: i32,
    // +0x2C (destination Y)
    pub y: i32,
}

impl Default for WaypointData {
    fn default() -> Self {
        Self {
            layer_net_id: 0,
            name: String::new(),
            waypoint_id: 0,
            x: 0,
            y: 0,
        }
    }
}

impl WaypointData {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u64(self.layer_net_id);
        w.write_wstring(&self.name);
        w.write_u32(self.waypoint_id);
        w.write_i32(self.x);
        w.write_i32(self.y);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.layer_net_id = r.read_u64()?;
        out.name = r.read_wstring()?;
        out.waypoint_id = r.read_u32()?;
        out.x = r.read_i32()?;
        out.y = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2344: `eEGS_WAYPOINT_INSERT_REQ`.
/// Live: ffffff7f + u64 layer_net_id.
#[derive(Debug, Clone, PartialEq)]
pub struct WaypointInsertReq {
    pub header: u32,
    pub layer_net_id: u64,
}

impl Default for WaypointInsertReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            layer_net_id: 0,
        }
    }
}

impl WaypointInsertReq {
    pub const OPCODE: u32 = 2344;
    pub const CLIENT_NAME: &'static str = "eEGS_WAYPOINT_INSERT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u64(self.layer_net_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.layer_net_id = r.read_u64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for WaypointInsertReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2345: `eEGS_WAYPOINT_INSERT_ACK`.
/// Handler (JAppPageSquarePortal::OneEGS_WAYPOINT_INSERT_ACK).
/// Assert a client routine: nLayerNetID >> jData.
#[derive(Debug, Clone, PartialEq)]
pub struct WaypointInsertAck {
    pub result: u32,
    pub layer_net_id: u64,
    pub waypoint: WaypointData,
}

impl Default for WaypointInsertAck {
    fn default() -> Self {
        Self {
            result: 0,
            layer_net_id: 0,
            waypoint: WaypointData::default(),
        }
    }
}

impl WaypointInsertAck {
    pub const OPCODE: u32 = 2345;
    pub const CLIENT_NAME: &'static str = "eEGS_WAYPOINT_INSERT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u64(self.layer_net_id);
        self.waypoint.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        if out.result != 0 { return Ok(out); }
        out.layer_net_id = r.read_u64()?;
        out.waypoint = WaypointData::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for WaypointInsertAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2358: `eEGS_GUIDE_BEGINNER_UPDATE_REQ`.
/// Sender. Captures always carry the header.
#[derive(Debug, Clone, PartialEq)]
pub struct GuideBeginnerUpdateReq {
    pub header: u32,
    pub guide_ids: Vec<u32>,
}

impl Default for GuideBeginnerUpdateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            guide_ids: Vec::new(),
        }
    }
}

impl GuideBeginnerUpdateReq {
    pub const OPCODE: u32 = 2358;
    pub const CLIENT_NAME: &'static str = "eEGS_GUIDE_BEGINNER_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.guide_ids.len() as u32);
        for item in &self.guide_ids {
            w.write_u32(*item);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        let hdr = r.read_u32()?;
        if hdr != REQUEST_HEADER { return Err(WireError::InvalidHeader(hdr)); }
        out.header = hdr;
        out.guide_ids = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuideBeginnerUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2445: `eEGS_ACHIEVE_UPDATE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct AchieveUpdateAck {
    pub result: u32,
}

impl Default for AchieveUpdateAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl AchieveUpdateAck {
    pub const OPCODE: u32 = 2445;
    pub const CLIENT_NAME: &'static str = "eEGS_ACHIEVE_UPDATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AchieveUpdateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2447: `eEGS_ACHIEVE_DIV_UPDATE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct AchieveDivUpdateAck {
    pub result: u32,
}

impl Default for AchieveDivUpdateAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl AchieveDivUpdateAck {
    pub const OPCODE: u32 = 2447;
    pub const CLIENT_NAME: &'static str = "eEGS_ACHIEVE_DIV_UPDATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AchieveDivUpdateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2496: `eEGS_NPC_MAKING_KAIRO_REQ`.
/// Sender: J-wstring kairo id.
#[derive(Debug, Clone, PartialEq)]
pub struct NpcMakingKairoReq {
    pub header: u32,
    pub kairo_id: String,
}

impl Default for NpcMakingKairoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            kairo_id: String::new(),
        }
    }
}

impl NpcMakingKairoReq {
    pub const OPCODE: u32 = 2496;
    pub const CLIENT_NAME: &'static str = "eEGS_NPC_MAKING_KAIRO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.kairo_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.kairo_id = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for NpcMakingKairoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2497: `eEGS_NPC_MAKING_KAIRO_ACK`.
/// JAppPageMakingKairo::OneEGS_NPC_MAKING_KAIRO_ACK.
#[derive(Debug, Clone, PartialEq)]
pub struct NpcMakingKairoAck {
    pub result: i32,
    pub kairo: KairoResult,
    pub remain_gold: i64,
}

impl Default for NpcMakingKairoAck {
    fn default() -> Self {
        Self {
            result: 0,
            kairo: KairoResult::default(),
            remain_gold: 0,
        }
    }
}

impl NpcMakingKairoAck {
    pub const OPCODE: u32 = 2497;
    pub const CLIENT_NAME: &'static str = "eEGS_NPC_MAKING_KAIRO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        self.kairo.encode(w);
        w.write_i64(self.remain_gold);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.kairo = KairoResult::decode(r)?;
        out.remain_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for NpcMakingKairoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2728: `eEGS_NPC_SEAL_ITEM_REQ`.
/// Sender (case 0xAA8): i64 item uid.
#[derive(Debug, Clone, PartialEq)]
pub struct NpcSealItemReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for NpcSealItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl NpcSealItemReq {
    pub const OPCODE: u32 = 2728;
    pub const CLIENT_NAME: &'static str = "eEGS_NPC_SEAL_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for NpcSealItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2729: `eEGS_NPC_SEAL_ITEM_ACK`.
/// JAppPageSealing::OneEGS_NPC_SEAL_ITEM_ACK.
#[derive(Debug, Clone, PartialEq)]
pub struct NpcSealItemAck {
    pub result: i32,
    // A client routine (must be non-empty on result 0)
    pub items: Vec<Item>,
    pub remain_gold: i64,
}

impl Default for NpcSealItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            remain_gold: 0,
        }
    }
}

impl NpcSealItemAck {
    pub const OPCODE: u32 = 2729;
    pub const CLIENT_NAME: &'static str = "eEGS_NPC_SEAL_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i64(self.remain_gold);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.remain_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for NpcSealItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5382: `eERC_QUESTITEM_DROP_REQ`.
/// Sender: nMissionID, nLayerID, fPosX, fPosY, bJump.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestItemDropReq {
    pub header: u32,
    pub mission_id: u32,
    pub layer_id: i32,
    pub pos_x: f32,
    pub pos_y: f32,
    pub jump: bool,
}

impl Default for QuestItemDropReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            mission_id: 0,
            layer_id: 0,
            pos_x: 0.0,
            pos_y: 0.0,
            jump: false,
        }
    }
}

impl QuestItemDropReq {
    pub const OPCODE: u32 = 5382;
    pub const CLIENT_NAME: &'static str = "eERC_QUESTITEM_DROP_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.mission_id);
        w.write_i32(self.layer_id);
        w.write_f32(self.pos_x);
        w.write_f32(self.pos_y);
        w.write_bool(self.jump);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.mission_id = r.read_u32()?;
        out.layer_id = r.read_i32()?;
        out.pos_x = r.read_f32()?;
        out.pos_y = r.read_f32()?;
        out.jump = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestItemDropReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5383: `eERC_QUESTITEM_DROP_ACK`.
/// JUserClient::OneERC_QUESTITEM_DROP_ACK.
/// Assert a client routine: nMissionID >> nLayerID >> fPosX >> fPosY >> bJump >> vecDropItem.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestItemDropAck {
    pub result: i32,
    pub mission_id: u32,
    pub layer_id: i32,
    pub pos_x: f32,
    pub pos_y: f32,
    pub jump: bool,
    // A client routine (0x1A-byte drop entries)
    pub drops: Vec<ItemDropEntry>,
}

impl Default for QuestItemDropAck {
    fn default() -> Self {
        Self {
            result: 0,
            mission_id: 0,
            layer_id: 0,
            pos_x: 0.0,
            pos_y: 0.0,
            jump: false,
            drops: Vec::new(),
        }
    }
}

impl QuestItemDropAck {
    pub const OPCODE: u32 = 5383;
    pub const CLIENT_NAME: &'static str = "eERC_QUESTITEM_DROP_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u32(self.mission_id);
        w.write_i32(self.layer_id);
        w.write_f32(self.pos_x);
        w.write_f32(self.pos_y);
        w.write_bool(self.jump);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.drops.len() as u32);
        for item in &self.drops {
            item.encode(w);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.mission_id = r.read_u32()?;
        out.layer_id = r.read_i32()?;
        out.pos_x = r.read_f32()?;
        out.pos_y = r.read_f32()?;
        out.jump = r.read_bool()?;
        out.drops = r.read_tagged_vector(|r| Ok(ItemDropEntry::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for QuestItemDropAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

