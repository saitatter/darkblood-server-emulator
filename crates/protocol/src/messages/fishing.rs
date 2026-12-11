// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/fishing.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Fishing domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::types::Item;

/// Opcode 2523: `eEGS_FISHING_START_REQ`.
/// Sender, called from the fishing page
/// start a client routine with the target's id string (+8 of the page's target, e.g.
/// "Fish_ACT1_N0") and the ItemID of the page's slots 4 and 5. Before sending, the
/// page refuses outside a town (UI_2950), without the hole's license (UI_2952) and
/// with a full inventory (UI_227).
#[derive(Debug, Clone, PartialEq)]
pub struct FishingStartReq {
    pub header: u32,
    // live: "Fish_ACT1_N0"
    pub fishing_hole_id: String,
    // live: jhash(fishing_hole_id)
    pub hole_hash: u32,
    // live: jhash("ILurN1") from the page's Bait slot (Type 45 items)
    pub bait_item_id: u32,
    // live: -1 with the optional Boost slot empty (assumed: the Boost item's ItemID)
    pub boost_item_id: i32,
}

impl Default for FishingStartReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            fishing_hole_id: String::new(),
            hole_hash: 0,
            bait_item_id: 0,
            boost_item_id: -1,
        }
    }
}

impl FishingStartReq {
    pub const OPCODE: u32 = 2523;
    pub const CLIENT_NAME: &'static str = "eEGS_FISHING_START_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.fishing_hole_id);
        w.write_u32(self.hole_hash);
        w.write_u32(self.bait_item_id);
        w.write_i32(self.boost_item_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.fishing_hole_id = r.read_wstring()?;
        out.hole_hash = r.read_u32()?;
        out.bait_item_id = r.read_u32()?;
        out.boost_item_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FishingStartReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2524: `eEGS_FISHING_START_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct FishingStartAck {
    pub result: i32,
}

impl Default for FishingStartAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl FishingStartAck {
    pub const OPCODE: u32 = 2524;
    pub const CLIENT_NAME: &'static str = "eEGS_FISHING_START_ACK";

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

impl crate::Message for FishingStartAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2525: `eEGS_FISHING_STOP_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct FishingStopReq {
    pub header: u32,
}

impl Default for FishingStopReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl FishingStopReq {
    pub const OPCODE: u32 = 2525;
    pub const CLIENT_NAME: &'static str = "eEGS_FISHING_STOP_REQ";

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

impl crate::Message for FishingStopReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2526: `eEGS_FISHING_STOP_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct FishingStopAck {
    pub result: i32,
}

impl Default for FishingStopAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl FishingStopAck {
    pub const OPCODE: u32 = 2526;
    pub const CLIENT_NAME: &'static str = "eEGS_FISHING_STOP_ACK";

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

impl crate::Message for FishingStopAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2527: `eEGS_FISHING_RESULT_NOT`.
/// Handler (assert: vecItemOut >> bLicenseTime). Both fields are read
/// whatever the result (not ok_only), so a miss still carries the bait update. result 0 plays the catch
/// motion 0x41; nonzero plays 0x40 and shows JERI_FISHING_05 "You didn't catch anything."
/// The items go to the fishing page.
#[derive(Debug, Clone, PartialEq)]
pub struct FishingResultNot {
    pub result: i32,
    pub items: Vec<Item>,
    pub license_time: bool,
}

impl Default for FishingResultNot {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            license_time: false,
        }
    }
}

impl FishingResultNot {
    pub const OPCODE: u32 = 2527;
    pub const CLIENT_NAME: &'static str = "eEGS_FISHING_RESULT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_bool(self.license_time);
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
        out.license_time = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FishingResultNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2528: `eEGS_FISHING_FAILED_NOT`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct FishingFailedNot {
    pub result: i32,
}

impl Default for FishingFailedNot {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl FishingFailedNot {
    pub const OPCODE: u32 = 2528;
    pub const CLIENT_NAME: &'static str = "eEGS_FISHING_FAILED_NOT";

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

impl crate::Message for FishingFailedNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2529: `eEGS_FISHING_PROFICIENCY_NOT`.
/// Handler (assert: fProficiency >> iProficiencyType).
#[derive(Debug, Clone, PartialEq)]
pub struct FishingProficiencyNot {
    pub result: i32,
    pub proficiency: f32,
    pub proficiency_type: i32,
}

impl Default for FishingProficiencyNot {
    fn default() -> Self {
        Self {
            result: 0,
            proficiency: 0.0,
            proficiency_type: 0,
        }
    }
}

impl FishingProficiencyNot {
    pub const OPCODE: u32 = 2529;
    pub const CLIENT_NAME: &'static str = "eEGS_FISHING_PROFICIENCY_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_f32(self.proficiency);
        w.write_i32(self.proficiency_type);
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
        out.proficiency = r.read_f32()?;
        out.proficiency_type = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FishingProficiencyNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2541: `eEGS_FISHING_LICENSE_CHANGE_NOT`.
/// Handler (assert: nFishingHoleID >> nRemainTime >> nItemID).
#[derive(Debug, Clone, PartialEq)]
pub struct FishingLicenseChangeNot {
    pub result: i32,
    pub fishing_hole_id: i32,
    pub remain_time: i64,
    pub item_id: i32,
}

impl Default for FishingLicenseChangeNot {
    fn default() -> Self {
        Self {
            result: 0,
            fishing_hole_id: 0,
            remain_time: 0,
            item_id: 0,
        }
    }
}

impl FishingLicenseChangeNot {
    pub const OPCODE: u32 = 2541;
    pub const CLIENT_NAME: &'static str = "eEGS_FISHING_LICENSE_CHANGE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.fishing_hole_id);
        w.write_i64(self.remain_time);
        w.write_i32(self.item_id);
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
        out.fishing_hole_id = r.read_i32()?;
        out.remain_time = r.read_i64()?;
        out.item_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FishingLicenseChangeNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2542: `eEGS_FISHING_LICENSE_EXPIRE_NOT`.
/// Handler (assert: nExpireFishingHoleID).
#[derive(Debug, Clone, PartialEq)]
pub struct FishingLicenseExpireNot {
    pub expire_fishing_hole_id: i32,
}

impl Default for FishingLicenseExpireNot {
    fn default() -> Self {
        Self {
            expire_fishing_hole_id: 0,
        }
    }
}

impl FishingLicenseExpireNot {
    pub const OPCODE: u32 = 2542;
    pub const CLIENT_NAME: &'static str = "eEGS_FISHING_LICENSE_EXPIRE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.expire_fishing_hole_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.expire_fishing_hole_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FishingLicenseExpireNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

