// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/system.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - System domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::messages::character::CharacterWorldDetails;
use crate::messages::skills::LearnedSkill;
use crate::types::Item;

/// Opcode 2594: `eEGS_HTTPNOTICE_CHECK_REQ`.
/// Captured bodies are empty.
#[derive(Debug, Clone, PartialEq)]
pub struct HttpNoticeCheckReq {
}

impl Default for HttpNoticeCheckReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl HttpNoticeCheckReq {
    pub const OPCODE: u32 = 2594;
    pub const CLIENT_NAME: &'static str = "eEGS_HTTPNOTICE_CHECK_REQ";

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

impl crate::Message for HttpNoticeCheckReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2595: `eEGS_HTTPNOTICE_CHECK_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct HttpNoticeCheckAck {
    pub result: i32,
    // bWatch
    pub watch: bool,
}

impl Default for HttpNoticeCheckAck {
    fn default() -> Self {
        Self {
            result: 0,
            watch: false,
        }
    }
}

impl HttpNoticeCheckAck {
    pub const OPCODE: u32 = 2595;
    pub const CLIENT_NAME: &'static str = "eEGS_HTTPNOTICE_CHECK_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_bool(self.watch);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.watch = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for HttpNoticeCheckAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2216: `eEGS_PLAY_OPTION_UPDATE_REQ`.
/// Sender: A client routine uid, then a struct whose 0x1E tag
/// writes no byte. Captures carry no header. The struct is kept raw.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayOptionUpdateReq {
    pub char_uid: i64,
    pub raw: Vec<u8>,
}

impl Default for PlayOptionUpdateReq {
    fn default() -> Self {
        Self {
            char_uid: 0,
            raw: Vec::new(),
        }
    }
}

impl PlayOptionUpdateReq {
    pub const OPCODE: u32 = 2216;
    pub const CLIENT_NAME: &'static str = "eEGS_PLAY_OPTION_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_uid);
        w.write_bytes(&self.raw);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.char_uid = r.read_i64()?;
        out.raw = r.read_rest().to_vec();
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PlayOptionUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2406: `eEGS_CHAR_VERIFY_STAT_REQ`.
/// Sender writes one struct; captures mostly carry the header.
#[derive(Debug, Clone, PartialEq)]
pub struct CharVerifyStatReq {
    pub header: u32,
    pub raw_payload: Vec<u8>,
}

impl Default for CharVerifyStatReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            raw_payload: Vec::new(),
        }
    }
}

impl CharVerifyStatReq {
    pub const OPCODE: u32 = 2406;
    pub const CLIENT_NAME: &'static str = "eEGS_CHAR_VERIFY_STAT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_bytes(&self.raw_payload);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.raw_payload = r.read_rest().to_vec();
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CharVerifyStatReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2407: `eEGS_CHAR_VERIFY_STAT_ACK`.
/// On_eEGS_CHAR_VERIFY_STAT_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct CharVerifyStatAck {
    pub result: i32,
}

impl Default for CharVerifyStatAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl CharVerifyStatAck {
    pub const OPCODE: u32 = 2407;
    pub const CLIENT_NAME: &'static str = "eEGS_CHAR_VERIFY_STAT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CharVerifyStatAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5087: `eERC_LEVEL_UP_NOT`.
/// On_eERC_LEVEL_UP_NOT a client routine. Reader reads the AP array first,
/// then the fixed fields; the handler indexes the array to write the player's
/// remaining AP. The 0x1E and array tag checks consume no byte.
/// Build it with darkblood.games.progression.level_up_not.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelUpNot {
    // both entries hold the remaining AP, as in 2007
    pub ap_slots: Vec<u32>,
    pub char_uid: i64,
    pub new_level: u8,
    pub exp: u32,
    pub total_ap: u32,
    pub flag: bool,
}

impl Default for LevelUpNot {
    fn default() -> Self {
        Self {
            ap_slots: Vec::new(),
            char_uid: 0,
            new_level: 1,
            exp: 0,
            total_ap: 0,
            flag: true,
        }
    }
}

impl LevelUpNot {
    pub const OPCODE: u32 = 5087;
    pub const CLIENT_NAME: &'static str = "eERC_LEVEL_UP_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_varuint(self.ap_slots.len() as u32);
        for item in &self.ap_slots {
            w.write_u32(*item);
        }
        w.write_i64(self.char_uid);
        w.write_u8(self.new_level);
        w.write_u32(self.exp);
        w.write_u32(self.total_ap);
        w.write_bool(self.flag);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.ap_slots = r.read_vector(|r| Ok(r.read_u32()?))?;
        out.char_uid = r.read_i64()?;
        out.new_level = r.read_u8()?;
        out.exp = r.read_u32()?;
        out.total_ap = r.read_u32()?;
        out.flag = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LevelUpNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5086: `eERC_CHANGE_EXP_NOT`.
/// On_eERC_CHANGE_EXP_NOT a client routine (assert: nExpTotal >> jGainExp).
/// jGainExp (ctor, formatter): 8 x i32 + wstr.
/// total_gain_exp == -1 triggers GAME_238 (ascension required to gain EXP).
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeExpNot {
    // nExpTotal, written to player +0x78
    pub exp_total: i32,
    // +0x04 GAME_809 ("Basic %d"); nonzero enables breakdown
    pub basic_exp: i32,
    // +0x08 GAME_038 ("You've Gained %d EXP")
    pub total_gain_exp: i32,
    // +0x0C GAME_813 ("Bonus %d")
    pub bonus_exp: i32,
    // +0x10 GAME_811 ("Party %d")
    pub party_exp: i32,
    // +0x14 GAME_810 ("Difficulty %d")
    pub difficulty_exp: i32,
    // +0x18 UI_PUB_064 ("Guild Skill Reward: %d")
    pub guild_skill_exp: i32,
    // +0x1C UI_JP_QA_004 ("PC Bang %d")
    pub pcb_exp: i32,
    // +0x20 debug log text (ctor default "NULL")
    pub exp_log: String,
}

impl Default for ChangeExpNot {
    fn default() -> Self {
        Self {
            exp_total: 0,
            basic_exp: 0,
            total_gain_exp: 0,
            bonus_exp: 0,
            party_exp: 0,
            difficulty_exp: 0,
            guild_skill_exp: 0,
            pcb_exp: 0,
            exp_log: String::new(),
        }
    }
}

impl ChangeExpNot {
    pub const OPCODE: u32 = 5086;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_EXP_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.exp_total);
        w.write_i32(0);
        w.write_i32(self.basic_exp);
        w.write_i32(self.total_gain_exp);
        w.write_i32(self.bonus_exp);
        w.write_i32(self.party_exp);
        w.write_i32(self.difficulty_exp);
        w.write_i32(self.guild_skill_exp);
        w.write_i32(self.pcb_exp);
        w.write_wstring(&self.exp_log);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.exp_total = r.read_i32()?;
        let _ = r.read_i32()?;
        out.basic_exp = r.read_i32()?;
        out.total_gain_exp = r.read_i32()?;
        out.bonus_exp = r.read_i32()?;
        out.party_exp = r.read_i32()?;
        out.difficulty_exp = r.read_i32()?;
        out.guild_skill_exp = r.read_i32()?;
        out.pcb_exp = r.read_i32()?;
        out.exp_log = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeExpNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2310: `eEGS_CHAR_NICK_CHANGE_REQ`.
/// Sender: i64 rename item UID (dialog+0xB8),
/// then J-wstring new nickname (item consumed in 2311 vecItemOut).
#[derive(Debug, Clone, PartialEq)]
pub struct CharNickChangeReq {
    pub header: u32,
    pub item_uid: i64,
    pub new_name: String,
}

impl Default for CharNickChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            new_name: String::new(),
        }
    }
}

impl CharNickChangeReq {
    pub const OPCODE: u32 = 2310;
    pub const CLIENT_NAME: &'static str = "eEGS_CHAR_NICK_CHANGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_wstring(&self.new_name);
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
        out.new_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CharNickChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2311: `eEGS_CHAR_NICK_CHANGE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct CharNickChangeAck {
    pub result: i32,
    pub items: Vec<Item>,
    pub new_name: String,
}

impl Default for CharNickChangeAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            new_name: String::new(),
        }
    }
}

impl CharNickChangeAck {
    pub const OPCODE: u32 = 2311;
    pub const CLIENT_NAME: &'static str = "eEGS_CHAR_NICK_CHANGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_wstring(&self.new_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.new_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CharNickChangeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2319: `eEGS_KEYBOARD_SET_CUSTOM_KEY_REQ`.
/// Sender: writes REQUEST_HEADER + wstr.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardSetCustomKeyReq {
    pub header: u32,
    pub keys: String,
}

impl Default for KeyboardSetCustomKeyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            keys: String::new(),
        }
    }
}

impl KeyboardSetCustomKeyReq {
    pub const OPCODE: u32 = 2319;
    pub const CLIENT_NAME: &'static str = "eEGS_KEYBOARD_SET_CUSTOM_KEY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.keys);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.keys = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for KeyboardSetCustomKeyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2320: `eEGS_KEYBOARD_SET_CUSTOM_KEY_ACK`.
/// Handler (assert: strCustomKey, reads u32 result + wstr).
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardSetCustomKeyAck {
    pub result: u32,
    pub keys: String,
}

impl Default for KeyboardSetCustomKeyAck {
    fn default() -> Self {
        Self {
            result: 0,
            keys: String::new(),
        }
    }
}

impl KeyboardSetCustomKeyAck {
    pub const OPCODE: u32 = 2320;
    pub const CLIENT_NAME: &'static str = "eEGS_KEYBOARD_SET_CUSTOM_KEY_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_wstring(&self.keys);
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
        out.keys = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for KeyboardSetCustomKeyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2335: `eEGS_TITLE_CHANGE_REQ`.
/// Sender: one 4-byte value.
#[derive(Debug, Clone, PartialEq)]
pub struct TitleChangeReq {
    pub header: u32,
    pub title_id: i32,
}

impl Default for TitleChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            title_id: 0,
        }
    }
}

impl TitleChangeReq {
    pub const OPCODE: u32 = 2335;
    pub const CLIENT_NAME: &'static str = "eEGS_TITLE_CHANGE_REQ";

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

impl crate::Message for TitleChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2336: `eEGS_TITLE_CHANGE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct TitleChangeAck {
    pub result: i32,
    pub title_id: i32,
}

impl Default for TitleChangeAck {
    fn default() -> Self {
        Self {
            result: 0,
            title_id: 0,
        }
    }
}

impl TitleChangeAck {
    pub const OPCODE: u32 = 2336;
    pub const CLIENT_NAME: &'static str = "eEGS_TITLE_CHANGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.title_id);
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
        out.title_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TitleChangeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2327: `eEGS_ACHIEVE_GET_LIST_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct AchieveGetListReq {
    pub header: u32,
}

impl Default for AchieveGetListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl AchieveGetListReq {
    pub const OPCODE: u32 = 2327;
    pub const CLIENT_NAME: &'static str = "eEGS_ACHIEVE_GET_LIST_REQ";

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

impl crate::Message for AchieveGetListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Achievement state, struct. The id is JHashString(AchieveID), as
/// loaded. The bool is sent as "completed" and the i32 as 0;
/// neither is confirmed. The time is assumed to be Unix seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct AchieveEntry {
    pub achieve_hash: u32,
    pub completed_at: i64,
}

impl Default for AchieveEntry {
    fn default() -> Self {
        Self {
            achieve_hash: 0,
            completed_at: 0,
        }
    }
}

impl AchieveEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.achieve_hash);
        w.write_bool(true);
        w.write_i32(0);
        w.write_i64(self.completed_at);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.achieve_hash = r.read_u32()?;
        let _ = r.read_bool()?;
        let _ = r.read_i32()?;
        out.completed_at = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Title entry (vecTitleList in 2328/2330 asserts).
/// 13-byte raw block: A client routine looks up the first u32 (title_id)
/// and announces UI_2660. Remaining 9 bytes not confirmed.
#[derive(Debug, Clone, PartialEq)]
pub struct AchieveCompletion {
    pub achieve_hash: u32,
}

impl Default for AchieveCompletion {
    fn default() -> Self {
        Self {
            achieve_hash: 0,
        }
    }
}

impl AchieveCompletion {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.achieve_hash);
        w.write_bytes(&[0u8; 9]);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.achieve_hash = r.read_u32()?;
        let _ = r.read_array::<9>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2328: `eEGS_ACHIEVE_GET_LIST_ACK`.
/// Handler (assert: jAchieveTotalInfo >> vecTitleList).
/// Reader reads divisions, completed, and a trailing bool (+0x18,
/// ignored by consumer a client routine), then vecTitleList.
#[derive(Debug, Clone, PartialEq)]
pub struct AchieveGetListAck {
    pub result: i32,
    // A client routine: division -> counter
    pub divisions: std::collections::BTreeMap<u32, i64>,
    // A client routine
    pub completed: std::collections::BTreeMap<u32, AchieveEntry>,
    pub completions: Vec<AchieveCompletion>,
}

impl Default for AchieveGetListAck {
    fn default() -> Self {
        Self {
            result: 0,
            divisions: std::collections::BTreeMap::new(),
            completed: std::collections::BTreeMap::new(),
            completions: Vec::new(),
        }
    }
}

impl AchieveGetListAck {
    pub const OPCODE: u32 = 2328;
    pub const CLIENT_NAME: &'static str = "eEGS_ACHIEVE_GET_LIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.divisions.len() as u32);
        for (k, v) in &self.divisions {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_i64(*v);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.completed.len() as u32);
        for (k, v) in &self.completed {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            v.encode(w);
        }
        w.write_bool(false);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.completions.len() as u32);
        for item in &self.completions {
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
        out.divisions = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i64()?))?;
        out.completed = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(AchieveEntry::decode(r)?))?;
        let _ = r.read_bool()?;
        out.completions = r.read_tagged_vector(|r| Ok(AchieveCompletion::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AchieveGetListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2444: `eEGS_ACHIEVE_UPDATE_REQ`.
/// Sender: hashes of achievements the client completed itself
/// (group/hidden). Answered by 2445. Not yet observed live.
#[derive(Debug, Clone, PartialEq)]
pub struct AchieveUpdateReq {
    pub header: u32,
    pub hashes: Vec<u32>,
}

impl Default for AchieveUpdateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            hashes: Vec::new(),
        }
    }
}

impl AchieveUpdateReq {
    pub const OPCODE: u32 = 2444;
    pub const CLIENT_NAME: &'static str = "eEGS_ACHIEVE_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.hashes.len() as u32);
        for item in &self.hashes {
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
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.hashes = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AchieveUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2446: `eEGS_ACHIEVE_DIV_UPDATE_REQ`.
/// Sent after a dungeon run; captures carry no header. Per-run deltas
/// (division 24: 192, 194, 70, ...).
#[derive(Debug, Clone, PartialEq)]
pub struct AchieveDivUpdateReq {
    pub amounts: std::collections::BTreeMap<u32, i64>,
}

impl Default for AchieveDivUpdateReq {
    fn default() -> Self {
        Self {
            amounts: std::collections::BTreeMap::new(),
        }
    }
}

impl AchieveDivUpdateReq {
    pub const OPCODE: u32 = 2446;
    pub const CLIENT_NAME: &'static str = "eEGS_ACHIEVE_DIV_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.amounts.len() as u32);
        for (k, v) in &self.amounts {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_i64(*v);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.amounts = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AchieveDivUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2329: `eEGS_ACHIEVE_CHANGE_NOT`.
/// Handler (assert a client routine: mapAchieveChangeProg >>
/// mapAchieveDailyChangeProg >> mapAchieveDivChangeFailed).
/// All 3 maps (u32, i64).
#[derive(Debug, Clone, PartialEq)]
pub struct AchieveChangeNot {
    // overwrites division counter
    pub change_prog: std::collections::BTreeMap<u32, i64>,
    // read and freed on client
    pub daily_change_prog: std::collections::BTreeMap<u32, i64>,
    // adds delta to division counter
    pub div_change_failed: std::collections::BTreeMap<u32, i64>,
}

impl Default for AchieveChangeNot {
    fn default() -> Self {
        Self {
            change_prog: std::collections::BTreeMap::new(),
            daily_change_prog: std::collections::BTreeMap::new(),
            div_change_failed: std::collections::BTreeMap::new(),
        }
    }
}

impl AchieveChangeNot {
    pub const OPCODE: u32 = 2329;
    pub const CLIENT_NAME: &'static str = "eEGS_ACHIEVE_CHANGE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.change_prog.len() as u32);
        for (k, v) in &self.change_prog {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_i64(*v);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.daily_change_prog.len() as u32);
        for (k, v) in &self.daily_change_prog {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_i64(*v);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.div_change_failed.len() as u32);
        for (k, v) in &self.div_change_failed {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_i64(*v);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.change_prog = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i64()?))?;
        out.daily_change_prog = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i64()?))?;
        out.div_change_failed = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AchieveChangeNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2330: `eEGS_ACHIEVE_COMPLETE_NOT`.
/// Handler: entries applied to the
/// achievement page, then completion blocks whose first u32 is
/// looked up to print the completion message.
#[derive(Debug, Clone, PartialEq)]
pub struct AchieveCompleteNot {
    pub entries: Vec<AchieveEntry>,
    pub completions: Vec<AchieveCompletion>,
}

impl Default for AchieveCompleteNot {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            completions: Vec::new(),
        }
    }
}

impl AchieveCompleteNot {
    pub const OPCODE: u32 = 2330;
    pub const CLIENT_NAME: &'static str = "eEGS_ACHIEVE_COMPLETE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.entries.len() as u32);
        for item in &self.entries {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.completions.len() as u32);
        for item in &self.completions {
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
        out.entries = r.read_tagged_vector(|r| Ok(AchieveEntry::decode(r)?))?;
        out.completions = r.read_tagged_vector(|r| Ok(AchieveCompletion::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AchieveCompleteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2283: `eEGS_PROMOTION_NOT`.
/// Handler. Assert a client routine: ucJob >> iMarginAp >> mapLearnSkill.
/// to reset/apply skills and prints
/// GAME_241 ("Class has been changed") and UI_1060 ("A skill has been initialized").
#[derive(Debug, Clone, PartialEq)]
pub struct PromotionNot {
    pub result: i32,
    pub new_class: u8,
    pub sp: i32,
    // mapLearnSkill
    pub skills: std::collections::BTreeMap<u16, LearnedSkill>,
}

impl Default for PromotionNot {
    fn default() -> Self {
        Self {
            result: 0,
            new_class: 1,
            sp: 0,
            skills: std::collections::BTreeMap::new(),
        }
    }
}

impl PromotionNot {
    pub const OPCODE: u32 = 2283;
    pub const CLIENT_NAME: &'static str = "eEGS_PROMOTION_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(self.new_class);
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
        out.new_class = r.read_u8()?;
        out.sp = r.read_i32()?;
        out.skills = r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PromotionNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2286: `eEGS_REBIRTH_COIN_CHANGE_NOT`.
/// Handler: owned rebirth coins stored at player +0x7C; a positive
/// difference shows UI_2653 ("received N coins").
#[derive(Debug, Clone, PartialEq)]
pub struct RebirthCoinChangeNot {
    pub result: i32,
    pub coins: i16,
}

impl Default for RebirthCoinChangeNot {
    fn default() -> Self {
        Self {
            result: 0,
            coins: 10,
        }
    }
}

impl RebirthCoinChangeNot {
    pub const OPCODE: u32 = 2286;
    pub const CLIENT_NAME: &'static str = "eEGS_REBIRTH_COIN_CHANGE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i16(self.coins);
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
        out.coins = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RebirthCoinChangeNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2709: `eEGS_USE_ARENA_SP_ITEM_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct UseArenaSpItemReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for UseArenaSpItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl UseArenaSpItemReq {
    pub const OPCODE: u32 = 2709;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_ARENA_SP_ITEM_REQ";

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

impl crate::Message for UseArenaSpItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2710: `eEGS_USE_ARENA_SP_ITEM_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct UseArenaSpItemAck {
    pub result: i32,
    pub consumed_items: Vec<Item>,
    pub arena_sp: i32,
}

impl Default for UseArenaSpItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            consumed_items: Vec::new(),
            arena_sp: 0,
        }
    }
}

impl UseArenaSpItemAck {
    pub const OPCODE: u32 = 2710;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_ARENA_SP_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.consumed_items.len() as u32);
        for item in &self.consumed_items {
            item.encode(w);
        }
        w.write_i32(self.arena_sp);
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
        out.consumed_items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.arena_sp = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseArenaSpItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5256: `eERC_SECOND_PASS_CREATE_REQ`.
/// Sender writes a J-wstring.
#[derive(Debug, Clone, PartialEq)]
pub struct SecondPassCreateReq {
    pub header: u32,
    pub password: String,
}

impl Default for SecondPassCreateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            password: String::new(),
        }
    }
}

impl SecondPassCreateReq {
    pub const OPCODE: u32 = 5256;
    pub const CLIENT_NAME: &'static str = "eERC_SECOND_PASS_CREATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.password);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.password = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SecondPassCreateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5257: `eERC_SECOND_PASS_CREATE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct SecondPassCreateAck {
    pub result: i32,
}

impl Default for SecondPassCreateAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl SecondPassCreateAck {
    pub const OPCODE: u32 = 5257;
    pub const CLIENT_NAME: &'static str = "eERC_SECOND_PASS_CREATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SecondPassCreateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5258: `eERC_SECOND_PASS_MODIFY_REQ`.
/// Sender writes two J-wstrings.
#[derive(Debug, Clone, PartialEq)]
pub struct SecondPassModifyReq {
    pub header: u32,
    pub old_password: String,
    pub new_password: String,
}

impl Default for SecondPassModifyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            old_password: String::new(),
            new_password: String::new(),
        }
    }
}

impl SecondPassModifyReq {
    pub const OPCODE: u32 = 5258;
    pub const CLIENT_NAME: &'static str = "eERC_SECOND_PASS_MODIFY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.old_password);
        w.write_wstring(&self.new_password);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.old_password = r.read_wstring()?;
        out.new_password = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SecondPassModifyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5259: `eERC_SECOND_PASS_MODIFY_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct SecondPassModifyAck {
    pub result: i32,
}

impl Default for SecondPassModifyAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl SecondPassModifyAck {
    pub const OPCODE: u32 = 5259;
    pub const CLIENT_NAME: &'static str = "eERC_SECOND_PASS_MODIFY_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SecondPassModifyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5260: `eERC_SECOND_PASS_AUTH_REQ`.
/// Sender writes a J-wstring.
#[derive(Debug, Clone, PartialEq)]
pub struct SecondPassAuthReq {
    pub header: u32,
    pub password: String,
}

impl Default for SecondPassAuthReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            password: String::new(),
        }
    }
}

impl SecondPassAuthReq {
    pub const OPCODE: u32 = 5260;
    pub const CLIENT_NAME: &'static str = "eERC_SECOND_PASS_AUTH_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.password);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.password = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SecondPassAuthReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5261: `eERC_SECOND_PASS_AUTH_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct SecondPassAuthAck {
    pub result: i32,
}

impl Default for SecondPassAuthAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl SecondPassAuthAck {
    pub const OPCODE: u32 = 5261;
    pub const CLIENT_NAME: &'static str = "eERC_SECOND_PASS_AUTH_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SecondPassAuthAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Struct (5125 GTargetListAck & 5046 vecTargetState element).
/// Applied by JGTarget::Update (log).
#[derive(Debug, Clone, PartialEq)]
pub struct TargetState {
    // +0x00 GTarget UID (matched against JGTarget+0x1C)
    pub target_uid: i32,
    // +0x04 JGTarget+0x370 (gathering/fishing target active)
    pub is_active: bool,
    // +0x05 JGTarget+0x371 (", Jackpot" bonus target)
    pub is_jackpot: bool,
}

impl Default for TargetState {
    fn default() -> Self {
        Self {
            target_uid: 0,
            is_active: false,
            is_jackpot: false,
        }
    }
}

impl TargetState {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.target_uid);
        w.write_bool(self.is_active);
        w.write_bool(self.is_jackpot);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.target_uid = r.read_i32()?;
        out.is_active = r.read_bool()?;
        out.is_jackpot = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5125: `eERC_GTARGET_LIST_ACK`.
/// Dispatcher (schema from tools/codegen/extract_schemas.py).
#[derive(Debug, Clone, PartialEq)]
pub struct GTargetListAck {
    pub result: u32,
    pub targets: Vec<TargetState>,
}

impl Default for GTargetListAck {
    fn default() -> Self {
        Self {
            result: 0,
            targets: Vec::new(),
        }
    }
}

impl GTargetListAck {
    pub const OPCODE: u32 = 5125;
    pub const CLIENT_NAME: &'static str = "eERC_GTARGET_LIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.targets.len() as u32);
        for item in &self.targets {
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
        out.targets = r.read_tagged_vector(|r| Ok(TargetState::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GTargetListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5126: `eERC_CHANGE_GTARGET_NOT`.
/// Dispatcher: same reader as 5125 (result,
/// then "jEvt.Read >> vecTargetState"), applied -> JGTarget::Update.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeGTargetNot {
    pub result: u32,
    pub targets: Vec<TargetState>,
}

impl Default for ChangeGTargetNot {
    fn default() -> Self {
        Self {
            result: 0,
            targets: Vec::new(),
        }
    }
}

impl ChangeGTargetNot {
    pub const OPCODE: u32 = 5126;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_GTARGET_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.targets.len() as u32);
        for item in &self.targets {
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
        out.targets = r.read_tagged_vector(|r| Ok(TargetState::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeGTargetNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5096: `eERC_UPDATE_CHAR_INFO_NOT`.
/// Handler. Sent by the world manager as character details
/// followed by the guild name.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateCharInfoNot {
    pub character: CharacterWorldDetails,
    pub guild_name: String,
}

impl Default for UpdateCharInfoNot {
    fn default() -> Self {
        Self {
            character: crate::messages::character::CharacterWorldDetails::default(),
            guild_name: String::new(),
        }
    }
}

impl UpdateCharInfoNot {
    pub const OPCODE: u32 = 5096;
    pub const CLIENT_NAME: &'static str = "eERC_UPDATE_CHAR_INFO_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        self.character.encode(w);
        w.write_wstring(&self.guild_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.character = CharacterWorldDetails::decode(r)?;
        out.guild_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UpdateCharInfoNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2020: `eEGS_CLOSE_CONNECTION_NOT`.
/// Handler (reads u32 result/reason only).
#[derive(Debug, Clone, PartialEq)]
pub struct CloseConnectionNot {
    pub reason: u32,
}

impl Default for CloseConnectionNot {
    fn default() -> Self {
        Self {
            reason: 0,
        }
    }
}

impl CloseConnectionNot {
    pub const OPCODE: u32 = 2020;
    pub const CLIENT_NAME: &'static str = "eEGS_CLOSE_CONNECTION_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.reason);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.reason = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CloseConnectionNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2023: `eEGS_STRESS_CHANGED_NOT`.
/// Handler (assert: sStress >> sStressPcb >> sStressWeek >> nTodayCronosStress).
#[derive(Debug, Clone, PartialEq)]
pub struct StressChangedNot {
    pub stress: i16,
    pub stress_pcb: i16,
    pub stress_week: i16,
    pub today_cronos_stress: i32,
}

impl Default for StressChangedNot {
    fn default() -> Self {
        Self {
            stress: 0,
            stress_pcb: 0,
            stress_week: 0,
            today_cronos_stress: 0,
        }
    }
}

impl StressChangedNot {
    pub const OPCODE: u32 = 2023;
    pub const CLIENT_NAME: &'static str = "eEGS_STRESS_CHANGED_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i16(self.stress);
        w.write_i16(self.stress_pcb);
        w.write_i16(self.stress_week);
        w.write_i32(self.today_cronos_stress);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.stress = r.read_i16()?;
        out.stress_pcb = r.read_i16()?;
        out.stress_week = r.read_i16()?;
        out.today_cronos_stress = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for StressChangedNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2582: `eEGS_CHANGE_MAINSPIRIT_NOT`.
/// Handler (assert: nMainSpiritStoneItemID).
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeMainSpiritNot {
    pub main_spirit_stone_item_id: i32,
}

impl Default for ChangeMainSpiritNot {
    fn default() -> Self {
        Self {
            main_spirit_stone_item_id: 0,
        }
    }
}

impl ChangeMainSpiritNot {
    pub const OPCODE: u32 = 2582;
    pub const CLIENT_NAME: &'static str = "eEGS_CHANGE_MAINSPIRIT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.main_spirit_stone_item_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.main_spirit_stone_item_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeMainSpiritNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2626: `eEGS_INDULGENCE_NOT`.
/// Handler (assert: sAccrueStep).
#[derive(Debug, Clone, PartialEq)]
pub struct IndulgenceNot {
    pub accrue_step: i16,
}

impl Default for IndulgenceNot {
    fn default() -> Self {
        Self {
            accrue_step: 0,
        }
    }
}

impl IndulgenceNot {
    pub const OPCODE: u32 = 2626;
    pub const CLIENT_NAME: &'static str = "eEGS_INDULGENCE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i16(self.accrue_step);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.accrue_step = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for IndulgenceNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

