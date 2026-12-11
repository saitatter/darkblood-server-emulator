// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/lobby.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Lobby domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::messages::character::CharacterWorldDetails;
use crate::messages::character::LobbyCharacterEntry;
use crate::messages::dungeon::DungeonHistory;
use crate::messages::pets::MonsterCardInfo;
use crate::messages::pets::PetInfo;
use crate::messages::pets::RidingInfo;
use crate::messages::quests::QuestSpecialInfo;
use crate::messages::quests::WaypointData;
use crate::messages::skills::LearnedSkill;
use crate::messages::skills::QuickSlot;
use crate::messages::system::AchieveEntry;
use crate::messages::system::TargetState;
use crate::types::ActiveQuest;
use crate::types::Bag;
use crate::types::Item;

/// Server List entry of 2403.
#[derive(Debug, Clone, PartialEq)]
pub struct GameServer {
    pub name: String,
    // meaning unknown
    pub u16: u16,
    // meaning unknown
    pub u64: u64,
    // meaning unknown
    pub flag_a: bool,
    // meaning unknown
    pub flag_b: bool,
    // meaning unknown
    pub flag_c: bool,
}

impl Default for GameServer {
    fn default() -> Self {
        Self {
            name: "Offline".to_owned(),
            u16: 0,
            u64: 0,
            flag_a: false,
            flag_b: false,
            flag_c: true,
        }
    }
}

impl GameServer {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.name);
        w.write_u16(self.u16);
        w.write_u64(self.u64);
        w.write_bool(self.flag_a);
        w.write_bool(self.flag_b);
        w.write_bool(self.flag_c);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.name = r.read_wstring()?;
        out.u16 = r.read_u16()?;
        out.u64 = r.read_u64()?;
        out.flag_a = r.read_bool()?;
        out.flag_b = r.read_bool()?;
        out.flag_c = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Channel List entry of 2022.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelSquare {
    pub square_id: u64,
    pub name: String,
    // meaning unknown
    pub a: u32,
    // 100 = "Normal · [Good]" in the UI
    pub load: u32,
    // meaning unknown
    pub c: u32,
}

impl Default for ChannelSquare {
    fn default() -> Self {
        Self {
            square_id: 1,
            name: "Channel 1".to_owned(),
            a: 0,
            load: 100,
            c: 0,
        }
    }
}

impl ChannelSquare {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u64(self.square_id);
        w.write_wstring(&self.name);
        w.write_u32(self.a);
        w.write_u32(self.load);
        w.write_u32(self.c);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.square_id = r.read_u64()?;
        out.name = r.read_wstring()?;
        out.a = r.read_u32()?;
        out.load = r.read_u32()?;
        out.c = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5020: `eERC_AUTHENTICATE_GAMEUSER_ACK`.
/// Welcome: handler, body reader; result 0 -> success.
#[derive(Debug, Clone, PartialEq)]
pub struct AuthenticateGameUserAck {
    pub result: u32,
    pub account_uid: u64,
    pub account: String,
    // nAccountID (sent 0)
    pub account_id: u32,
    // nAuthLevel: 1 unlocks the GM console (JAppPageCheat)
    pub auth_level: u32,
    // m_bAdultUser: unlocks the Blood Effect option (JNetUserMgr+0x4C)
    pub adult_user: bool,
    // server local time
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
}

impl Default for AuthenticateGameUserAck {
    fn default() -> Self {
        Self {
            result: 0,
            account_uid: 0,
            account: String::new(),
            account_id: 0,
            auth_level: 0,
            adult_user: false,
            year: 0,
            month: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
        }
    }
}

impl AuthenticateGameUserAck {
    pub const OPCODE: u32 = 5020;
    pub const CLIENT_NAME: &'static str = "eERC_AUTHENTICATE_GAMEUSER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u64(self.account_uid);
        w.write_wstring(&self.account);
        w.write_u32(self.account_id);
        w.write_u32(self.auth_level);
        w.write_bool(false);
        w.write_bool(self.adult_user);
        w.write_bool(false);
        w.write_u64(0);
        w.write_empty_container(Some(crate::jser::TAG_MAP));
        w.write_u32(0);
        w.write_u32(0);
        w.write_u8(0);
        w.write_wstring(&String::new());
        w.write_u16(self.year);
        w.write_u16(self.month);
        w.write_u16(self.day);
        w.write_u16(self.hour);
        w.write_u16(self.minute);
        w.write_u16(self.second);
        w.write_u64(0);
        w.write_u64(0);
        w.write_u16(0);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.account_uid = r.read_u64()?;
        out.account = r.read_wstring()?;
        out.account_id = r.read_u32()?;
        out.auth_level = r.read_u32()?;
        let _ = r.read_bool()?;
        out.adult_user = r.read_bool()?;
        let _ = r.read_bool()?;
        let _ = r.read_u64()?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_MAP))?;
        let _ = r.read_u32()?;
        let _ = r.read_u32()?;
        let _ = r.read_u8()?;
        let _ = r.read_wstring()?;
        out.year = r.read_u16()?;
        out.month = r.read_u16()?;
        out.day = r.read_u16()?;
        out.hour = r.read_u16()?;
        out.minute = r.read_u16()?;
        out.second = r.read_u16()?;
        let _ = r.read_u64()?;
        let _ = r.read_u64()?;
        let _ = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AuthenticateGameUserAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2403: `eEGS_DB_LIST_GET_ACK`.
/// On_eEGS_DB_LIST_GET_ACK a client routine: server list keyed by server id.
#[derive(Debug, Clone, PartialEq)]
pub struct DbListAck {
    pub result: u32,
    pub servers: std::collections::BTreeMap<u32, GameServer>,
}

impl Default for DbListAck {
    fn default() -> Self {
        Self {
            result: 0,
            servers: std::collections::BTreeMap::new(),
        }
    }
}

impl DbListAck {
    pub const OPCODE: u32 = 2403;
    pub const CLIENT_NAME: &'static str = "eEGS_DB_LIST_GET_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.servers.len() as u32);
        for (k, v) in &self.servers {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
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
        out.servers = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(GameServer::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DbListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2022: `eEGS_SQUARELIST_ACK`.
/// On_eEGS_SQUARELIST_ACK a client routine: channel list.
#[derive(Debug, Clone, PartialEq)]
pub struct SquareListAck {
    pub result: u32,
    pub squares: Vec<ChannelSquare>,
}

impl Default for SquareListAck {
    fn default() -> Self {
        Self {
            result: 0,
            squares: Vec::new(),
        }
    }
}

impl SquareListAck {
    pub const OPCODE: u32 = 2022;
    pub const CLIENT_NAME: &'static str = "eEGS_SQUARELIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.squares.len() as u32);
        for item in &self.squares {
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
        out.squares = r.read_tagged_vector(|r| Ok(ChannelSquare::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SquareListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2009: `eEGS_GET_CHARLIST_ACK`.
/// On_eEGS_GET_CHARLIST_ACK a client routine. Characters, then the
/// worn Item records copied into the character-select
/// models (owner = that character's id).
#[derive(Debug, Clone, PartialEq)]
pub struct CharListAck {
    pub result: u32,
    pub characters: Vec<LobbyCharacterEntry>,
    pub worn_items: Vec<Item>,
    // character slots (CHAR_SLOTS)
    pub slots: u8,
}

impl Default for CharListAck {
    fn default() -> Self {
        Self {
            result: 0,
            characters: Vec::new(),
            worn_items: Vec::new(),
            slots: 0,
        }
    }
}

impl CharListAck {
    pub const OPCODE: u32 = 2009;
    pub const CLIENT_NAME: &'static str = "eEGS_GET_CHARLIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.characters.len() as u32);
        for item in &self.characters {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.worn_items.len() as u32);
        for item in &self.worn_items {
            item.encode(w);
        }
        w.write_u8(self.slots);
        w.write_u8(0);
        w.write_bool(false);
        w.write_empty_container(Some(crate::jser::TAG_MAP));
        w.write_empty_container(Some(crate::jser::TAG_SET));
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.characters = r.read_tagged_vector(|r| Ok(LobbyCharacterEntry::decode(r)?))?;
        out.worn_items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.slots = r.read_u8()?;
        let _ = r.read_u8()?;
        let _ = r.read_bool()?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_MAP))?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_SET))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CharListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2012: `eEGS_CREATE_CHARACTER_REQ`.
/// Native character creation request (observed in the local client).
#[derive(Debug, Clone, PartialEq)]
pub struct CreateCharacterReq {
    pub header: u32,
    pub char_class: u8,
    pub name: String,
    pub face: u32,
    pub hair: u32,
    // head, arms, chest, torso, legs
    pub body_sliders: [u8; 5],
    // trailing byte preserved with the character
    pub extra: u8,
}

impl Default for CreateCharacterReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_class: 0,
            name: String::new(),
            face: 0,
            hair: 0,
            body_sliders: [0u8; 5],
            extra: 0,
        }
    }
}

impl CreateCharacterReq {
    pub const OPCODE: u32 = 2012;
    pub const CLIENT_NAME: &'static str = "eEGS_CREATE_CHARACTER_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(self.char_class);
        w.write_wstring(&self.name);
        w.write_u32(self.face);
        w.write_u32(self.hair);
        w.write_bytes(&self.body_sliders);
        w.write_u8(self.extra);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.char_class = r.read_u8()?;
        out.name = r.read_wstring()?;
        out.face = r.read_u32()?;
        out.hair = r.read_u32()?;
        out.body_sliders = r.read_array::<5>()?;
        out.extra = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CreateCharacterReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2013: `eEGS_CREATE_CHARACTER_ACK`.
/// On_eEGS_CREATE_CHARACTER_ACK a client routine: the new lobby entry.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateCharacterAck {
    pub result: u32,
    pub character: LobbyCharacterEntry,
}

impl Default for CreateCharacterAck {
    fn default() -> Self {
        Self {
            result: 0,
            character: LobbyCharacterEntry::default(),
        }
    }
}

impl CreateCharacterAck {
    pub const OPCODE: u32 = 2013;
    pub const CLIENT_NAME: &'static str = "eEGS_CREATE_CHARACTER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        self.character.encode(w);
        w.write_u8(0);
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
        out.character = LobbyCharacterEntry::decode(r)?;
        let _ = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CreateCharacterAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Extended storage tab info (reader, 0x13 bytes on wire, 0x1B in memory).
/// A client routine converts remain_sec to expiry ms; A client routine indexes slots\[0..1\]
/// for storage groups 2 and 3 (group 1 = slots 0..19 is always unlocked).
#[derive(Debug, Clone, PartialEq)]
pub struct DepotSlotInfo {
    pub active: bool,
    pub slot_index: u16,
    pub expire_date: u64,
    pub remain_sec: i64,
}

impl Default for DepotSlotInfo {
    fn default() -> Self {
        Self {
            active: false,
            slot_index: 0xFFFF,
            expire_date: 0,
            remain_sec: 0,
        }
    }
}

impl DepotSlotInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bool(self.active);
        w.write_u16(self.slot_index);
        w.write_u64(self.expire_date);
        w.write_i64(self.remain_sec);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.active = r.read_bool()?;
        out.slot_index = r.read_u16()?;
        out.expire_date = r.read_u64()?;
        out.remain_sec = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Extended pet-storage tab info in 2007.
/// Unlike a client routine (field-by-field, 0x13 bytes), a client routine reads the full
/// 0x1B-byte (27-byte) packed struct verbatim after the 0x1E struct tag.
#[derive(Debug, Clone, PartialEq)]
pub struct PetDepotSlotInfo {
    pub active: bool,
    pub slot_index: u16,
    pub expire_date: u64,
    pub remain_sec: i64,
}

impl Default for PetDepotSlotInfo {
    fn default() -> Self {
        Self {
            active: false,
            slot_index: 0xFFFF,
            expire_date: 0,
            remain_sec: 0,
        }
    }
}

impl PetDepotSlotInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bool(self.active);
        w.write_u16(self.slot_index);
        w.write_u64(self.expire_date);
        w.write_i64(self.remain_sec);
        w.write_u64(0);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.active = r.read_bool()?;
        out.slot_index = r.read_u16()?;
        out.expire_date = r.read_u64()?;
        out.remain_sec = r.read_i64()?;
        let _ = r.read_u64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Per-character depot record in 2007 map.
#[derive(Debug, Clone, PartialEq)]
pub struct DepotInfo {
    // +0x00 m_nCharUID (passed to 2036 DragItemReq on storage drop)
    pub char_uid: i64,
    // +0x08 m_nAr (displayed in Page_Storage depot_ar)
    pub gold: i64,
    // +0x10 m_strCharName (shown in Page_Storage char_division)
    pub char_name: String,
    // +0x2C stored items (container=2, owner=char_uid)
    pub items: Vec<Item>,
    // +0x3C MUST contain 2 entries (groups 2 & 3)
    pub slots: Vec<DepotSlotInfo>,
    // +0x4C shared depot expiration
    pub share_expire_time: u64,
}

impl Default for DepotInfo {
    fn default() -> Self {
        Self {
            char_uid: 0,
            gold: 0,
            char_name: String::new(),
            items: Vec::new(),
            slots: Vec::new(),
            share_expire_time: 0,
        }
    }
}

impl DepotInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_uid);
        w.write_i64(self.gold);
        w.write_wstring(&self.char_name);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.slots.len() as u32);
        for item in &self.slots {
            item.encode(w);
        }
        w.write_u64(self.share_expire_time);
        w.write_i64(0);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.char_uid = r.read_i64()?;
        out.gold = r.read_i64()?;
        out.char_name = r.read_wstring()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.slots = r.read_tagged_vector(|r| Ok(DepotSlotInfo::decode(r)?))?;
        out.share_expire_time = r.read_u64()?;
        let _ = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2002: `eEGS_KNOCK_SQUARELIST_ACK`.
/// Handler (reply to 2001); the server sends only the result.
#[derive(Debug, Clone, PartialEq)]
pub struct KnockSquareListAck {
    pub result: u32,
}

impl Default for KnockSquareListAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl KnockSquareListAck {
    pub const OPCODE: u32 = 2002;
    pub const CLIENT_NAME: &'static str = "eEGS_KNOCK_SQUARELIST_ACK";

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

impl crate::Message for KnockSquareListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2017: `eEGS_ENTER_MAPTOOL_ACK`.
/// Handler (reply to 2016); the server sends only the result.
#[derive(Debug, Clone, PartialEq)]
pub struct EnterMaptoolAck {
    pub result: u32,
}

impl Default for EnterMaptoolAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl EnterMaptoolAck {
    pub const OPCODE: u32 = 2017;
    pub const CLIENT_NAME: &'static str = "eEGS_ENTER_MAPTOOL_ACK";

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

impl crate::Message for EnterMaptoolAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2006: `eEGS_SELECT_CHAR_REQ`.
/// Live: ffffff7f + u64 character id.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectCharacterReq {
    pub header: u32,
    pub char_id: u64,
}

impl Default for SelectCharacterReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_id: 0,
        }
    }
}

impl SelectCharacterReq {
    pub const OPCODE: u32 = 2006;
    pub const CLIENT_NAME: &'static str = "eEGS_SELECT_CHAR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u64(self.char_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.char_id = r.read_u64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SelectCharacterReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2007: `eEGS_SELECT_CHAR_ACK`.
/// Handler: untagged struct starting with the result (the
/// handler peeks it with a client routine and the reader rereads the same word),
/// nested character details, then the fields below. Field
/// meanings are unknown unless commented; they are sent as zero or empty. +0xNNN are
/// offsets in the reader's struct; consumers were traced in the handler's assembly
/// (esp-tracked, checked against the bag/item/depot/count/waypoint/pet anchors).
#[derive(Debug, Clone, PartialEq)]
pub struct SelectCharacterAck {
    pub result: u32,
    // A client routine (+0x395 -> JProficiencyMgr::Init, 10 floats)
    pub proficiencies: Vec<f32>,
    pub character: CharacterWorldDetails,
    // A client routine, consumed by JDepotMgr a client routine
    pub depots: std::collections::BTreeMap<i64, DepotInfo>,
    // A client routine (+0x293), consumed
    pub bags: Vec<Bag>,
    // A client routine (+0x2A3), inserted after the bags
    pub items: Vec<Item>,
    // A client routine (+0x2B3)
    pub quickslots: Vec<QuickSlot>,
    // A client routine, element reader (as 2698)
    pub skills: std::collections::BTreeMap<u16, LearnedSkill>,
    // +0x2DF a client routine; A client routine applies it, also used by 3108
    pub dungeon_history: std::collections::BTreeMap<String, DungeonHistory>,
    // A client routine (set of map codes)
    pub cleared_maps: Vec<String>,
    // A client routine; same map 2074 fills
    pub active_quests: Vec<ActiveQuest>,
    // A client routine
    pub u32_set_a: Vec<u32>,
    // A client routine -> JQuestMgr::Init (restores TempSkillSet on relog)
    pub quest_special_info: QuestSpecialInfo,
    // A client routine
    pub u32_set_b: Vec<u32>,
    // +0x217 -> AppPage(0x12).a client routine, the same setter as 2449
    pub pcbang_coin_remain: u32,
    // +0x255 -> JGuildManager +0xC4, compared to notice time +0xB4
    pub guild_notice_viewed_at: u64,
    // +0x3BD -> +0xB0; same as fDunBonusExpRate in 2301
    pub dungeon_bonus_exp_rate: f32,
    // +0x3C1 -> a client routine; same setter as 2301
    pub dungeon_bonus_exp_remain_sec: i64,
    // A client routine (+0x3D1 ->)
    pub daily_dun_enter_counts: std::collections::BTreeMap<u32, i16>,
    // A client routine (+0x3DD ->)
    pub daily_dun_clear_counts: std::collections::BTreeMap<u32, i16>,
    // A client routine (+0x25D -> custom keyboard bindings)
    pub custom_keys: String,
    // +0x3EB jAchieveTotalInfo (as 2328) -> AppPage(0x6B).a client routine
    pub achieve_divisions: std::collections::BTreeMap<u32, i64>,
    // +0x3F7
    pub achieve_completed: std::collections::BTreeMap<u32, AchieveEntry>,
    // A client routine (u64 + WaypointData)
    pub waypoints: std::collections::BTreeMap<u64, WaypointData>,
    // +0x40C JAppPagePersonalStore::SetExpire: expiry = _time64 + this
    pub personal_store_expire_sec: i64,
    // +0x414 nOpenItemID, same SetExpireRemain argument as 2377
    pub personal_store_open_item_id: u32,
    // A client routine (+0x418 -> JProficiencyMgr::Init, max 2 chosen prof types 0..6)
    pub learned_proficiencies: Vec<u32>,
    // +0x428 vecCashItemOut: Premium inventory ProductIDs, handler passes it
    pub cash_items: Vec<u32>,
    // +0x438 sIncrBrokerCount (2398); AppPage(0x46) +0x120
    pub broker_extra_listing_count: i16,
    // +0x43A nIncrBrokerRemainExpireTime (2398); A client routine adds _time64
    pub broker_extra_listing_remain_sec: i64,
    // A client routine, applied to the same map as 2418/2419
    pub server_buffs: std::collections::BTreeMap<u32, Vec<u32>>,
    // A client routine (unlocked mounts)
    pub ridings: std::collections::BTreeMap<u32, RidingInfo>,
    // A client routine
    pub pets: std::collections::BTreeMap<i64, PetInfo>,
    // +0x0C active summoned pet UID (0 if none)
    pub summoned_pet_uid: i64,
    // +0x14 whether a pet is currently summoned
    pub pet_summoned: bool,
    // A client routine (Page_Pet +0x23C, 0x1B bytes each)
    pub pet_depot_slots: Vec<PetDepotSlotInfo>,
    // +0x303 mapSellEquipinfo (2587), page 0x2A +0x10C
    pub bulk_sell_equipment: std::collections::BTreeMap<i16, bool>,
    // vecCustomItemList (2589), page 0x2A +0x118
    pub bulk_sell_items: Vec<i32>,
    // +0x4AB -> AppPage(0x93).a client routine: BaseSlotCount(60) + this
    pub monster_card_add_slots: u16,
    // A client routine, copied to the Monster Card page
    pub u32_vec_c: Vec<u32>,
    // A client routine; applied, as 2602
    pub monster_cards: std::collections::BTreeMap<i64, MonsterCardInfo>,
    // A client routine (+0x3E9 -> player +0x304, UI_3408 Left Challenge Opportunity)
    pub citadel_play_count: i16,
    // +0x4C9 -> a client routine; 2703 writes nGroupID -> sUsageCount, 2704 clears
    pub usage_limits: std::collections::BTreeMap<u32, i16>,
    // vecInsertItem (assert: jAck >> vecInsertItem)
    pub insert_items: Vec<Item>,
}

impl Default for SelectCharacterAck {
    fn default() -> Self {
        Self {
            result: 0,
            proficiencies: Vec::new(),
            character: crate::messages::character::CharacterWorldDetails::default(),
            depots: std::collections::BTreeMap::new(),
            bags: Vec::new(),
            items: Vec::new(),
            quickslots: Vec::new(),
            skills: std::collections::BTreeMap::new(),
            dungeon_history: std::collections::BTreeMap::new(),
            cleared_maps: Vec::new(),
            active_quests: Vec::new(),
            u32_set_a: Vec::new(),
            quest_special_info: QuestSpecialInfo::default(),
            u32_set_b: Vec::new(),
            pcbang_coin_remain: 0,
            guild_notice_viewed_at: 0,
            dungeon_bonus_exp_rate: 0.0,
            dungeon_bonus_exp_remain_sec: 0,
            daily_dun_enter_counts: std::collections::BTreeMap::new(),
            daily_dun_clear_counts: std::collections::BTreeMap::new(),
            custom_keys: String::new(),
            achieve_divisions: std::collections::BTreeMap::new(),
            achieve_completed: std::collections::BTreeMap::new(),
            waypoints: std::collections::BTreeMap::new(),
            personal_store_expire_sec: 0,
            personal_store_open_item_id: 0,
            learned_proficiencies: Vec::new(),
            cash_items: Vec::new(),
            broker_extra_listing_count: 0,
            broker_extra_listing_remain_sec: 0,
            server_buffs: std::collections::BTreeMap::new(),
            ridings: std::collections::BTreeMap::new(),
            pets: std::collections::BTreeMap::new(),
            summoned_pet_uid: 0,
            pet_summoned: false,
            pet_depot_slots: Vec::new(),
            bulk_sell_equipment: std::collections::BTreeMap::new(),
            bulk_sell_items: Vec::new(),
            monster_card_add_slots: 0,
            u32_vec_c: Vec::new(),
            monster_cards: std::collections::BTreeMap::new(),
            citadel_play_count: 0,
            usage_limits: std::collections::BTreeMap::new(),
            insert_items: Vec::new(),
        }
    }
}

impl SelectCharacterAck {
    pub const OPCODE: u32 = 2007;
    pub const CLIENT_NAME: &'static str = "eEGS_SELECT_CHAR_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_empty_container(None);
        w.write_varuint(self.proficiencies.len() as u32);
        for item in &self.proficiencies {
            w.write_f32(*item);
        }
        self.character.encode(w);
        w.write_u64(0);
        w.write_u64(0);
        w.write_u64(0);
        w.write_u64(0);
        w.write_u8(0);
        w.write_u8(0);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.depots.len() as u32);
        for (k, v) in &self.depots {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.bags.len() as u32);
        for item in &self.bags {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.quickslots.len() as u32);
        for item in &self.quickslots {
            item.encode(w);
        }
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.skills.len() as u32);
        for (k, v) in &self.skills {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u16(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.dungeon_history.len() as u32);
        for (k, v) in &self.dungeon_history {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_wstring(&k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.cleared_maps.len() as u32);
        for item in &self.cleared_maps {
            w.write_wstring(&item);
        }
        w.write_empty_container(Some(crate::jser::TAG_MAP));
        w.write_u64(0);
        w.write_u32(0);
        w.write_u32(0);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.active_quests.len() as u32);
        for item in &self.active_quests {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.u32_set_a.len() as u32);
        for item in &self.u32_set_a {
            w.write_u32(*item);
        }
        self.quest_special_info.encode(w);
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.u32_set_b.len() as u32);
        for item in &self.u32_set_b {
            w.write_u32(*item);
        }
        w.write_u64(0);
        w.write_u64(0);
        w.write_u64(0);
        w.write_u32(self.pcbang_coin_remain);
        w.write_u64(0);
        w.write_u64(0);
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_u64(self.guild_notice_viewed_at);
        w.write_bool(false);
        w.write_bool(false);
        w.write_f32(self.dungeon_bonus_exp_rate);
        w.write_i64(self.dungeon_bonus_exp_remain_sec);
        w.write_u64(0);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.daily_dun_enter_counts.len() as u32);
        for (k, v) in &self.daily_dun_enter_counts {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_i16(*v);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.daily_dun_clear_counts.len() as u32);
        for (k, v) in &self.daily_dun_clear_counts {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_i16(*v);
        }
        w.write_wstring(&self.custom_keys);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.achieve_divisions.len() as u32);
        for (k, v) in &self.achieve_divisions {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_i64(*v);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.achieve_completed.len() as u32);
        for (k, v) in &self.achieve_completed {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            v.encode(w);
        }
        w.write_bool(false);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.waypoints.len() as u32);
        for (k, v) in &self.waypoints {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u64(*k);
            v.encode(w);
        }
        w.write_u64(0);
        w.write_i64(self.personal_store_expire_sec);
        w.write_u32(self.personal_store_open_item_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.learned_proficiencies.len() as u32);
        for item in &self.learned_proficiencies {
            w.write_u32(*item);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.cash_items.len() as u32);
        for item in &self.cash_items {
            w.write_u32(*item);
        }
        w.write_i16(self.broker_extra_listing_count);
        w.write_i64(self.broker_extra_listing_remain_sec);
        w.write_u64(0);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.server_buffs.len() as u32);
        for (k, v) in &self.server_buffs {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_u8(crate::jser::TAG_SET);
            w.write_varuint((*v).len() as u32);
            for item in &(*v) {
                w.write_u32(*item);
            }
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.ridings.len() as u32);
        for (k, v) in &self.ridings {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.pets.len() as u32);
        for (k, v) in &self.pets {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            v.encode(w);
        }
        w.write_i64(self.summoned_pet_uid);
        w.write_bool(self.pet_summoned);
        w.write_u64(0);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.pet_depot_slots.len() as u32);
        for item in &self.pet_depot_slots {
            item.encode(w);
        }
        w.write_u32(0);
        w.write_u64(0);
        w.write_u64(0);
        w.write_u64(0);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.bulk_sell_equipment.len() as u32);
        for (k, v) in &self.bulk_sell_equipment {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i16(*k);
            w.write_bool(*v);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.bulk_sell_items.len() as u32);
        for item in &self.bulk_sell_items {
            w.write_i32(*item);
        }
        w.write_u16(self.monster_card_add_slots);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.u32_vec_c.len() as u32);
        for item in &self.u32_vec_c {
            w.write_u32(*item);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.monster_cards.len() as u32);
        for (k, v) in &self.monster_cards {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            v.encode(w);
        }
        w.write_i16(self.citadel_play_count);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.usage_limits.len() as u32);
        for (k, v) in &self.usage_limits {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_i16(*v);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.insert_items.len() as u32);
        for item in &self.insert_items {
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
        let _ = r.read_empty_container(None)?;
        out.proficiencies = r.read_vector(|r| Ok(r.read_f32()?))?;
        out.character = CharacterWorldDetails::decode(r)?;
        let _ = r.read_u64()?;
        let _ = r.read_u64()?;
        let _ = r.read_u64()?;
        let _ = r.read_u64()?;
        let _ = r.read_u8()?;
        let _ = r.read_u8()?;
        out.depots = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(DepotInfo::decode(r)?))?;
        out.bags = r.read_tagged_vector(|r| Ok(Bag::decode(r)?))?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.quickslots = r.read_tagged_vector(|r| Ok(QuickSlot::decode(r)?))?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        out.skills = r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?;
        out.dungeon_history = r.read_tagged_map(|r| Ok(r.read_wstring()?), |r| Ok(DungeonHistory::decode(r)?))?;
        out.cleared_maps = r.read_tagged_set(|r| Ok(r.read_wstring()?))?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_MAP))?;
        let _ = r.read_u64()?;
        let _ = r.read_u32()?;
        let _ = r.read_u32()?;
        out.active_quests = { r.expect_tag(crate::jser::TAG_MAP)?; r.read_vector(|r| Ok(ActiveQuest::decode(r)?))? };
        out.u32_set_a = r.read_tagged_set(|r| Ok(r.read_u32()?))?;
        out.quest_special_info = QuestSpecialInfo::decode(r)?;
        out.u32_set_b = r.read_tagged_set(|r| Ok(r.read_u32()?))?;
        let _ = r.read_u64()?;
        let _ = r.read_u64()?;
        let _ = r.read_u64()?;
        out.pcbang_coin_remain = r.read_u32()?;
        let _ = r.read_u64()?;
        let _ = r.read_u64()?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        out.guild_notice_viewed_at = r.read_u64()?;
        let _ = r.read_bool()?;
        let _ = r.read_bool()?;
        out.dungeon_bonus_exp_rate = r.read_f32()?;
        out.dungeon_bonus_exp_remain_sec = r.read_i64()?;
        let _ = r.read_u64()?;
        out.daily_dun_enter_counts = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i16()?))?;
        out.daily_dun_clear_counts = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i16()?))?;
        out.custom_keys = r.read_wstring()?;
        out.achieve_divisions = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i64()?))?;
        out.achieve_completed = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(AchieveEntry::decode(r)?))?;
        let _ = r.read_bool()?;
        out.waypoints = r.read_tagged_map(|r| Ok(r.read_u64()?), |r| Ok(WaypointData::decode(r)?))?;
        let _ = r.read_u64()?;
        out.personal_store_expire_sec = r.read_i64()?;
        out.personal_store_open_item_id = r.read_u32()?;
        out.learned_proficiencies = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.cash_items = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.broker_extra_listing_count = r.read_i16()?;
        out.broker_extra_listing_remain_sec = r.read_i64()?;
        let _ = r.read_u64()?;
        out.server_buffs = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_tagged_set(|r| Ok(r.read_u32()?))?))?;
        out.ridings = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(RidingInfo::decode(r)?))?;
        out.pets = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(PetInfo::decode(r)?))?;
        out.summoned_pet_uid = r.read_i64()?;
        out.pet_summoned = r.read_bool()?;
        let _ = r.read_u64()?;
        out.pet_depot_slots = r.read_tagged_vector(|r| Ok(PetDepotSlotInfo::decode(r)?))?;
        let _ = r.read_u32()?;
        let _ = r.read_u64()?;
        let _ = r.read_u64()?;
        let _ = r.read_u64()?;
        out.bulk_sell_equipment = r.read_tagged_map(|r| Ok(r.read_i16()?), |r| Ok(r.read_bool()?))?;
        out.bulk_sell_items = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        out.monster_card_add_slots = r.read_u16()?;
        out.u32_vec_c = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.monster_cards = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(MonsterCardInfo::decode(r)?))?;
        out.citadel_play_count = r.read_i16()?;
        out.usage_limits = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i16()?))?;
        out.insert_items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SelectCharacterAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5028: `eERC_JOIN_SQUARE_REQ`.
/// Live: ffffff7f + u64 square id.
#[derive(Debug, Clone, PartialEq)]
pub struct JoinSquareReq {
    pub header: u32,
    pub square_id: u64,
}

impl Default for JoinSquareReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            square_id: 1,
        }
    }
}

impl JoinSquareReq {
    pub const OPCODE: u32 = 5028;
    pub const CLIENT_NAME: &'static str = "eERC_JOIN_SQUARE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u64(self.square_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.square_id = r.read_u64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for JoinSquareReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5030: `eERC_JOIN_LAYER_REQ`.
/// ffffff7f + u64 layer_net_id, then a bool "use waypoint" when travelling by
/// portal (absent in the server-built implied join, 5128).
#[derive(Debug, Clone, PartialEq)]
pub struct JoinLayerReq {
    pub header: u32,
    pub layer_net_id: u64,
    // 1 byte: use waypoint; empty when not sent
    pub waypoint: Vec<u8>,
}

impl Default for JoinLayerReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            layer_net_id: 0,
            waypoint: Vec::new(),
        }
    }
}

impl JoinLayerReq {
    pub const OPCODE: u32 = 5030;
    pub const CLIENT_NAME: &'static str = "eERC_JOIN_LAYER_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u64(self.layer_net_id);
        w.write_bytes(&self.waypoint);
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
        out.waypoint = r.read_rest().to_vec();
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for JoinLayerReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5029: `eERC_JOIN_SQUARE_ACK`.
/// Reader.
#[derive(Debug, Clone, PartialEq)]
pub struct JoinSquareAck {
    pub result: u32,
    pub square_id: u64,
}

impl Default for JoinSquareAck {
    fn default() -> Self {
        Self {
            result: 0,
            square_id: 1,
        }
    }
}

impl JoinSquareAck {
    pub const OPCODE: u32 = 5029;
    pub const CLIENT_NAME: &'static str = "eERC_JOIN_SQUARE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u64(self.square_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.square_id = r.read_u64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for JoinSquareAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5134: `eERC_SQUARE_CHANGE_RELAY_ADDRESS_NOT`.
/// Reader: implicit 0x1E struct = 6 raw bytes written to
/// the relay buffer; the handler then calls JP2PClient::Connect.
#[derive(Debug, Clone, PartialEq)]
pub struct RelayAddressNot {
    // network byte order
    pub ip: std::net::Ipv4Addr,
    pub port: u16,
}

impl Default for RelayAddressNot {
    fn default() -> Self {
        Self {
            ip: std::net::Ipv4Addr::new(127, 0, 0, 1),
            port: 9401,
        }
    }
}

impl RelayAddressNot {
    pub const OPCODE: u32 = 5134;
    pub const CLIENT_NAME: &'static str = "eERC_SQUARE_CHANGE_RELAY_ADDRESS_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_ipv4(self.ip);
        w.write_u16(self.port);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.ip = r.read_ipv4()?;
        out.port = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RelayAddressNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5046: `eERC_BACK_TO_SQUARE_ACK`.
/// Handler; names from "nJoinSquareUID >> nJoinLayerNetID >>
/// vecTargetState >> bUseWaypoint >> iCurAr". Outside SquarePlay the handler
/// validates the layer id like CanEnter, stores it at player+0xF0, changes to
/// eAS_SquarePlay and reconnects the relay.
#[derive(Debug, Clone, PartialEq)]
pub struct BackToSquareAck {
    pub result: u32,
    pub square_uid: u64,
    pub layer_net_id: u64,
    // vecTargetState
    pub target_states: Vec<TargetState>,
    pub use_waypoint: bool,
    // iCurAr: current AR; 0 showed 0 AR in town until relog
    pub cur_ar: i64,
}

impl Default for BackToSquareAck {
    fn default() -> Self {
        Self {
            result: 0,
            square_uid: 1,
            layer_net_id: crate::types::default_layer_net_id(),
            target_states: Vec::new(),
            use_waypoint: false,
            cur_ar: 0,
        }
    }
}

impl BackToSquareAck {
    pub const OPCODE: u32 = 5046;
    pub const CLIENT_NAME: &'static str = "eERC_BACK_TO_SQUARE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u64(self.square_uid);
        w.write_u64(self.layer_net_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.target_states.len() as u32);
        for item in &self.target_states {
            item.encode(w);
        }
        w.write_bool(self.use_waypoint);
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
        out.square_uid = r.read_u64()?;
        out.layer_net_id = r.read_u64()?;
        out.target_states = r.read_tagged_vector(|r| Ok(TargetState::decode(r)?))?;
        out.use_waypoint = r.read_bool()?;
        out.cur_ar = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BackToSquareAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// ProudNet relay RMI 3001 JoinGroupACK (relay PIDL), not a JEvent.
#[derive(Debug, Clone, PartialEq)]
pub struct RelayJoinGroupAck {
    pub group_host_id: u32,
}

impl Default for RelayJoinGroupAck {
    fn default() -> Self {
        Self {
            group_host_id: 0x10000,
        }
    }
}

impl RelayJoinGroupAck {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bytes(&[0x00, 0x03]);
        w.write_bytes(&[0xb9, 0x0b]);
        w.write_u32(self.group_host_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        r.expect_bytes(&[0x00, 0x03])?;
        r.expect_bytes(&[0xb9, 0x0b])?;
        out.group_host_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Player entry of 5027.
#[derive(Debug, Clone, PartialEq)]
pub struct PageCharTemp {
    pub char_id: i64,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub name: String,
    pub char_class: u8,
    pub level: i64,
    pub guild_uid: i64,
    pub guild_name: String,
    // server-list key in bits 54-58: key << 54
    pub server_bits: u64,
}

impl Default for PageCharTemp {
    fn default() -> Self {
        Self {
            char_id: 0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            name: String::new(),
            char_class: 1,
            level: 1,
            guild_uid: 0,
            guild_name: String::new(),
            server_bits: 0,
        }
    }
}

impl PageCharTemp {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_id);
        w.write_f32(self.x);
        w.write_f32(self.y);
        w.write_f32(self.z);
        w.write_wstring(&self.name);
        w.write_u8(self.char_class);
        w.write_i64(self.level);
        w.write_i64(self.guild_uid);
        w.write_wstring(&self.guild_name);
        w.write_u64(self.server_bits);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.char_id = r.read_i64()?;
        out.x = r.read_f32()?;
        out.y = r.read_f32()?;
        out.z = r.read_f32()?;
        out.name = r.read_wstring()?;
        out.char_class = r.read_u8()?;
        out.level = r.read_i64()?;
        out.guild_uid = r.read_i64()?;
        out.guild_name = r.read_wstring()?;
        out.server_bits = r.read_u64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5027: `eERC_JOIN_LAYER_NOT`.
/// Handler: vecPageCharTemp, vecDuel. Spawns players in the town layer.
#[derive(Debug, Clone, PartialEq)]
pub struct JoinLayerNot {
    pub players: Vec<PageCharTemp>,
    // vecDuel
    pub duels: Vec<[u8; 36]>,
}

impl Default for JoinLayerNot {
    fn default() -> Self {
        Self {
            players: Vec::new(),
            duels: Vec::new(),
        }
    }
}

impl JoinLayerNot {
    pub const OPCODE: u32 = 5027;
    pub const CLIENT_NAME: &'static str = "eERC_JOIN_LAYER_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.players.len() as u32);
        for item in &self.players {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.duels.len() as u32);
        for item in &self.duels {
            w.write_bytes(item.as_slice());
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.players = r.read_tagged_vector(|r| Ok(PageCharTemp::decode(r)?))?;
        out.duels = r.read_tagged_vector(|r| Ok(r.read_array::<36>()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for JoinLayerNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2014: `eEGS_DELETE_CHARACTER_REQ`.
/// Live: ffffff7f 0200000000000000 deletes character 2.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteCharacterReq {
    pub header: u32,
    // nDelCharUID
    pub char_uid: i64,
}

impl Default for DeleteCharacterReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
        }
    }
}

impl DeleteCharacterReq {
    pub const OPCODE: u32 = 2014;
    pub const CLIENT_NAME: &'static str = "eEGS_DELETE_CHARACTER_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.char_uid);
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
        out.char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DeleteCharacterReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2015: `eEGS_DELETE_CHARACTER_ACK`.
/// On_eEGS_DELETE_CHARACTER_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteCharacterAck {
    pub result: i32,
    // nDelCharUID
    pub char_uid: i64,
    // nUserDelCompleteTime (0 = instant)
    pub complete_time: i32,
}

impl Default for DeleteCharacterAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            complete_time: 0,
        }
    }
}

impl DeleteCharacterAck {
    pub const OPCODE: u32 = 2015;
    pub const CLIENT_NAME: &'static str = "eEGS_DELETE_CHARACTER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.char_uid);
        w.write_i32(self.complete_time);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.char_uid = r.read_i64()?;
        out.complete_time = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DeleteCharacterAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2244: `eEGS_CHEAT_SYSTEM_DELETE_CHARACTER_REQ`.
/// Live: ffffff7f 0800000000000000 (Instant Delete button on character select).
#[derive(Debug, Clone, PartialEq)]
pub struct CheatSystemDeleteCharacterReq {
    pub header: u32,
    // nDelCharUID
    pub char_uid: i64,
}

impl Default for CheatSystemDeleteCharacterReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
        }
    }
}

impl CheatSystemDeleteCharacterReq {
    pub const OPCODE: u32 = 2244;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_SYSTEM_DELETE_CHARACTER_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.char_uid);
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
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatSystemDeleteCharacterReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2245: `eEGS_CHEAT_SYSTEM_DELETE_CHARACTER_ACK`.
/// Handler: reads u32 result; if 0 reads i64 char_uid and removes slot immediately.
#[derive(Debug, Clone, PartialEq)]
pub struct CheatSystemDeleteCharacterAck {
    pub result: u32,
    pub char_uid: i64,
}

impl Default for CheatSystemDeleteCharacterAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
        }
    }
}

impl CheatSystemDeleteCharacterAck {
    pub const OPCODE: u32 = 2245;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_SYSTEM_DELETE_CHARACTER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.char_uid);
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
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CheatSystemDeleteCharacterAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2247: `eEGS_UNDELETE_CHARACTER_ACK`.
/// Handler. Result 0 clears the pending deletion of that slot
/// (with flag 0, time 0). Request 2246 has the same body as 2014.
#[derive(Debug, Clone, PartialEq)]
pub struct UndeleteCharacterAck {
    pub result: i32,
    pub char_uid: i64,
}

impl Default for UndeleteCharacterAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
        }
    }
}

impl UndeleteCharacterAck {
    pub const OPCODE: u32 = 2247;
    pub const CLIENT_NAME: &'static str = "eEGS_UNDELETE_CHARACTER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.char_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UndeleteCharacterAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5165: `eERC_ARENA_BACK_TO_SQUARE_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaBackToSquareReq {
}

impl Default for ArenaBackToSquareReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl ArenaBackToSquareReq {
    pub const OPCODE: u32 = 5165;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_BACK_TO_SQUARE_REQ";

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

impl crate::Message for ArenaBackToSquareReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5166: `eERC_ARENA_BACK_TO_SQUARE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaBackToSquareAck {
    pub result: i32,
}

impl Default for ArenaBackToSquareAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl ArenaBackToSquareAck {
    pub const OPCODE: u32 = 5166;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_BACK_TO_SQUARE_ACK";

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

impl crate::Message for ArenaBackToSquareAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2323: `eEGS_CHAR_NICK_CHANGE_BY_INTEGRATE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct CharNickChangeByIntegrateReq {
    pub header: u32,
    pub char_uid: i64,
    pub old_nick: String,
    pub new_nick: String,
}

impl Default for CharNickChangeByIntegrateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
            old_nick: String::new(),
            new_nick: String::new(),
        }
    }
}

impl CharNickChangeByIntegrateReq {
    pub const OPCODE: u32 = 2323;
    pub const CLIENT_NAME: &'static str = "eEGS_CHAR_NICK_CHANGE_BY_INTEGRATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.char_uid);
        w.write_wstring(&self.old_nick);
        w.write_wstring(&self.new_nick);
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
        out.old_nick = r.read_wstring()?;
        out.new_nick = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CharNickChangeByIntegrateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2324: `eEGS_CHAR_NICK_CHANGE_BY_INTEGRATE_ACK`.
/// Handler (assert: nCharUID >> strNewNick).
#[derive(Debug, Clone, PartialEq)]
pub struct CharNickChangeByIntegrateAck {
    pub result: u32,
    pub char_uid: i64,
    pub new_nick: String,
}

impl Default for CharNickChangeByIntegrateAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            new_nick: String::new(),
        }
    }
}

impl CharNickChangeByIntegrateAck {
    pub const OPCODE: u32 = 2324;
    pub const CLIENT_NAME: &'static str = "eEGS_CHAR_NICK_CHANGE_BY_INTEGRATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.char_uid);
        w.write_wstring(&self.new_nick);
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
        out.new_nick = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CharNickChangeByIntegrateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2404: `eEGS_EVENT_DELETE_CHARACTER_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct EventDeleteCharacterReq {
    pub header: u32,
    pub char_uid: i64,
}

impl Default for EventDeleteCharacterReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
        }
    }
}

impl EventDeleteCharacterReq {
    pub const OPCODE: u32 = 2404;
    pub const CLIENT_NAME: &'static str = "eEGS_EVENT_DELETE_CHARACTER_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.char_uid);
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
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for EventDeleteCharacterReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2405: `eEGS_EVENT_DELETE_CHARACTER_ACK`.
/// Handler (assert: nDeleteCharUID).
#[derive(Debug, Clone, PartialEq)]
pub struct EventDeleteCharacterAck {
    pub result: u32,
    pub delete_char_uid: i64,
}

impl Default for EventDeleteCharacterAck {
    fn default() -> Self {
        Self {
            result: 0,
            delete_char_uid: 0,
        }
    }
}

impl EventDeleteCharacterAck {
    pub const OPCODE: u32 = 2405;
    pub const CLIENT_NAME: &'static str = "eEGS_EVENT_DELETE_CHARACTER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.delete_char_uid);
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
        out.delete_char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for EventDeleteCharacterAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2441: `eEGS_CHARSLOT_EXTEND_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct CharSlotExtendReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for CharSlotExtendReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl CharSlotExtendReq {
    pub const OPCODE: u32 = 2441;
    pub const CLIENT_NAME: &'static str = "eEGS_CHARSLOT_EXTEND_REQ";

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

impl crate::Message for CharSlotExtendReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2442: `eEGS_CHARSLOT_EXTEND_ACK`.
/// Handler (assert: ucLimitCreateChar >> vecOutItem).
#[derive(Debug, Clone, PartialEq)]
pub struct CharSlotExtendAck {
    pub result: u32,
    pub limit_create_char: u8,
    pub items: Vec<Item>,
}

impl Default for CharSlotExtendAck {
    fn default() -> Self {
        Self {
            result: 0,
            limit_create_char: 6,
            items: Vec::new(),
        }
    }
}

impl CharSlotExtendAck {
    pub const OPCODE: u32 = 2442;
    pub const CLIENT_NAME: &'static str = "eEGS_CHARSLOT_EXTEND_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(self.limit_create_char);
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
        out.limit_create_char = r.read_u8()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CharSlotExtendAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5128: `eERC_IMPLIED_JOIN_LAYER_REQ`.
/// Sender -> replies with 5031 JoinLayerAck.
#[derive(Debug, Clone, PartialEq)]
pub struct ImpliedJoinLayerReq {
    pub header: u32,
    pub layer_net_id: i64,
    pub flag: bool,
}

impl Default for ImpliedJoinLayerReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            layer_net_id: 0,
            flag: false,
        }
    }
}

impl ImpliedJoinLayerReq {
    pub const OPCODE: u32 = 5128;
    pub const CLIENT_NAME: &'static str = "eERC_IMPLIED_JOIN_LAYER_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.layer_net_id);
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
        out.layer_net_id = r.read_i64()?;
        out.flag = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ImpliedJoinLayerReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5033: `eERC_LEAVE_SQUARE_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct LeaveSquareAck {
    pub result: u32,
}

impl Default for LeaveSquareAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl LeaveSquareAck {
    pub const OPCODE: u32 = 5033;
    pub const CLIENT_NAME: &'static str = "eERC_LEAVE_SQUARE_ACK";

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

impl crate::Message for LeaveSquareAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5038: `eERC_LEAVE_LAYER_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct LeaveLayerAck {
    pub result: u32,
}

impl Default for LeaveLayerAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl LeaveLayerAck {
    pub const OPCODE: u32 = 5038;
    pub const CLIENT_NAME: &'static str = "eERC_LEAVE_LAYER_ACK";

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

impl crate::Message for LeaveLayerAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5039: `eERC_LEAVE_LAYER_NOT`.
/// Handler: u32 result, i64 char_uid.
#[derive(Debug, Clone, PartialEq)]
pub struct LeaveLayerNot {
    pub result: u32,
    pub char_uid: i64,
}

impl Default for LeaveLayerNot {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
        }
    }
}

impl LeaveLayerNot {
    pub const OPCODE: u32 = 5039;
    pub const CLIENT_NAME: &'static str = "eERC_LEAVE_LAYER_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_i64(self.char_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LeaveLayerNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

