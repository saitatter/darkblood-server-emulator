// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/events.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Events domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::types::Item;

/// Opcode 2391: `eEGS_ROULETTE_MANAGER_INFO_ACK`.
/// JAppPageRoulette::OneEGS_ROULETTE_MANAGER_INFO_ACK:
/// No result u32; implicit struct 0x1E (no wire tag) + 0x0D raw bytes.
/// +0x00 i32 manager_id, +0x04 bool active, +0x05 i64 jackpot_ar (stored at +0x1C0).
#[derive(Debug, Clone, PartialEq)]
pub struct RouletteManagerInfoAck {
    pub manager_id: i32,
    pub active: bool,
    pub jackpot_ar: i64,
}

impl Default for RouletteManagerInfoAck {
    fn default() -> Self {
        Self {
            manager_id: 1,
            active: true,
            jackpot_ar: 1000000,
        }
    }
}

impl RouletteManagerInfoAck {
    pub const OPCODE: u32 = 2391;
    pub const CLIENT_NAME: &'static str = "eEGS_ROULETTE_MANAGER_INFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.manager_id);
        w.write_bool(self.active);
        w.write_i64(self.jackpot_ar);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.manager_id = r.read_i32()?;
        out.active = r.read_bool()?;
        out.jackpot_ar = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RouletteManagerInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2095: `eEGS_NPC_FIRST_MEET_ACK`.
/// Reader.
#[derive(Debug, Clone, PartialEq)]
pub struct NpcFirstMeetAck {
    pub result: u32,
    pub npc_id: u32,
}

impl Default for NpcFirstMeetAck {
    fn default() -> Self {
        Self {
            result: 0,
            npc_id: 0,
        }
    }
}

impl NpcFirstMeetAck {
    pub const OPCODE: u32 = 2095;
    pub const CLIENT_NAME: &'static str = "eEGS_NPC_FIRST_MEET_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u32(self.npc_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.npc_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for NpcFirstMeetAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5351: `eERC_REQUEST_TEACHING_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestTeachingReq {
    pub target_uid: i64,
}

impl Default for RequestTeachingReq {
    fn default() -> Self {
        Self {
            target_uid: 0,
        }
    }
}

impl RequestTeachingReq {
    pub const OPCODE: u32 = 5351;
    pub const CLIENT_NAME: &'static str = "eERC_REQUEST_TEACHING_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.target_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.target_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RequestTeachingReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5352: `eERC_REQUEST_TEACHING_ACK`.
/// Handler (assert: nRequestCharUID >> strRequestCharNick >> ucLevel >>
/// ucJob >> bNovice).
#[derive(Debug, Clone, PartialEq)]
pub struct RequestTeachingAck {
    pub result: i32,
    // nRequestCharUID
    pub target_uid: i64,
    // strRequestCharNick
    pub target_name: String,
    // ucLevel
    pub level: u8,
    // ucJob
    pub job: u8,
    // bNovice
    pub novice: bool,
}

impl Default for RequestTeachingAck {
    fn default() -> Self {
        Self {
            result: 0,
            target_uid: 0,
            target_name: String::new(),
            level: 0,
            job: 0,
            novice: true,
        }
    }
}

impl RequestTeachingAck {
    pub const OPCODE: u32 = 5352;
    pub const CLIENT_NAME: &'static str = "eERC_REQUEST_TEACHING_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.target_uid);
        w.write_wstring(&self.target_name);
        w.write_u8(self.level);
        w.write_u8(self.job);
        w.write_bool(self.novice);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.target_uid = r.read_i64()?;
        out.target_name = r.read_wstring()?;
        out.level = r.read_u8()?;
        out.job = r.read_u8()?;
        out.novice = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RequestTeachingAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5353: `eERC_ACCEPT_REQUEST_TEACHING_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct AcceptRequestTeachingReq {
    pub mentor_uid: i64,
}

impl Default for AcceptRequestTeachingReq {
    fn default() -> Self {
        Self {
            mentor_uid: 0,
        }
    }
}

impl AcceptRequestTeachingReq {
    pub const OPCODE: u32 = 5353;
    pub const CLIENT_NAME: &'static str = "eERC_ACCEPT_REQUEST_TEACHING_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.mentor_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.mentor_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AcceptRequestTeachingReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5354: `eERC_ACCEPT_REQUEST_TEACHING_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct AcceptRequestTeachingAck {
    pub result: i32,
    pub accepted: bool,
    pub mentor_uid: i64,
    pub mentor_name: String,
}

impl Default for AcceptRequestTeachingAck {
    fn default() -> Self {
        Self {
            result: 0,
            accepted: true,
            mentor_uid: 0,
            mentor_name: String::new(),
        }
    }
}

impl AcceptRequestTeachingAck {
    pub const OPCODE: u32 = 5354;
    pub const CLIENT_NAME: &'static str = "eERC_ACCEPT_REQUEST_TEACHING_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_bool(self.accepted);
        w.write_i64(self.mentor_uid);
        w.write_wstring(&self.mentor_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.accepted = r.read_bool()?;
        out.mentor_uid = r.read_i64()?;
        out.mentor_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AcceptRequestTeachingAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5355: `eERC_TEACHING_GET_INFO_NOT`.
/// Handler. Layout not recovered; 32 zero bytes by default.
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingGetInfoNot {
    pub info_payload: [u8; 32],
}

impl Default for TeachingGetInfoNot {
    fn default() -> Self {
        Self {
            info_payload: [0u8; 32],
        }
    }
}

impl TeachingGetInfoNot {
    pub const OPCODE: u32 = 5355;
    pub const CLIENT_NAME: &'static str = "eERC_TEACHING_GET_INFO_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bytes(&self.info_payload);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.info_payload = r.read_array::<32>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TeachingGetInfoNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5344: `eERC_TREASURE_START_NOT`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct TreasureStartNot {
    pub result: i32,
}

impl Default for TreasureStartNot {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl TreasureStartNot {
    pub const OPCODE: u32 = 5344;
    pub const CLIENT_NAME: &'static str = "eERC_TREASURE_START_NOT";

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

impl crate::Message for TreasureStartNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5345: `eERC_TREASURE_END_NOT`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct TreasureEndNot {
    pub result: i32,
}

impl Default for TreasureEndNot {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl TreasureEndNot {
    pub const OPCODE: u32 = 5345;
    pub const CLIENT_NAME: &'static str = "eERC_TREASURE_END_NOT";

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

impl crate::Message for TreasureEndNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5346: `eERC_CITADEL_REWARD_NOT`.
/// Handler (assert: mapCitadelRewardItemUnit >> vecItem).
#[derive(Debug, Clone, PartialEq)]
pub struct CitadelRewardNot {
    pub result: i32,
    pub items: Vec<Item>,
}

impl Default for CitadelRewardNot {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl CitadelRewardNot {
    pub const OPCODE: u32 = 5346;
    pub const CLIENT_NAME: &'static str = "eERC_CITADEL_REWARD_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_empty_container(Some(crate::jser::TAG_MAP));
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
        let _ = r.read_empty_container(Some(crate::jser::TAG_MAP))?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CitadelRewardNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5362: `eERC_GOLDGOBLIEN_APPEAR_NOT`.
/// Handler (assert: nWarflagSlotID >> vecMonID).
#[derive(Debug, Clone, PartialEq)]
pub struct GoldGoblinAppearNot {
    // nWarflagSlotID
    pub goblin_id: i32,
    // vecMonID (u32 elements)
    pub monster_ids: Vec<u32>,
}

impl Default for GoldGoblinAppearNot {
    fn default() -> Self {
        Self {
            goblin_id: 1,
            monster_ids: Vec::new(),
        }
    }
}

impl GoldGoblinAppearNot {
    pub const OPCODE: u32 = 5362;
    pub const CLIENT_NAME: &'static str = "eERC_GOLDGOBLIEN_APPEAR_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.goblin_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.monster_ids.len() as u32);
        for item in &self.monster_ids {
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
        out.goblin_id = r.read_i32()?;
        out.monster_ids = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GoldGoblinAppearNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5363: `eERC_GOLDGOBLIEN_ATTACK_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct GoldGoblinAttackReq {
    pub goblin_id: i32,
    pub damage: i32,
}

impl Default for GoldGoblinAttackReq {
    fn default() -> Self {
        Self {
            goblin_id: 1,
            damage: 100,
        }
    }
}

impl GoldGoblinAttackReq {
    pub const OPCODE: u32 = 5363;
    pub const CLIENT_NAME: &'static str = "eERC_GOLDGOBLIEN_ATTACK_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.goblin_id);
        w.write_i32(self.damage);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.goblin_id = r.read_i32()?;
        out.damage = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GoldGoblinAttackReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5364: `eERC_GOLDGOBLIEN_ATTACK_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct GoldGoblinAttackAck {
    pub result: i32,
}

impl Default for GoldGoblinAttackAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GoldGoblinAttackAck {
    pub const OPCODE: u32 = 5364;
    pub const CLIENT_NAME: &'static str = "eERC_GOLDGOBLIEN_ATTACK_ACK";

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

impl crate::Message for GoldGoblinAttackAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5365: `eERC_GOLDGOBLIEN_DEAD_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct GoldGoblinDeadReq {
    pub goblin_id: i32,
}

impl Default for GoldGoblinDeadReq {
    fn default() -> Self {
        Self {
            goblin_id: 1,
        }
    }
}

impl GoldGoblinDeadReq {
    pub const OPCODE: u32 = 5365;
    pub const CLIENT_NAME: &'static str = "eERC_GOLDGOBLIEN_DEAD_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.goblin_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.goblin_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GoldGoblinDeadReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5366: `eERC_GOLDGOBLIEN_DEAD_ACK`.
/// Handler (assert: nDeadMobID >> iLayerID >> fX >> fY >> vecDropItem).
/// The earlier layout sent two i16 where the client reads two 4-byte floats.
#[derive(Debug, Clone, PartialEq)]
pub struct GoldGoblinDeadAck {
    pub result: i32,
    // nDeadMobID
    pub goblin_id: i32,
    // iLayerID
    pub layer_id: i32,
    // fX
    pub x: f32,
    // fY
    pub y: f32,
    // vecDropItem (element layout not re-checked)
    pub items: Vec<Item>,
}

impl Default for GoldGoblinDeadAck {
    fn default() -> Self {
        Self {
            result: 0,
            goblin_id: 1,
            layer_id: 0,
            x: 0.0,
            y: 0.0,
            items: Vec::new(),
        }
    }
}

impl GoldGoblinDeadAck {
    pub const OPCODE: u32 = 5366;
    pub const CLIENT_NAME: &'static str = "eERC_GOLDGOBLIEN_DEAD_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i32(self.goblin_id);
        w.write_i32(self.layer_id);
        w.write_f32(self.x);
        w.write_f32(self.y);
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
        out.goblin_id = r.read_i32()?;
        out.layer_id = r.read_i32()?;
        out.x = r.read_f32()?;
        out.y = r.read_f32()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GoldGoblinDeadAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5367: `eERC_GOLDGOBLIEN_DISAPPEAR_NOT`.
#[derive(Debug, Clone, PartialEq)]
pub struct GoldGoblinDisappearNot {
    pub goblin_id: i32,
}

impl Default for GoldGoblinDisappearNot {
    fn default() -> Self {
        Self {
            goblin_id: 1,
        }
    }
}

impl GoldGoblinDisappearNot {
    pub const OPCODE: u32 = 5367;
    pub const CLIENT_NAME: &'static str = "eERC_GOLDGOBLIEN_DISAPPEAR_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.goblin_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.goblin_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GoldGoblinDisappearNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

