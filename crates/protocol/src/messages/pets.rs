// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/pets.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Pet, Mount and Taming domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::messages::commerce::DateTime6;
use crate::types::Item;

/// Opcode 2348: `eEGS_TAMEING_MONSTER_INSERT_REQ`.
/// Sender writes a struct and a 4-byte value; the two
/// i32 below are the earlier guess and are not confirmed.
#[derive(Debug, Clone, PartialEq)]
pub struct TameingMonsterInsertReq {
    pub header: u32,
    pub monster_id: i32,
    pub slot: i32,
}

impl Default for TameingMonsterInsertReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            monster_id: 0,
            slot: 0,
        }
    }
}

impl TameingMonsterInsertReq {
    pub const OPCODE: u32 = 2348;
    pub const CLIENT_NAME: &'static str = "eEGS_TAMEING_MONSTER_INSERT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.monster_id);
        w.write_i32(self.slot);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.monster_id = r.read_i32()?;
        out.slot = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TameingMonsterInsertReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// 8-byte element of vecTameingList (raw 8),
/// the same struct the 2348 sender writes with a client routine. The split into two i32
/// follows the request's earlier guess and is not confirmed.
#[derive(Debug, Clone, PartialEq)]
pub struct TamedMonster {
    pub monster_id: i32,
    pub slot: i32,
}

impl Default for TamedMonster {
    fn default() -> Self {
        Self {
            monster_id: 0,
            slot: 0,
        }
    }
}

impl TamedMonster {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.monster_id);
        w.write_i32(self.slot);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.monster_id = r.read_i32()?;
        out.slot = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2349: `eEGS_TAMEING_MONSTER_INSERT_ACK`.
/// Handler (assert: vecTameingList).
#[derive(Debug, Clone, PartialEq)]
pub struct TamingMonsterInsertAck {
    pub result: u32,
    // vecTameingList: the character's full list
    pub tamed: Vec<TamedMonster>,
}

impl Default for TamingMonsterInsertAck {
    fn default() -> Self {
        Self {
            result: 0,
            tamed: Vec::new(),
        }
    }
}

impl TamingMonsterInsertAck {
    pub const OPCODE: u32 = 2349;
    pub const CLIENT_NAME: &'static str = "eEGS_TAMEING_MONSTER_INSERT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.tamed.len() as u32);
        for item in &self.tamed {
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
        out.tamed = r.read_tagged_vector(|r| Ok(TamedMonster::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TamingMonsterInsertAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2350: `eEGS_TAMEING_MONSTER_DELETE_REQ`.
/// Sender: two 4-byte values.
#[derive(Debug, Clone, PartialEq)]
pub struct TameingMonsterDeleteReq {
    pub header: u32,
    pub monster_id: i32,
    pub slot: i32,
}

impl Default for TameingMonsterDeleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            monster_id: 0,
            slot: 0,
        }
    }
}

impl TameingMonsterDeleteReq {
    pub const OPCODE: u32 = 2350;
    pub const CLIENT_NAME: &'static str = "eEGS_TAMEING_MONSTER_DELETE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.monster_id);
        w.write_i32(self.slot);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.monster_id = r.read_i32()?;
        out.slot = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TameingMonsterDeleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2351: `eEGS_TAMEING_MONSTER_DELETE_ACK`.
/// Handler (assert: vecTameingList >> nMonsterID).
#[derive(Debug, Clone, PartialEq)]
pub struct TamingMonsterDeleteAck {
    pub result: u32,
    // vecTameingList: the list after the deletion
    pub tamed: Vec<TamedMonster>,
    // nMonsterID
    pub monster_id: u32,
}

impl Default for TamingMonsterDeleteAck {
    fn default() -> Self {
        Self {
            result: 0,
            tamed: Vec::new(),
            monster_id: 0,
        }
    }
}

impl TamingMonsterDeleteAck {
    pub const OPCODE: u32 = 2351;
    pub const CLIENT_NAME: &'static str = "eEGS_TAMEING_MONSTER_DELETE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.tamed.len() as u32);
        for item in &self.tamed {
            item.encode(w);
        }
        w.write_u32(self.monster_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.tamed = r.read_tagged_vector(|r| Ok(TamedMonster::decode(r)?))?;
        out.monster_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TamingMonsterDeleteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Mount record a client routine (40 bytes, used by 2007, 2435, 2436, 2647).
#[derive(Debug, Clone, PartialEq)]
pub struct RidingInfo {
    // +0x0C (up to 2 x 10-byte dye blocks)
    pub dye_colors: Vec<[u8; 10]>,
    // +0x00 (jhash("ridecall2"), matches riding.lua ID)
    pub riding_id: u32,
    // +0x04 remaining seconds (> 0; 0 triggers dismount in 2436)
    pub remain_sec: i64,
    // +0x20 expiration timestamp
    pub expire_date: u64,
}

impl Default for RidingInfo {
    fn default() -> Self {
        Self {
            dye_colors: Vec::new(),
            riding_id: 0,
            remain_sec: 0,
            expire_date: 0,
        }
    }
}

impl RidingInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_varuint(self.dye_colors.len() as u32);
        for item in &self.dye_colors {
            w.write_bytes(item.as_slice());
        }
        w.write_u32(self.riding_id);
        w.write_i64(self.remain_sec);
        w.write_u64(self.expire_date);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.dye_colors = r.read_vector(|r| Ok(r.read_array::<10>()?))?;
        out.riding_id = r.read_u32()?;
        out.remain_sec = r.read_i64()?;
        out.expire_date = r.read_u64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2434: `eEGS_RIDING_GET_LIST_REQ`.
/// No sender recovered; no fields known.
#[derive(Debug, Clone, PartialEq)]
pub struct RidingGetListReq {
    pub header: u32,
}

impl Default for RidingGetListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl RidingGetListReq {
    pub const OPCODE: u32 = 2434;
    pub const CLIENT_NAME: &'static str = "eEGS_RIDING_GET_LIST_REQ";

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

impl crate::Message for RidingGetListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2435: `eEGS_RIDING_GET_LIST_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct RidingGetListAck {
    pub result: u32,
    // mapRidingInfo
    pub ridings: std::collections::BTreeMap<u32, RidingInfo>,
}

impl Default for RidingGetListAck {
    fn default() -> Self {
        Self {
            result: 0,
            ridings: std::collections::BTreeMap::new(),
        }
    }
}

impl RidingGetListAck {
    pub const OPCODE: u32 = 2435;
    pub const CLIENT_NAME: &'static str = "eEGS_RIDING_GET_LIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.ridings.len() as u32);
        for (k, v) in &self.ridings {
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
        if out.result != 0 { return Ok(out); }
        out.ridings = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(RidingInfo::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RidingGetListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2437: `eEGS_RIDING_RIDE_OBJECT_REQ`.
/// Sender: one 4-byte value.
#[derive(Debug, Clone, PartialEq)]
pub struct RidingRideObjectReq {
    pub header: u32,
    pub ride_object_id: u32,
}

impl Default for RidingRideObjectReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            ride_object_id: 0,
        }
    }
}

impl RidingRideObjectReq {
    pub const OPCODE: u32 = 2437;
    pub const CLIENT_NAME: &'static str = "eEGS_RIDING_RIDE_OBJECT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.ride_object_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.ride_object_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RidingRideObjectReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2438: `eEGS_RIDING_RIDE_OBJECT_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct RidingRideObjectAck {
    pub result: u32,
    pub ride_object_id: u32,
}

impl Default for RidingRideObjectAck {
    fn default() -> Self {
        Self {
            result: 0,
            ride_object_id: 0,
        }
    }
}

impl RidingRideObjectAck {
    pub const OPCODE: u32 = 2438;
    pub const CLIENT_NAME: &'static str = "eEGS_RIDING_RIDE_OBJECT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u32(self.ride_object_id);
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
        out.ride_object_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RidingRideObjectAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Pet record a client routine (ctor, used by 2465 PetCreateAck).
#[derive(Debug, Clone, PartialEq)]
pub struct PetInfo {
    // +0x42 (up to 2 x 10-byte dye blocks)
    pub dye_colors: Vec<[u8; 10]>,
    // +0x00
    pub pet_uid: i64,
    // +0x08 (jhash("PetCall001"))
    pub pet_id: u32,
    // +0x0C
    pub level: u8,
    // +0x0D
    pub exp: i32,
    // +0x11
    pub satiety: i16,
    // +0x15
    pub name: String,
    // +0x31 pet skill indices (u16 elements)
    pub skills: Vec<u16>,
    // +0x41
    pub is_cash_food: bool,
    // +0x13 (pet depot slot; -1 = active nurture slot)
    pub slot: i16,
}

impl Default for PetInfo {
    fn default() -> Self {
        Self {
            dye_colors: Vec::new(),
            pet_uid: -1,
            pet_id: 0xFFFFFFFF,
            level: 1,
            exp: 0,
            satiety: 100,
            name: String::new(),
            skills: Vec::new(),
            is_cash_food: false,
            slot: -1,
        }
    }
}

impl PetInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_varuint(self.dye_colors.len() as u32);
        for item in &self.dye_colors {
            w.write_bytes(item.as_slice());
        }
        w.write_i64(self.pet_uid);
        w.write_u32(self.pet_id);
        w.write_u8(self.level);
        w.write_i32(self.exp);
        w.write_i16(self.satiety);
        w.write_wstring(&self.name);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.skills.len() as u32);
        for item in &self.skills {
            w.write_u16(*item);
        }
        w.write_bool(self.is_cash_food);
        w.write_i16(self.slot);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.dye_colors = r.read_vector(|r| Ok(r.read_array::<10>()?))?;
        out.pet_uid = r.read_i64()?;
        out.pet_id = r.read_u32()?;
        out.level = r.read_u8()?;
        out.exp = r.read_i32()?;
        out.satiety = r.read_i16()?;
        out.name = r.read_wstring()?;
        out.skills = r.read_tagged_vector(|r| Ok(r.read_u16()?))?;
        out.is_cash_food = r.read_bool()?;
        out.slot = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2464: `eEGS_PET_CREATE_REQ`.
/// Sender: item UID of the Pet Egg being hatched.
#[derive(Debug, Clone, PartialEq)]
pub struct PetCreateReq {
    pub header: u32,
    pub pet_uid: i64,
}

impl Default for PetCreateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            pet_uid: 0,
        }
    }
}

impl PetCreateReq {
    pub const OPCODE: u32 = 2464;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_CREATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.pet_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.pet_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetCreateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2465: `eEGS_PET_CREATE_ACK`.
/// Handler (assert: vecItem >> nItemID >> jNewPetInfo).
/// Updates inventory (vecItem), registers jNewPetInfo, refreshes
/// UI \[0, 7, 0x15\], and opens page 0x7C (Pet window).
#[derive(Debug, Clone, PartialEq)]
pub struct PetCreateAck {
    pub result: u32,
    // vecItem (consumed Pet Egg tombstone)
    pub items: Vec<Item>,
    // nItemID (jhash of consumed Pet Egg code)
    pub item_id: u32,
    // jNewPetInfo
    pub pet: PetInfo,
}

impl Default for PetCreateAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            item_id: 0,
            pet: PetInfo::default(),
        }
    }
}

impl PetCreateAck {
    pub const OPCODE: u32 = 2465;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_CREATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_u32(self.item_id);
        self.pet.encode(w);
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
        out.item_id = r.read_u32()?;
        out.pet = PetInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetCreateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2466: `eEGS_PET_DELETE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PetDeleteReq {
    pub header: u32,
    pub pet_uid: i64,
}

impl Default for PetDeleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            pet_uid: 0,
        }
    }
}

impl PetDeleteReq {
    pub const OPCODE: u32 = 2466;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_DELETE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.pet_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.pet_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetDeleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2467: `eEGS_PET_DELETE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct PetDeleteAck {
    pub result: u32,
    pub pet_uid: i64,
}

impl Default for PetDeleteAck {
    fn default() -> Self {
        Self {
            result: 0,
            pet_uid: 0,
        }
    }
}

impl PetDeleteAck {
    pub const OPCODE: u32 = 2467;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_DELETE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.pet_uid);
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
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetDeleteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2468: `eEGS_PET_SUMMON_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct PetSummonReq {
}

impl Default for PetSummonReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl PetSummonReq {
    pub const OPCODE: u32 = 2468;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_SUMMON_REQ";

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

impl crate::Message for PetSummonReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2469: `eEGS_PET_SUMMON_ACK`.
/// Handler (assert: sNurturePoint).
/// Updates active pet's sNurturePoint, sets user+0x31C = 1,
/// and broadcasts UI/peer refresh \[0x13\].
#[derive(Debug, Clone, PartialEq)]
pub struct PetSummonAck {
    pub result: u32,
    // sNurturePoint
    pub satiety: u16,
}

impl Default for PetSummonAck {
    fn default() -> Self {
        Self {
            result: 0,
            satiety: 100,
        }
    }
}

impl PetSummonAck {
    pub const OPCODE: u32 = 2469;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_SUMMON_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u16(self.satiety);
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
        out.satiety = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetSummonAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2470: `eEGS_PET_RELEASE_SUMMON_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct PetReleaseSummonReq {
}

impl Default for PetReleaseSummonReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl PetReleaseSummonReq {
    pub const OPCODE: u32 = 2470;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_RELEASE_SUMMON_REQ";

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

impl crate::Message for PetReleaseSummonReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2471: `eEGS_PET_RELEASE_SUMMON_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct PetReleaseSummonAck {
    pub result: u32,
}

impl Default for PetReleaseSummonAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl PetReleaseSummonAck {
    pub const OPCODE: u32 = 2471;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_RELEASE_SUMMON_ACK";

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

impl crate::Message for PetReleaseSummonAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2473: `eEGS_PET_SAVE_REQ`.
/// Sender: one 2-byte value.
#[derive(Debug, Clone, PartialEq)]
pub struct PetSaveReq {
    pub header: u32,
    // selected destination slot from the Pet page
    pub slot_index: u16,
}

impl Default for PetSaveReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            slot_index: 0,
        }
    }
}

impl PetSaveReq {
    pub const OPCODE: u32 = 2473;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_SAVE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u16(self.slot_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.slot_index = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetSaveReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2474: `eEGS_PET_SAVE_ACK`.
/// Handler (assert: sSlotIndex).
#[derive(Debug, Clone, PartialEq)]
pub struct PetSaveAck {
    pub result: u32,
    pub slot_index: u16,
}

impl Default for PetSaveAck {
    fn default() -> Self {
        Self {
            result: 0,
            slot_index: 0,
        }
    }
}

impl PetSaveAck {
    pub const OPCODE: u32 = 2474;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_SAVE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u16(self.slot_index);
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
        out.slot_index = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetSaveAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2475: `eEGS_PET_LOAD_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PetLoadReq {
    pub header: u32,
    pub pet_uid: i64,
}

impl Default for PetLoadReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            pet_uid: 0,
        }
    }
}

impl PetLoadReq {
    pub const OPCODE: u32 = 2475;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_LOAD_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.pet_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.pet_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetLoadReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2476: `eEGS_PET_LOAD_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct PetLoadAck {
    pub result: u32,
    pub pet_uid: i64,
}

impl Default for PetLoadAck {
    fn default() -> Self {
        Self {
            result: 0,
            pet_uid: 0,
        }
    }
}

impl PetLoadAck {
    pub const OPCODE: u32 = 2476;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_LOAD_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.pet_uid);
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
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetLoadAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2477: `eEGS_PET_REPLACE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PetReplaceReq {
    pub header: u32,
    pub pet_uid: i64,
}

impl Default for PetReplaceReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            pet_uid: 0,
        }
    }
}

impl PetReplaceReq {
    pub const OPCODE: u32 = 2477;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_REPLACE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.pet_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.pet_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetReplaceReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2478: `eEGS_PET_REPLACE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct PetReplaceAck {
    pub result: u32,
    pub pet_uid: i64,
}

impl Default for PetReplaceAck {
    fn default() -> Self {
        Self {
            result: 0,
            pet_uid: 0,
        }
    }
}

impl PetReplaceAck {
    pub const OPCODE: u32 = 2478;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_REPLACE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.pet_uid);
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
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetReplaceAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2480: `eEGS_PET_EAT_NORMAL_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PetEatNormalReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for PetEatNormalReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl PetEatNormalReq {
    pub const OPCODE: u32 = 2480;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_EAT_NORMAL_REQ";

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

impl crate::Message for PetEatNormalReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2481: `eEGS_PET_EAT_NORMAL_ACK`.
/// Handler (assert: vecItem >> sNurturePetSatiety >> bCashFood).
#[derive(Debug, Clone, PartialEq)]
pub struct PetEatNormalAck {
    pub result: u32,
    // vecItem: updated food item stacks
    pub items: Vec<Item>,
    // sNurturePetSatiety
    pub satiety: u16,
    // bCashFood
    pub cash_food: bool,
}

impl Default for PetEatNormalAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            satiety: 100,
            cash_food: false,
        }
    }
}

impl PetEatNormalAck {
    pub const OPCODE: u32 = 2481;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_EAT_NORMAL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_u16(self.satiety);
        w.write_bool(self.cash_food);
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
        out.satiety = r.read_u16()?;
        out.cash_food = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetEatNormalAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2484: `eEGS_PET_EVOLUTION_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct PetEvolutionReq {
}

impl Default for PetEvolutionReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl PetEvolutionReq {
    pub const OPCODE: u32 = 2484;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_EVOLUTION_REQ";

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

impl crate::Message for PetEvolutionReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2485: `eEGS_PET_EVOLUTION_ACK`.
/// Handler (assert: nPetUID >> nNewPetID >> vecSkill >> nCurAr).
#[derive(Debug, Clone, PartialEq)]
pub struct PetEvolutionAck {
    pub result: u32,
    // nPetUID
    pub old_pet_uid: i64,
    // nNewPetID
    pub new_pet_id: u32,
    // vecSkill (u16 skill indices)
    pub skills: Vec<u16>,
    // nCurAr: the player's AR after the evolution cost (was sent as a pet UID)
    pub cur_ar: i64,
}

impl Default for PetEvolutionAck {
    fn default() -> Self {
        Self {
            result: 0,
            old_pet_uid: 0,
            new_pet_id: 0,
            skills: Vec::new(),
            cur_ar: 0,
        }
    }
}

impl PetEvolutionAck {
    pub const OPCODE: u32 = 2485;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_EVOLUTION_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.old_pet_uid);
        w.write_u32(self.new_pet_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.skills.len() as u32);
        for item in &self.skills {
            w.write_u16(*item);
        }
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
        out.old_pet_uid = r.read_i64()?;
        out.new_pet_id = r.read_u32()?;
        out.skills = r.read_tagged_vector(|r| Ok(r.read_u16()?))?;
        out.cur_ar = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetEvolutionAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2510: `eEGS_PET_NICK_CHANGE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PetNickChangeReq {
    pub header: u32,
    pub pet_uid: i64,
    pub new_name: String,
}

impl Default for PetNickChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            pet_uid: 0,
            new_name: String::new(),
        }
    }
}

impl PetNickChangeReq {
    pub const OPCODE: u32 = 2510;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_NICK_CHANGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.pet_uid);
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
        out.pet_uid = r.read_i64()?;
        out.new_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetNickChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2511: `eEGS_PET_NICK_CHANGE_AKC`.
/// Handler (client name eEGS_PET_NICK_CHANGE_AKC; assert a client routine:
/// vecItemOut >> nPetUID >> strNewNick).
#[derive(Debug, Clone, PartialEq)]
pub struct PetNickChangeAck {
    pub result: u32,
    // vecItemOut: consumed rename item updates
    pub items_out: Vec<Item>,
    pub pet_uid: i64,
    pub new_name: String,
}

impl Default for PetNickChangeAck {
    fn default() -> Self {
        Self {
            result: 0,
            items_out: Vec::new(),
            pet_uid: 0,
            new_name: String::new(),
        }
    }
}

impl PetNickChangeAck {
    pub const OPCODE: u32 = 2511;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_NICK_CHANGE_AKC";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items_out.len() as u32);
        for item in &self.items_out {
            item.encode(w);
        }
        w.write_i64(self.pet_uid);
        w.write_wstring(&self.new_name);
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
        out.items_out = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.pet_uid = r.read_i64()?;
        out.new_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetNickChangeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2436: `eEGS_RIDING_CHANGE_LIST_NOT`.
/// Handler (assert: mapRidingInfo, reader).
#[derive(Debug, Clone, PartialEq)]
pub struct RidingChangeListNot {
    // mapRidingInfo
    pub ridings: std::collections::BTreeMap<u32, RidingInfo>,
}

impl Default for RidingChangeListNot {
    fn default() -> Self {
        Self {
            ridings: std::collections::BTreeMap::new(),
        }
    }
}

impl RidingChangeListNot {
    pub const OPCODE: u32 = 2436;
    pub const CLIENT_NAME: &'static str = "eEGS_RIDING_CHANGE_LIST_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.ridings.len() as u32);
        for (k, v) in &self.ridings {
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
        out.ridings = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(RidingInfo::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RidingChangeListNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2479: `eEGS_PET_CONSUME_SATIETY_NOT`.
/// Handler (assert: nPetUID >> sConsumeSatiety).
#[derive(Debug, Clone, PartialEq)]
pub struct PetConsumeSatietyNot {
    pub pet_uid: i64,
    pub consume_satiety: i16,
}

impl Default for PetConsumeSatietyNot {
    fn default() -> Self {
        Self {
            pet_uid: 0,
            consume_satiety: 0,
        }
    }
}

impl PetConsumeSatietyNot {
    pub const OPCODE: u32 = 2479;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_CONSUME_SATIETY_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.pet_uid);
        w.write_i16(self.consume_satiety);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.pet_uid = r.read_i64()?;
        out.consume_satiety = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetConsumeSatietyNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2482: `eEGS_PET_EAT_CASH_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PetEatCashReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for PetEatCashReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl PetEatCashReq {
    pub const OPCODE: u32 = 2482;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_EAT_CASH_REQ";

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

impl crate::Message for PetEatCashReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2483: `eEGS_PET_EAT_CASH_ACK`.
/// Handler (assert: vecItem >> sNurturePetSatiety >> bCashFood).
#[derive(Debug, Clone, PartialEq)]
pub struct PetEatCashAck {
    pub result: u32,
    pub items: Vec<Item>,
    pub satiety: i16,
    pub is_cash_food: bool,
}

impl Default for PetEatCashAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            satiety: 100,
            is_cash_food: true,
        }
    }
}

impl PetEatCashAck {
    pub const OPCODE: u32 = 2483;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_EAT_CASH_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.satiety = r.read_i16()?;
        out.is_cash_food = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetEatCashAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2492: `eEGS_PET_CASH_FOOD_EQUIP_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PetCashFoodEquipReq {
    pub header: u32,
    pub cash_food_item_uid: i64,
}

impl Default for PetCashFoodEquipReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            cash_food_item_uid: 0,
        }
    }
}

impl PetCashFoodEquipReq {
    pub const OPCODE: u32 = 2492;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_CASH_FOOD_EQUIP_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.cash_food_item_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.cash_food_item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetCashFoodEquipReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2493: `eEGS_PET_CASH_FOOD_EQUIP_ACK`.
/// Handler (assert: nCashFoodItemUID).
#[derive(Debug, Clone, PartialEq)]
pub struct PetCashFoodEquipAck {
    pub result: u32,
    pub cash_food_item_uid: i64,
}

impl Default for PetCashFoodEquipAck {
    fn default() -> Self {
        Self {
            result: 0,
            cash_food_item_uid: 0,
        }
    }
}

impl PetCashFoodEquipAck {
    pub const OPCODE: u32 = 2493;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_CASH_FOOD_EQUIP_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.cash_food_item_uid);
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
        out.cash_food_item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetCashFoodEquipAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2494: `eEGS_PET_CASH_FOOD_UNEQUIP_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct PetCashFoodUnequipReq {
    pub header: u32,
}

impl Default for PetCashFoodUnequipReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl PetCashFoodUnequipReq {
    pub const OPCODE: u32 = 2494;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_CASH_FOOD_UNEQUIP_REQ";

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

impl crate::Message for PetCashFoodUnequipReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2495: `eEGS_PET_CASH_FOOD_UNEQUIP_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct PetCashFoodUnequipAck {
    pub result: u32,
}

impl Default for PetCashFoodUnequipAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl PetCashFoodUnequipAck {
    pub const OPCODE: u32 = 2495;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_CASH_FOOD_UNEQUIP_ACK";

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

impl crate::Message for PetCashFoodUnequipAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2498: `eEGS_PET_EXTEND_DEPOT_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PetExtendDepotReq {
    pub header: u32,
    pub item_uid: i64,
    pub depot_slot_index: i16,
}

impl Default for PetExtendDepotReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            depot_slot_index: 0,
        }
    }
}

impl PetExtendDepotReq {
    pub const OPCODE: u32 = 2498;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_EXTEND_DEPOT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i16(self.depot_slot_index);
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
        out.depot_slot_index = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetExtendDepotReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2499: `eEGS_PET_EXTEND_DEPOT_ACK`.
/// Handler (assert: sDepotSlotIndex >> nExtendTime >> vecOutItem).
#[derive(Debug, Clone, PartialEq)]
pub struct PetExtendDepotAck {
    pub result: u32,
    pub depot_slot_index: i16,
    pub extend_time: i64,
    pub items: Vec<Item>,
}

impl Default for PetExtendDepotAck {
    fn default() -> Self {
        Self {
            result: 0,
            depot_slot_index: 0,
            extend_time: 0,
            items: Vec::new(),
        }
    }
}

impl PetExtendDepotAck {
    pub const OPCODE: u32 = 2499;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_EXTEND_DEPOT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i16(self.depot_slot_index);
        w.write_i64(self.extend_time);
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
        out.depot_slot_index = r.read_i16()?;
        out.extend_time = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetExtendDepotAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2500: `eEGS_PET_SWITCH_STORAGE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PetSwitchStorageReq {
    pub header: u32,
    pub move_slot_index: i16,
    pub target_slot_index: i16,
}

impl Default for PetSwitchStorageReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            move_slot_index: 0,
            target_slot_index: 0,
        }
    }
}

impl PetSwitchStorageReq {
    pub const OPCODE: u32 = 2500;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_SWITCH_STORAGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.move_slot_index);
        w.write_i16(self.target_slot_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.move_slot_index = r.read_i16()?;
        out.target_slot_index = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetSwitchStorageReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2501: `eEGS_PET_SWITCH_STORAGE_ACK`.
/// Handler (assert: sMoveSlotIndex >> sTargetSlotIndex).
#[derive(Debug, Clone, PartialEq)]
pub struct PetSwitchStorageAck {
    pub result: u32,
    pub move_slot_index: i16,
    pub target_slot_index: i16,
}

impl Default for PetSwitchStorageAck {
    fn default() -> Self {
        Self {
            result: 0,
            move_slot_index: 0,
            target_slot_index: 0,
        }
    }
}

impl PetSwitchStorageAck {
    pub const OPCODE: u32 = 2501;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_SWITCH_STORAGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i16(self.move_slot_index);
        w.write_i16(self.target_slot_index);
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
        out.move_slot_index = r.read_i16()?;
        out.target_slot_index = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetSwitchStorageAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2502: `eEGS_PET_DEPOT_EXTEND_EXPIRE_NOT`.
/// Handler (assert: sPetDepotIndex).
#[derive(Debug, Clone, PartialEq)]
pub struct PetDepotExtendExpireNot {
    pub pet_depot_index: i16,
}

impl Default for PetDepotExtendExpireNot {
    fn default() -> Self {
        Self {
            pet_depot_index: 0,
        }
    }
}

impl PetDepotExtendExpireNot {
    pub const OPCODE: u32 = 2502;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_DEPOT_EXTEND_EXPIRE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i16(self.pet_depot_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.pet_depot_index = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetDepotExtendExpireNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2516: `eEGS_PET_DYEING_NOT`.
/// Handler (assert: jResultPetInfo, reader).
#[derive(Debug, Clone, PartialEq)]
pub struct PetDyeingNot {
    // A client routine (up to 2 x 10-byte dye blocks)
    pub dye_colors: Vec<[u8; 10]>,
    pub pet_uid: i64,
    pub pet_id: i32,
    pub level: u8,
    pub exp: i32,
    pub satiety: i16,
    pub name: String,
    // A client routine: pet skill indices (u16)
    pub skills: Vec<u16>,
    pub is_summoned: bool,
    pub status: i16,
}

impl Default for PetDyeingNot {
    fn default() -> Self {
        Self {
            dye_colors: Vec::new(),
            pet_uid: 0,
            pet_id: 0,
            level: 1,
            exp: 0,
            satiety: 100,
            name: String::new(),
            skills: Vec::new(),
            is_summoned: false,
            status: 0,
        }
    }
}

impl PetDyeingNot {
    pub const OPCODE: u32 = 2516;
    pub const CLIENT_NAME: &'static str = "eEGS_PET_DYEING_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_varuint(self.dye_colors.len() as u32);
        for item in &self.dye_colors {
            w.write_bytes(item.as_slice());
        }
        w.write_i64(self.pet_uid);
        w.write_i32(self.pet_id);
        w.write_u8(self.level);
        w.write_i32(self.exp);
        w.write_i16(self.satiety);
        w.write_wstring(&self.name);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.skills.len() as u32);
        for item in &self.skills {
            w.write_u16(*item);
        }
        w.write_bool(self.is_summoned);
        w.write_i16(self.status);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.dye_colors = r.read_vector(|r| Ok(r.read_array::<10>()?))?;
        out.pet_uid = r.read_i64()?;
        out.pet_id = r.read_i32()?;
        out.level = r.read_u8()?;
        out.exp = r.read_i32()?;
        out.satiety = r.read_i16()?;
        out.name = r.read_wstring()?;
        out.skills = r.read_tagged_vector(|r| Ok(r.read_u16()?))?;
        out.is_summoned = r.read_bool()?;
        out.status = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetDyeingNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2646: `eEGS_RIDING_EXPIRE_UPDATE_REQ`.
/// Sender (assert: nItemUID << iRidingID).
#[derive(Debug, Clone, PartialEq)]
pub struct RidingExpireUpdateReq {
    pub header: u32,
    pub item_uid: i64,
    pub riding_id: u32,
}

impl Default for RidingExpireUpdateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            riding_id: 0,
        }
    }
}

impl RidingExpireUpdateReq {
    pub const OPCODE: u32 = 2646;
    pub const CLIENT_NAME: &'static str = "eEGS_RIDING_EXPIRE_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_u32(self.riding_id);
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
        out.riding_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RidingExpireUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2647: `eEGS_RIDING_EXPIRE_UPDATE_ACK`.
/// Handler (assert: mapRidinglist >> vecOutItem).
#[derive(Debug, Clone, PartialEq)]
pub struct RidingExpireUpdateAck {
    pub result: u32,
    // mapRidinglist
    pub ridings: std::collections::BTreeMap<u32, RidingInfo>,
    pub items: Vec<Item>,
}

impl Default for RidingExpireUpdateAck {
    fn default() -> Self {
        Self {
            result: 0,
            ridings: std::collections::BTreeMap::new(),
            items: Vec::new(),
        }
    }
}

impl RidingExpireUpdateAck {
    pub const OPCODE: u32 = 2647;
    pub const CLIENT_NAME: &'static str = "eEGS_RIDING_EXPIRE_UPDATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.ridings.len() as u32);
        for (k, v) in &self.ridings {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            v.encode(w);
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
        out.result = r.read_u32()?;
        if out.result != 0 { return Ok(out); }
        out.ridings = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(RidingInfo::decode(r)?))?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RidingExpireUpdateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// jNot of 5323, reader (21 raw bytes) -> a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct PetLevelUpInfo {
    pub char_uid: i64,
    pub pet_uid: i64,
    pub level: u8,
    pub exp: i32,
}

impl Default for PetLevelUpInfo {
    fn default() -> Self {
        Self {
            char_uid: 0,
            pet_uid: 0,
            level: 0,
            exp: 0,
        }
    }
}

impl PetLevelUpInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_uid);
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
        out.char_uid = r.read_i64()?;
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

/// Opcode 5323: `eERC_PET_LEVEL_UP_NOT`.
/// Handler (assert: jNot).
#[derive(Debug, Clone, PartialEq)]
pub struct PetLevelUpNot {
    pub level_up_info: PetLevelUpInfo,
}

impl Default for PetLevelUpNot {
    fn default() -> Self {
        Self {
            level_up_info: PetLevelUpInfo::default(),
        }
    }
}

impl PetLevelUpNot {
    pub const OPCODE: u32 = 5323;
    pub const CLIENT_NAME: &'static str = "eERC_PET_LEVEL_UP_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        self.level_up_info.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.level_up_info = PetLevelUpInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetLevelUpNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5324: `eERC_PET_CHANGE_EXP_NOT`.
/// Handler (assert: nPetUID >> nChangeExp >> jGainExp).
#[derive(Debug, Clone, PartialEq)]
pub struct PetChangeExpNot {
    pub pet_uid: i64,
    pub change_exp: i32,
    pub gain_0: i32,
    pub gain_1: i32,
    pub gain_2: i32,
    pub gain_3: i32,
    pub gain_4: i32,
    pub gain_5: i32,
    pub gain_6: i32,
    pub gain_7: i32,
    pub text: String,
}

impl Default for PetChangeExpNot {
    fn default() -> Self {
        Self {
            pet_uid: 0,
            change_exp: 0,
            gain_0: 0,
            gain_1: 0,
            gain_2: 0,
            gain_3: 0,
            gain_4: 0,
            gain_5: 0,
            gain_6: 0,
            gain_7: 0,
            text: String::new(),
        }
    }
}

impl PetChangeExpNot {
    pub const OPCODE: u32 = 5324;
    pub const CLIENT_NAME: &'static str = "eERC_PET_CHANGE_EXP_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.pet_uid);
        w.write_i32(self.change_exp);
        w.write_i32(self.gain_0);
        w.write_i32(self.gain_1);
        w.write_i32(self.gain_2);
        w.write_i32(self.gain_3);
        w.write_i32(self.gain_4);
        w.write_i32(self.gain_5);
        w.write_i32(self.gain_6);
        w.write_i32(self.gain_7);
        w.write_wstring(&self.text);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.pet_uid = r.read_i64()?;
        out.change_exp = r.read_i32()?;
        out.gain_0 = r.read_i32()?;
        out.gain_1 = r.read_i32()?;
        out.gain_2 = r.read_i32()?;
        out.gain_3 = r.read_i32()?;
        out.gain_4 = r.read_i32()?;
        out.gain_5 = r.read_i32()?;
        out.gain_6 = r.read_i32()?;
        out.gain_7 = r.read_i32()?;
        out.text = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PetChangeExpNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Monster card record, reader (2614).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardInfo {
    pub card_uid: i64,
    pub card_id: u32,
    pub level: i16,
    pub owner_uid: i64,
    // 0x1E + a client routine (6 x u16)
    pub expire_time: DateTime6,
    // A client routine; eight-byte options
    pub options: Vec<i64>,
}

impl Default for MonsterCardInfo {
    fn default() -> Self {
        Self {
            card_uid: 0,
            card_id: 0,
            level: 1,
            owner_uid: 0,
            expire_time: DateTime6::default(),
            options: Vec::new(),
        }
    }
}

impl MonsterCardInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.card_uid);
        w.write_u32(self.card_id);
        w.write_i16(self.level);
        w.write_i64(self.owner_uid);
        self.expire_time.encode(w);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.options.len() as u32);
        for item in &self.options {
            w.write_i64(*item);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.card_uid = r.read_i64()?;
        out.card_id = r.read_u32()?;
        out.level = r.read_i16()?;
        out.owner_uid = r.read_i64()?;
        out.expire_time = DateTime6::decode(r)?;
        out.options = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Monster card lotto entry, reader (2634).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardLottoEntry {
    pub reg_uid: i64,
    pub char_uid: i64,
    pub lotto_key: i32,
    // A client routine
    pub numbers: Vec<i32>,
    pub rewarded: bool,
}

impl Default for MonsterCardLottoEntry {
    fn default() -> Self {
        Self {
            reg_uid: 0,
            char_uid: 0,
            lotto_key: 0,
            numbers: Vec::new(),
            rewarded: false,
        }
    }
}

impl MonsterCardLottoEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.reg_uid);
        w.write_i64(self.char_uid);
        w.write_i32(self.lotto_key);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.numbers.len() as u32);
        for item in &self.numbers {
            w.write_i32(*item);
        }
        w.write_bool(self.rewarded);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.reg_uid = r.read_i64()?;
        out.char_uid = r.read_i64()?;
        out.lotto_key = r.read_i32()?;
        out.numbers = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        out.rewarded = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2602: `eEGS_MONSTERCARD_GET_LIST_ACK`.
/// Handler (assert: vecDeck >> mapMonCardList).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardListAck {
    pub result: u32,
    // vecDeck
    pub deck_uids: Vec<i64>,
    // mapMonCardList
    pub cards: std::collections::BTreeMap<i64, MonsterCardInfo>,
}

impl Default for MonsterCardListAck {
    fn default() -> Self {
        Self {
            result: 0,
            deck_uids: Vec::new(),
            cards: std::collections::BTreeMap::new(),
        }
    }
}

impl MonsterCardListAck {
    pub const OPCODE: u32 = 2602;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_GET_LIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.deck_uids.len() as u32);
        for item in &self.deck_uids {
            w.write_i64(*item);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.cards.len() as u32);
        for (k, v) in &self.cards {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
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
        out.deck_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        out.cards = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(MonsterCardInfo::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2603: `eEGS_MONSTERCARD_CHANGE_LIST_NOT`.
/// Handler (assert: vecNewCard >> vecDelCard >> bFromRandomCard).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardChangeListNot {
    pub new_cards: Vec<MonsterCardInfo>,
    pub del_cards: Vec<i64>,
    pub from_random_card: bool,
}

impl Default for MonsterCardChangeListNot {
    fn default() -> Self {
        Self {
            new_cards: Vec::new(),
            del_cards: Vec::new(),
            from_random_card: false,
        }
    }
}

impl MonsterCardChangeListNot {
    pub const OPCODE: u32 = 2603;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_CHANGE_LIST_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.new_cards.len() as u32);
        for item in &self.new_cards {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.del_cards.len() as u32);
        for item in &self.del_cards {
            w.write_i64(*item);
        }
        w.write_bool(self.from_random_card);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.new_cards = r.read_tagged_vector(|r| Ok(MonsterCardInfo::decode(r)?))?;
        out.del_cards = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        out.from_random_card = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardChangeListNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2604: `eEGS_MONSTERCARD_INSERT_REQ`.
/// Insert monster card request.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardInsertReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for MonsterCardInsertReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl MonsterCardInsertReq {
    pub const OPCODE: u32 = 2604;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_INSERT_REQ";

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

impl crate::Message for MonsterCardInsertReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2605: `eEGS_MONSTERCARD_INSERT_ACK`.
/// Reply to 2604.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardInsertAck {
    pub result: u32,
}

impl Default for MonsterCardInsertAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl MonsterCardInsertAck {
    pub const OPCODE: u32 = 2605;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_INSERT_ACK";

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

impl crate::Message for MonsterCardInsertAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2606: `eEGS_MONSTERCARD_MERGE_REQ`.
/// Merge monster cards request.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardMergeReq {
    pub header: u32,
    pub card_uids: Vec<i64>,
}

impl Default for MonsterCardMergeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            card_uids: Vec::new(),
        }
    }
}

impl MonsterCardMergeReq {
    pub const OPCODE: u32 = 2606;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_MERGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.card_uids.len() as u32);
        for item in &self.card_uids {
            w.write_i64(*item);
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
        out.card_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardMergeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2607: `eEGS_MONSTERCARD_MERGE_ACK`.
/// Handler (assert: vecNewCard >> vecDelCard >> nCurAr).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardMergeAck {
    pub result: u32,
    pub new_cards: Vec<MonsterCardInfo>,
    pub del_cards: Vec<i64>,
    pub cur_ar: i64,
}

impl Default for MonsterCardMergeAck {
    fn default() -> Self {
        Self {
            result: 0,
            new_cards: Vec::new(),
            del_cards: Vec::new(),
            cur_ar: 0,
        }
    }
}

impl MonsterCardMergeAck {
    pub const OPCODE: u32 = 2607;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_MERGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.new_cards.len() as u32);
        for item in &self.new_cards {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.del_cards.len() as u32);
        for item in &self.del_cards {
            w.write_i64(*item);
        }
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
        out.new_cards = r.read_tagged_vector(|r| Ok(MonsterCardInfo::decode(r)?))?;
        out.del_cards = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        out.cur_ar = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardMergeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2609: `eEGS_MONSTERCARD_GET_CHAR_DECK_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardDeckAck {
    pub result: u32,
    // cards
    pub card_uids: Vec<i64>,
}

impl Default for MonsterCardDeckAck {
    fn default() -> Self {
        Self {
            result: 0,
            card_uids: Vec::new(),
        }
    }
}

impl MonsterCardDeckAck {
    pub const OPCODE: u32 = 2609;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_GET_CHAR_DECK_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.card_uids.len() as u32);
        for item in &self.card_uids {
            w.write_i64(*item);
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
        out.card_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardDeckAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2610: `eEGS_MONSTERCARD_SET_CHAR_DECK_REQ`.
/// Equip monster card deck request.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardSetCharDeckReq {
    pub header: u32,
    pub deck_uids: Vec<i64>,
}

impl Default for MonsterCardSetCharDeckReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            deck_uids: Vec::new(),
        }
    }
}

impl MonsterCardSetCharDeckReq {
    pub const OPCODE: u32 = 2610;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_SET_CHAR_DECK_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.deck_uids.len() as u32);
        for item in &self.deck_uids {
            w.write_i64(*item);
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
        out.deck_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardSetCharDeckReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2611: `eEGS_MONSTERCARD_SET_CHAR_DECK_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardSetCharDeckAck {
    pub result: u32,
    pub deck_uids: Vec<i64>,
    pub updated_cards: Vec<MonsterCardInfo>,
}

impl Default for MonsterCardSetCharDeckAck {
    fn default() -> Self {
        Self {
            result: 0,
            deck_uids: Vec::new(),
            updated_cards: Vec::new(),
        }
    }
}

impl MonsterCardSetCharDeckAck {
    pub const OPCODE: u32 = 2611;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_SET_CHAR_DECK_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.deck_uids.len() as u32);
        for item in &self.deck_uids {
            w.write_i64(*item);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.updated_cards.len() as u32);
        for item in &self.updated_cards {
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
        out.deck_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        out.updated_cards = r.read_tagged_vector(|r| Ok(MonsterCardInfo::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardSetCharDeckAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2613: `eEGS_MONSTERCARD_RELEASE_ALL_CHAR_REQ`.
/// Release all equipped monster cards request.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardReleaseAllCharReq {
    pub header: u32,
    pub card_uid: i64,
}

impl Default for MonsterCardReleaseAllCharReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            card_uid: 0,
        }
    }
}

impl MonsterCardReleaseAllCharReq {
    pub const OPCODE: u32 = 2613;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_RELEASE_ALL_CHAR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.card_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.card_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardReleaseAllCharReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2614: `eEGS_MONSTERCARD_RELEASE_ALL_CHAR_ACK`.
/// Handler (assert: vecDeck >> jCard).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardReleaseAllCharAck {
    pub result: u32,
    pub deck_uids: Vec<i64>,
    pub card: MonsterCardInfo,
}

impl Default for MonsterCardReleaseAllCharAck {
    fn default() -> Self {
        Self {
            result: 0,
            deck_uids: Vec::new(),
            card: MonsterCardInfo::default(),
        }
    }
}

impl MonsterCardReleaseAllCharAck {
    pub const OPCODE: u32 = 2614;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_RELEASE_ALL_CHAR_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.deck_uids.len() as u32);
        for item in &self.deck_uids {
            w.write_i64(*item);
        }
        self.card.encode(w);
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
        out.deck_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        out.card = MonsterCardInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardReleaseAllCharAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2615: `eEGS_MONSTERCARD_EXTEND_SLOT_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardExtendSlotReq {
}

impl Default for MonsterCardExtendSlotReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl MonsterCardExtendSlotReq {
    pub const OPCODE: u32 = 2615;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_EXTEND_SLOT_REQ";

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

impl crate::Message for MonsterCardExtendSlotReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2616: `eEGS_MONSTERCARD_EXTEND_SLOT_ACK`.
/// Handler (assert: m_sMaxInvenCnt >> nCurAr).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardExtendSlotAck {
    pub result: u32,
    pub max_inven_cnt: i16,
    pub cur_ar: i64,
}

impl Default for MonsterCardExtendSlotAck {
    fn default() -> Self {
        Self {
            result: 0,
            max_inven_cnt: 60,
            cur_ar: 0,
        }
    }
}

impl MonsterCardExtendSlotAck {
    pub const OPCODE: u32 = 2616;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_EXTEND_SLOT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i16(self.max_inven_cnt);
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
        out.max_inven_cnt = r.read_i16()?;
        out.cur_ar = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardExtendSlotAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2618: `eEGS_MONSTERCARD_GET_ALBUM_ACK`.
/// Handler (assert: m_vecAlbum).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardAlbumAck {
    pub result: u32,
    // m_vecAlbum
    pub album_ids: Vec<u32>,
}

impl Default for MonsterCardAlbumAck {
    fn default() -> Self {
        Self {
            result: 0,
            album_ids: Vec::new(),
        }
    }
}

impl MonsterCardAlbumAck {
    pub const OPCODE: u32 = 2618;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_GET_ALBUM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.album_ids.len() as u32);
        for item in &self.album_ids {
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
        out.result = r.read_u32()?;
        if out.result != 0 { return Ok(out); }
        out.album_ids = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardAlbumAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2619: `eEGS_MONSTERCARD_INSERT_ALBUM_NOT`.
/// Handler (assert: nAlbumCardID).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardInsertAlbumNot {
    pub album_card_id: u32,
}

impl Default for MonsterCardInsertAlbumNot {
    fn default() -> Self {
        Self {
            album_card_id: 0,
        }
    }
}

impl MonsterCardInsertAlbumNot {
    pub const OPCODE: u32 = 2619;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_INSERT_ALBUM_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.album_card_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.album_card_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardInsertAlbumNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2632: `eEGS_MONSTERCARD_CHANGE_EVENTCARD_LIST_NOT`.
/// Handler (assert: mapNewEventCard >> m_nEventPoint).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardChangeEventCardListNot {
    pub new_event_cards: std::collections::BTreeMap<i32, i32>,
    pub event_point: i32,
}

impl Default for MonsterCardChangeEventCardListNot {
    fn default() -> Self {
        Self {
            new_event_cards: std::collections::BTreeMap::new(),
            event_point: 0,
        }
    }
}

impl MonsterCardChangeEventCardListNot {
    pub const OPCODE: u32 = 2632;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_CHANGE_EVENTCARD_LIST_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.new_event_cards.len() as u32);
        for (k, v) in &self.new_event_cards {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i32(*k);
            w.write_i32(*v);
        }
        w.write_i32(self.event_point);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.new_event_cards = r.read_tagged_map(|r| Ok(r.read_i32()?), |r| Ok(r.read_i32()?))?;
        out.event_point = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardChangeEventCardListNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2633: `eEGS_MONSTERCARD_LOTTO_REG_REQ`.
/// Register monster card lotto numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardLottoRegReq {
    pub header: u32,
    pub numbers: Vec<i32>,
}

impl Default for MonsterCardLottoRegReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            numbers: Vec::new(),
        }
    }
}

impl MonsterCardLottoRegReq {
    pub const OPCODE: u32 = 2633;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_LOTTO_REG_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.numbers.len() as u32);
        for item in &self.numbers {
            w.write_i32(*item);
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
        out.numbers = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardLottoRegReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2634: `eEGS_MONSTERCARD_LOTTO_REG_ACK`.
/// Handler (assert: jLottoEntry >> mapEventCardOut >> nCurAr).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardLottoRegAck {
    pub result: u32,
    pub entry: MonsterCardLottoEntry,
    pub event_cards_out: std::collections::BTreeMap<i32, i32>,
    pub cur_ar: i64,
}

impl Default for MonsterCardLottoRegAck {
    fn default() -> Self {
        Self {
            result: 0,
            entry: MonsterCardLottoEntry::default(),
            event_cards_out: std::collections::BTreeMap::new(),
            cur_ar: 0,
        }
    }
}

impl MonsterCardLottoRegAck {
    pub const OPCODE: u32 = 2634;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_LOTTO_REG_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        self.entry.encode(w);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.event_cards_out.len() as u32);
        for (k, v) in &self.event_cards_out {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i32(*k);
            w.write_i32(*v);
        }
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
        out.entry = MonsterCardLottoEntry::decode(r)?;
        out.event_cards_out = r.read_tagged_map(|r| Ok(r.read_i32()?), |r| Ok(r.read_i32()?))?;
        out.cur_ar = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardLottoRegAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2635: `eEGS_MONSTERCARD_LOTTO_NUMBER_NOT`.
/// Monster card lotto number notice.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardLottoNumberNot {
    pub lotto_key: i32,
    pub win_numbers: Vec<i32>,
}

impl Default for MonsterCardLottoNumberNot {
    fn default() -> Self {
        Self {
            lotto_key: 0,
            win_numbers: Vec::new(),
        }
    }
}

impl MonsterCardLottoNumberNot {
    pub const OPCODE: u32 = 2635;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_LOTTO_NUMBER_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.lotto_key);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.win_numbers.len() as u32);
        for item in &self.win_numbers {
            w.write_i32(*item);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.lotto_key = r.read_i32()?;
        out.win_numbers = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardLottoNumberNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2636: `eEGS_MONSTERCARD_GET_REWARD_LOTTO_REQ`.
/// Claim monster card lotto reward.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardGetRewardLottoReq {
    pub header: u32,
    pub lotto_reg_uid: i64,
}

impl Default for MonsterCardGetRewardLottoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            lotto_reg_uid: 0,
        }
    }
}

impl MonsterCardGetRewardLottoReq {
    pub const OPCODE: u32 = 2636;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_GET_REWARD_LOTTO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.lotto_reg_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.lotto_reg_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardGetRewardLottoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2637: `eEGS_MONSTERCARD_GET_REWARD_LOTTO_ACK`.
/// Handler (assert: nLottoRegUID >> nRank >> vecItemOut).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardGetRewardLottoAck {
    pub result: u32,
    pub lotto_reg_uid: i64,
    pub rank: i32,
    pub items: Vec<Item>,
}

impl Default for MonsterCardGetRewardLottoAck {
    fn default() -> Self {
        Self {
            result: 0,
            lotto_reg_uid: 0,
            rank: 0,
            items: Vec::new(),
        }
    }
}

impl MonsterCardGetRewardLottoAck {
    pub const OPCODE: u32 = 2637;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_GET_REWARD_LOTTO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.lotto_reg_uid);
        w.write_i32(self.rank);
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
        out.lotto_reg_uid = r.read_i64()?;
        out.rank = r.read_i32()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardGetRewardLottoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2638: `eEGS_MONSTERCARD_GET_REWARD_POINT_ARRIVAL_REQ`.
/// Claim monster card event point reward.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardGetRewardPointArrivalReq {
    pub header: u32,
    pub choice_point: i32,
}

impl Default for MonsterCardGetRewardPointArrivalReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            choice_point: 0,
        }
    }
}

impl MonsterCardGetRewardPointArrivalReq {
    pub const OPCODE: u32 = 2638;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_GET_REWARD_POINT_ARRIVAL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.choice_point);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.choice_point = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardGetRewardPointArrivalReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2639: `eEGS_MONSTERCARD_GET_REWARD_POINT_ARRIVAL_ACK`.
/// Handler (assert: nChoicePoint >> vecOut).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardGetRewardPointArrivalAck {
    pub result: u32,
    pub choice_point: i32,
    pub items: Vec<Item>,
}

impl Default for MonsterCardGetRewardPointArrivalAck {
    fn default() -> Self {
        Self {
            result: 0,
            choice_point: 0,
            items: Vec::new(),
        }
    }
}

impl MonsterCardGetRewardPointArrivalAck {
    pub const OPCODE: u32 = 2639;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_GET_REWARD_POINT_ARRIVAL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.choice_point);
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
        out.choice_point = r.read_i32()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardGetRewardPointArrivalAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2643: `eEGS_MONSTERCARD_LOTTO_INFO_NOT`.
/// Handler (assert: m_nCurLottoKey >> m_tEventStartDate >> m_tEventEndDate >> m_tLottoStartDate >> m_mapWinCardDeck >> m_mapWinCnt).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardLottoInfoNot {
    pub cur_lotto_key: i32,
    pub event_start_date: [u8; 12],
    pub event_end_date: [u8; 12],
    pub lotto_start_date: [u8; 12],
    // m_mapWinCardDeck
    pub win_card_decks: std::collections::BTreeMap<u32, Vec<u32>>,
    // m_mapWinCnt
    pub win_counts: std::collections::BTreeMap<u32, Vec<u32>>,
}

impl Default for MonsterCardLottoInfoNot {
    fn default() -> Self {
        Self {
            cur_lotto_key: 0,
            event_start_date: [0u8; 12],
            event_end_date: [0u8; 12],
            lotto_start_date: [0u8; 12],
            win_card_decks: std::collections::BTreeMap::new(),
            win_counts: std::collections::BTreeMap::new(),
        }
    }
}

impl MonsterCardLottoInfoNot {
    pub const OPCODE: u32 = 2643;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_LOTTO_INFO_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.cur_lotto_key);
        w.write_bytes(&self.event_start_date);
        w.write_bytes(&self.event_end_date);
        w.write_bytes(&self.lotto_start_date);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.win_card_decks.len() as u32);
        for (k, v) in &self.win_card_decks {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_u8(crate::jser::TAG_SET);
            w.write_varuint((*v).len() as u32);
            for item in &(*v) {
                w.write_u32(*item);
            }
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.win_counts.len() as u32);
        for (k, v) in &self.win_counts {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_u8(crate::jser::TAG_VECTOR);
            w.write_varuint((*v).len() as u32);
            for item in &(*v) {
                w.write_u32(*item);
            }
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.cur_lotto_key = r.read_i32()?;
        out.event_start_date = r.read_array::<12>()?;
        out.event_end_date = r.read_array::<12>()?;
        out.lotto_start_date = r.read_array::<12>()?;
        out.win_card_decks = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_tagged_set(|r| Ok(r.read_u32()?))?))?;
        out.win_counts = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_tagged_vector(|r| Ok(r.read_u32()?))?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardLottoInfoNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2644: `eEGS_MONSTERCARD_LOTTO_NOTIFY_NOT`.
/// Monster card lotto notification.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardLottoNotifyNot {
    pub lotto_key: i32,
}

impl Default for MonsterCardLottoNotifyNot {
    fn default() -> Self {
        Self {
            lotto_key: 0,
        }
    }
}

impl MonsterCardLottoNotifyNot {
    pub const OPCODE: u32 = 2644;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_LOTTO_NOTIFY_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.lotto_key);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.lotto_key = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardLottoNotifyNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2645: `eEGS_MONSTERCARD_LOTTO_INFO_UPDATE_NOT`.
/// Handler (assert: nNewLottoEntryTime >> setWinNum >> vecWinCount).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterCardLottoInfoUpdateNot {
    pub new_lotto_entry_time: i32,
    pub win_nums: Vec<i32>,
    pub win_counts: Vec<i32>,
}

impl Default for MonsterCardLottoInfoUpdateNot {
    fn default() -> Self {
        Self {
            new_lotto_entry_time: 0,
            win_nums: Vec::new(),
            win_counts: Vec::new(),
        }
    }
}

impl MonsterCardLottoInfoUpdateNot {
    pub const OPCODE: u32 = 2645;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTERCARD_LOTTO_INFO_UPDATE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.new_lotto_entry_time);
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.win_nums.len() as u32);
        for item in &self.win_nums {
            w.write_i32(*item);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.win_counts.len() as u32);
        for item in &self.win_counts {
            w.write_i32(*item);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.new_lotto_entry_time = r.read_i32()?;
        out.win_nums = r.read_tagged_set(|r| Ok(r.read_i32()?))?;
        out.win_counts = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterCardLottoInfoUpdateNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

