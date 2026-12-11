// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/gm.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - GM Console & Cheat domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::messages::character::ArenaGradeInfo;
use crate::messages::character::CharacterWorldDetails;
use crate::messages::inventory::ItemDropEntry;
use crate::messages::skills::LearnedSkill;
use crate::types::Item;

/// Opcode 2057: `eEGS_CHEAT_LEVEL_UP_REQ`.
/// Sender (console: lv <level>).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatLevelUpReq {
    pub header: u32,
    pub target_level: u8,
}

impl Default for CheatLevelUpReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_level: 1,
        }
    }
}

impl CheatLevelUpReq {
    pub const OPCODE: u32 = 2057;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_LEVEL_UP_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(self.target_level);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.target_level = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatLevelUpReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2058: `eEGS_CHEAT_LEVEL_UP_ACK`.
/// Handler (assert: jChar).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatLevelUpAck {
    pub result: u32,
    pub character: CharacterWorldDetails,
}

impl Default for CheatLevelUpAck {
    fn default() -> Self {
        Self {
            result: 0,
            character: crate::messages::character::CharacterWorldDetails::default(),
        }
    }
}

impl CheatLevelUpAck {
    pub const OPCODE: u32 = 2058;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_LEVEL_UP_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        self.character.encode(w);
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
        out.character = CharacterWorldDetails::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatLevelUpAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2102: `eEGS_CHEAT_INSERT_COIN_ACK`.
/// Handler: u32 result, i16 sTotalRebirthCoin.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatInsertCoinAck {
    pub result: u32,
    // sTotalRebirthCoin
    pub total_coins: i16,
}

impl Default for CheatInsertCoinAck {
    fn default() -> Self {
        Self {
            result: 0,
            total_coins: 0,
        }
    }
}

impl CheatInsertCoinAck {
    pub const OPCODE: u32 = 2102;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INSERT_COIN_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i16(self.total_coins);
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
        out.total_coins = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatInsertCoinAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2104: `eEGS_CHEAT_INSERT_AR_ACK`.
/// Handler: u32 result, i64 nCurAr.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatInsertArAck {
    pub result: u32,
    // nCurAr
    pub cur_ar: i64,
}

impl Default for CheatInsertArAck {
    fn default() -> Self {
        Self {
            result: 0,
            cur_ar: 0,
        }
    }
}

impl CheatInsertArAck {
    pub const OPCODE: u32 = 2104;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INSERT_AR_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.cur_ar);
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
        out.cur_ar = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatInsertArAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2106: `eEGS_CHEAT_INSERT_AP_ACK`.
/// Handler: u32 result.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatInsertApAck {
    pub result: u32,
}

impl Default for CheatInsertApAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatInsertApAck {
    pub const OPCODE: u32 = 2106;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INSERT_AP_ACK";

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

impl crate::Message for CheatInsertApAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2059: `eEGS_CHEAT_ITEM_DROP_REQ`.
/// Sender (console: itemdrop <item_id>).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatItemDropReq {
    pub header: u32,
    pub item_id: u32,
}

impl Default for CheatItemDropReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_id: 0,
        }
    }
}

impl CheatItemDropReq {
    pub const OPCODE: u32 = 2059;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_ITEM_DROP_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.item_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.item_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatItemDropReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2060: `eEGS_CHEAT_ITEM_DROP_ACK`.
/// Handler (assert: nDropCharUID >> vecDropItem).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatItemDropAck {
    pub result: u32,
    pub drop_char_uid: i64,
    // vecDropItem (the 5064 drop record)
    pub drops: Vec<ItemDropEntry>,
}

impl Default for CheatItemDropAck {
    fn default() -> Self {
        Self {
            result: 0,
            drop_char_uid: 0,
            drops: Vec::new(),
        }
    }
}

impl CheatItemDropAck {
    pub const OPCODE: u32 = 2060;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_ITEM_DROP_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.drop_char_uid);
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
        out.result = r.read_u32()?;
        if out.result != 0 { return Ok(out); }
        out.drop_char_uid = r.read_i64()?;
        out.drops = r.read_tagged_vector(|r| Ok(ItemDropEntry::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatItemDropAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2061: `eEGS_CHEAT_LEARN_ALL_SKILL_REQ`.
/// Sender (console: allskill).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatLearnAllSkillReq {
    pub header: u32,
    pub flag: bool,
}

impl Default for CheatLearnAllSkillReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            flag: true,
        }
    }
}

impl CheatLearnAllSkillReq {
    pub const OPCODE: u32 = 2061;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_LEARN_ALL_SKILL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_bool(self.flag);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.flag = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatLearnAllSkillReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2062: `eEGS_CHEAT_LEARN_ALL_SKILL_ACK`.
/// Handler (assert: vecCheatSkill).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatLearnAllSkillAck {
    pub result: u32,
    // vecCheatSkill (LearnedSkill layout)
    pub skills: Vec<LearnedSkill>,
}

impl Default for CheatLearnAllSkillAck {
    fn default() -> Self {
        Self {
            result: 0,
            skills: Vec::new(),
        }
    }
}

impl CheatLearnAllSkillAck {
    pub const OPCODE: u32 = 2062;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_LEARN_ALL_SKILL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.skills.len() as u32);
        for item in &self.skills {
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
        if out.result != 0 { return Ok(out); }
        out.skills = r.read_tagged_vector(|r| Ok(LearnedSkill::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatLearnAllSkillAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2063: `eEGS_CHEAT_LEARN_SKILL_REQ`.
/// Sender (console: skill <id> <lv>).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatLearnSkillReq {
    pub header: u32,
    pub skill_id: i16,
    pub skill_level: u8,
}

impl Default for CheatLearnSkillReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            skill_id: 0,
            skill_level: 1,
        }
    }
}

impl CheatLearnSkillReq {
    pub const OPCODE: u32 = 2063;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_LEARN_SKILL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.skill_id);
        w.write_u8(self.skill_level);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.skill_id = r.read_i16()?;
        out.skill_level = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatLearnSkillReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2064: `eEGS_CHEAT_LEARN_SKILL_ACK`.
/// Handler (assert: vecCheatSkill).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatLearnSkillAck {
    pub result: u32,
    // vecCheatSkill (LearnedSkill layout)
    pub skills: Vec<LearnedSkill>,
}

impl Default for CheatLearnSkillAck {
    fn default() -> Self {
        Self {
            result: 0,
            skills: Vec::new(),
        }
    }
}

impl CheatLearnSkillAck {
    pub const OPCODE: u32 = 2064;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_LEARN_SKILL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.skills.len() as u32);
        for item in &self.skills {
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
        if out.result != 0 { return Ok(out); }
        out.skills = r.read_tagged_vector(|r| Ok(LearnedSkill::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatLearnSkillAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Shared struct for 2088/2089.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPleaseData {
    pub char_uid: i64,
    pub cheat_index: i16,
    pub str_arg1: String,
    pub str_arg2: String,
    pub int_arg1: i64,
    pub int_arg2: i64,
    pub int_arg3: i64,
    pub time_arg: i64,
}

impl Default for CheatPleaseData {
    fn default() -> Self {
        Self {
            char_uid: 0,
            cheat_index: 0,
            str_arg1: String::new(),
            str_arg2: String::new(),
            int_arg1: 0,
            int_arg2: 0,
            int_arg3: 0,
            time_arg: 0,
        }
    }
}

impl CheatPleaseData {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_uid);
        w.write_i16(self.cheat_index);
        w.write_wstring(&self.str_arg1);
        w.write_wstring(&self.str_arg2);
        w.write_i64(self.int_arg1);
        w.write_i64(self.int_arg2);
        w.write_i64(self.int_arg3);
        w.write_i64(self.time_arg);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.char_uid = r.read_i64()?;
        out.cheat_index = r.read_i16()?;
        out.str_arg1 = r.read_wstring()?;
        out.str_arg2 = r.read_wstring()?;
        out.int_arg1 = r.read_i64()?;
        out.int_arg2 = r.read_i64()?;
        out.int_arg3 = r.read_i64()?;
        out.time_arg = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2088: `eEGS_CHEAT_PLEASE_REQ`.
/// Sender (assert: jREQ.m_sCheatIndex >= 0 && < eCHI_MAX).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPleaseReq {
    pub header: u32,
    pub cheat: CheatPleaseData,
}

impl Default for CheatPleaseReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            cheat: CheatPleaseData::default(),
        }
    }
}

impl CheatPleaseReq {
    pub const OPCODE: u32 = 2088;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PLEASE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        self.cheat.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.cheat = CheatPleaseData::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPleaseReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2089: `eEGS_CHEAT_PLEASE_ACK`.
/// Handler (assert: jAck, reader).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPleaseAck {
    pub result: u32,
    pub cheat: CheatPleaseData,
}

impl Default for CheatPleaseAck {
    fn default() -> Self {
        Self {
            result: 0,
            cheat: CheatPleaseData::default(),
        }
    }
}

impl CheatPleaseAck {
    pub const OPCODE: u32 = 2089;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PLEASE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        self.cheat.encode(w);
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
        out.cheat = CheatPleaseData::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPleaseAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2093: `eEGS_CHEAT_QUEST_COMPLETE_REQ`.
/// Console: questclear <quest_id> (JAppPageCheat case 0x17). The quest reference
/// is written: implicit 0x1E struct (no wire byte) + wstr via
/// A client routine; the matching reader hashes the code (JHashString).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatQuestCompleteReq {
    pub header: u32,
    pub quest_code: String,
}

impl Default for CheatQuestCompleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            quest_code: String::new(),
        }
    }
}

impl CheatQuestCompleteReq {
    pub const OPCODE: u32 = 2093;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_QUEST_COMPLETE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.quest_code);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.quest_code = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatQuestCompleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2096: `eEGS_CHEAT_QUEST_RESET_REQ`.
/// Console: questcancel <quest_id> (case 0x18): the quest reference as in 2093.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatQuestResetReq {
    pub header: u32,
    pub quest_code: String,
}

impl Default for CheatQuestResetReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            quest_code: String::new(),
        }
    }
}

impl CheatQuestResetReq {
    pub const OPCODE: u32 = 2096;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_QUEST_RESET_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.quest_code);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.quest_code = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatQuestResetReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2097: `eEGS_CHEAT_QUEST_RESET_ACK`.
/// JAppPageQuestDlg::OneEGS_CHEAT_QUEST_RESET_ACK a client routine (assert: iQuestID).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatQuestResetAck {
    pub result: u32,
    pub quest_id: u32,
}

impl Default for CheatQuestResetAck {
    fn default() -> Self {
        Self {
            result: 0,
            quest_id: 0,
        }
    }
}

impl CheatQuestResetAck {
    pub const OPCODE: u32 = 2097;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_QUEST_RESET_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u32(self.quest_id);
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
        out.quest_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatQuestResetAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2099: `eEGS_CHEAT_QUEST_START_REQ`.
/// Console: queststart <quest_id> (case 0x19): the dict entry's
/// +0x94 string, then the entry's +0x20. Live (Q0001S01): no
/// header word, wstr "2015-02-23 15:42:11, " (meaning unknown), h32 0xA094458B
/// = JHashString("Q0001S01").
#[derive(Debug, Clone, PartialEq)]
pub struct CheatQuestStartReq {
    pub header: u32,
    pub quest_id: u32,
}

impl Default for CheatQuestStartReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            quest_id: 0,
        }
    }
}

impl CheatQuestStartReq {
    pub const OPCODE: u32 = 2099;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_QUEST_START_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&String::new());
        w.write_u32(self.quest_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        let _ = r.read_wstring()?;
        out.quest_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatQuestStartReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2101: `eEGS_CHEAT_INSERT_COIN_REQ`.
/// Sender (console: coin <amount>; assert: sRebirthCoin > 0).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatInsertCoinReq {
    pub header: u32,
    pub coins: i16,
}

impl Default for CheatInsertCoinReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            coins: 1,
        }
    }
}

impl CheatInsertCoinReq {
    pub const OPCODE: u32 = 2101;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INSERT_COIN_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.coins);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.coins = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatInsertCoinReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2103: `eEGS_CHEAT_INSERT_AR_REQ`.
/// Sender (console: ar <amount>).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatInsertArReq {
    pub header: u32,
    pub amount: i64,
}

impl Default for CheatInsertArReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            amount: 0,
        }
    }
}

impl CheatInsertArReq {
    pub const OPCODE: u32 = 2103;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INSERT_AR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.amount);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.amount = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatInsertArReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2105: `eEGS_CHEAT_INSERT_AP_REQ`.
/// Sender (console: ap <amount>; assert: nInsertAP > 0).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatInsertApReq {
    pub header: u32,
    pub amount: i32,
}

impl Default for CheatInsertApReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            amount: 1,
        }
    }
}

impl CheatInsertApReq {
    pub const OPCODE: u32 = 2105;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INSERT_AP_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.amount);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.amount = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatInsertApReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2107: `eEGS_CHEAT_DELETE_ALL_INVEN_ITEM_REQ`.
/// Sender (console: clearbag; empty body).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatDeleteAllInvenItemReq {
    pub header: u32,
}

impl Default for CheatDeleteAllInvenItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatDeleteAllInvenItemReq {
    pub const OPCODE: u32 = 2107;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_DELETE_ALL_INVEN_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatDeleteAllInvenItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2108: `eEGS_CHEAT_DELETE_ALL_INVEN_ITEM_ACK`.
/// Handler (assert: vecItem).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatDeleteAllInvenItemAck {
    pub result: u32,
    pub items: Vec<Item>,
}

impl Default for CheatDeleteAllInvenItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl CheatDeleteAllInvenItemAck {
    pub const OPCODE: u32 = 2108;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_DELETE_ALL_INVEN_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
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
        if out.result != 0 { return Ok(out); }
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatDeleteAllInvenItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2123: `eEGS_CHEAT_ITEM_UPGRADE_REQ`.
/// Sender (assert: nUpgItemUID << nUpgStoneUID << nSubItemUID).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatItemUpgradeReq {
    pub header: u32,
    pub upg_item_uid: i64,
    pub upg_stone_uid: i64,
    pub sub_item_uid: i64,
}

impl Default for CheatItemUpgradeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            upg_item_uid: 0,
            upg_stone_uid: 0,
            sub_item_uid: 0,
        }
    }
}

impl CheatItemUpgradeReq {
    pub const OPCODE: u32 = 2123;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_ITEM_UPGRADE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.upg_item_uid);
        w.write_i64(self.upg_stone_uid);
        w.write_i64(self.sub_item_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.upg_item_uid = r.read_i64()?;
        out.upg_stone_uid = r.read_i64()?;
        out.sub_item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatItemUpgradeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2124: `eEGS_CHEAT_PROMOTION_REQ`.
/// Promotion cheat request.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPromotionReq {
    pub header: u32,
    pub target_job: u8,
}

impl Default for CheatPromotionReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_job: 1,
        }
    }
}

impl CheatPromotionReq {
    pub const OPCODE: u32 = 2124;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PROMOTION_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(self.target_job);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.target_job = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPromotionReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2125: `eEGS_CHEAT_PROMOTION_ACK`.
/// Handler (assert: ucJob).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPromotionAck {
    pub result: u32,
    pub job: u8,
}

impl Default for CheatPromotionAck {
    fn default() -> Self {
        Self {
            result: 0,
            job: 1,
        }
    }
}

impl CheatPromotionAck {
    pub const OPCODE: u32 = 2125;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PROMOTION_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(self.job);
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
        out.job = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPromotionAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2130: `eEGS_CHEAT_CHANGE_STRESS_REQ`.
/// Sender (console: stress).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatChangeStressReq {
    pub header: u32,
    pub stress: i32,
    pub stress_pcb: i32,
    pub stress_week: i32,
    pub is_all: bool,
}

impl Default for CheatChangeStressReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            stress: 0,
            stress_pcb: 0,
            stress_week: 0,
            is_all: false,
        }
    }
}

impl CheatChangeStressReq {
    pub const OPCODE: u32 = 2130;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_CHANGE_STRESS_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.stress);
        w.write_i32(self.stress_pcb);
        w.write_i32(self.stress_week);
        w.write_bool(self.is_all);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.stress = r.read_i32()?;
        out.stress_pcb = r.read_i32()?;
        out.stress_week = r.read_i32()?;
        out.is_all = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatChangeStressReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2137: `eEGS_CHEAT_ITEM_CALL_REQ`.
/// Sender (console: itemcall <item_id> <count>).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatItemCallReq {
    pub header: u32,
    pub item_id: u32,
    pub count: i16,
    pub param: i32,
}

impl Default for CheatItemCallReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_id: 0,
            count: 1,
            param: 0,
        }
    }
}

impl CheatItemCallReq {
    pub const OPCODE: u32 = 2137;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_ITEM_CALL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.item_id);
        w.write_i16(self.count);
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
        out.item_id = r.read_u32()?;
        out.count = r.read_i16()?;
        out.param = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatItemCallReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2138: `eEGS_CHEAT_ITEM_CALL_ACK`.
/// Handler (assert: nCharUID >> vecCallItem).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatItemCallAck {
    pub result: u32,
    pub char_uid: i64,
    pub items: Vec<Item>,
}

impl Default for CheatItemCallAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            items: Vec::new(),
        }
    }
}

impl CheatItemCallAck {
    pub const OPCODE: u32 = 2138;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_ITEM_CALL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.char_uid);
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
        if out.result != 0 { return Ok(out); }
        out.char_uid = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatItemCallAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2141: `eEGS_CHEAT_CHANGE_ITEM_QUALITY_REQ`.
/// Console: quality.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatChangeItemQualityReq {
    pub header: u32,
    pub item_uid: i64,
    pub quality: i16,
}

impl Default for CheatChangeItemQualityReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            quality: 0,
        }
    }
}

impl CheatChangeItemQualityReq {
    pub const OPCODE: u32 = 2141;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_CHANGE_ITEM_QUALITY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i16(self.quality);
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
        out.quality = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatChangeItemQualityReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2142: `eEGS_CHEAT_CHANGE_ITEM_QUALITY_ACK`.
/// Handler (assert: vecItem).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatChangeItemQualityAck {
    pub result: u32,
    pub items: Vec<Item>,
}

impl Default for CheatChangeItemQualityAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl CheatChangeItemQualityAck {
    pub const OPCODE: u32 = 2142;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_CHANGE_ITEM_QUALITY_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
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
        if out.result != 0 { return Ok(out); }
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatChangeItemQualityAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2170: `eEGS_CHEAT_GUILD_FALLOUT_FINISH_REQ`.
/// Sender (console: falloutend).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildFalloutFinishReq {
    pub header: u32,
}

impl Default for CheatGuildFalloutFinishReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatGuildFalloutFinishReq {
    pub const OPCODE: u32 = 2170;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_FALLOUT_FINISH_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatGuildFalloutFinishReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2171: `eEGS_CHEAT_GUILD_FALLOUT_FINISH_ACK`.
/// Reply to 2170.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildFalloutFinishAck {
    pub result: u32,
}

impl Default for CheatGuildFalloutFinishAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatGuildFalloutFinishAck {
    pub const OPCODE: u32 = 2171;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_FALLOUT_FINISH_ACK";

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

impl crate::Message for CheatGuildFalloutFinishAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2194: `eEGS_CHEAT_GUILD_DISMISSAL_FINISH_REQ`.
/// Sender (console: dismissalend).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildDismissalFinishReq {
    pub header: u32,
}

impl Default for CheatGuildDismissalFinishReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatGuildDismissalFinishReq {
    pub const OPCODE: u32 = 2194;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_DISMISSAL_FINISH_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatGuildDismissalFinishReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2195: `eEGS_CHEAT_GUILD_DISMISSAL_FINISH_ACK`.
/// Reply to 2194.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildDismissalFinishAck {
    pub result: u32,
}

impl Default for CheatGuildDismissalFinishAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatGuildDismissalFinishAck {
    pub const OPCODE: u32 = 2195;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_DISMISSAL_FINISH_ACK";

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

impl crate::Message for CheatGuildDismissalFinishAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2197: `eEGS_CHEAT_GUILD_ADD_POINT_REQ`.
/// Sender (console: guildpoint <pts>).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildAddPointReq {
    pub header: u32,
    pub points: i32,
}

impl Default for CheatGuildAddPointReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            points: 0,
        }
    }
}

impl CheatGuildAddPointReq {
    pub const OPCODE: u32 = 2197;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_ADD_POINT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.points);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.points = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatGuildAddPointReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2198: `eEGS_CHEAT_GUILD_ADD_POINT_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildAddPointAck {
    pub result: u32,
}

impl Default for CheatGuildAddPointAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatGuildAddPointAck {
    pub const OPCODE: u32 = 2198;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_ADD_POINT_ACK";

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

impl crate::Message for CheatGuildAddPointAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2199: `eEGS_CHEAT_GUILD_LEVEL_REQ`.
/// Sender (console: guildlv <lv>).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildLevelReq {
    pub header: u32,
    pub level: i16,
}

impl Default for CheatGuildLevelReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            level: 1,
        }
    }
}

impl CheatGuildLevelReq {
    pub const OPCODE: u32 = 2199;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_LEVEL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.level);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.level = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatGuildLevelReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2200: `eEGS_CHEAT_GUILD_LEVEL_ACK`.
/// Handler (assert: sLv).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildLevelAck {
    pub result: u32,
    pub level: i16,
}

impl Default for CheatGuildLevelAck {
    fn default() -> Self {
        Self {
            result: 0,
            level: 1,
        }
    }
}

impl CheatGuildLevelAck {
    pub const OPCODE: u32 = 2200;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_LEVEL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i16(self.level);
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
        out.level = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatGuildLevelAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2212: `eEGS_CHEAT_GUILD_ALL_SKILL_INIT_REQ`.
/// Sender (console: guildskillinit).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildAllSkillInitReq {
    pub header: u32,
}

impl Default for CheatGuildAllSkillInitReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatGuildAllSkillInitReq {
    pub const OPCODE: u32 = 2212;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_ALL_SKILL_INIT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatGuildAllSkillInitReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2213: `eEGS_CHEAT_GUILD_ALL_SKILL_INIT_ACK`.
/// Reply to 2212.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildAllSkillInitAck {
    pub result: u32,
}

impl Default for CheatGuildAllSkillInitAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatGuildAllSkillInitAck {
    pub const OPCODE: u32 = 2213;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_ALL_SKILL_INIT_ACK";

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

impl crate::Message for CheatGuildAllSkillInitAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2232: `eEGS_CHEAT_DEPOT_SIZE_INCREASE_REQ`.
/// Sender (console: incdepot).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatDepotSizeIncreaseReq {
    pub header: u32,
}

impl Default for CheatDepotSizeIncreaseReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatDepotSizeIncreaseReq {
    pub const OPCODE: u32 = 2232;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_DEPOT_SIZE_INCREASE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatDepotSizeIncreaseReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2233: `eEGS_CHEAT_DEPOT_SIZE_INCREASE_ACK`.
/// Reply to 2232.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatDepotSizeIncreaseAck {
    pub result: u32,
}

impl Default for CheatDepotSizeIncreaseAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatDepotSizeIncreaseAck {
    pub const OPCODE: u32 = 2233;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_DEPOT_SIZE_INCREASE_ACK";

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

impl crate::Message for CheatDepotSizeIncreaseAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2238: `eEGS_CHEAT_PROFICIENCY_CHANGE_REQ`.
/// Console: proficiency <type> <value>.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatProficiencyChangeReq {
    pub header: u32,
    pub prof_type: i32,
    pub value: f32,
}

impl Default for CheatProficiencyChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            prof_type: 0,
            value: 0.0,
        }
    }
}

impl CheatProficiencyChangeReq {
    pub const OPCODE: u32 = 2238;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PROFICIENCY_CHANGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.prof_type);
        w.write_f32(self.value);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.prof_type = r.read_i32()?;
        out.value = r.read_f32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatProficiencyChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2239: `eEGS_CHEAT_PROFICIENCY_CHANGE_ACK`.
/// Handler (assert: iType >> fValue).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatProficiencyChangeAck {
    pub result: u32,
    pub prof_type: i32,
    pub value: f32,
}

impl Default for CheatProficiencyChangeAck {
    fn default() -> Self {
        Self {
            result: 0,
            prof_type: 0,
            value: 0.0,
        }
    }
}

impl CheatProficiencyChangeAck {
    pub const OPCODE: u32 = 2239;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PROFICIENCY_CHANGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.prof_type);
        w.write_f32(self.value);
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
        out.prof_type = r.read_i32()?;
        out.value = r.read_f32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatProficiencyChangeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2488: `eEGS_CHEAT_PET_SATIETY_REQ`.
/// Sender (console: petsatiety).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPetSatietyReq {
    pub header: u32,
    pub satiety: i16,
    pub is_cash_food: bool,
}

impl Default for CheatPetSatietyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            satiety: 100,
            is_cash_food: false,
        }
    }
}

impl CheatPetSatietyReq {
    pub const OPCODE: u32 = 2488;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PET_SATIETY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.satiety);
        w.write_bool(self.is_cash_food);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.satiety = r.read_i16()?;
        out.is_cash_food = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPetSatietyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2489: `eEGS_CHEAT_PET_SATIETY_ACK`.
/// Handler (assert: sSatiety >> bCashFood).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPetSatietyAck {
    pub result: u32,
    pub satiety: i16,
    pub is_cash_food: bool,
}

impl Default for CheatPetSatietyAck {
    fn default() -> Self {
        Self {
            result: 0,
            satiety: 100,
            is_cash_food: false,
        }
    }
}

impl CheatPetSatietyAck {
    pub const OPCODE: u32 = 2489;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PET_SATIETY_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i16(self.satiety);
        w.write_bool(self.is_cash_food);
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
        out.satiety = r.read_i16()?;
        out.is_cash_food = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPetSatietyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2490: `eEGS_CHEAT_PET_EVOLUTION_REQ`.
/// Sender (console: petevolution).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPetEvolutionReq {
    pub header: u32,
    pub pet_id: i32,
    pub param: i32,
}

impl Default for CheatPetEvolutionReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            pet_id: 0,
            param: 0,
        }
    }
}

impl CheatPetEvolutionReq {
    pub const OPCODE: u32 = 2490;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PET_EVOLUTION_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.pet_id);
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
        out.pet_id = r.read_i32()?;
        out.param = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPetEvolutionReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2491: `eEGS_CHEAT_PET_EVOLUTION_ACK`.
/// Handler (assert: nPetUID >> nNewPetID >> vecSkill).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPetEvolutionAck {
    pub result: u32,
    pub pet_uid: i64,
    pub new_pet_id: i32,
    // vecSkill (u16 skill indices as 2485)
    pub skills: Vec<u16>,
}

impl Default for CheatPetEvolutionAck {
    fn default() -> Self {
        Self {
            result: 0,
            pet_uid: 0,
            new_pet_id: 0,
            skills: Vec::new(),
        }
    }
}

impl CheatPetEvolutionAck {
    pub const OPCODE: u32 = 2491;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PET_EVOLUTION_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.pet_uid);
        w.write_i32(self.new_pet_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.skills.len() as u32);
        for item in &self.skills {
            w.write_u16(*item);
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
        if out.result != 0 { return Ok(out); }
        out.pet_uid = r.read_i64()?;
        out.new_pet_id = r.read_i32()?;
        out.skills = r.read_tagged_vector(|r| Ok(r.read_u16()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPetEvolutionAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2512: `eEGS_CHEAT_TITLE_GET_ALL_REQ`.
/// Console: title get all.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatTitleGetAllReq {
    pub header: u32,
}

impl Default for CheatTitleGetAllReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatTitleGetAllReq {
    pub const OPCODE: u32 = 2512;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_TITLE_GET_ALL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatTitleGetAllReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2514: `eEGS_CHEAT_TITLE_CHANGE_REQ`.
/// Console: title change.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatTitleChangeReq {
    pub header: u32,
    pub title_id: i32,
}

impl Default for CheatTitleChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            title_id: 0,
        }
    }
}

impl CheatTitleChangeReq {
    pub const OPCODE: u32 = 2514;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_TITLE_CHANGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.title_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.title_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatTitleChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2522: `eEGS_CHEAT_ACHIEVE_COMPLETE_REQ`.
/// Console: achieve complete.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatAchieveCompleteReq {
    pub header: u32,
    pub achieve_id: i32,
}

impl Default for CheatAchieveCompleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            achieve_id: 0,
        }
    }
}

impl CheatAchieveCompleteReq {
    pub const OPCODE: u32 = 2522;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_ACHIEVE_COMPLETE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.achieve_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.achieve_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatAchieveCompleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2624: `eEGS_CHEAT_MONSTERCARD_CLEAR_REQ`.
/// Clear monster card inventory.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatMonsterCardClearReq {
    pub header: u32,
}

impl Default for CheatMonsterCardClearReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatMonsterCardClearReq {
    pub const OPCODE: u32 = 2624;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_MONSTERCARD_CLEAR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatMonsterCardClearReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2625: `eEGS_CHEAT_MONSTERCARD_CLEAR_ACK`.
/// Reply to 2624.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatMonsterCardClearAck {
    pub result: u32,
}

impl Default for CheatMonsterCardClearAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatMonsterCardClearAck {
    pub const OPCODE: u32 = 2625;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_MONSTERCARD_CLEAR_ACK";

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

impl crate::Message for CheatMonsterCardClearAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2627: `eEGS_CHEAT_INDULGENCE_TIME_CHANGE_REQ`.
/// Sender (assert: nTime).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatIndulgenceTimeChangeReq {
    pub header: u32,
    pub time_val: i64,
}

impl Default for CheatIndulgenceTimeChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            time_val: 0,
        }
    }
}

impl CheatIndulgenceTimeChangeReq {
    pub const OPCODE: u32 = 2627;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INDULGENCE_TIME_CHANGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.time_val);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.time_val = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatIndulgenceTimeChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2660: `eEGS_CHEAT_EXPLORE_COMPLETE_REQ`.
/// Console: exploreclear (case 0x9B): i64 then i32.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatExploreCompleteReq {
    pub header: u32,
    pub char_uid: i64,
}

impl Default for CheatExploreCompleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
        }
    }
}

impl CheatExploreCompleteReq {
    pub const OPCODE: u32 = 2660;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_EXPLORE_COMPLETE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.char_uid);
        w.write_i32(0);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.char_uid = r.read_i64()?;
        let _ = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatExploreCompleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2661: `eEGS_CHEAT_EXPLORE_COMPLETE_ACK`.
/// Reply to 2660.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatExploreCompleteAck {
    pub result: u32,
}

impl Default for CheatExploreCompleteAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatExploreCompleteAck {
    pub const OPCODE: u32 = 2661;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_EXPLORE_COMPLETE_ACK";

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

impl crate::Message for CheatExploreCompleteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2687: `eEGS_CHEAT_GUILD_BROKER_EXIT_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildBrokerExitReq {
    pub header: u32,
}

impl Default for CheatGuildBrokerExitReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatGuildBrokerExitReq {
    pub const OPCODE: u32 = 2687;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_BROKER_EXIT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatGuildBrokerExitReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2688: `eEGS_CHEAT_GUILD_BROKER_EXIT_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildBrokerExitAck {
    pub result: u32,
}

impl Default for CheatGuildBrokerExitAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatGuildBrokerExitAck {
    pub const OPCODE: u32 = 2688;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_BROKER_EXIT_ACK";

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

impl crate::Message for CheatGuildBrokerExitAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2689: `eEGS_CHEAT_GUILD_BROKER_REWARD_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildBrokerRewardReq {
    pub header: u32,
}

impl Default for CheatGuildBrokerRewardReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatGuildBrokerRewardReq {
    pub const OPCODE: u32 = 2689;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_BROKER_REWARD_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatGuildBrokerRewardReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2690: `eEGS_CHEAT_GUILD_BROKER_REWARD_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatGuildBrokerRewardAck {
    pub result: u32,
}

impl Default for CheatGuildBrokerRewardAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatGuildBrokerRewardAck {
    pub const OPCODE: u32 = 2690;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_GUILD_BROKER_REWARD_ACK";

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

impl crate::Message for CheatGuildBrokerRewardAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2691: `eEGS_CHEAT_CHANGE_VALIDGUILD_COUNT_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatChangeValidGuildCountReq {
    pub header: u32,
    pub count: i32,
}

impl Default for CheatChangeValidGuildCountReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            count: 0,
        }
    }
}

impl CheatChangeValidGuildCountReq {
    pub const OPCODE: u32 = 2691;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_CHANGE_VALIDGUILD_COUNT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.count = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatChangeValidGuildCountReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2692: `eEGS_CHEAT_CHANGE_VALIDGUILD_COUNT_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatChangeValidGuildCountAck {
    pub result: u32,
}

impl Default for CheatChangeValidGuildCountAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatChangeValidGuildCountAck {
    pub const OPCODE: u32 = 2692;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_CHANGE_VALIDGUILD_COUNT_ACK";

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

impl crate::Message for CheatChangeValidGuildCountAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5117: `eERC_CHEAT_VIEW_ITEM_DROP_LOG_NOT`.
/// Handler (assert: strLog).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatViewItemDropLogNot {
    pub log: String,
}

impl Default for CheatViewItemDropLogNot {
    fn default() -> Self {
        Self {
            log: String::new(),
        }
    }
}

impl CheatViewItemDropLogNot {
    pub const OPCODE: u32 = 5117;
    pub const CLIENT_NAME: &'static str = "eERC_CHEAT_VIEW_ITEM_DROP_LOG_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.log);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.log = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatViewItemDropLogNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5129: `eERC_CHEAT_SUMMON_REQUEST_NOT`.
/// Sender (console: usercall <nick> <x> <y>).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatSummonRequestNot {
    pub header: u32,
    pub target_nick: String,
    pub pos_x: f32,
    pub pos_y: f32,
}

impl Default for CheatSummonRequestNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_nick: String::new(),
            pos_x: 0.0,
            pos_y: 0.0,
        }
    }
}

impl CheatSummonRequestNot {
    pub const OPCODE: u32 = 5129;
    pub const CLIENT_NAME: &'static str = "eERC_CHEAT_SUMMON_REQUEST_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.target_nick);
        w.write_f32(self.pos_x);
        w.write_f32(self.pos_y);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.target_nick = r.read_wstring()?;
        out.pos_x = r.read_f32()?;
        out.pos_y = r.read_f32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatSummonRequestNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5252: `eERC_CHEAT_FORCE_ITEM_DROP_NOT`.
/// Console: forcedrop (case 0x7C): an empty event sent with a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatForceItemDropNot {
    pub header: u32,
}

impl Default for CheatForceItemDropNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatForceItemDropNot {
    pub const OPCODE: u32 = 5252;
    pub const CLIENT_NAME: &'static str = "eERC_CHEAT_FORCE_ITEM_DROP_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatForceItemDropNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5262: `eERC_CHEAT_SECOND_PASS_DELETE_REQ`.
/// Delete second password PIN.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatSecondPassDeleteReq {
    pub header: u32,
}

impl Default for CheatSecondPassDeleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatSecondPassDeleteReq {
    pub const OPCODE: u32 = 5262;
    pub const CLIENT_NAME: &'static str = "eERC_CHEAT_SECOND_PASS_DELETE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatSecondPassDeleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5263: `eERC_CHEAT_SECOND_PASS_DELETE_ACK`.
/// Reply to 5262.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatSecondPassDeleteAck {
    pub result: u32,
}

impl Default for CheatSecondPassDeleteAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CheatSecondPassDeleteAck {
    pub const OPCODE: u32 = 5263;
    pub const CLIENT_NAME: &'static str = "eERC_CHEAT_SECOND_PASS_DELETE_ACK";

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

impl crate::Message for CheatSecondPassDeleteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2240: `eEGS_CHEAT_DEPOT_SHARE_EXPIRE_TIME_ADD_REQ`.
/// Console: sharedepot <days> (case 0x3C) -> sender. No ACK handler
/// in this build; the share expiry is announced with 2400.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatDepotShareExpireTimeAddReq {
    pub header: u32,
    pub days: i16,
}

impl Default for CheatDepotShareExpireTimeAddReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            days: 0,
        }
    }
}

impl CheatDepotShareExpireTimeAddReq {
    pub const OPCODE: u32 = 2240;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_DEPOT_SHARE_EXPIRE_TIME_ADD_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.days);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.days = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatDepotShareExpireTimeAddReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2260: `eEGS_CHEAT_VISIBLE_CHANGE_REQ`.
/// Console: showme (true) / hideme (false), sender.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatVisibleChangeReq {
    pub header: u32,
    pub visible: bool,
}

impl Default for CheatVisibleChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            visible: false,
        }
    }
}

impl CheatVisibleChangeReq {
    pub const OPCODE: u32 = 2260;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_VISIBLE_CHANGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_bool(self.visible);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.visible = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatVisibleChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2261: `eEGS_CHEAT_VISIBLE_CHANGE_ACK`.
/// JAppPageCheat::OneEGS_CHEAT_VISIBLE_CHANGE_ACK a client routine (assert: bIsHide).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatVisibleChangeAck {
    pub result: u32,
    pub is_hide: bool,
}

impl Default for CheatVisibleChangeAck {
    fn default() -> Self {
        Self {
            result: 0,
            is_hide: false,
        }
    }
}

impl CheatVisibleChangeAck {
    pub const OPCODE: u32 = 2261;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_VISIBLE_CHANGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_bool(self.is_hide);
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
        out.is_hide = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatVisibleChangeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2274: `eEGS_CHEAT_REQUEST_TELEPORT_NOT`.
/// Console: movetouser <name> (case 0x7B) -> sender.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatRequestTeleportNot {
    pub header: u32,
    pub target_nick: String,
}

impl Default for CheatRequestTeleportNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_nick: String::new(),
        }
    }
}

impl CheatRequestTeleportNot {
    pub const OPCODE: u32 = 2274;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_REQUEST_TELEPORT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.target_nick);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.target_nick = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatRequestTeleportNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2275: `eEGS_ACKNOWLEDGE_TELEPORT_NOT`.
/// JAppPageCheat::OneEGS_ACKNOWLEDGE_TELEPORT_NOT a client routine (assert: nCharUID >>
/// fPosX >> fPosY >> nLayerNetID >> nSquareUID).
#[derive(Debug, Clone, PartialEq)]
pub struct AcknowledgeTeleportNot {
    pub result: u32,
    pub char_uid: i64,
    pub pos_x: f32,
    pub pos_y: f32,
    pub layer_net_id: i64,
    pub square_uid: i64,
}

impl Default for AcknowledgeTeleportNot {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            pos_x: 0.0,
            pos_y: 0.0,
            layer_net_id: 0,
            square_uid: 0,
        }
    }
}

impl AcknowledgeTeleportNot {
    pub const OPCODE: u32 = 2275;
    pub const CLIENT_NAME: &'static str = "eEGS_ACKNOWLEDGE_TELEPORT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.char_uid);
        w.write_f32(self.pos_x);
        w.write_f32(self.pos_y);
        w.write_i64(self.layer_net_id);
        w.write_i64(self.square_uid);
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
        out.char_uid = r.read_i64()?;
        out.pos_x = r.read_f32()?;
        out.pos_y = r.read_f32()?;
        out.layer_net_id = r.read_i64()?;
        out.square_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AcknowledgeTeleportNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2277: `eEGS_CHEAT_KICK_CHAR_REQ`.
/// Console: kick <name> (case 0x3F): wstr then bool. No ACK handler.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatKickCharReq {
    pub header: u32,
    pub target_nick: String,
}

impl Default for CheatKickCharReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_nick: String::new(),
        }
    }
}

impl CheatKickCharReq {
    pub const OPCODE: u32 = 2277;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_KICK_CHAR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.target_nick);
        w.write_bool(false);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.target_nick = r.read_wstring()?;
        let _ = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatKickCharReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2279: `eEGS_CHEAT_INIT_SKILL_REQ`.
/// Console: skillinit (case 0x40): empty. Reply 2280 InitSkillNot.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatInitSkillReq {
    pub header: u32,
}

impl Default for CheatInitSkillReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatInitSkillReq {
    pub const OPCODE: u32 = 2279;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INIT_SKILL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatInitSkillReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2281: `eEGS_CHEAT_INIT_PROFICIENCY_REQ`.
/// Console: proficiencyinit <index> (case 0x41).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatInitProficiencyReq {
    pub header: u32,
    pub pf_index: i32,
}

impl Default for CheatInitProficiencyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            pf_index: 0,
        }
    }
}

impl CheatInitProficiencyReq {
    pub const OPCODE: u32 = 2281;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INIT_PROFICIENCY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.pf_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.pf_index = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatInitProficiencyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2282: `eEGS_CHEAT_INIT_PROFICIENCY_ACK`.
/// JAppPageCheat::OneEGS_CHEAT_INIT_PROFICIENCY_ACK a client routine (assert: iPfIndex >>
/// mapSkill; elements a client routine as 2698).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatInitProficiencyAck {
    pub result: u32,
    pub pf_index: i32,
    pub skills: std::collections::BTreeMap<u16, LearnedSkill>,
}

impl Default for CheatInitProficiencyAck {
    fn default() -> Self {
        Self {
            result: 0,
            pf_index: 0,
            skills: std::collections::BTreeMap::new(),
        }
    }
}

impl CheatInitProficiencyAck {
    pub const OPCODE: u32 = 2282;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INIT_PROFICIENCY_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.pf_index);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.skills.len() as u32);
        for (k, v) in &self.skills {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u16(*k);
            v.encode(w);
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
        if out.result != 0 { return Ok(out); }
        out.pf_index = r.read_i32()?;
        out.skills = r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatInitProficiencyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2312: `eEGS_CHEAT_ARENA_LEVEL_UP_REQ`.
/// Console: arenagrade <level> <exp_percent> (case 0x44): i16 then f32.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatArenaLevelUpReq {
    pub header: u32,
    pub level: i16,
    pub exp_percent: f32,
}

impl Default for CheatArenaLevelUpReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            level: 0,
            exp_percent: 0.0,
        }
    }
}

impl CheatArenaLevelUpReq {
    pub const OPCODE: u32 = 2312;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_ARENA_LEVEL_UP_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.level);
        w.write_f32(self.exp_percent);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.level = r.read_i16()?;
        out.exp_percent = r.read_f32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatArenaLevelUpReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2313: `eEGS_CHEAT_ARENA_LEVEL_UP_ACK`.
/// JAppPageCheat::OneEGS_CHEAT_ARENA_LEVEL_UP_ACK a client routine (assert: jInfo).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatArenaLevelUpAck {
    pub result: u32,
    pub info: ArenaGradeInfo,
}

impl Default for CheatArenaLevelUpAck {
    fn default() -> Self {
        Self {
            result: 0,
            info: ArenaGradeInfo::default(),
        }
    }
}

impl CheatArenaLevelUpAck {
    pub const OPCODE: u32 = 2313;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_ARENA_LEVEL_UP_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        self.info.encode(w);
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
        out.info = ArenaGradeInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatArenaLevelUpAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2316: `eEGS_CHEAT_INSERT_PVP_POINT_REQ`.
/// Console: arenapoint <points> (case 0x45) -> sender.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatInsertPvpPointReq {
    pub header: u32,
    pub points: i64,
}

impl Default for CheatInsertPvpPointReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            points: 0,
        }
    }
}

impl CheatInsertPvpPointReq {
    pub const OPCODE: u32 = 2316;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INSERT_PVP_POINT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.points);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.points = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatInsertPvpPointReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2317: `eEGS_CHEAT_INSERT_PVP_POINT_ACK`.
/// JAppPageCheat::OneEGS_CHEAT_INSERT_PVP_POINT_ACK a client routine (assert: nCurPVPPoint).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatInsertPvpPointAck {
    pub result: u32,
    pub cur_pvp_point: i64,
}

impl Default for CheatInsertPvpPointAck {
    fn default() -> Self {
        Self {
            result: 0,
            cur_pvp_point: 0,
        }
    }
}

impl CheatInsertPvpPointAck {
    pub const OPCODE: u32 = 2317;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_INSERT_PVP_POINT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.cur_pvp_point);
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
        out.cur_pvp_point = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatInsertPvpPointAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2375: `eEGS_CHEAT_DUNGEON_COUNT_CLEAR_REQ`.
/// Console: dungeonenterinit (case 0x46): empty. No ACK handler in this build.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatDungeonCountClearReq {
    pub header: u32,
}

impl Default for CheatDungeonCountClearReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatDungeonCountClearReq {
    pub const OPCODE: u32 = 2375;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_DUNGEON_COUNT_CLEAR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatDungeonCountClearReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2378: `eEGS_CHEAT_PERSONALSHOP_EXPIRE_TIME_UPDATE_REQ`.
/// Console: pstoretime <value> (case 0x47). No ACK.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPersonalShopExpireTimeUpdateReq {
    pub header: u32,
    pub value: i32,
}

impl Default for CheatPersonalShopExpireTimeUpdateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            value: 0,
        }
    }
}

impl CheatPersonalShopExpireTimeUpdateReq {
    pub const OPCODE: u32 = 2378;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PERSONALSHOP_EXPIRE_TIME_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.value);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.value = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPersonalShopExpireTimeUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2379: `eEGS_CHEAT_PERSONALSHOP_EXPIRE_TIME_CLEAR_REQ`.
/// Console: pstoreinit (case 0x48): empty. No ACK.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPersonalShopExpireTimeClearReq {
    pub header: u32,
}

impl Default for CheatPersonalShopExpireTimeClearReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatPersonalShopExpireTimeClearReq {
    pub const OPCODE: u32 = 2379;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PERSONALSHOP_EXPIRE_TIME_CLEAR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPersonalShopExpireTimeClearReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2396: `eEGS_CHEAT_BILLING_CASH_CHANGE_REQ`.
/// Console: cash <amount> (case 0x7D).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatBillingCashChangeReq {
    pub header: u32,
    pub amount: i32,
}

impl Default for CheatBillingCashChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            amount: 0,
        }
    }
}

impl CheatBillingCashChangeReq {
    pub const OPCODE: u32 = 2396;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_BILLING_CASH_CHANGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.amount);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.amount = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatBillingCashChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2397: `eEGS_CHEAT_BILLING_CASH_CHANGE_ACK`.
/// JAppPageCashshop::OneEGS_CHEAT_BILLING_CASH_CHANGE_ACK a client routine (assert: nCurCash).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatBillingCashChangeAck {
    pub result: u32,
    pub cur_cash: i64,
}

impl Default for CheatBillingCashChangeAck {
    fn default() -> Self {
        Self {
            result: 0,
            cur_cash: 0,
        }
    }
}

impl CheatBillingCashChangeAck {
    pub const OPCODE: u32 = 2397;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_BILLING_CASH_CHANGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.cur_cash);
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
        out.cur_cash = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatBillingCashChangeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2412: `eEGS_CHEAT_MISSION_COMPLETE_REQ`.
/// Console: missionclear <quest>,<index> (case 0x81): the mission's
/// reference (quest +0x2A4 missions, 0xA4 bytes each, +0x20) written like 2093.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatMissionCompleteReq {
    pub header: u32,
    pub mission_code: String,
}

impl Default for CheatMissionCompleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            mission_code: String::new(),
        }
    }
}

impl CheatMissionCompleteReq {
    pub const OPCODE: u32 = 2412;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_MISSION_COMPLETE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.mission_code);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.mission_code = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatMissionCompleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2414: `eEGS_CHEAT_FORCE_ITEM_UPGRADE_REQ`.
/// Console: forceupgrade <weapon|cloth>,<level> -> sender (one per item).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatForceItemUpgradeReq {
    pub header: u32,
    pub item_uid: i64,
    pub level: i16,
}

impl Default for CheatForceItemUpgradeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            level: 0,
        }
    }
}

impl CheatForceItemUpgradeReq {
    pub const OPCODE: u32 = 2414;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_FORCE_ITEM_UPGRADE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i16(self.level);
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
        out.level = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatForceItemUpgradeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2415: `eEGS_CHEAT_FORCE_ITEM_UPGRADE_ACK`.
/// JUserClient::OneEGS_CHEAT_FORCE_ITEM_UPGRADE_ACK a client routine (assert: vecItemOut).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatForceItemUpgradeAck {
    pub result: u32,
    pub items: Vec<Item>,
}

impl Default for CheatForceItemUpgradeAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl CheatForceItemUpgradeAck {
    pub const OPCODE: u32 = 2415;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_FORCE_ITEM_UPGRADE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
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
        if out.result != 0 { return Ok(out); }
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatForceItemUpgradeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2430: `eEGS_CHEAT_DUNGEON_MASTER_REQ`.
/// Console: dungeonmaster (case 0x85): empty. 2431 has no reader.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatDungeonMasterReq {
    pub header: u32,
}

impl Default for CheatDungeonMasterReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatDungeonMasterReq {
    pub const OPCODE: u32 = 2430;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_DUNGEON_MASTER_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatDungeonMasterReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2486: `eEGS_CHEAT_PET_LEVEL_REQ`.
/// Console: petlv <level> -> sender.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPetLevelReq {
    pub header: u32,
    pub level: u8,
}

impl Default for CheatPetLevelReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            level: 0,
        }
    }
}

impl CheatPetLevelReq {
    pub const OPCODE: u32 = 2486;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PET_LEVEL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(self.level);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.level = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPetLevelReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2487: `eEGS_CHEAT_PET_LEVEL_ACK`.
/// JUserClient::OneEGS_CHEAT_PET_LEVEL_ACK a client routine (assert: nPetUID >> ucLv >> nExp).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatPetLevelAck {
    pub result: u32,
    pub pet_uid: i64,
    pub level: u8,
    pub exp: i32,
}

impl Default for CheatPetLevelAck {
    fn default() -> Self {
        Self {
            result: 0,
            pet_uid: 0,
            level: 0,
            exp: 0,
        }
    }
}

impl CheatPetLevelAck {
    pub const OPCODE: u32 = 2487;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_PET_LEVEL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.pet_uid);
        w.write_u8(self.level);
        w.write_i32(self.exp);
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
        out.pet_uid = r.read_i64()?;
        out.level = r.read_u8()?;
        out.exp = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatPetLevelAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2560: `eEGS_CHEAT_LEAGUE_SEASON_ARENA_CHASTAT_EXP_REQ`.
/// Console: statexp <exp> (case 0x97). No ACK handler.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatLeagueSeasonArenaStatExpReq {
    pub header: u32,
    pub exp: i32,
}

impl Default for CheatLeagueSeasonArenaStatExpReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            exp: 0,
        }
    }
}

impl CheatLeagueSeasonArenaStatExpReq {
    pub const OPCODE: u32 = 2560;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_LEAGUE_SEASON_ARENA_CHASTAT_EXP_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.exp);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.exp = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatLeagueSeasonArenaStatExpReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2612: `eEGS_CHEAT_MONSTERCARD_INSERT_REQ`.
/// Console: moncard <card> <grade> (case 0x98). Live ("Card0001 1"):
/// ffffff7f e065f47f 0100 = JHashString of the typed card id, then i16 grade.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatMonsterCardInsertReq {
    pub header: u32,
    pub card_id: u32,
    pub grade: i16,
}

impl Default for CheatMonsterCardInsertReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            card_id: 0,
            grade: 0,
        }
    }
}

impl CheatMonsterCardInsertReq {
    pub const OPCODE: u32 = 2612;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_MONSTERCARD_INSERT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.card_id);
        w.write_i16(self.grade);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.card_id = r.read_u32()?;
        out.grade = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatMonsterCardInsertReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2670: `eEGS_CHEAT_TEACHING_CHANGEINFO_REQ`.
/// Console: teachinfo <novice|request>,<on|off> (case 0x9D): i32 then bool.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatTeachingChangeInfoReq {
    pub header: u32,
    pub kind: i32,
    pub on: bool,
}

impl Default for CheatTeachingChangeInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            kind: 0,
            on: false,
        }
    }
}

impl CheatTeachingChangeInfoReq {
    pub const OPCODE: u32 = 2670;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_TEACHING_CHANGEINFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.kind);
        w.write_bool(self.on);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.kind = r.read_i32()?;
        out.on = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatTeachingChangeInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2671: `eEGS_CHEAT_TEACHING_CHANGEINFO_ACK`.
/// JAppPageCheat::OneEGS_CHEAT_TEACH_CHANGE_INFO_ACK a client routine (assert: bNovice >> bRequest).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatTeachingChangeInfoAck {
    pub result: u32,
    pub novice: bool,
    pub request: bool,
}

impl Default for CheatTeachingChangeInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            novice: false,
            request: false,
        }
    }
}

impl CheatTeachingChangeInfoAck {
    pub const OPCODE: u32 = 2671;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_TEACHING_CHANGEINFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_bool(self.novice);
        w.write_bool(self.request);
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
        out.novice = r.read_bool()?;
        out.request = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatTeachingChangeInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5115: `eERC_CHEAT_FULL_ITEM_DROP_NOT`.
/// Console: alldrop (case 0x31): empty relay event.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatFullItemDropNot {
    pub header: u32,
}

impl Default for CheatFullItemDropNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatFullItemDropNot {
    pub const OPCODE: u32 = 5115;
    pub const CLIENT_NAME: &'static str = "eERC_CHEAT_FULL_ITEM_DROP_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatFullItemDropNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5116: `eERC_CHEAT_VIEW_ITEM_DROP_NOT`.
/// Console: viewdrop (case 0x32): empty relay event.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatViewItemDropNot {
    pub header: u32,
}

impl Default for CheatViewItemDropNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CheatViewItemDropNot {
    pub const OPCODE: u32 = 5116;
    pub const CLIENT_NAME: &'static str = "eERC_CHEAT_VIEW_ITEM_DROP_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatViewItemDropNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

