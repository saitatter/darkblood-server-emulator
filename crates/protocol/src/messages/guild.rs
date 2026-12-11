// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/guild.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Guild domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::messages::inventory::AddedItemNotice;
use crate::types::Item;

/// Opcode 2150: `eEGS_GUILD_CREATE_REQ`.
/// No sender recovered; kept as the earlier raw UTF-16 form.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildCreateReq {
    pub header: u32,
    pub guild_name: String,
}

impl Default for GuildCreateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            guild_name: String::new(),
        }
    }
}

impl GuildCreateReq {
    pub const OPCODE: u32 = 2150;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_CREATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wrest(&self.guild_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.guild_name = r.read_wrest()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildCreateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5121: `eERC_GUILD_CREATE_PROPOSAL_REQ`.
/// Sender writes a J-wstring.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildCreateProposalReq {
    pub header: u32,
    pub guild_name: String,
}

impl Default for GuildCreateProposalReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            guild_name: String::new(),
        }
    }
}

impl GuildCreateProposalReq {
    pub const OPCODE: u32 = 5121;
    pub const CLIENT_NAME: &'static str = "eERC_GUILD_CREATE_PROPOSAL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.guild_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.guild_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildCreateProposalReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2151: `eEGS_GUILD_CREATE_ACK`.
/// On_eEGS_GUILD_CREATE_ACK a client routine (assert: nNewGuildUID >> strGuildName >> nCurAr).
/// The UID is read and dropped; 2157 GuildInfoNot puts the player in the guild.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildCreateAck {
    pub result: i32,
    pub guild_uid: i64,
    // A client routine
    pub guild_name: String,
    // nCurAr -> player +0x70 (AR)
    pub remain_gold: i64,
}

impl Default for GuildCreateAck {
    fn default() -> Self {
        Self {
            result: 0,
            guild_uid: 1,
            guild_name: String::new(),
            remain_gold: 0,
        }
    }
}

impl GuildCreateAck {
    pub const OPCODE: u32 = 2151;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_CREATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.guild_uid);
        w.write_wstring(&self.guild_name);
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
        out.guild_uid = r.read_i64()?;
        out.guild_name = r.read_wstring()?;
        out.remain_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildCreateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5122: `eERC_GUILD_CREATE_PROPOSAL_ACK`.
/// On_eERC_GUILD_CREATE_PROPOSAL_ACK a client routine: a nonzero result is shown through
/// A client routine; result 0 only logs "Never get here~!". Success is answered with
/// 2151 to the founder and 5123 to the other members instead.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildCreateProposalAck {
    pub result: i32,
}

impl Default for GuildCreateProposalAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildCreateProposalAck {
    pub const OPCODE: u32 = 5122;
    pub const CLIENT_NAME: &'static str = "eERC_GUILD_CREATE_PROPOSAL_ACK";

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

impl crate::Message for GuildCreateProposalAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2155: `eEGS_GUILD_PERSON_JOIN_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonJoinReq {
    pub header: u32,
    pub guild_uid: i64,
}

impl Default for GuildPersonJoinReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            guild_uid: 0,
        }
    }
}

impl GuildPersonJoinReq {
    pub const OPCODE: u32 = 2155;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_JOIN_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.guild_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.guild_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonJoinReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2156: `eEGS_GUILD_PERSON_JOIN_ACK`.
/// On_eEGS_GUILD_PERSON_JOIN_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonJoinAck {
    pub result: i32,
}

impl Default for GuildPersonJoinAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildPersonJoinAck {
    pub const OPCODE: u32 = 2156;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_JOIN_ACK";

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

impl crate::Message for GuildPersonJoinAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2160: `eEGS_GUILD_INVITE_REQ`.
/// Live 2026-11-29: header tag 0x7FFFFFFF followed by J-wstring target nick.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildInviteReq {
    pub header: u32,
    pub char_name: String,
}

impl Default for GuildInviteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_name: String::new(),
        }
    }
}

impl GuildInviteReq {
    pub const OPCODE: u32 = 2160;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_INVITE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.char_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.char_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildInviteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2161: `eEGS_GUILD_INVITE_ACK`.
/// On_eEGS_GUILD_INVITE_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildInviteAck {
    pub result: i32,
}

impl Default for GuildInviteAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildInviteAck {
    pub const OPCODE: u32 = 2161;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_INVITE_ACK";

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

impl crate::Message for GuildInviteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2162: `eEGS_GUILD_PERSON_LEAVE_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonLeaveReq {
    pub header: u32,
}

impl Default for GuildPersonLeaveReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl GuildPersonLeaveReq {
    pub const OPCODE: u32 = 2162;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_LEAVE_REQ";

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

impl crate::Message for GuildPersonLeaveReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2163: `eEGS_GUILD_PERSON_LEAVE_ACK`.
/// On_eEGS_GUILD_PERSON_LEAVE_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonLeaveAck {
    pub result: i32,
}

impl Default for GuildPersonLeaveAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildPersonLeaveAck {
    pub const OPCODE: u32 = 2163;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_LEAVE_ACK";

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

impl crate::Message for GuildPersonLeaveAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2179: `eEGS_GUILD_MONEY_IN_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildMoneyInReq {
    pub header: u32,
    pub amount: i64,
}

impl Default for GuildMoneyInReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            amount: 0,
        }
    }
}

impl GuildMoneyInReq {
    pub const OPCODE: u32 = 2179;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_MONEY_IN_REQ";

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

impl crate::Message for GuildMoneyInReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2180: `eEGS_GUILD_MONEY_IN_ACK`.
/// On_eEGS_GUILD_MONEY_IN_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildMoneyInAck {
    pub result: i32,
    // the player's AR after the transfer, written to player +0x70
    pub remain_gold: i64,
}

impl Default for GuildMoneyInAck {
    fn default() -> Self {
        Self {
            result: 0,
            remain_gold: 0,
        }
    }
}

impl GuildMoneyInAck {
    pub const OPCODE: u32 = 2180;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_MONEY_IN_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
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
        out.remain_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildMoneyInAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2181: `eEGS_GUILD_MONEY_OUT_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildMoneyOutReq {
    pub header: u32,
    pub amount: i64,
}

impl Default for GuildMoneyOutReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            amount: 0,
        }
    }
}

impl GuildMoneyOutReq {
    pub const OPCODE: u32 = 2181;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_MONEY_OUT_REQ";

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

impl crate::Message for GuildMoneyOutReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2182: `eEGS_GUILD_MONEY_OUT_ACK`.
/// On_eEGS_GUILD_MONEY_OUT_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildMoneyOutAck {
    pub result: i32,
    // the player's AR after the transfer, written to player +0x70
    pub remain_gold: i64,
}

impl Default for GuildMoneyOutAck {
    fn default() -> Self {
        Self {
            result: 0,
            remain_gold: 0,
        }
    }
}

impl GuildMoneyOutAck {
    pub const OPCODE: u32 = 2182;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_MONEY_OUT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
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
        out.remain_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildMoneyOutAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2183: `eEGS_GUILD_LEVEL_UP_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildLevelUpReq {
    pub header: u32,
}

impl Default for GuildLevelUpReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl GuildLevelUpReq {
    pub const OPCODE: u32 = 2183;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_LEVEL_UP_REQ";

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

impl crate::Message for GuildLevelUpReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2184: `eEGS_GUILD_LEVEL_UP_ACK`.
/// On_eEGS_GUILD_LEVEL_UP_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildLevelUpAck {
    pub result: i32,
    pub new_level: i16,
}

impl Default for GuildLevelUpAck {
    fn default() -> Self {
        Self {
            result: 0,
            new_level: 1,
        }
    }
}

impl GuildLevelUpAck {
    pub const OPCODE: u32 = 2184;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_LEVEL_UP_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i16(self.new_level);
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
        out.new_level = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildLevelUpAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2185: `eEGS_GUILD_NOTICE_MODIFY_REQ`.
/// Sender writes a J-wstring.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildNoticeModifyReq {
    pub header: u32,
    pub notice: String,
}

impl Default for GuildNoticeModifyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            notice: String::new(),
        }
    }
}

impl GuildNoticeModifyReq {
    pub const OPCODE: u32 = 2185;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_NOTICE_MODIFY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.notice);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.notice = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildNoticeModifyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2186: `eEGS_GUILD_NOTICE_MODIFY_ACK`.
/// On_eEGS_GUILD_NOTICE_MODIFY_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildNoticeModifyAck {
    pub result: i32,
}

impl Default for GuildNoticeModifyAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildNoticeModifyAck {
    pub const OPCODE: u32 = 2186;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_NOTICE_MODIFY_ACK";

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

impl crate::Message for GuildNoticeModifyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2188: `eEGS_GUILD_NOTICE_DELETE_REQ`.
/// No fields known.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildNoticeDeleteReq {
    pub header: u32,
}

impl Default for GuildNoticeDeleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl GuildNoticeDeleteReq {
    pub const OPCODE: u32 = 2188;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_NOTICE_DELETE_REQ";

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

impl crate::Message for GuildNoticeDeleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2189: `eEGS_GUILD_NOTICE_DELETE_ACK`.
/// On_eEGS_GUILD_NOTICE_DELETE_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildNoticeDeleteAck {
    pub result: i32,
}

impl Default for GuildNoticeDeleteAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildNoticeDeleteAck {
    pub const OPCODE: u32 = 2189;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_NOTICE_DELETE_ACK";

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

impl crate::Message for GuildNoticeDeleteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2214: `eEGS_GUILD_ALL_SKILL_INIT_REQ`.
/// No fields known.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildAllSkillInitReq {
    pub header: u32,
}

impl Default for GuildAllSkillInitReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl GuildAllSkillInitReq {
    pub const OPCODE: u32 = 2214;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_ALL_SKILL_INIT_REQ";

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

impl crate::Message for GuildAllSkillInitReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2215: `eEGS_GUILD_ALL_SKILL_INIT_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildAllSkillInitAck {
    pub result: i32,
    // meaning unknown
    pub param: i32,
}

impl Default for GuildAllSkillInitAck {
    fn default() -> Self {
        Self {
            result: 0,
            param: 0,
        }
    }
}

impl GuildAllSkillInitAck {
    pub const OPCODE: u32 = 2215;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_ALL_SKILL_INIT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.param);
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
        out.param = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildAllSkillInitAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2314: `eEGS_GUILD_NAME_CHANGE_REQ`.
/// Sender: A client routine then a J-wstring (the earlier decoder read the
/// name first).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildNameChangeReq {
    pub header: u32,
    // meaning of the i64 not confirmed
    pub item_uid: i64,
    pub new_name: String,
}

impl Default for GuildNameChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            new_name: String::new(),
        }
    }
}

impl GuildNameChangeReq {
    pub const OPCODE: u32 = 2314;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_NAME_CHANGE_REQ";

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

impl crate::Message for GuildNameChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2315: `eEGS_GUILD_NAME_CHANGE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildNameChangeAck {
    pub result: i32,
    pub items: Vec<Item>,
    pub new_name: String,
}

impl Default for GuildNameChangeAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            new_name: String::new(),
        }
    }
}

impl GuildNameChangeAck {
    pub const OPCODE: u32 = 2315;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_NAME_CHANGE_ACK";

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

impl crate::Message for GuildNameChangeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// jGuild, reader (variable length: two J-wstrings; the earlier raw\[64\]
/// could not match it). Consumed by JGuildManager::OnGuildInfoNot a client routine, which
/// copies the whole struct and sets the player's +0x210 guild UID,
/// a string from +0x0C and guild level (+0x234) from +0x29.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildInfo {
    // +0x00 -> player +0x210
    pub guild_uid: i64,
    // +0x0C, assigned to the player with the UID (assumed guild name)
    pub name: String,
    // +0x28 -> JGuildManager +0x28; A client routine clears the leader UID unless 1 (active)
    pub guild_state: u8,
    // +0x29 -> JGuildManager +0x38 guild level and player +0x234
    pub level: u16,
    // +0x43 -> JGuildManager +0x78, formatted as AR
    pub funds: i64,
    // +0x4B -> JGuildManager +0x98, displayed
    pub notice: String,
    // +0x67 -> JGuildManager +0xB4, date in the same notice view
    pub notice_time: u64,
    // +0x6F -> JGuildManager +0x30, compared to local char UID
    pub leader_uid: i64,
}

impl Default for GuildInfo {
    fn default() -> Self {
        Self {
            guild_uid: 0,
            name: String::new(),
            guild_state: 0,
            level: 1,
            funds: 0,
            notice: String::new(),
            notice_time: 0,
            leader_uid: 0,
        }
    }
}

impl GuildInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.guild_uid);
        w.write_wstring(&self.name);
        w.write_u8(self.guild_state);
        w.write_u16(self.level);
        w.write_u32(0);
        w.write_u32(0);
        w.write_u32(0);
        w.write_u32(0);
        w.write_u32(0);
        w.write_u32(0);
        w.write_i64(self.funds);
        w.write_wstring(&self.notice);
        w.write_u64(self.notice_time);
        w.write_i64(self.leader_uid);
        w.write_u64(0);
        w.write_u64(0);
        w.write_u64(0);
        w.write_u32(0);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.guild_uid = r.read_i64()?;
        out.name = r.read_wstring()?;
        out.guild_state = r.read_u8()?;
        out.level = r.read_u16()?;
        let _ = r.read_u32()?;
        let _ = r.read_u32()?;
        let _ = r.read_u32()?;
        let _ = r.read_u32()?;
        let _ = r.read_u32()?;
        let _ = r.read_u32()?;
        out.funds = r.read_i64()?;
        out.notice = r.read_wstring()?;
        out.notice_time = r.read_u64()?;
        out.leader_uid = r.read_i64()?;
        let _ = r.read_u64()?;
        let _ = r.read_u64()?;
        let _ = r.read_u64()?;
        let _ = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Element of 2158 vecModifyPersonList: A client routine.
/// A client routine maps the wire record to the roster rendered.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildMember {
    // +0x00 compared to local character UID
    pub char_uid: i64,
    // +0x10 memberlist_nick
    pub name: String,
    // +0x2C roster +0x30; -1 is the removal sentinel
    pub grade: u16,
    // +0x30 roster +0x2E; memberlist_class
    pub char_class: u8,
    // +0x31 roster +0x2C; memberlist_lv
    pub level: u8,
    // +0x38 memberlist_connect_time
    pub connect_time: u64,
    // +0x40 memberlist_join_time
    pub join_time: u64,
    // +0x6C roster +0x08; -1 = offline, otherwise a key from 2022
    pub square_uid: i64,
    // +0x48 roster +0x4C; memberlist_contribution
    pub contribution: u32,
    // +0x4C roster +0x50; memberlist_contribution_week
    pub weekly_contribution: u32,
    // +0x50 roster +0x54; memberlist_memo
    pub memo: String,
}

impl Default for GuildMember {
    fn default() -> Self {
        Self {
            char_uid: 0,
            name: String::new(),
            grade: 0,
            char_class: 0,
            level: 0,
            connect_time: 0,
            join_time: 0,
            square_uid: 0,
            contribution: 0,
            weekly_contribution: 0,
            memo: String::new(),
        }
    }
}

impl GuildMember {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_uid);
        w.write_i64(0);
        w.write_wstring(&self.name);
        w.write_u16(self.grade);
        w.write_u16(0);
        w.write_u8(self.char_class);
        w.write_u8(self.level);
        w.write_u16(0);
        w.write_u32(0);
        w.write_u64(self.connect_time);
        w.write_u64(self.join_time);
        w.write_i64(self.square_uid);
        w.write_i64(0);
        w.write_u32(self.contribution);
        w.write_u32(self.weekly_contribution);
        w.write_wstring(&self.memo);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.char_uid = r.read_i64()?;
        let _ = r.read_i64()?;
        out.name = r.read_wstring()?;
        out.grade = r.read_u16()?;
        let _ = r.read_u16()?;
        out.char_class = r.read_u8()?;
        out.level = r.read_u8()?;
        let _ = r.read_u16()?;
        let _ = r.read_u32()?;
        out.connect_time = r.read_u64()?;
        out.join_time = r.read_u64()?;
        out.square_uid = r.read_i64()?;
        let _ = r.read_i64()?;
        out.contribution = r.read_u32()?;
        out.weekly_contribution = r.read_u32()?;
        out.memo = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2157: `eEGS_GUILD_INFO_NOT`.
/// Handler (assert: jGuild).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildInfoNot {
    pub guild: GuildInfo,
}

impl Default for GuildInfoNot {
    fn default() -> Self {
        Self {
            guild: GuildInfo::default(),
        }
    }
}

impl GuildInfoNot {
    pub const OPCODE: u32 = 2157;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_INFO_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        self.guild.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.guild = GuildInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildInfoNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2158: `eEGS_GUILD_PERSON_LIST_NOT`.
/// Handler (assert: vecModifyPersonList).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonListNot {
    // vecModifyPersonList
    pub members: Vec<GuildMember>,
}

impl Default for GuildPersonListNot {
    fn default() -> Self {
        Self {
            members: Vec::new(),
        }
    }
}

impl GuildPersonListNot {
    pub const OPCODE: u32 = 2158;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_LIST_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.members.len() as u32);
        for item in &self.members {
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
        out.members = r.read_tagged_vector(|r| Ok(GuildMember::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonListNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2164: `eEGS_GUILD_PERSON_GRADE_MODIFY_REQ`.
/// Sender: tag 0x10 vector, then a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonGradeModifyReq {
    pub header: u32,
    pub member_uids: Vec<i64>,
    pub new_grade: i16,
}

impl Default for GuildPersonGradeModifyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            member_uids: Vec::new(),
            new_grade: 1,
        }
    }
}

impl GuildPersonGradeModifyReq {
    pub const OPCODE: u32 = 2164;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_GRADE_MODIFY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.member_uids.len() as u32);
        for item in &self.member_uids {
            w.write_i64(*item);
        }
        w.write_i16(self.new_grade);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.member_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        out.new_grade = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonGradeModifyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2165: `eEGS_GUILD_PERSON_GRADE_MODIFY_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonGradeModifyAck {
    pub result: i32,
    pub member_uid: i64,
    pub new_grade: i16,
}

impl Default for GuildPersonGradeModifyAck {
    fn default() -> Self {
        Self {
            result: 0,
            member_uid: 0,
            new_grade: 1,
        }
    }
}

impl GuildPersonGradeModifyAck {
    pub const OPCODE: u32 = 2165;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_GRADE_MODIFY_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.member_uid);
        w.write_i16(self.new_grade);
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
        out.member_uid = r.read_i64()?;
        out.new_grade = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonGradeModifyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Guild skill record, reader (16 raw bytes; ctor).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildSkillEntry {
    pub skill_id: u16,
    pub skill_level: u8,
    pub is_used: bool,
    pub remain_time: u32,
    pub cool_time: u32,
    pub param: u32,
}

impl Default for GuildSkillEntry {
    fn default() -> Self {
        Self {
            skill_id: 0xFFFF,
            skill_level: 0,
            is_used: false,
            remain_time: 0,
            cool_time: 0,
            param: 0,
        }
    }
}

impl GuildSkillEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u16(self.skill_id);
        w.write_u8(self.skill_level);
        w.write_bool(self.is_used);
        w.write_u32(self.remain_time);
        w.write_u32(self.cool_time);
        w.write_u32(self.param);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.skill_id = r.read_u16()?;
        out.skill_level = r.read_u8()?;
        out.is_used = r.read_bool()?;
        out.remain_time = r.read_u32()?;
        out.cool_time = r.read_u32()?;
        out.param = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2205: `eEGS_GUILD_SKILL_NOT`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildSkillNot {
    pub flag: bool,
    pub skills: Vec<GuildSkillEntry>,
}

impl Default for GuildSkillNot {
    fn default() -> Self {
        Self {
            flag: false,
            skills: Vec::new(),
        }
    }
}

impl GuildSkillNot {
    pub const OPCODE: u32 = 2205;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_SKILL_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bool(self.flag);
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
        out.flag = r.read_bool()?;
        out.skills = r.read_tagged_vector(|r| Ok(GuildSkillEntry::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildSkillNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Guild history log entry, reader (2159).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildHistoryEntry {
    // +0x00
    pub history_uid: i64,
    // +0x08
    pub guild_uid: i64,
    // +0x10
    pub history_type: i16,
    // +0x12; reused for amount (types 4/5) or previous grade (type 0)
    pub actor_uid: i64,
    // +0x1A; reused for new grade (type 0)
    pub target_uid: i64,
    // +0x22
    pub actor_name: String,
    // +0x3E
    pub target_name: String,
    // +0x5A
    pub detail: String,
    // +0x76
    pub timestamp: i64,
}

impl Default for GuildHistoryEntry {
    fn default() -> Self {
        Self {
            history_uid: 0,
            guild_uid: 0,
            history_type: 0,
            actor_uid: 0,
            target_uid: 0,
            actor_name: String::new(),
            target_name: String::new(),
            detail: String::new(),
            timestamp: 0,
        }
    }
}

impl GuildHistoryEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.history_uid);
        w.write_i64(self.guild_uid);
        w.write_i16(self.history_type);
        w.write_i64(self.actor_uid);
        w.write_i64(self.target_uid);
        w.write_wstring(&self.actor_name);
        w.write_wstring(&self.target_name);
        w.write_wstring(&self.detail);
        w.write_i64(self.timestamp);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.history_uid = r.read_i64()?;
        out.guild_uid = r.read_i64()?;
        out.history_type = r.read_i16()?;
        out.actor_uid = r.read_i64()?;
        out.target_uid = r.read_i64()?;
        out.actor_name = r.read_wstring()?;
        out.target_name = r.read_wstring()?;
        out.detail = r.read_wstring()?;
        out.timestamp = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2159: `eEGS_GUILD_HISTORY_NOT`.
/// Handler (assert: bFullHistory >> vecNewHistory, reader).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildHistoryNot {
    pub full_history: bool,
    pub entries: Vec<GuildHistoryEntry>,
}

impl Default for GuildHistoryNot {
    fn default() -> Self {
        Self {
            full_history: false,
            entries: Vec::new(),
        }
    }
}

impl GuildHistoryNot {
    pub const OPCODE: u32 = 2159;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_HISTORY_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bool(self.full_history);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.entries.len() as u32);
        for item in &self.entries {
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
        out.full_history = r.read_bool()?;
        out.entries = r.read_tagged_vector(|r| Ok(GuildHistoryEntry::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildHistoryNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2166: `eEGS_GUILD_FALLOUT_START_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildFalloutStartReq {
    pub header: u32,
}

impl Default for GuildFalloutStartReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl GuildFalloutStartReq {
    pub const OPCODE: u32 = 2166;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_FALLOUT_START_REQ";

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

impl crate::Message for GuildFalloutStartReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2167: `eEGS_GUILD_FALLOUT_START_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildFalloutStartAck {
    pub result: i32,
}

impl Default for GuildFalloutStartAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildFalloutStartAck {
    pub const OPCODE: u32 = 2167;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_FALLOUT_START_ACK";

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

impl crate::Message for GuildFalloutStartAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2168: `eEGS_GUILD_FALLOUT_STOP_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildFalloutStopReq {
    pub header: u32,
}

impl Default for GuildFalloutStopReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl GuildFalloutStopReq {
    pub const OPCODE: u32 = 2168;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_FALLOUT_STOP_REQ";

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

impl crate::Message for GuildFalloutStopReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2169: `eEGS_GUILD_FALLOUT_STOP_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildFalloutStopAck {
    pub result: i32,
}

impl Default for GuildFalloutStopAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildFalloutStopAck {
    pub const OPCODE: u32 = 2169;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_FALLOUT_STOP_ACK";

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

impl crate::Message for GuildFalloutStopAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2172: `eEGS_GUILD_FALLOUT_COMPLETE_NOT`.
/// Handler (assert: nDelGuildUID).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildFalloutCompleteNot {
    pub del_guild_uid: i64,
}

impl Default for GuildFalloutCompleteNot {
    fn default() -> Self {
        Self {
            del_guild_uid: 0,
        }
    }
}

impl GuildFalloutCompleteNot {
    pub const OPCODE: u32 = 2172;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_FALLOUT_COMPLETE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.del_guild_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.del_guild_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildFalloutCompleteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2173: `eEGS_GUILD_GRADE_DELEGATION_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildGradeDelegationReq {
    pub header: u32,
    pub target_uid: i64,
}

impl Default for GuildGradeDelegationReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_uid: 0,
        }
    }
}

impl GuildGradeDelegationReq {
    pub const OPCODE: u32 = 2173;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_GRADE_DELEGATION_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.target_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.target_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildGradeDelegationReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2174: `eEGS_GUILD_GRADE_DELEGATION_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildGradeDelegationAck {
    pub result: i32,
}

impl Default for GuildGradeDelegationAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildGradeDelegationAck {
    pub const OPCODE: u32 = 2174;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_GRADE_DELEGATION_ACK";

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

impl crate::Message for GuildGradeDelegationAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2175: `eEGS_GUILD_PERSON_EXPULSION_REQ`.
/// Sender: tag 0x10 vector<i64>.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonExpulsionReq {
    pub header: u32,
    pub member_uids: Vec<i64>,
}

impl Default for GuildPersonExpulsionReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            member_uids: Vec::new(),
        }
    }
}

impl GuildPersonExpulsionReq {
    pub const OPCODE: u32 = 2175;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_EXPULSION_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.member_uids.len() as u32);
        for item in &self.member_uids {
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
        out.member_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonExpulsionReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2176: `eEGS_GUILD_PERSON_EXPULSION_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonExpulsionAck {
    pub result: i32,
}

impl Default for GuildPersonExpulsionAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildPersonExpulsionAck {
    pub const OPCODE: u32 = 2176;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_EXPULSION_ACK";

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

impl crate::Message for GuildPersonExpulsionAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2187: `eEGS_GUILD_VIEWED_NOTICE_NOT`.
/// Sender: i64 timestamp (fire-and-forget).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildViewedNoticeNot {
    pub header: u32,
    pub notice_time: i64,
}

impl Default for GuildViewedNoticeNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            notice_time: 0,
        }
    }
}

impl GuildViewedNoticeNot {
    pub const OPCODE: u32 = 2187;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_VIEWED_NOTICE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.notice_time);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.notice_time = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildViewedNoticeNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2190: `eEGS_GUILD_DISMISSAL_START_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildDismissalStartReq {
    pub header: u32,
}

impl Default for GuildDismissalStartReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl GuildDismissalStartReq {
    pub const OPCODE: u32 = 2190;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_DISMISSAL_START_REQ";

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

impl crate::Message for GuildDismissalStartReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2191: `eEGS_GUILD_DISMISSAL_START_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildDismissalStartAck {
    pub result: i32,
}

impl Default for GuildDismissalStartAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildDismissalStartAck {
    pub const OPCODE: u32 = 2191;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_DISMISSAL_START_ACK";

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

impl crate::Message for GuildDismissalStartAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2192: `eEGS_GUILD_DISMISSAL_STOP_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildDismissalStopReq {
    pub header: u32,
}

impl Default for GuildDismissalStopReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl GuildDismissalStopReq {
    pub const OPCODE: u32 = 2192;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_DISMISSAL_STOP_REQ";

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

impl crate::Message for GuildDismissalStopReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2193: `eEGS_GUILD_DISMISSAL_STOP_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildDismissalStopAck {
    pub result: i32,
}

impl Default for GuildDismissalStopAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildDismissalStopAck {
    pub const OPCODE: u32 = 2193;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_DISMISSAL_STOP_ACK";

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

impl crate::Message for GuildDismissalStopAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2206: `eEGS_GUILD_LEARN_SKILL_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildLearnSkillReq {
    pub header: u32,
    pub skill_id: i16,
    pub skill_level: u8,
}

impl Default for GuildLearnSkillReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            skill_id: 0,
            skill_level: 0,
        }
    }
}

impl GuildLearnSkillReq {
    pub const OPCODE: u32 = 2206;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_LEARN_SKILL_REQ";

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

impl crate::Message for GuildLearnSkillReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2207: `eEGS_GUILD_LEARN_SKILL_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildLearnSkillAck {
    pub result: i32,
}

impl Default for GuildLearnSkillAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildLearnSkillAck {
    pub const OPCODE: u32 = 2207;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_LEARN_SKILL_ACK";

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

impl crate::Message for GuildLearnSkillAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2208: `eEGS_GUILD_SKILL_CHANGE_USE_STATE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildSkillChangeUseStateReq {
    pub header: u32,
    pub skill_id: i16,
}

impl Default for GuildSkillChangeUseStateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            skill_id: 0,
        }
    }
}

impl GuildSkillChangeUseStateReq {
    pub const OPCODE: u32 = 2208;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_SKILL_CHANGE_USE_STATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.skill_id);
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
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildSkillChangeUseStateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2209: `eEGS_GUILD_SKILL_CHANGE_USE_STATE_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildSkillChangeUseStateAck {
    pub result: i32,
}

impl Default for GuildSkillChangeUseStateAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildSkillChangeUseStateAck {
    pub const OPCODE: u32 = 2209;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_SKILL_CHANGE_USE_STATE_ACK";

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

impl crate::Message for GuildSkillChangeUseStateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2218: `eEGS_REFUSE_GUILD_INVITE_NOT`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct RefuseGuildInviteNot {
    pub header: u32,
    pub inviter_name: String,
}

impl Default for RefuseGuildInviteNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            inviter_name: String::new(),
        }
    }
}

impl RefuseGuildInviteNot {
    pub const OPCODE: u32 = 2218;
    pub const CLIENT_NAME: &'static str = "eEGS_REFUSE_GUILD_INVITE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.inviter_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.inviter_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RefuseGuildInviteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5123: `eERC_GUILD_CREATE_COMPLETE_NOT`.
/// Handler (assert: nNewGuildUID >> strGuildName).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildCreateCompleteNot {
    pub new_guild_uid: i64,
    pub guild_name: String,
}

impl Default for GuildCreateCompleteNot {
    fn default() -> Self {
        Self {
            new_guild_uid: 0,
            guild_name: String::new(),
        }
    }
}

impl GuildCreateCompleteNot {
    pub const OPCODE: u32 = 5123;
    pub const CLIENT_NAME: &'static str = "eERC_GUILD_CREATE_COMPLETE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.new_guild_uid);
        w.write_wstring(&self.guild_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.new_guild_uid = r.read_i64()?;
        out.guild_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildCreateCompleteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5127: `eERC_CURRENT_GUILD_SKILL_NOT`.
/// Handler (assert: nGuildUID >> nSendCharUID >> vecUseSkill).
#[derive(Debug, Clone, PartialEq)]
pub struct CurrentGuildSkillNot {
    pub guild_uid: i64,
    pub send_char_uid: i64,
    pub use_skills: Vec<GuildSkillEntry>,
}

impl Default for CurrentGuildSkillNot {
    fn default() -> Self {
        Self {
            guild_uid: 0,
            send_char_uid: 0,
            use_skills: Vec::new(),
        }
    }
}

impl CurrentGuildSkillNot {
    pub const OPCODE: u32 = 5127;
    pub const CLIENT_NAME: &'static str = "eERC_CURRENT_GUILD_SKILL_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.guild_uid);
        w.write_i64(self.send_char_uid);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.use_skills.len() as u32);
        for item in &self.use_skills {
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
        out.guild_uid = r.read_i64()?;
        out.send_char_uid = r.read_i64()?;
        out.use_skills = r.read_tagged_vector(|r| Ok(GuildSkillEntry::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CurrentGuildSkillNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6015: `eERT_GUILD_INVITE_REQ`.
/// Handler (eERT_GUILD_INVITE_REQ delivered to invitee).
/// Assert: strRecvCharNick >> jInfo.m_uidGuild >> jInfo.m_strGuildName >>
/// jInfo.m_strInviteName >> jInfo.m_strMasterName >> jInfo.m_sGuildLv >> jInfo.m_sMemberCount.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildInviteNot {
    pub recv_char_nick: String,
    pub guild_uid: i64,
    pub guild_name: String,
    pub invite_name: String,
    pub master_name: String,
    pub guild_lv: i16,
    pub member_count: i16,
}

impl Default for GuildInviteNot {
    fn default() -> Self {
        Self {
            recv_char_nick: String::new(),
            guild_uid: 0,
            guild_name: String::new(),
            invite_name: String::new(),
            master_name: String::new(),
            guild_lv: 1,
            member_count: 1,
        }
    }
}

impl GuildInviteNot {
    pub const OPCODE: u32 = 6015;
    pub const CLIENT_NAME: &'static str = "eERT_GUILD_INVITE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.recv_char_nick);
        w.write_i64(self.guild_uid);
        w.write_wstring(&self.guild_name);
        w.write_wstring(&self.invite_name);
        w.write_wstring(&self.master_name);
        w.write_i16(self.guild_lv);
        w.write_i16(self.member_count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.recv_char_nick = r.read_wstring()?;
        out.guild_uid = r.read_i64()?;
        out.guild_name = r.read_wstring()?;
        out.invite_name = r.read_wstring()?;
        out.master_name = r.read_wstring()?;
        out.guild_lv = r.read_i16()?;
        out.member_count = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildInviteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6016: `eERT_GUILD_INVITE_ACK`.
/// Handler (eERT_GUILD_INVITE_ACK; reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildInviteResultAck {
    pub result: i32,
}

impl Default for GuildInviteResultAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuildInviteResultAck {
    pub const OPCODE: u32 = 6016;
    pub const CLIENT_NAME: &'static str = "eERT_GUILD_INVITE_ACK";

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

impl crate::Message for GuildInviteResultAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6017: `eERT_GUILD_PERSON_EXPULSION_COMPLETE_NOT`.
/// Handler (empty body; clears client guild state and shows GAME_281).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonExpulsionCompleteNot {
}

impl Default for GuildPersonExpulsionCompleteNot {
    fn default() -> Self {
        Self {
        }
    }
}

impl GuildPersonExpulsionCompleteNot {
    pub const OPCODE: u32 = 6017;
    pub const CLIENT_NAME: &'static str = "eERT_GUILD_PERSON_EXPULSION_COMPLETE_NOT";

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

impl crate::Message for GuildPersonExpulsionCompleteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6019: `eERT_REFUSE_GUILD_INVITE_NOT`.
/// Handler (assert: strMyNick >> strRefuserNick).
#[derive(Debug, Clone, PartialEq)]
pub struct RefuseGuildInviteForwardNot {
    pub my_nick: String,
    pub refuser_nick: String,
}

impl Default for RefuseGuildInviteForwardNot {
    fn default() -> Self {
        Self {
            my_nick: String::new(),
            refuser_nick: String::new(),
        }
    }
}

impl RefuseGuildInviteForwardNot {
    pub const OPCODE: u32 = 6019;
    pub const CLIENT_NAME: &'static str = "eERT_REFUSE_GUILD_INVITE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.my_nick);
        w.write_wstring(&self.refuser_nick);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.my_nick = r.read_wstring()?;
        out.refuser_nick = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RefuseGuildInviteForwardNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2674: `eEGS_GUILD_PERSON_INTRODUTION_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonIntroductionReq {
    pub header: u32,
    pub greeting: String,
    pub memo: String,
}

impl Default for GuildPersonIntroductionReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            greeting: String::new(),
            memo: String::new(),
        }
    }
}

impl GuildPersonIntroductionReq {
    pub const OPCODE: u32 = 2674;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_INTRODUTION_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.greeting);
        w.write_wstring(&self.memo);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.greeting = r.read_wstring()?;
        out.memo = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonIntroductionReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2675: `eEGS_GUILD_PERSON_INTRODUTION_ACK`.
/// Handler (assert: strGreeting >> strMemo).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonIntroductionAck {
    pub result: i32,
    pub greeting: String,
    pub memo: String,
}

impl Default for GuildPersonIntroductionAck {
    fn default() -> Self {
        Self {
            result: 0,
            greeting: String::new(),
            memo: String::new(),
        }
    }
}

impl GuildPersonIntroductionAck {
    pub const OPCODE: u32 = 2675;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_INTRODUTION_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_wstring(&self.greeting);
        w.write_wstring(&self.memo);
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
        out.greeting = r.read_wstring()?;
        out.memo = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonIntroductionAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2677: `eEGS_GUILD_MISSION_NOT`.
/// Handler (assert: jGuildMission, reader).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildMissionNot {
    // +0x00
    pub guild_uid: i64,
    // +0x08
    pub mission_uid: i64,
    // +0x10
    pub mission_name: String,
    // +0x2C
    pub mission_id: i32,
    // +0x30
    pub cur_count: i32,
    // +0x34
    pub max_count: i32,
    // +0x38
    pub reward_point: i32,
    // +0x3C
    pub expire_time: i64,
    // +0x44
    pub update_time: i64,
}

impl Default for GuildMissionNot {
    fn default() -> Self {
        Self {
            guild_uid: 0,
            mission_uid: 0,
            mission_name: String::new(),
            mission_id: 0,
            cur_count: 0,
            max_count: 0,
            reward_point: 0,
            expire_time: 0,
            update_time: 0,
        }
    }
}

impl GuildMissionNot {
    pub const OPCODE: u32 = 2677;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_MISSION_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.guild_uid);
        w.write_i64(self.mission_uid);
        w.write_wstring(&self.mission_name);
        w.write_i32(self.mission_id);
        w.write_i32(self.cur_count);
        w.write_i32(self.max_count);
        w.write_i32(self.reward_point);
        w.write_i64(self.expire_time);
        w.write_i64(self.update_time);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.guild_uid = r.read_i64()?;
        out.mission_uid = r.read_i64()?;
        out.mission_name = r.read_wstring()?;
        out.mission_id = r.read_i32()?;
        out.cur_count = r.read_i32()?;
        out.max_count = r.read_i32()?;
        out.reward_point = r.read_i32()?;
        out.expire_time = r.read_i64()?;
        out.update_time = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildMissionNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Guild auction/broker item entry, reader (2679).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildBrokerEntry {
    // +0x00
    pub broker_id: i32,
    // +0x04
    pub state: u8,
    // +0x05
    pub item_id: i32,
    // +0x09
    pub item_count: i16,
    // +0x0B
    pub bid_guild_uid: i64,
    // +0x13
    pub bid_guild_name: String,
    // +0x2F
    pub bid_point: i32,
    // +0x33
    pub min_point: i32,
}

impl Default for GuildBrokerEntry {
    fn default() -> Self {
        Self {
            broker_id: 0,
            state: 0,
            item_id: 0,
            item_count: 0,
            bid_guild_uid: 0,
            bid_guild_name: String::new(),
            bid_point: 0,
            min_point: 0,
        }
    }
}

impl GuildBrokerEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.broker_id);
        w.write_u8(self.state);
        w.write_i32(self.item_id);
        w.write_i16(self.item_count);
        w.write_i64(self.bid_guild_uid);
        w.write_wstring(&self.bid_guild_name);
        w.write_i32(self.bid_point);
        w.write_i32(self.min_point);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.broker_id = r.read_i32()?;
        out.state = r.read_u8()?;
        out.item_id = r.read_i32()?;
        out.item_count = r.read_i16()?;
        out.bid_guild_uid = r.read_i64()?;
        out.bid_guild_name = r.read_wstring()?;
        out.bid_point = r.read_i32()?;
        out.min_point = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2678: `eEGS_GUILD_BROKER_LIST_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildBrokerListReq {
    pub header: u32,
}

impl Default for GuildBrokerListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl GuildBrokerListReq {
    pub const OPCODE: u32 = 2678;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_BROKER_LIST_REQ";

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

impl crate::Message for GuildBrokerListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2679: `eEGS_GUILD_BROKER_LIST_ACK`.
/// Handler (assert: mapGuildBroker >> nRemainSecond).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildBrokerListAck {
    pub result: i32,
    pub brokers: std::collections::BTreeMap<i32, GuildBrokerEntry>,
    pub remain_second: i64,
}

impl Default for GuildBrokerListAck {
    fn default() -> Self {
        Self {
            result: 0,
            brokers: std::collections::BTreeMap::new(),
            remain_second: 0,
        }
    }
}

impl GuildBrokerListAck {
    pub const OPCODE: u32 = 2679;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_BROKER_LIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.brokers.len() as u32);
        for (k, v) in &self.brokers {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i32(*k);
            v.encode(w);
        }
        w.write_i64(self.remain_second);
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
        out.brokers = r.read_tagged_map(|r| Ok(r.read_i32()?), |r| Ok(GuildBrokerEntry::decode(r)?))?;
        out.remain_second = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildBrokerListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2680: `eEGS_GUILD_BROKER_BID_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildBrokerBidReq {
    pub header: u32,
    pub broker_id: i32,
    pub bid_point: i32,
}

impl Default for GuildBrokerBidReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            broker_id: 0,
            bid_point: 0,
        }
    }
}

impl GuildBrokerBidReq {
    pub const OPCODE: u32 = 2680;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_BROKER_BID_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.broker_id);
        w.write_i32(self.bid_point);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.broker_id = r.read_i32()?;
        out.bid_point = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildBrokerBidReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2681: `eEGS_GUILD_BROKER_BID_ACK`.
/// Handler (assert: nID >> nBidPoint).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildBrokerBidAck {
    pub result: i32,
    pub broker_id: i32,
    pub bid_point: i32,
}

impl Default for GuildBrokerBidAck {
    fn default() -> Self {
        Self {
            result: 0,
            broker_id: 0,
            bid_point: 0,
        }
    }
}

impl GuildBrokerBidAck {
    pub const OPCODE: u32 = 2681;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_BROKER_BID_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.broker_id);
        w.write_i32(self.bid_point);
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
        out.broker_id = r.read_i32()?;
        out.bid_point = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildBrokerBidAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2682: `eEGS_GUILD_BROKER_RETURN_POINT_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildBrokerReturnPointReq {
    pub header: u32,
    pub broker_id: i32,
}

impl Default for GuildBrokerReturnPointReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            broker_id: 0,
        }
    }
}

impl GuildBrokerReturnPointReq {
    pub const OPCODE: u32 = 2682;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_BROKER_RETURN_POINT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.broker_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.broker_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildBrokerReturnPointReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2683: `eEGS_GUILD_BROKER_RETURN_POINT_ACK`.
/// Handler (assert: nID >> nReturnPoint).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildBrokerReturnPointAck {
    pub result: i32,
    pub broker_id: i32,
    pub return_point: i32,
}

impl Default for GuildBrokerReturnPointAck {
    fn default() -> Self {
        Self {
            result: 0,
            broker_id: 0,
            return_point: 0,
        }
    }
}

impl GuildBrokerReturnPointAck {
    pub const OPCODE: u32 = 2683;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_BROKER_RETURN_POINT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.broker_id);
        w.write_i32(self.return_point);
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
        out.broker_id = r.read_i32()?;
        out.return_point = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildBrokerReturnPointAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2684: `eEGS_GUILD_SUPPLY_GET_REWARD_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildSupplyGetRewardReq {
    pub header: u32,
    pub supply_reward_uid: i64,
}

impl Default for GuildSupplyGetRewardReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            supply_reward_uid: 0,
        }
    }
}

impl GuildSupplyGetRewardReq {
    pub const OPCODE: u32 = 2684;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_SUPPLY_GET_REWARD_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.supply_reward_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.supply_reward_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildSupplyGetRewardReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2685: `eEGS_GUILD_SUPPLY_GET_REWARD_ACK`.
/// Handler (assert: nSupplyRewardUID >> vecItemOut).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildSupplyGetRewardAck {
    pub result: i32,
    pub supply_reward_uid: i64,
    pub items: Vec<Item>,
}

impl Default for GuildSupplyGetRewardAck {
    fn default() -> Self {
        Self {
            result: 0,
            supply_reward_uid: 0,
            items: Vec::new(),
        }
    }
}

impl GuildSupplyGetRewardAck {
    pub const OPCODE: u32 = 2685;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_SUPPLY_GET_REWARD_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.supply_reward_uid);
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
        out.supply_reward_uid = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildSupplyGetRewardAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2686: `eEGS_GUILD_SUPPLY_LIST_NOT`.
/// Handler (assert: mapRewardItem >> vecRewardBuff).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildSupplyListNot {
    pub reward_items: std::collections::BTreeMap<i64, AddedItemNotice>,
    pub reward_buffs: Vec<i32>,
}

impl Default for GuildSupplyListNot {
    fn default() -> Self {
        Self {
            reward_items: std::collections::BTreeMap::new(),
            reward_buffs: Vec::new(),
        }
    }
}

impl GuildSupplyListNot {
    pub const OPCODE: u32 = 2686;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_SUPPLY_LIST_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.reward_items.len() as u32);
        for (k, v) in &self.reward_items {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.reward_buffs.len() as u32);
        for item in &self.reward_buffs {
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
        out.reward_items = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(AddedItemNotice::decode(r)?))?;
        out.reward_buffs = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildSupplyListNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2426: `eEGS_GUILD_PERSON_ARENA_GRADE_MODIFY_REQ`.
/// Request for 2427.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonArenaGradeModifyReq {
    pub header: u32,
    pub char_uids: Vec<i64>,
    pub arena_permission: i16,
}

impl Default for GuildPersonArenaGradeModifyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uids: Vec::new(),
            arena_permission: 0,
        }
    }
}

impl GuildPersonArenaGradeModifyReq {
    pub const OPCODE: u32 = 2426;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_ARENA_GRADE_MODIFY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.char_uids.len() as u32);
        for item in &self.char_uids {
            w.write_i64(*item);
        }
        w.write_i16(self.arena_permission);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.char_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        out.arena_permission = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonArenaGradeModifyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2427: `eEGS_GUILD_PERSON_ARENA_GRADE_MODIFY_ACK`.
/// Handler (assert: vecChangeCharUID >> sChangeArenaPermission).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonArenaGradeModifyAck {
    pub result: i32,
    pub char_uids: Vec<i64>,
    pub arena_permission: i16,
}

impl Default for GuildPersonArenaGradeModifyAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uids: Vec::new(),
            arena_permission: 0,
        }
    }
}

impl GuildPersonArenaGradeModifyAck {
    pub const OPCODE: u32 = 2427;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_ARENA_GRADE_MODIFY_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.char_uids.len() as u32);
        for item in &self.char_uids {
            w.write_i64(*item);
        }
        w.write_i16(self.arena_permission);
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
        out.char_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        out.arena_permission = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonArenaGradeModifyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Value for map<i16, set<i64>> in 2454/2455/2456.
#[derive(Debug, Clone, PartialEq)]
pub struct SiegeTeamMembers {
    pub member_uids: Vec<i64>,
}

impl Default for SiegeTeamMembers {
    fn default() -> Self {
        Self {
            member_uids: Vec::new(),
        }
    }
}

impl SiegeTeamMembers {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.member_uids.len() as u32);
        for item in &self.member_uids {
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
        out.member_uids = r.read_tagged_set(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2450: `eEGS_GUILD_SIEGE_CHANGE_OFFICER_REQ`.
/// Request for 2451.
#[derive(Debug, Clone, PartialEq)]
pub struct GuildSiegeChangeOfficerReq {
    pub header: u32,
    pub change_char_uid: i64,
}

impl Default for GuildSiegeChangeOfficerReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            change_char_uid: 0,
        }
    }
}

impl GuildSiegeChangeOfficerReq {
    pub const OPCODE: u32 = 2450;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_SIEGE_CHANGE_OFFICER_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.change_char_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.change_char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildSiegeChangeOfficerReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2451: `eEGS_GUILD_SIEGE_CHANGE_OFFICER_ACK`.
/// Handler (assert: nChangeCharUID >> mapChangeCharUID).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildSiegeChangeOfficerAck {
    pub result: i32,
    pub change_char_uid: i64,
    pub changed_chars: std::collections::BTreeMap<i64, i16>,
}

impl Default for GuildSiegeChangeOfficerAck {
    fn default() -> Self {
        Self {
            result: 0,
            change_char_uid: 0,
            changed_chars: std::collections::BTreeMap::new(),
        }
    }
}

impl GuildSiegeChangeOfficerAck {
    pub const OPCODE: u32 = 2451;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_SIEGE_CHANGE_OFFICER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.change_char_uid);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.changed_chars.len() as u32);
        for (k, v) in &self.changed_chars {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_i16(*v);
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
        out.change_char_uid = r.read_i64()?;
        out.changed_chars = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_i16()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildSiegeChangeOfficerAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2452: `eEGS_GUILD_SIEGE_CHANGE_OFFICER_NOT`.
/// Handler (assert: nNewOfficerUID).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildSiegeChangeOfficerNot {
    pub new_officer_uid: i64,
}

impl Default for GuildSiegeChangeOfficerNot {
    fn default() -> Self {
        Self {
            new_officer_uid: 0,
        }
    }
}

impl GuildSiegeChangeOfficerNot {
    pub const OPCODE: u32 = 2452;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_SIEGE_CHANGE_OFFICER_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.new_officer_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.new_officer_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildSiegeChangeOfficerNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2453: `eEGS_GUILD_PERSON_SIEGE_TEAMIDX_MODIFY_REQ`.
/// Sender (writer: map<i64, i16>).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonSiegeTeamIdxModifyReq {
    pub header: u32,
    pub team_changes: std::collections::BTreeMap<i64, i16>,
}

impl Default for GuildPersonSiegeTeamIdxModifyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            team_changes: std::collections::BTreeMap::new(),
        }
    }
}

impl GuildPersonSiegeTeamIdxModifyReq {
    pub const OPCODE: u32 = 2453;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_SIEGE_TEAMIDX_MODIFY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.team_changes.len() as u32);
        for (k, v) in &self.team_changes {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_i16(*v);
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
        out.team_changes = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_i16()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonSiegeTeamIdxModifyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2454: `eEGS_GUILD_PERSON_SIEGE_TEAMIDX_MODIFY_ACK`.
/// Handler (assert: mapTeamCharList, reader).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonSiegeTeamIdxModifyAck {
    pub result: i32,
    pub team_char_list: std::collections::BTreeMap<i16, SiegeTeamMembers>,
}

impl Default for GuildPersonSiegeTeamIdxModifyAck {
    fn default() -> Self {
        Self {
            result: 0,
            team_char_list: std::collections::BTreeMap::new(),
        }
    }
}

impl GuildPersonSiegeTeamIdxModifyAck {
    pub const OPCODE: u32 = 2454;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_SIEGE_TEAMIDX_MODIFY_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.team_char_list.len() as u32);
        for (k, v) in &self.team_char_list {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i16(*k);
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
        out.team_char_list = r.read_tagged_map(|r| Ok(r.read_i16()?), |r| Ok(SiegeTeamMembers::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonSiegeTeamIdxModifyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2455: `eEGS_GUILD_PERSON_SIEGE_TEAMIDX_MODIFY_NOT`.
/// Handler (assert: mapTeamCharList, reader).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildPersonSiegeTeamIdxModifyNot {
    pub team_char_list: std::collections::BTreeMap<i16, SiegeTeamMembers>,
}

impl Default for GuildPersonSiegeTeamIdxModifyNot {
    fn default() -> Self {
        Self {
            team_char_list: std::collections::BTreeMap::new(),
        }
    }
}

impl GuildPersonSiegeTeamIdxModifyNot {
    pub const OPCODE: u32 = 2455;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_PERSON_SIEGE_TEAMIDX_MODIFY_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.team_char_list.len() as u32);
        for (k, v) in &self.team_char_list {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i16(*k);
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
        out.team_char_list = r.read_tagged_map(|r| Ok(r.read_i16()?), |r| Ok(SiegeTeamMembers::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildPersonSiegeTeamIdxModifyNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2456: `eEGS_GUILD_UPDATE_SIEGEINFO_NOT`.
/// Handler (assert: jNewGuildSiegeinfo, reader).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildUpdateSiegeInfoNot {
    pub guild_uid: i64,
    pub siege_officer_uid: i64,
    pub team_char_list: std::collections::BTreeMap<i16, SiegeTeamMembers>,
}

impl Default for GuildUpdateSiegeInfoNot {
    fn default() -> Self {
        Self {
            guild_uid: 0,
            siege_officer_uid: 0,
            team_char_list: std::collections::BTreeMap::new(),
        }
    }
}

impl GuildUpdateSiegeInfoNot {
    pub const OPCODE: u32 = 2456;
    pub const CLIENT_NAME: &'static str = "eEGS_GUILD_UPDATE_SIEGEINFO_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.guild_uid);
        w.write_i64(self.siege_officer_uid);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.team_char_list.len() as u32);
        for (k, v) in &self.team_char_list {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i16(*k);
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
        out.guild_uid = r.read_i64()?;
        out.siege_officer_uid = r.read_i64()?;
        out.team_char_list = r.read_tagged_map(|r| Ok(r.read_i16()?), |r| Ok(SiegeTeamMembers::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuildUpdateSiegeInfoNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2599: `eEGS_CITADEL_ROUND_CLEAR_REQ`.
/// Sender (assert: nCurRound).
#[derive(Debug, Clone, PartialEq)]
pub struct CitadelRoundClearReq {
    pub header: u32,
    pub cur_round: i32,
}

impl Default for CitadelRoundClearReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            cur_round: 0,
        }
    }
}

impl CitadelRoundClearReq {
    pub const OPCODE: u32 = 2599;
    pub const CLIENT_NAME: &'static str = "eEGS_CITADEL_ROUND_CLEAR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.cur_round);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.cur_round = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CitadelRoundClearReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2600: `eEGS_CITADEL_ROUND_CLEAR_ACK`.
/// Handler (assert: nNextRound).
#[derive(Debug, Clone, PartialEq)]
pub struct CitadelRoundClearAck {
    pub result: i32,
    pub next_round: i32,
}

impl Default for CitadelRoundClearAck {
    fn default() -> Self {
        Self {
            result: 0,
            next_round: 0,
        }
    }
}

impl CitadelRoundClearAck {
    pub const OPCODE: u32 = 2600;
    pub const CLIENT_NAME: &'static str = "eEGS_CITADEL_ROUND_CLEAR_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.next_round);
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
        out.next_round = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CitadelRoundClearAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2631: `eEGS_CIDADEL_PLAY_COUNT_UPDATE_NOT`.
/// Handler (assert: sRemainCitadelPlayCount; writes player +0x304).
#[derive(Debug, Clone, PartialEq)]
pub struct CitadelPlayCountUpdateNot {
    pub remain_play_count: i16,
}

impl Default for CitadelPlayCountUpdateNot {
    fn default() -> Self {
        Self {
            remain_play_count: 0,
        }
    }
}

impl CitadelPlayCountUpdateNot {
    pub const OPCODE: u32 = 2631;
    pub const CLIENT_NAME: &'static str = "eEGS_CIDADEL_PLAY_COUNT_UPDATE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i16(self.remain_play_count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.remain_play_count = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CitadelPlayCountUpdateNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2676: `eEGS_UPDATE_CITADEL_HISTORY_NOT`.
/// Handler (assert: strDunID).
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateCitadelHistoryNot {
    pub result: i32,
    pub dun_id: String,
}

impl Default for UpdateCitadelHistoryNot {
    fn default() -> Self {
        Self {
            result: 0,
            dun_id: String::new(),
        }
    }
}

impl UpdateCitadelHistoryNot {
    pub const OPCODE: u32 = 2676;
    pub const CLIENT_NAME: &'static str = "eEGS_UPDATE_CITADEL_HISTORY_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_wstring(&self.dun_id);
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
        out.dun_id = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UpdateCitadelHistoryNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

