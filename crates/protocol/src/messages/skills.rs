// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/skills.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Skills domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::types::Item;

/// 2007/2580/2429 quickslot element a client routine (25 bytes, defaults),
/// loaded.
#[derive(Debug, Clone, PartialEq)]
pub struct QuickSlot {
    // 0 item, 1 skill
    pub r#type: u8,
    pub slot: u8,
    // nRefID
    pub ref_id: i32,
    // nRefUID
    pub ref_uid: i64,
}

impl Default for QuickSlot {
    fn default() -> Self {
        Self {
            r#type: 0,
            slot: 0,
            ref_id: 0,
            ref_uid: 0,
        }
    }
}

impl QuickSlot {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(self.r#type);
        w.write_u8(self.slot);
        w.write_i32(self.ref_id);
        w.write_i64(self.ref_uid);
        w.write_bool(false);
        w.write_i64(0);
        w.write_u16(0xFFFF);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.r#type = r.read_u8()?;
        out.slot = r.read_u8()?;
        out.ref_id = r.read_i32()?;
        out.ref_uid = r.read_i64()?;
        let _ = r.read_bool()?;
        let _ = r.read_i64()?;
        let _ = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Value of the learned-skill map, element reader. Shared by 2698
/// and 2007; the map key is the skill index.
#[derive(Debug, Clone, PartialEq)]
pub struct LearnedSkill {
    pub skill_index: u16,
    pub level: u8,
    pub speech: String,
    pub locked: bool,
    // +0x21, toggled by 2152
    pub show_cooltime: bool,
}

impl Default for LearnedSkill {
    fn default() -> Self {
        Self {
            skill_index: 0,
            level: 0,
            speech: String::new(),
            locked: false,
            show_cooltime: false,
        }
    }
}

impl LearnedSkill {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u16(self.skill_index);
        w.write_u8(self.level);
        w.write_wstring(&self.speech);
        w.write_bool(self.locked);
        w.write_bool(self.show_cooltime);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.skill_index = r.read_u16()?;
        out.level = r.read_u8()?;
        out.speech = r.read_wstring()?;
        out.locked = r.read_bool()?;
        out.show_cooltime = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Element of the 2697 request vector: tag 0x0F, then the pair.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillLevel {
    pub skill_index: u16,
    pub level: u8,
}

impl Default for SkillLevel {
    fn default() -> Self {
        Self {
            skill_index: 0,
            level: 0,
        }
    }
}

impl SkillLevel {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bytes(&[0x0f]);
        w.write_u16(self.skill_index);
        w.write_u8(self.level);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        r.expect_bytes(&[0x0f])?;
        out.skill_index = r.read_u16()?;
        out.level = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2050: `eEGS_LEARN_SKILL_REQ`.
/// Sender: A client routine sKindNameIndex, a client routine ucLevel.
#[derive(Debug, Clone, PartialEq)]
pub struct LearnSkillReq {
    pub header: u32,
    pub skill_index: u16,
    pub level: u8,
}

impl Default for LearnSkillReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            skill_index: 0,
            level: 1,
        }
    }
}

impl LearnSkillReq {
    pub const OPCODE: u32 = 2050;
    pub const CLIENT_NAME: &'static str = "eEGS_LEARN_SKILL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u16(self.skill_index);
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
        out.skill_index = r.read_u16()?;
        out.level = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LearnSkillReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2051: `eEGS_LEARN_SKILL_ACK`.
/// On_eEGS_LEARN_SKILL_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct LearnSkillAck {
    pub result: i32,
    pub skill_index: u16,
    pub level: u8,
    pub remain_sp: i32,
    pub remain_gold: i64,
}

impl Default for LearnSkillAck {
    fn default() -> Self {
        Self {
            result: 0,
            skill_index: 0,
            level: 1,
            remain_sp: 100,
            remain_gold: 10000,
        }
    }
}

impl LearnSkillAck {
    pub const OPCODE: u32 = 2051;
    pub const CLIENT_NAME: &'static str = "eEGS_LEARN_SKILL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u16(self.skill_index);
        w.write_u8(self.level);
        w.write_i32(self.remain_sp);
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
        out.skill_index = r.read_u16()?;
        out.level = r.read_u8()?;
        out.remain_sp = r.read_i32()?;
        out.remain_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LearnSkillAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2117: `eEGS_UPDATE_SKILL_LOCKED_REQ`.
/// Sender: A client routine sKindNameIndex, a client routine bLocked.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateSkillLockedReq {
    pub header: u32,
    pub skill_index: i16,
    pub locked: bool,
}

impl Default for UpdateSkillLockedReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            skill_index: 0,
            locked: false,
        }
    }
}

impl UpdateSkillLockedReq {
    pub const OPCODE: u32 = 2117;
    pub const CLIENT_NAME: &'static str = "eEGS_UPDATE_SKILL_LOCKED_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.skill_index);
        w.write_bool(self.locked);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.skill_index = r.read_i16()?;
        out.locked = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UpdateSkillLockedReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2118: `eEGS_UPDATE_SKILL_LOCKED_ACK`.
/// On_eEGS_UPDATE_SKILL_LOCKED_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateSkillLockedAck {
    pub result: i32,
    pub skill_index: i16,
    pub locked: bool,
}

impl Default for UpdateSkillLockedAck {
    fn default() -> Self {
        Self {
            result: 0,
            skill_index: 0,
            locked: false,
        }
    }
}

impl UpdateSkillLockedAck {
    pub const OPCODE: u32 = 2118;
    pub const CLIENT_NAME: &'static str = "eEGS_UPDATE_SKILL_LOCKED_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i16(self.skill_index);
        w.write_bool(self.locked);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.skill_index = r.read_i16()?;
        out.locked = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UpdateSkillLockedAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2053: `eEGS_MODIFY_SKILL_SPEECH_REQ`.
/// Sender: A client routine sKindNameIndex, a client routine strSpeech (J-wstring).
#[derive(Debug, Clone, PartialEq)]
pub struct ModifySkillSpeechReq {
    pub header: u32,
    pub skill_index: u16,
    pub speech: String,
}

impl Default for ModifySkillSpeechReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            skill_index: 0,
            speech: String::new(),
        }
    }
}

impl ModifySkillSpeechReq {
    pub const OPCODE: u32 = 2053;
    pub const CLIENT_NAME: &'static str = "eEGS_MODIFY_SKILL_SPEECH_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u16(self.skill_index);
        w.write_wstring(&self.speech);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.skill_index = r.read_u16()?;
        out.speech = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ModifySkillSpeechReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2054: `eEGS_MODIFY_SKILL_SPEECH_ACK`.
/// On_eEGS_MODIFY_SKILL_SPEECH_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct ModifySkillSpeechAck {
    pub result: i32,
    pub skill_index: u16,
    pub speech: String,
}

impl Default for ModifySkillSpeechAck {
    fn default() -> Self {
        Self {
            result: 0,
            skill_index: 0,
            speech: String::new(),
        }
    }
}

impl ModifySkillSpeechAck {
    pub const OPCODE: u32 = 2054;
    pub const CLIENT_NAME: &'static str = "eEGS_MODIFY_SKILL_SPEECH_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u16(self.skill_index);
        w.write_wstring(&self.speech);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.skill_index = r.read_u16()?;
        out.speech = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ModifySkillSpeechAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2055: `eEGS_DELETE_SKILL_SPEECH_REQ`.
/// Sender: A client routine sKindNameIndex.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteSkillSpeechReq {
    pub header: u32,
    pub skill_index: u16,
}

impl Default for DeleteSkillSpeechReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            skill_index: 0,
        }
    }
}

impl DeleteSkillSpeechReq {
    pub const OPCODE: u32 = 2055;
    pub const CLIENT_NAME: &'static str = "eEGS_DELETE_SKILL_SPEECH_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u16(self.skill_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.skill_index = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DeleteSkillSpeechReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2056: `eEGS_DELETE_SKILL_SPEECH_ACK`.
/// On_eEGS_DELETE_SKILL_SPEECH_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteSkillSpeechAck {
    pub result: i32,
    pub skill_index: u16,
}

impl Default for DeleteSkillSpeechAck {
    fn default() -> Self {
        Self {
            result: 0,
            skill_index: 0,
        }
    }
}

impl DeleteSkillSpeechAck {
    pub const OPCODE: u32 = 2056;
    pub const CLIENT_NAME: &'static str = "eEGS_DELETE_SKILL_SPEECH_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u16(self.skill_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.skill_index = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DeleteSkillSpeechAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2280: `eEGS_INIT_SKILL_NOT`.
/// Handler. Assert a client routine: iMarginAP >> mapSkill.
#[derive(Debug, Clone, PartialEq)]
pub struct InitSkillNot {
    pub result: i32,
    // iMarginAP
    pub sp: i32,
    // mapSkill
    pub skills: std::collections::BTreeMap<u16, LearnedSkill>,
}

impl Default for InitSkillNot {
    fn default() -> Self {
        Self {
            result: 0,
            sp: 0,
            skills: std::collections::BTreeMap::new(),
        }
    }
}

impl InitSkillNot {
    pub const OPCODE: u32 = 2280;
    pub const CLIENT_NAME: &'static str = "eEGS_INIT_SKILL_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.sp);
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
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.sp = r.read_i32()?;
        out.skills = r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for InitSkillNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2111: `eEGS_USE_LEARN_SKILL_ITEM_REQ`.
/// Sender: A client routine item uid, a client routine skill id (4 bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct UseLearnSkillItemReq {
    pub header: u32,
    pub item_uid: i64,
    pub skill_id: i32,
}

impl Default for UseLearnSkillItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            skill_id: 0,
        }
    }
}

impl UseLearnSkillItemReq {
    pub const OPCODE: u32 = 2111;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_LEARN_SKILL_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i32(self.skill_id);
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
        out.skill_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseLearnSkillItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2112: `eEGS_USE_LEARN_SKILL_ITEM_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct UseLearnSkillItemAck {
    pub result: i32,
    pub skill_id: i16,
    pub skill_level: u8,
    pub item_code: i32,
    pub count: i32,
    pub items: Vec<Item>,
    pub sp: i32,
}

impl Default for UseLearnSkillItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            skill_id: 0,
            skill_level: 1,
            item_code: 0,
            count: 1,
            items: Vec::new(),
            sp: 0,
        }
    }
}

impl UseLearnSkillItemAck {
    pub const OPCODE: u32 = 2112;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_LEARN_SKILL_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i16(self.skill_id);
        w.write_u8(self.skill_level);
        w.write_i32(self.item_code);
        w.write_i32(self.count);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i32(self.sp);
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
        out.skill_id = r.read_i16()?;
        out.skill_level = r.read_u8()?;
        out.item_code = r.read_i32()?;
        out.count = r.read_i32()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.sp = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseLearnSkillItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2109: `eEGS_INSERT_AP_NOT`.
/// Handler: reads iTotalAp (written to player +0x88, delta printed
/// in chat as iTotalAp - old_total) then iMarginAp (written to player +0x8C).
#[derive(Debug, Clone, PartialEq)]
pub struct InsertApNot {
    pub total_ap: i32,
    pub current_ap: i32,
}

impl Default for InsertApNot {
    fn default() -> Self {
        Self {
            total_ap: 0,
            current_ap: 0,
        }
    }
}

impl InsertApNot {
    pub const OPCODE: u32 = 2109;
    pub const CLIENT_NAME: &'static str = "eEGS_INSERT_AP_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.total_ap);
        w.write_i32(self.current_ap);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.total_ap = r.read_i32()?;
        out.current_ap = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for InsertApNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2697: `eEGS_LEARN_SKILL_LIST_REQ`.
/// Sender. Uncompressed captures carry 0x7FFFFFFF; larger batches
/// (many skill points) are zlib-compressed by the client and decode without it.
#[derive(Debug, Clone, PartialEq)]
pub struct LearnSkillListReq {
    pub header: u32,
    pub skills: Vec<SkillLevel>,
}

impl Default for LearnSkillListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            skills: Vec::new(),
        }
    }
}

impl LearnSkillListReq {
    pub const OPCODE: u32 = 2697;
    pub const CLIENT_NAME: &'static str = "eEGS_LEARN_SKILL_LIST_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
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
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.skills = r.read_tagged_vector(|r| Ok(SkillLevel::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LearnSkillListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2698: `eEGS_LEARN_SKILL_LIST_ACK`.
/// On_opcode_2698 a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct LearnSkillListAck {
    pub result: i32,
    pub skills: std::collections::BTreeMap<u16, LearnedSkill>,
    pub remain_sp: i32,
    pub remain_gold: i64,
}

impl Default for LearnSkillListAck {
    fn default() -> Self {
        Self {
            result: 0,
            skills: std::collections::BTreeMap::new(),
            remain_sp: 100,
            remain_gold: 10000,
        }
    }
}

impl LearnSkillListAck {
    pub const OPCODE: u32 = 2698;
    pub const CLIENT_NAME: &'static str = "eEGS_LEARN_SKILL_LIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.skills.len() as u32);
        for (k, v) in &self.skills {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u16(*k);
            v.encode(w);
        }
        w.write_i32(self.remain_sp);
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
        out.skills = r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?;
        out.remain_sp = r.read_i32()?;
        out.remain_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LearnSkillListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2152: `eEGS_SKILL_UPDATE_SHOWCOOLTIME_REQ`.
/// Sender. Assert a client routine: sSkillKindNameIdx << bShowCoolTime.
/// Fire-and-forget: client applies locally; 2153 has no handler.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillUpdateShowCoolTimeReq {
    pub header: u32,
    // sSkillKindNameIdx
    pub skill_index: u16,
    // bShowCoolTime
    pub show_cooltime: bool,
}

impl Default for SkillUpdateShowCoolTimeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            skill_index: 0,
            show_cooltime: false,
        }
    }
}

impl SkillUpdateShowCoolTimeReq {
    pub const OPCODE: u32 = 2152;
    pub const CLIENT_NAME: &'static str = "eEGS_SKILL_UPDATE_SHOWCOOLTIME_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u16(self.skill_index);
        w.write_bool(self.show_cooltime);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.skill_index = r.read_u16()?;
        out.show_cooltime = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SkillUpdateShowCoolTimeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2302: `eEGS_READJUST_QUALITY_REQ`.
/// Sender: two i64 item UIDs (target equipment + readjust scroll).
#[derive(Debug, Clone, PartialEq)]
pub struct ReadjustQualityReq {
    pub header: u32,
    pub target_item_uid: i64,
    pub material_item_uid: i64,
}

impl Default for ReadjustQualityReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_item_uid: 0,
            material_item_uid: 0,
        }
    }
}

impl ReadjustQualityReq {
    pub const OPCODE: u32 = 2302;
    pub const CLIENT_NAME: &'static str = "eEGS_READJUST_QUALITY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.target_item_uid);
        w.write_i64(self.material_item_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.target_item_uid = r.read_i64()?;
        out.material_item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ReadjustQualityReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2303: `eEGS_READJUST_QUALITY_ACK`.
/// JAppPageReadjustQuality::OneEGS_READJUST_QUALITY_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadjustQualityAck {
    pub result: i32,
    // A client routine (must be non-empty on result 0)
    pub items: Vec<Item>,
}

impl Default for ReadjustQualityAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl ReadjustQualityAck {
    pub const OPCODE: u32 = 2303;
    pub const CLIENT_NAME: &'static str = "eEGS_READJUST_QUALITY_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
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
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ReadjustQualityAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2384: `eEGS_INIT_PROFICIENCY_REQ`.
/// Sender: i64 item UID + i32 proficiency index.
#[derive(Debug, Clone, PartialEq)]
pub struct InitProficiencyReq {
    pub header: u32,
    pub item_uid: i64,
    pub pf_index: i32,
}

impl Default for InitProficiencyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            pf_index: 0,
        }
    }
}

impl InitProficiencyReq {
    pub const OPCODE: u32 = 2384;
    pub const CLIENT_NAME: &'static str = "eEGS_INIT_PROFICIENCY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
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
        out.item_uid = r.read_i64()?;
        out.pf_index = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for InitProficiencyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2385: `eEGS_INIT_PROFICIENCY_ACK`.
/// Handler. Assert a client routine: nItemUID >> vecItem >> iPfIndex >> mapSkill.
#[derive(Debug, Clone, PartialEq)]
pub struct InitProficiencyAck {
    pub result: i32,
    // nItemUID
    pub item_uid: i64,
    // vecItem
    pub items: Vec<Item>,
    // iPfIndex
    pub pf_index: i32,
    // mapSkill
    pub skills: std::collections::BTreeMap<u16, LearnedSkill>,
}

impl Default for InitProficiencyAck {
    fn default() -> Self {
        Self {
            result: 0,
            item_uid: 0,
            items: Vec::new(),
            pf_index: 0,
            skills: std::collections::BTreeMap::new(),
        }
    }
}

impl InitProficiencyAck {
    pub const OPCODE: u32 = 2385;
    pub const CLIENT_NAME: &'static str = "eEGS_INIT_PROFICIENCY_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.item_uid);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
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
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.item_uid = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.pf_index = r.read_i32()?;
        out.skills = r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for InitProficiencyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2577: `eEGS_DUALSKILL_EXPIRE_NOT`.
/// Handler. Assert a client routine: sCurDualSkillIndex.
#[derive(Debug, Clone, PartialEq)]
pub struct DualSkillExpireNot {
    pub cur_dual_skill_index: u16,
}

impl Default for DualSkillExpireNot {
    fn default() -> Self {
        Self {
            cur_dual_skill_index: 0,
        }
    }
}

impl DualSkillExpireNot {
    pub const OPCODE: u32 = 2577;
    pub const CLIENT_NAME: &'static str = "eEGS_DUALSKILL_EXPIRE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u16(self.cur_dual_skill_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.cur_dual_skill_index = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DualSkillExpireNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2578: `eEGS_DUALSKILL_ACTIVE_NOT`.
/// Handler. Assert a client routine: nExtendTime >> sAddDay >> sCurDualSkillIndex >> nItemID.
#[derive(Debug, Clone, PartialEq)]
pub struct DualSkillActiveNot {
    // nExtendTime (remaining duration)
    pub extend_time: i64,
    // sAddDay
    pub add_day: u16,
    // sCurDualSkillIndex
    pub cur_dual_skill_index: u16,
    // nItemID
    pub item_id: u32,
}

impl Default for DualSkillActiveNot {
    fn default() -> Self {
        Self {
            extend_time: 0,
            add_day: 0,
            cur_dual_skill_index: 0,
            item_id: 0,
        }
    }
}

impl DualSkillActiveNot {
    pub const OPCODE: u32 = 2578;
    pub const CLIENT_NAME: &'static str = "eEGS_DUALSKILL_ACTIVE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.extend_time);
        w.write_u16(self.add_day);
        w.write_u16(self.cur_dual_skill_index);
        w.write_u32(self.item_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.extend_time = r.read_i64()?;
        out.add_day = r.read_u16()?;
        out.cur_dual_skill_index = r.read_u16()?;
        out.item_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DualSkillActiveNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2579: `eEGS_DUALSKILL_CHANGE_INDEX_REQ`.
/// Sender: u16 sDualSkillIndex (0 or 1).
#[derive(Debug, Clone, PartialEq)]
pub struct DualSkillChangeIndexReq {
    pub header: u32,
    pub dual_skill_index: u16,
}

impl Default for DualSkillChangeIndexReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            dual_skill_index: 0,
        }
    }
}

impl DualSkillChangeIndexReq {
    pub const OPCODE: u32 = 2579;
    pub const CLIENT_NAME: &'static str = "eEGS_DUALSKILL_CHANGE_INDEX_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u16(self.dual_skill_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.dual_skill_index = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DualSkillChangeIndexReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2580: `eEGS_DUALSKILL_CHANGE_INDEX_ACK`.
/// Handler. Assert a client routine: mapLearnSkill >> vecQuickSlot >> nMarginAP >> sDualSkillIndex.
#[derive(Debug, Clone, PartialEq)]
pub struct DualSkillChangeIndexAck {
    pub result: i32,
    // mapLearnSkill
    pub skills: std::collections::BTreeMap<u16, LearnedSkill>,
    // vecQuickSlot
    pub quickslots: Vec<QuickSlot>,
    // nMarginAP
    pub remain_sp: i32,
    // sDualSkillIndex
    pub dual_skill_index: u16,
}

impl Default for DualSkillChangeIndexAck {
    fn default() -> Self {
        Self {
            result: 0,
            skills: std::collections::BTreeMap::new(),
            quickslots: Vec::new(),
            remain_sp: 0,
            dual_skill_index: 0,
        }
    }
}

impl DualSkillChangeIndexAck {
    pub const OPCODE: u32 = 2580;
    pub const CLIENT_NAME: &'static str = "eEGS_DUALSKILL_CHANGE_INDEX_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.skills.len() as u32);
        for (k, v) in &self.skills {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u16(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.quickslots.len() as u32);
        for item in &self.quickslots {
            item.encode(w);
        }
        w.write_i32(self.remain_sp);
        w.write_u16(self.dual_skill_index);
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
        out.skills = r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?;
        out.quickslots = r.read_tagged_vector(|r| Ok(QuickSlot::decode(r)?))?;
        out.remain_sp = r.read_i32()?;
        out.dual_skill_index = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DualSkillChangeIndexAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

