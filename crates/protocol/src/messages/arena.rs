// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/arena.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Arena, PvP Duels, and League domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::messages::character::ArenaGradeInfo;
use crate::messages::commerce::DateTime6;
use crate::messages::dungeon::RoomMemberInfo;
use crate::messages::lobby::PageCharTemp;
use crate::messages::skills::LearnedSkill;
use crate::messages::skills::QuickSlot;
use crate::messages::social::LeagueArenaCharInfo;

/// Opcode 5100: `eERC_DUEL_REQUEST_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct DuelRequestReq {
    pub header: u32,
    pub target_uid: i64,
}

impl Default for DuelRequestReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_uid: 0,
        }
    }
}

impl DuelRequestReq {
    pub const OPCODE: u32 = 5100;
    pub const CLIENT_NAME: &'static str = "eERC_DUEL_REQUEST_REQ";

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

impl crate::Message for DuelRequestReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5101: `eERC_DUEL_REQUEST_ACK`.
/// Table case.
#[derive(Debug, Clone, PartialEq)]
pub struct DuelRequestAck {
    pub result: u32,
    pub target_uid: i64,
    pub target_name: String,
    pub level: u8,
    pub char_class: u8,
}

impl Default for DuelRequestAck {
    fn default() -> Self {
        Self {
            result: 0,
            target_uid: 0,
            target_name: "Opponent".to_owned(),
            level: 1,
            char_class: 1,
        }
    }
}

impl DuelRequestAck {
    pub const OPCODE: u32 = 5101;
    pub const CLIENT_NAME: &'static str = "eERC_DUEL_REQUEST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.target_uid);
        w.write_wstring(&self.target_name);
        w.write_u8(self.level);
        w.write_u8(self.char_class);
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
        out.target_uid = r.read_i64()?;
        out.target_name = r.read_wstring()?;
        out.level = r.read_u8()?;
        out.char_class = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DuelRequestAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// jDuel (36 raw bytes), consumed (5098) and a client routine (5099).
#[derive(Debug, Clone, PartialEq)]
pub struct DuelInfo {
    // +0x00 -> duel manager +0x74
    pub duel_uid: i32,
    // +0x04 -> raw character ID
    pub challenger_uid: i64,
    // +0x0C -> raw character ID
    pub champion_uid: i64,
    // +0x14 -> duel manager +0x80
    pub center_x: f32,
    // +0x18 -> duel manager +0x84
    pub center_y: f32,
    // +0x1C
    pub field_1c: i32,
    // +0x20
    pub field_20: i32,
}

impl Default for DuelInfo {
    fn default() -> Self {
        Self {
            duel_uid: -1,
            challenger_uid: 0,
            champion_uid: 0,
            center_x: 0.0,
            center_y: 0.0,
            field_1c: -1,
            field_20: -1,
        }
    }
}

impl DuelInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.duel_uid);
        w.write_i64(self.challenger_uid);
        w.write_i64(self.champion_uid);
        w.write_f32(self.center_x);
        w.write_f32(self.center_y);
        w.write_i32(self.field_1c);
        w.write_i32(self.field_20);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.duel_uid = r.read_i32()?;
        out.challenger_uid = r.read_i64()?;
        out.champion_uid = r.read_i64()?;
        out.center_x = r.read_f32()?;
        out.center_y = r.read_f32()?;
        out.field_1c = r.read_i32()?;
        out.field_20 = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// 21-byte duel result record, consumed (5106).
#[derive(Debug, Clone, PartialEq)]
pub struct DuelResultInfo {
    // +0x00
    pub winner_uid: i64,
    // +0x08
    pub loser_uid: i64,
    // +0x10 (1=normal, 2=giveup, 3=draw)
    pub end_type: u8,
    // +0x11 -> matched against duel manager +0x74
    pub duel_uid: i32,
}

impl Default for DuelResultInfo {
    fn default() -> Self {
        Self {
            winner_uid: -1,
            loser_uid: -1,
            end_type: 1,
            duel_uid: -1,
        }
    }
}

impl DuelResultInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.winner_uid);
        w.write_i64(self.loser_uid);
        w.write_u8(self.end_type);
        w.write_i32(self.duel_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.winner_uid = r.read_i64()?;
        out.loser_uid = r.read_i64()?;
        out.end_type = r.read_u8()?;
        out.duel_uid = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5097: `eERC_DUEL_START_REQ`.
/// Sender: i64 opponent_uid, f32 center_x, f32 center_y.
#[derive(Debug, Clone, PartialEq)]
pub struct DuelStartReq {
    pub header: u32,
    pub opponent_uid: i64,
    pub center_x: f32,
    pub center_y: f32,
}

impl Default for DuelStartReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            opponent_uid: 0,
            center_x: 0.0,
            center_y: 0.0,
        }
    }
}

impl DuelStartReq {
    pub const OPCODE: u32 = 5097;
    pub const CLIENT_NAME: &'static str = "eERC_DUEL_START_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.opponent_uid);
        w.write_f32(self.center_x);
        w.write_f32(self.center_y);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.opponent_uid = r.read_i64()?;
        out.center_x = r.read_f32()?;
        out.center_y = r.read_f32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DuelStartReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5098: `eERC_DUEL_START_ACK`.
/// Table case (assert: jDuel >> mapChallengerSkillList >>
/// mapChampionSkillList >> vecChallengerProficiency >> vecChampionProficiency >>
/// ucChallengerLevel >> ucChampionLevel >> jRelayAddress). The earlier layout stopped
/// after one map, so the client read past the end of the reply.
#[derive(Debug, Clone, PartialEq)]
pub struct DuelStartAck {
    pub result: u32,
    // jDuel (36 raw bytes)
    pub duel: DuelInfo,
    // mapChallengerSkillList (elements)
    pub challenger_skills: std::collections::BTreeMap<u16, LearnedSkill>,
    // mapChampionSkillList
    pub champion_skills: std::collections::BTreeMap<u16, LearnedSkill>,
    // vecChallengerProficiency
    pub challenger_proficiency: Vec<f32>,
    // vecChampionProficiency
    pub champion_proficiency: Vec<f32>,
    // ucChallengerLevel
    pub challenger_level: u8,
    // ucChampionLevel
    pub champion_level: u8,
    // jRelayAddress: IPv4 + u16 port
    pub relay: [u8; 6],
}

impl Default for DuelStartAck {
    fn default() -> Self {
        Self {
            result: 0,
            duel: DuelInfo::default(),
            challenger_skills: std::collections::BTreeMap::new(),
            champion_skills: std::collections::BTreeMap::new(),
            challenger_proficiency: Vec::new(),
            champion_proficiency: Vec::new(),
            challenger_level: 1,
            champion_level: 1,
            relay: [0u8; 6],
        }
    }
}

impl DuelStartAck {
    pub const OPCODE: u32 = 5098;
    pub const CLIENT_NAME: &'static str = "eERC_DUEL_START_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        self.duel.encode(w);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.challenger_skills.len() as u32);
        for (k, v) in &self.challenger_skills {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u16(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.champion_skills.len() as u32);
        for (k, v) in &self.champion_skills {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u16(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.challenger_proficiency.len() as u32);
        for item in &self.challenger_proficiency {
            w.write_f32(*item);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.champion_proficiency.len() as u32);
        for item in &self.champion_proficiency {
            w.write_f32(*item);
        }
        w.write_u8(self.challenger_level);
        w.write_u8(self.champion_level);
        w.write_bytes(&self.relay);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.duel = DuelInfo::decode(r)?;
        out.challenger_skills = r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?;
        out.champion_skills = r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?;
        out.challenger_proficiency = r.read_tagged_vector(|r| Ok(r.read_f32()?))?;
        out.champion_proficiency = r.read_tagged_vector(|r| Ok(r.read_f32()?))?;
        out.challenger_level = r.read_u8()?;
        out.champion_level = r.read_u8()?;
        out.relay = r.read_array::<6>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DuelStartAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5099: `eERC_DUEL_START_NOT`.
/// Table case: 36-byte jDuel struct for spectators.
#[derive(Debug, Clone, PartialEq)]
pub struct DuelStartNot {
    pub duel: DuelInfo,
}

impl Default for DuelStartNot {
    fn default() -> Self {
        Self {
            duel: DuelInfo::default(),
        }
    }
}

impl DuelStartNot {
    pub const OPCODE: u32 = 5099;
    pub const CLIENT_NAME: &'static str = "eERC_DUEL_START_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        self.duel.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.duel = DuelInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DuelStartNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5102: `eERC_DUEL_P2P_DIRECT_CONNECT_RESULT_NOT`.
/// Live 2026-11-29: eERC_DUEL_P2P_DIRECT_CONNECT_RESULT_NOT (0x7FFFFFFF + bool success).
#[derive(Debug, Clone, PartialEq)]
pub struct DuelP2pDirectConnectResultNot {
    pub header: u32,
    pub success: bool,
}

impl Default for DuelP2pDirectConnectResultNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            success: false,
        }
    }
}

impl DuelP2pDirectConnectResultNot {
    pub const OPCODE: u32 = 5102;
    pub const CLIENT_NAME: &'static str = "eERC_DUEL_P2P_DIRECT_CONNECT_RESULT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_bool(self.success);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.success = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DuelP2pDirectConnectResultNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5105: `eERC_DUEL_RESULT_REQ`.
/// Live 2026-11-29: 21-byte DuelResultInfo (winner_uid, loser_uid=-1, end_type, duel_uid=-1).
#[derive(Debug, Clone, PartialEq)]
pub struct DuelResultReq {
    pub header: u32,
    pub duel_result: DuelResultInfo,
}

impl Default for DuelResultReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            duel_result: DuelResultInfo::default(),
        }
    }
}

impl DuelResultReq {
    pub const OPCODE: u32 = 5105;
    pub const CLIENT_NAME: &'static str = "eERC_DUEL_RESULT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        self.duel_result.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.duel_result = DuelResultInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DuelResultReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5106: `eERC_DUEL_RESULT_ACK`.
/// Table case: result, 21-byte DuelResultInfo struct.
#[derive(Debug, Clone, PartialEq)]
pub struct DuelResultAck {
    pub result: u32,
    pub duel_result: DuelResultInfo,
}

impl Default for DuelResultAck {
    fn default() -> Self {
        Self {
            result: 0,
            duel_result: DuelResultInfo::default(),
        }
    }
}

impl DuelResultAck {
    pub const OPCODE: u32 = 5106;
    pub const CLIENT_NAME: &'static str = "eERC_DUEL_RESULT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        self.duel_result.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.duel_result = DuelResultInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DuelResultAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5108: `eERC_DUEL_GIVEUP_NOT`.
#[derive(Debug, Clone, PartialEq)]
pub struct DuelGiveupNot {
    pub surrender_char_uid: i64,
}

impl Default for DuelGiveupNot {
    fn default() -> Self {
        Self {
            surrender_char_uid: 0,
        }
    }
}

impl DuelGiveupNot {
    pub const OPCODE: u32 = 5108;
    pub const CLIENT_NAME: &'static str = "eERC_DUEL_GIVEUP_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.surrender_char_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.surrender_char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DuelGiveupNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5112: `eERC_DUEL_REFUSE_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct DuelRefuseReq {
    pub header: u32,
    pub challenger_uid: i64,
}

impl Default for DuelRefuseReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            challenger_uid: 0,
        }
    }
}

impl DuelRefuseReq {
    pub const OPCODE: u32 = 5112;
    pub const CLIENT_NAME: &'static str = "eERC_DUEL_REFUSE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.challenger_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.challenger_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DuelRefuseReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5113: `eERC_DUEL_REFUSE_ACK`.
/// Table case.
#[derive(Debug, Clone, PartialEq)]
pub struct DuelRefuseAck {
    pub result: u32,
    pub target_uid: i64,
    pub target_name: String,
    pub level: u8,
    pub char_class: u8,
}

impl Default for DuelRefuseAck {
    fn default() -> Self {
        Self {
            result: 0,
            target_uid: 0,
            target_name: "Opponent".to_owned(),
            level: 1,
            char_class: 1,
        }
    }
}

impl DuelRefuseAck {
    pub const OPCODE: u32 = 5113;
    pub const CLIENT_NAME: &'static str = "eERC_DUEL_REFUSE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.target_uid);
        w.write_wstring(&self.target_name);
        w.write_u8(self.level);
        w.write_u8(self.char_class);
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
        out.target_uid = r.read_i64()?;
        out.target_name = r.read_wstring()?;
        out.level = r.read_u8()?;
        out.char_class = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DuelRefuseAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2304: `eEGS_ARENA_SQUARELIST_REQ`.
/// The native Arena button sends no request fields.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaSquareListReq {
}

impl Default for ArenaSquareListReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl ArenaSquareListReq {
    pub const OPCODE: u32 = 2304;
    pub const CLIENT_NAME: &'static str = "eEGS_ARENA_SQUARELIST_REQ";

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

impl crate::Message for ArenaSquareListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Element a client routine (same reader as the 2022 channel entry).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaSquare {
    pub square_id: u64,
    pub name: String,
    pub load: u32,
}

impl Default for ArenaSquare {
    fn default() -> Self {
        Self {
            square_id: 101,
            name: "Arena 1".to_owned(),
            load: 50,
        }
    }
}

impl ArenaSquare {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u64(self.square_id);
        w.write_wstring(&self.name);
        w.write_u32(0);
        w.write_u32(self.load);
        w.write_u32(0);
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
        let _ = r.read_u32()?;
        out.load = r.read_u32()?;
        let _ = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2305: `eEGS_ARENA_SQUARELIST_ACK`.
/// Case.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaSquareListAck {
    pub result: u32,
    pub squares: Vec<ArenaSquare>,
}

impl Default for ArenaSquareListAck {
    fn default() -> Self {
        Self {
            result: 0,
            squares: Vec::new(),
        }
    }
}

impl ArenaSquareListAck {
    pub const OPCODE: u32 = 2305;
    pub const CLIENT_NAME: &'static str = "eEGS_ARENA_SQUARELIST_ACK";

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
        out.squares = r.read_tagged_vector(|r| Ok(ArenaSquare::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaSquareListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5137: `eERC_ARENA_JOIN_SQUARE_REQ`.
/// Native channel confirmation writes the selected channel UID.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaJoinSquareReq {
    pub header: u32,
    pub channel_uid: i64,
}

impl Default for ArenaJoinSquareReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            channel_uid: 0,
        }
    }
}

impl ArenaJoinSquareReq {
    pub const OPCODE: u32 = 5137;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_JOIN_SQUARE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.channel_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.channel_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaJoinSquareReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5138: `eERC_ARENA_JOIN_SQUARE_ACK`.
/// Channel-selection handler reads m_iCurChannelUID on success.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaJoinSquareAck {
    pub result: u32,
    pub square_id: i64,
}

impl Default for ArenaJoinSquareAck {
    fn default() -> Self {
        Self {
            result: 0,
            square_id: 101,
        }
    }
}

impl ArenaJoinSquareAck {
    pub const OPCODE: u32 = 5138;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_JOIN_SQUARE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.square_id);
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
        out.square_id = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaJoinSquareAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// sARENA_ROOM_INFO: base then extension
/// . Field meanings beyond the names are guesses.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaRoomInfo {
    pub room_id: u64,
    pub room_name: String,
    pub map_id: u16,
    pub game_mode: u16,
    pub max_players: u32,
    pub host_uid: u64,
    pub team_id: u64,
    pub state: u32,
    pub min_level: u32,
    pub field10: u16,
    pub field11: u16,
    pub field12: u16,
    pub field13: u16,
    pub field14: u32,
    pub field15: u32,
    pub field16: u32,
    pub field17: u16,
    pub password: String,
    pub notice: String,
    pub has_custom_map: bool,
    pub field22: u16,
    pub field23: u32,
    pub field24: u8,
}

impl Default for ArenaRoomInfo {
    fn default() -> Self {
        Self {
            room_id: 1,
            room_name: "Arena Room".to_owned(),
            map_id: 1,
            game_mode: 1,
            max_players: 8,
            host_uid: 0,
            team_id: 0,
            state: 0,
            min_level: 1,
            field10: 0,
            field11: 0,
            field12: 0,
            field13: 0,
            field14: 0,
            field15: 0,
            field16: 0,
            field17: 0,
            password: String::new(),
            notice: String::new(),
            has_custom_map: false,
            field22: 0,
            field23: 0,
            field24: 0,
        }
    }
}

impl ArenaRoomInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u64(self.room_id);
        w.write_wstring(&self.room_name);
        w.write_u16(self.map_id);
        w.write_u16(self.game_mode);
        w.write_u32(self.max_players);
        w.write_u64(self.host_uid);
        w.write_u64(self.team_id);
        w.write_u32(self.state);
        w.write_u32(self.min_level);
        w.write_u16(self.field10);
        w.write_u16(self.field11);
        w.write_u16(self.field12);
        w.write_u16(self.field13);
        w.write_u32(self.field14);
        w.write_u32(self.field15);
        w.write_u32(self.field16);
        w.write_u16(self.field17);
        w.write_wstring(&self.password);
        w.write_wstring(&self.notice);
        w.write_bool(self.has_custom_map);
        w.write_empty_container(Some(crate::jser::TAG_MAP));
        w.write_u16(self.field22);
        w.write_u32(self.field23);
        w.write_u8(self.field24);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.room_id = r.read_u64()?;
        out.room_name = r.read_wstring()?;
        out.map_id = r.read_u16()?;
        out.game_mode = r.read_u16()?;
        out.max_players = r.read_u32()?;
        out.host_uid = r.read_u64()?;
        out.team_id = r.read_u64()?;
        out.state = r.read_u32()?;
        out.min_level = r.read_u32()?;
        out.field10 = r.read_u16()?;
        out.field11 = r.read_u16()?;
        out.field12 = r.read_u16()?;
        out.field13 = r.read_u16()?;
        out.field14 = r.read_u32()?;
        out.field15 = r.read_u32()?;
        out.field16 = r.read_u32()?;
        out.field17 = r.read_u16()?;
        out.password = r.read_wstring()?;
        out.notice = r.read_wstring()?;
        out.has_custom_map = r.read_bool()?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_MAP))?;
        out.field22 = r.read_u16()?;
        out.field23 = r.read_u32()?;
        out.field24 = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2306: `eEGS_ARENA_GET_ROOMLIST_REQ`.
/// Sender: A client routine (4 bytes), a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaGetRoomListReq {
    pub header: u32,
    pub page: i32,
    // Lua_OnBtn_ShowWait a client routine
    pub waiting_only: bool,
}

impl Default for ArenaGetRoomListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            page: 0,
            waiting_only: false,
        }
    }
}

impl ArenaGetRoomListReq {
    pub const OPCODE: u32 = 2306;
    pub const CLIENT_NAME: &'static str = "eEGS_ARENA_GET_ROOMLIST_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.page);
        w.write_bool(self.waiting_only);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.page = r.read_i32()?;
        out.waiting_only = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaGetRoomListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2307: `eEGS_ARENA_GET_ROOMLIST_ACK`.
/// Case, item a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaGetRoomListAck {
    pub result: u32,
    pub flag: bool,
    // sent equal to len(rooms)
    pub room_count: i32,
    pub rooms: Vec<ArenaRoomInfo>,
}

impl Default for ArenaGetRoomListAck {
    fn default() -> Self {
        Self {
            result: 0,
            flag: true,
            room_count: 0,
            rooms: Vec::new(),
        }
    }
}

impl ArenaGetRoomListAck {
    pub const OPCODE: u32 = 2307;
    pub const CLIENT_NAME: &'static str = "eEGS_ARENA_GET_ROOMLIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_bool(self.flag);
        w.write_i32(self.room_count);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.rooms.len() as u32);
        for item in &self.rooms {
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
        out.flag = r.read_bool()?;
        out.room_count = r.read_i32()?;
        out.rooms = r.read_tagged_vector(|r| Ok(ArenaRoomInfo::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaGetRoomListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5153: `eERC_ARENA_CREATE_ROOM_REQ`.
/// Serializer.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaCreateRoomReq {
    pub header: u32,
    pub room: ArenaRoomInfo,
}

impl Default for ArenaCreateRoomReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            room: ArenaRoomInfo::default(),
        }
    }
}

impl ArenaCreateRoomReq {
    pub const OPCODE: u32 = 5153;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_CREATE_ROOM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        self.room.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.room = ArenaRoomInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaCreateRoomReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5154: `eERC_ARENA_CREATE_ROOM_ACK`.
/// Case: result, room, 6-byte slot config.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaCreateRoomAck {
    pub result: u32,
    pub room: ArenaRoomInfo,
    pub slot_config: [u8; 6],
}

impl Default for ArenaCreateRoomAck {
    fn default() -> Self {
        Self {
            result: 0,
            room: ArenaRoomInfo::default(),
            slot_config: [0u8; 6],
        }
    }
}

impl ArenaCreateRoomAck {
    pub const OPCODE: u32 = 5154;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_CREATE_ROOM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        self.room.encode(w);
        w.write_bytes(&self.slot_config);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.room = ArenaRoomInfo::decode(r)?;
        out.slot_config = r.read_array::<6>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaCreateRoomAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5145: `eERC_ARENA_JOIN_ROOM_REQ`.
/// Encoded.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaJoinRoomReq {
    pub header: u32,
    pub room_id: u64,
    pub password: String,
}

impl Default for ArenaJoinRoomReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            room_id: 0,
            password: String::new(),
        }
    }
}

impl ArenaJoinRoomReq {
    pub const OPCODE: u32 = 5145;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_JOIN_ROOM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u64(self.room_id);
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
        out.room_id = r.read_u64()?;
        out.password = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaJoinRoomReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5146: `eERC_ARENA_JOIN_ROOM_ACK`.
/// Handled (assert: jRoomInfo >> iHostUID >> vecJoinChar
/// >> jRelayAddr). The relay address was missing.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaJoinRoomAck {
    pub result: u32,
    pub room: ArenaRoomInfo,
    // iHostUID
    pub host_uid: u64,
    // jRelayAddr
    pub relay: [u8; 6],
}

impl Default for ArenaJoinRoomAck {
    fn default() -> Self {
        Self {
            result: 0,
            room: ArenaRoomInfo::default(),
            host_uid: 0,
            relay: [0u8; 6],
        }
    }
}

impl ArenaJoinRoomAck {
    pub const OPCODE: u32 = 5146;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_JOIN_ROOM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        self.room.encode(w);
        w.write_u64(self.host_uid);
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_bytes(&self.relay);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.room = ArenaRoomInfo::decode(r)?;
        out.host_uid = r.read_u64()?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        out.relay = r.read_array::<6>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaJoinRoomAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5148: `eERC_ARENA_LEAVE_ROOM_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaLeaveRoomReq {
    pub header: u32,
}

impl Default for ArenaLeaveRoomReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl ArenaLeaveRoomReq {
    pub const OPCODE: u32 = 5148;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_LEAVE_ROOM_REQ";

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

impl crate::Message for ArenaLeaveRoomReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5149: `eERC_ARENA_LEAVE_ROOM_ACK`.
/// Handler: jNot, vecCombatResult, mapArenaCharInfo, mapLeagueArenaCharInfo.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaLeaveRoomAck {
    pub result: u32,
    // jNot, a client routine
    pub leave_info: [u8; 14],
    // A client routine
    pub arena_info: std::collections::BTreeMap<i64, ArenaGradeInfo>,
    // A client routine
    pub league_info: std::collections::BTreeMap<i64, LeagueArenaCharInfo>,
}

impl Default for ArenaLeaveRoomAck {
    fn default() -> Self {
        Self {
            result: 0,
            leave_info: [0u8; 14],
            arena_info: std::collections::BTreeMap::new(),
            league_info: std::collections::BTreeMap::new(),
        }
    }
}

impl ArenaLeaveRoomAck {
    pub const OPCODE: u32 = 5149;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_LEAVE_ROOM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_bytes(&self.leave_info);
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.arena_info.len() as u32);
        for (k, v) in &self.arena_info {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.league_info.len() as u32);
        for (k, v) in &self.league_info {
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
        out.leave_info = r.read_array::<14>()?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        out.arena_info = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(ArenaGradeInfo::decode(r)?))?;
        out.league_info = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(LeagueArenaCharInfo::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaLeaveRoomAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2308: `eEGS_ARENA_GET_INVITELIST_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaGetInviteListReq {
    pub header: u32,
}

impl Default for ArenaGetInviteListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl ArenaGetInviteListReq {
    pub const OPCODE: u32 = 2308;
    pub const CLIENT_NAME: &'static str = "eEGS_ARENA_GET_INVITELIST_REQ";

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

impl crate::Message for ArenaGetInviteListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2309: `eEGS_ARENA_GET_INVITELIST_ACK`.
/// Case (assert: m_vecInviteUser >> m_iCurPage).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaGetInviteListAck {
    pub result: u32,
    // m_vecInviteUser (the 5061/2025 member struct)
    pub users: Vec<RoomMemberInfo>,
    // m_iCurPage (was missing)
    pub cur_page: u32,
}

impl Default for ArenaGetInviteListAck {
    fn default() -> Self {
        Self {
            result: 0,
            users: Vec::new(),
            cur_page: 0,
        }
    }
}

impl ArenaGetInviteListAck {
    pub const OPCODE: u32 = 2309;
    pub const CLIENT_NAME: &'static str = "eEGS_ARENA_GET_INVITELIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.users.len() as u32);
        for item in &self.users {
            item.encode(w);
        }
        w.write_u32(self.cur_page);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.users = r.read_tagged_vector(|r| Ok(RoomMemberInfo::decode(r)?))?;
        out.cur_page = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaGetInviteListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Arena team record (server state; not tied to a recovered reader).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamInfo {
    pub team_id: i64,
    pub team_type: i16,
    pub score: i32,
    pub member_count: i32,
    pub team_name: String,
    pub leader_name: String,
    pub notice: String,
    pub timestamp: u64,
    pub leader_uid: i64,
    pub field10: u32,
    pub field11: u32,
    pub field12: u32,
}

impl Default for ArenaTeamInfo {
    fn default() -> Self {
        Self {
            team_id: 1,
            team_type: 1,
            score: 1000,
            member_count: 1,
            team_name: "Gladiators".to_owned(),
            leader_name: "Leader".to_owned(),
            notice: "Welcome to Arena Team".to_owned(),
            timestamp: 0,
            leader_uid: 0,
            field10: 0,
            field11: 0,
            field12: 0,
        }
    }
}

impl ArenaTeamInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.team_id);
        w.write_i16(self.team_type);
        w.write_i32(self.score);
        w.write_i32(self.member_count);
        w.write_wstring(&self.team_name);
        w.write_wstring(&self.leader_name);
        w.write_wstring(&self.notice);
        w.write_u64(self.timestamp);
        w.write_i64(self.leader_uid);
        w.write_u32(self.field10);
        w.write_u32(self.field11);
        w.write_u32(self.field12);
        w.write_empty_container(Some(crate::jser::TAG_MAP));
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.team_id = r.read_i64()?;
        out.team_type = r.read_i16()?;
        out.score = r.read_i32()?;
        out.member_count = r.read_i32()?;
        out.team_name = r.read_wstring()?;
        out.leader_name = r.read_wstring()?;
        out.notice = r.read_wstring()?;
        out.timestamp = r.read_u64()?;
        out.leader_uid = r.read_i64()?;
        out.field10 = r.read_u32()?;
        out.field11 = r.read_u32()?;
        out.field12 = r.read_u32()?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_MAP))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5269: `eERC_ARENA_TEAM_CREATE_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamCreateReq {
    pub header: u32,
    pub team_name: String,
    pub team_type: i16,
}

impl Default for ArenaTeamCreateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            team_name: "Gladiators".to_owned(),
            team_type: 1,
        }
    }
}

impl ArenaTeamCreateReq {
    pub const OPCODE: u32 = 5269;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_TEAM_CREATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.team_name);
        w.write_i16(self.team_type);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.team_name = r.read_wstring()?;
        out.team_type = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaTeamCreateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5270: `eERC_ARENA_TEAM_CREATE_ACK`.
/// Table case.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamCreateAck {
    pub result: u32,
    pub team_id: i64,
    pub team_type: i16,
    pub score: i32,
    pub member_count: i32,
    pub team_name: String,
    pub leader_name: String,
    pub notice: String,
}

impl Default for ArenaTeamCreateAck {
    fn default() -> Self {
        Self {
            result: 0,
            team_id: 1,
            team_type: 1,
            score: 1000,
            member_count: 1,
            team_name: "Gladiators".to_owned(),
            leader_name: "Leader".to_owned(),
            notice: "Welcome to Arena Team".to_owned(),
        }
    }
}

impl ArenaTeamCreateAck {
    pub const OPCODE: u32 = 5270;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_TEAM_CREATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_i64(self.team_id);
        w.write_i16(self.team_type);
        w.write_i32(self.score);
        w.write_i32(self.member_count);
        w.write_wstring(&self.team_name);
        w.write_wstring(&self.leader_name);
        w.write_wstring(&self.notice);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.team_id = r.read_i64()?;
        out.team_type = r.read_i16()?;
        out.score = r.read_i32()?;
        out.member_count = r.read_i32()?;
        out.team_name = r.read_wstring()?;
        out.leader_name = r.read_wstring()?;
        out.notice = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaTeamCreateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5271: `eERC_ARENA_TEAM_JOIN_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamJoinReq {
    pub header: u32,
    pub team_id: i64,
}

impl Default for ArenaTeamJoinReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            team_id: 1,
        }
    }
}

impl ArenaTeamJoinReq {
    pub const OPCODE: u32 = 5271;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_TEAM_JOIN_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.team_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.team_id = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaTeamJoinReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5272: `eERC_ARENA_TEAM_JOIN_ACK`.
/// Table case.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamJoinAck {
    pub result: u32,
    pub team_id: i64,
    pub team_type: i16,
    pub score: i32,
    pub member_count: i32,
    pub team_name: String,
    pub leader_name: String,
    pub notice: String,
}

impl Default for ArenaTeamJoinAck {
    fn default() -> Self {
        Self {
            result: 0,
            team_id: 1,
            team_type: 1,
            score: 1000,
            member_count: 2,
            team_name: "Gladiators".to_owned(),
            leader_name: "Leader".to_owned(),
            notice: "Welcome to Arena Team".to_owned(),
        }
    }
}

impl ArenaTeamJoinAck {
    pub const OPCODE: u32 = 5272;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_TEAM_JOIN_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_i64(self.team_id);
        w.write_i16(self.team_type);
        w.write_i32(self.score);
        w.write_i32(self.member_count);
        w.write_wstring(&self.team_name);
        w.write_wstring(&self.leader_name);
        w.write_wstring(&self.notice);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.team_id = r.read_i64()?;
        out.team_type = r.read_i16()?;
        out.score = r.read_i32()?;
        out.member_count = r.read_i32()?;
        out.team_name = r.read_wstring()?;
        out.leader_name = r.read_wstring()?;
        out.notice = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaTeamJoinAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5274: `eERC_ARENA_TEAM_LEAVE_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamLeaveReq {
    pub header: u32,
}

impl Default for ArenaTeamLeaveReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl ArenaTeamLeaveReq {
    pub const OPCODE: u32 = 5274;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_TEAM_LEAVE_REQ";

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

impl crate::Message for ArenaTeamLeaveReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5275: `eERC_ARENA_TEAM_LEAVE_ACK`.
/// Table case: result, 14 raw bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamLeaveAck {
    pub result: u32,
    // jNotInfo, shared raw record a client routine
    pub leave_info: [u8; 14],
}

impl Default for ArenaTeamLeaveAck {
    fn default() -> Self {
        Self {
            result: 0,
            leave_info: [0u8; 14],
        }
    }
}

impl ArenaTeamLeaveAck {
    pub const OPCODE: u32 = 5275;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_TEAM_LEAVE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_bytes(&self.leave_info);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.leave_info = r.read_array::<14>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaTeamLeaveAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Ladder entry, a client routine (66 bytes). Row renderer a client routine draws
/// "name (server name)", class, level, UI_3078 "%d wins", rating and UI_ARN_030
/// "%d Consecutive Wins"; +0x32/+0x36 are not read there (order as LeagueArenaCharInfo).
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueRankEntry {
    pub rank: u32,
    pub char_uid: u64,
    pub char_name: String,
    // +0x28 looked up in the server list (AppPage 0xB); unknown ids show GAME_434 "Other server"
    pub server_id: u32,
    // +0x2C
    pub char_class: u8,
    // +0x2D
    pub char_level: u8,
    // +0x2E UI_3078 "%d wins"
    pub wins: u32,
    // +0x32 not drawn by the row
    pub losses: u32,
    // +0x36 not drawn by the row
    pub draws: u32,
    // +0x3A drawn as a number
    pub rating: u32,
    // +0x3E UI_ARN_030 "%d Consecutive Wins"
    pub win_streak: u32,
}

impl Default for LeagueRankEntry {
    fn default() -> Self {
        Self {
            rank: 1,
            char_uid: 0,
            char_name: String::new(),
            server_id: 1,
            char_class: 0,
            char_level: 1,
            wins: 0,
            losses: 0,
            draws: 0,
            rating: 1300,
            win_streak: 0,
        }
    }
}

impl LeagueRankEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.rank);
        w.write_u64(self.char_uid);
        w.write_wstring(&self.char_name);
        w.write_u32(self.server_id);
        w.write_u8(self.char_class);
        w.write_u8(self.char_level);
        w.write_u32(self.wins);
        w.write_u32(self.losses);
        w.write_u32(self.draws);
        w.write_u32(self.rating);
        w.write_u32(self.win_streak);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.rank = r.read_u32()?;
        out.char_uid = r.read_u64()?;
        out.char_name = r.read_wstring()?;
        out.server_id = r.read_u32()?;
        out.char_class = r.read_u8()?;
        out.char_level = r.read_u8()?;
        out.wins = r.read_u32()?;
        out.losses = r.read_u32()?;
        out.draws = r.read_u32()?;
        out.rating = r.read_u32()?;
        out.win_streak = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2550: `eEGS_LEAGUE_SEASON_ARENA_GET_RANK_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueSeasonArenaGetRankReq {
    pub header: u32,
    pub season_id: i32,
}

impl Default for LeagueSeasonArenaGetRankReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            season_id: 1,
        }
    }
}

impl LeagueSeasonArenaGetRankReq {
    pub const OPCODE: u32 = 2550;
    pub const CLIENT_NAME: &'static str = "eEGS_LEAGUE_SEASON_ARENA_GET_RANK_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.season_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.season_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LeagueSeasonArenaGetRankReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2551: `eEGS_LEAGUE_SEASON_ARENA_GET_RANK_ACK`.
/// Case (assert: nPageIdx >> m_vecSeasonRank >> jSeasonBeginTime).
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueSeasonArenaGetRankAck {
    pub result: u32,
    // nPageIdx (named season_id by the earlier server)
    pub season_id: i32,
    // m_vecSeasonRank
    pub ranks: Vec<LeagueRankEntry>,
    // jSeasonBeginTime
    pub season_begin_time: DateTime6,
}

impl Default for LeagueSeasonArenaGetRankAck {
    fn default() -> Self {
        Self {
            result: 0,
            season_id: 1,
            ranks: Vec::new(),
            season_begin_time: DateTime6::default(),
        }
    }
}

impl LeagueSeasonArenaGetRankAck {
    pub const OPCODE: u32 = 2551;
    pub const CLIENT_NAME: &'static str = "eEGS_LEAGUE_SEASON_ARENA_GET_RANK_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_i32(self.season_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.ranks.len() as u32);
        for item in &self.ranks {
            item.encode(w);
        }
        self.season_begin_time.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.season_id = r.read_i32()?;
        out.ranks = r.read_tagged_vector(|r| Ok(LeagueRankEntry::decode(r)?))?;
        out.season_begin_time = DateTime6::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LeagueSeasonArenaGetRankAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2552: `eEGS_LEAGUE_SEASON_ARENA_GET_MY_RANK_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueSeasonArenaGetMyRankReq {
    pub header: u32,
    pub season_id: i32,
}

impl Default for LeagueSeasonArenaGetMyRankReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            season_id: 1,
        }
    }
}

impl LeagueSeasonArenaGetMyRankReq {
    pub const OPCODE: u32 = 2552;
    pub const CLIENT_NAME: &'static str = "eEGS_LEAGUE_SEASON_ARENA_GET_MY_RANK_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.season_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.season_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LeagueSeasonArenaGetMyRankReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2553: `eEGS_LEAGUE_SEASON_ARENA_GET_MY_RANK_ACK`.
/// Table case: shown only when the player's win+lose+draw
/// (JUser +0x2A4/+0x2A8/+0x2AC) exceeds 9; a negative rank shows UI_2933 "Not ranked",
/// otherwise UI_2364 "%d place".
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueSeasonArenaGetMyRankAck {
    pub result: u32,
    pub my_rank: i32,
}

impl Default for LeagueSeasonArenaGetMyRankAck {
    fn default() -> Self {
        Self {
            result: 0,
            my_rank: -1,
        }
    }
}

impl LeagueSeasonArenaGetMyRankAck {
    pub const OPCODE: u32 = 2553;
    pub const CLIENT_NAME: &'static str = "eEGS_LEAGUE_SEASON_ARENA_GET_MY_RANK_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_i32(self.my_rank);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.my_rank = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LeagueSeasonArenaGetMyRankAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2537: `eEGS_LEAGUE_SEASON_CHAR_AWARD_NOT`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueSeasonCharAwardNot {
    pub season_id: i32,
    // A client routine
    pub awards: std::collections::BTreeMap<u32, u32>,
}

impl Default for LeagueSeasonCharAwardNot {
    fn default() -> Self {
        Self {
            season_id: 0,
            awards: std::collections::BTreeMap::new(),
        }
    }
}

impl LeagueSeasonCharAwardNot {
    pub const OPCODE: u32 = 2537;
    pub const CLIENT_NAME: &'static str = "eEGS_LEAGUE_SEASON_CHAR_AWARD_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.season_id);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.awards.len() as u32);
        for (k, v) in &self.awards {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_u32(*v);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.season_id = r.read_i32()?;
        out.awards = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LeagueSeasonCharAwardNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2538: `eEGS_LEAGUE_SEASON_GUILD_AWARD_NOT`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueSeasonGuildAwardNot {
    // same pair reader as 2537
    pub guild_awards: std::collections::BTreeMap<u32, u32>,
}

impl Default for LeagueSeasonGuildAwardNot {
    fn default() -> Self {
        Self {
            guild_awards: std::collections::BTreeMap::new(),
        }
    }
}

impl LeagueSeasonGuildAwardNot {
    pub const OPCODE: u32 = 2538;
    pub const CLIENT_NAME: &'static str = "eEGS_LEAGUE_SEASON_GUILD_AWARD_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.guild_awards.len() as u32);
        for (k, v) in &self.guild_awards {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_u32(*v);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.guild_awards = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LeagueSeasonGuildAwardNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2715: `eEGS_MINIGAME_GBB_START_REQ`.
/// Sender writes no fields (Rock-Paper-Scissors minigame).
#[derive(Debug, Clone, PartialEq)]
pub struct MinigameGbbStartReq {
    pub header: u32,
}

impl Default for MinigameGbbStartReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl MinigameGbbStartReq {
    pub const OPCODE: u32 = 2715;
    pub const CLIENT_NAME: &'static str = "eEGS_MINIGAME_GBB_START_REQ";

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

impl crate::Message for MinigameGbbStartReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2716: `eEGS_MINIGAME_GBB_START_ACK`.
/// Reply to 2715.
#[derive(Debug, Clone, PartialEq)]
pub struct MinigameGbbStartAck {
    pub result: u32,
}

impl Default for MinigameGbbStartAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl MinigameGbbStartAck {
    pub const OPCODE: u32 = 2716;
    pub const CLIENT_NAME: &'static str = "eEGS_MINIGAME_GBB_START_ACK";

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

impl crate::Message for MinigameGbbStartAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2717: `eEGS_GBB_CHALLENGE_REQ`.
/// Sender: choice (0/1/2).
#[derive(Debug, Clone, PartialEq)]
pub struct GbbChallengeReq {
    pub header: u32,
    pub choice: i16,
}

impl Default for GbbChallengeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            choice: 0,
        }
    }
}

impl GbbChallengeReq {
    pub const OPCODE: u32 = 2717;
    pub const CLIENT_NAME: &'static str = "eEGS_GBB_CHALLENGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.choice);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.choice = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GbbChallengeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2718: `eEGS_GBB_CHALLENGE_ACK`.
/// Reply to 2717.
#[derive(Debug, Clone, PartialEq)]
pub struct GbbChallengeAck {
    pub result: u32,
    pub server_choice: i16,
    pub outcome: i16,
}

impl Default for GbbChallengeAck {
    fn default() -> Self {
        Self {
            result: 0,
            server_choice: 0,
            outcome: 0,
        }
    }
}

impl GbbChallengeAck {
    pub const OPCODE: u32 = 2718;
    pub const CLIENT_NAME: &'static str = "eEGS_GBB_CHALLENGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_i16(self.server_choice);
        w.write_i16(self.outcome);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.server_choice = r.read_i16()?;
        out.outcome = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GbbChallengeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2719: `eEGS_GBB_GIVEUP_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct GbbGiveupReq {
    pub header: u32,
}

impl Default for GbbGiveupReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl GbbGiveupReq {
    pub const OPCODE: u32 = 2719;
    pub const CLIENT_NAME: &'static str = "eEGS_GBB_GIVEUP_REQ";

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

impl crate::Message for GbbGiveupReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2720: `eEGS_GBB_GIVEUP_ACK`.
/// Reply to 2719.
#[derive(Debug, Clone, PartialEq)]
pub struct GbbGiveupAck {
    pub result: u32,
}

impl Default for GbbGiveupAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GbbGiveupAck {
    pub const OPCODE: u32 = 2720;
    pub const CLIENT_NAME: &'static str = "eEGS_GBB_GIVEUP_ACK";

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

impl crate::Message for GbbGiveupAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5135: `eERC_ARENA_SQUARE_CHANGE_RELAY_ADDRESS_NOT`.
/// Handler (assert: *m_spArenaSquareP2PAddr, struct).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaSquareChangeRelayAddressNot {
    // *m_spArenaSquareP2PAddr: IPv4 + u16 port (reads 6 bytes; was raw[24])
    pub p2p_address: [u8; 6],
}

impl Default for ArenaSquareChangeRelayAddressNot {
    fn default() -> Self {
        Self {
            p2p_address: [0u8; 6],
        }
    }
}

impl ArenaSquareChangeRelayAddressNot {
    pub const OPCODE: u32 = 5135;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_SQUARE_CHANGE_RELAY_ADDRESS_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bytes(&self.p2p_address);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.p2p_address = r.read_array::<6>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaSquareChangeRelayAddressNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2472: `eEGS_ARENA_RANDOM_MATCHING_USER_CNT_NOT`.
/// Handler (assert: m_vecSeasonRankTop >> m_jSeasonBeginTime).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaRandomMatchingUserCntNot {
    // m_vecSeasonRankTop
    pub season_rank_top: Vec<LeagueRankEntry>,
    // m_jSeasonBeginTime (12 bytes, DateTime6 layout as in 2551)
    pub season_begin_time: DateTime6,
}

impl Default for ArenaRandomMatchingUserCntNot {
    fn default() -> Self {
        Self {
            season_rank_top: Vec::new(),
            season_begin_time: DateTime6::default(),
        }
    }
}

impl ArenaRandomMatchingUserCntNot {
    pub const OPCODE: u32 = 2472;
    pub const CLIENT_NAME: &'static str = "eEGS_ARENA_RANDOM_MATCHING_USER_CNT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.season_rank_top.len() as u32);
        for item in &self.season_rank_top {
            item.encode(w);
        }
        self.season_begin_time.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.season_rank_top = r.read_tagged_vector(|r| Ok(LeagueRankEntry::decode(r)?))?;
        out.season_begin_time = DateTime6::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaRandomMatchingUserCntNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2556: `eEGS_LEAGUE_SEASON_ARENA_CHARSTAT_UPDATE_REQ`.
/// Update league arena season char stats -> 2557.
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueSeasonArenaCharStatUpdateReq {
    pub header: u32,
    pub season_stat: std::collections::BTreeMap<String, i16>,
}

impl Default for LeagueSeasonArenaCharStatUpdateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            season_stat: std::collections::BTreeMap::new(),
        }
    }
}

impl LeagueSeasonArenaCharStatUpdateReq {
    pub const OPCODE: u32 = 2556;
    pub const CLIENT_NAME: &'static str = "eEGS_LEAGUE_SEASON_ARENA_CHARSTAT_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.season_stat.len() as u32);
        for (k, v) in &self.season_stat {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_wstring(&k);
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
        out.season_stat = r.read_tagged_map(|r| Ok(r.read_wstring()?), |r| Ok(r.read_i16()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LeagueSeasonArenaCharStatUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2557: `eEGS_LEAGUE_SEASON_ARENA_CHARSTAT_UPDATE_ACK`.
/// Handler (assert: jInfo.m_mapSeasonStat, map<wstr, i16>).
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueSeasonArenaCharStatUpdateAck {
    pub result: u32,
    pub season_stat: std::collections::BTreeMap<String, i16>,
}

impl Default for LeagueSeasonArenaCharStatUpdateAck {
    fn default() -> Self {
        Self {
            result: 0,
            season_stat: std::collections::BTreeMap::new(),
        }
    }
}

impl LeagueSeasonArenaCharStatUpdateAck {
    pub const OPCODE: u32 = 2557;
    pub const CLIENT_NAME: &'static str = "eEGS_LEAGUE_SEASON_ARENA_CHARSTAT_UPDATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.season_stat.len() as u32);
        for (k, v) in &self.season_stat {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_wstring(&k);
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
        out.result = r.read_u32()?;
        if out.result != 0 { return Ok(out); }
        out.season_stat = r.read_tagged_map(|r| Ok(r.read_wstring()?), |r| Ok(r.read_i16()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LeagueSeasonArenaCharStatUpdateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2561: `eEGS_LEAGUE_SEASON_ARENA_CHARSTAT_INIT_REQ`.
/// Reset league arena season char stats -> 2562.
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueSeasonArenaCharStatInitReq {
    pub header: u32,
}

impl Default for LeagueSeasonArenaCharStatInitReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl LeagueSeasonArenaCharStatInitReq {
    pub const OPCODE: u32 = 2561;
    pub const CLIENT_NAME: &'static str = "eEGS_LEAGUE_SEASON_ARENA_CHARSTAT_INIT_REQ";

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

impl crate::Message for LeagueSeasonArenaCharStatInitReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2562: `eEGS_LEAGUE_SEASON_ARENA_CHARSTAT_INIT_ACK`.
/// Handler (assert: nCurAr >> nSeasonInitStatCnt).
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueSeasonArenaCharStatInitAck {
    pub result: u32,
    pub cur_ar: i64,
    pub season_init_stat_cnt: i32,
}

impl Default for LeagueSeasonArenaCharStatInitAck {
    fn default() -> Self {
        Self {
            result: 0,
            cur_ar: 0,
            season_init_stat_cnt: 0,
        }
    }
}

impl LeagueSeasonArenaCharStatInitAck {
    pub const OPCODE: u32 = 2562;
    pub const CLIENT_NAME: &'static str = "eEGS_LEAGUE_SEASON_ARENA_CHARSTAT_INIT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.cur_ar);
        w.write_i32(self.season_init_stat_cnt);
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
        out.season_init_stat_cnt = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for LeagueSeasonArenaCharStatInitAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5139: `eERC_ARENA_LEAVE_SQUARE_REQ`.
/// Leave arena square -> 5140 ArenaLeaveSquareAck.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaLeaveSquareReq {
}

impl Default for ArenaLeaveSquareReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl ArenaLeaveSquareReq {
    pub const OPCODE: u32 = 5139;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_LEAVE_SQUARE_REQ";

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

impl crate::Message for ArenaLeaveSquareReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5140: `eERC_ARENA_LEAVE_SQUARE_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaLeaveSquareAck {
    pub result: u32,
}

impl Default for ArenaLeaveSquareAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl ArenaLeaveSquareAck {
    pub const OPCODE: u32 = 5140;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_LEAVE_SQUARE_ACK";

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

impl crate::Message for ArenaLeaveSquareAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5141: `eERC_ARENA_LEAVE_LAYER_NOT`.
/// Handler (assert: nLeaveCharUID).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaLeaveLayerNot {
    pub result: u32,
    pub leave_char_uid: i64,
}

impl Default for ArenaLeaveLayerNot {
    fn default() -> Self {
        Self {
            result: 0,
            leave_char_uid: 0,
        }
    }
}

impl ArenaLeaveLayerNot {
    pub const OPCODE: u32 = 5141;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_LEAVE_LAYER_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.leave_char_uid);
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
        out.leave_char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaLeaveLayerNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5142: `eERC_ARENA_JOIN_LAYER_REQ`.
/// Join arena square layer -> 5143.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaJoinLayerReq {
    pub header: u32,
    pub layer_net_id: i64,
}

impl Default for ArenaJoinLayerReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            layer_net_id: 0,
        }
    }
}

impl ArenaJoinLayerReq {
    pub const OPCODE: u32 = 5142;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_JOIN_LAYER_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.layer_net_id);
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
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaJoinLayerReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5143: `eERC_ARENA_JOIN_LAYER_ACK`.
/// Handler (assert: nJoinArenaSquareUID >> nJoinLayerNetID >> nJoinSquareUID).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaJoinLayerAck {
    pub result: u32,
    pub arena_square_uid: i64,
    pub join_layer_net_id: i64,
    pub join_square_uid: i64,
}

impl Default for ArenaJoinLayerAck {
    fn default() -> Self {
        Self {
            result: 0,
            arena_square_uid: 0,
            join_layer_net_id: 0,
            join_square_uid: 0,
        }
    }
}

impl ArenaJoinLayerAck {
    pub const OPCODE: u32 = 5143;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_JOIN_LAYER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.arena_square_uid);
        w.write_i64(self.join_layer_net_id);
        w.write_i64(self.join_square_uid);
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
        out.arena_square_uid = r.read_i64()?;
        out.join_layer_net_id = r.read_i64()?;
        out.join_square_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaJoinLayerAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5144: `eERC_ARENA_JOIN_LAYER_NOT`.
/// Handler (assert: vecPageCharTemp).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaJoinLayerNot {
    pub players: Vec<PageCharTemp>,
}

impl Default for ArenaJoinLayerNot {
    fn default() -> Self {
        Self {
            players: Vec::new(),
        }
    }
}

impl ArenaJoinLayerNot {
    pub const OPCODE: u32 = 5144;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_JOIN_LAYER_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.players.len() as u32);
        for item in &self.players {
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
        out.players = r.read_tagged_vector(|r| Ok(PageCharTemp::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaJoinLayerNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5150: `eERC_ARENA_LEAVE_ROOM_NOT`.
/// Handler (assert: jNot, struct: 14 raw bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaLeaveRoomNot {
    pub result: u32,
    pub leave_info: [u8; 14],
}

impl Default for ArenaLeaveRoomNot {
    fn default() -> Self {
        Self {
            result: 0,
            leave_info: [0u8; 14],
        }
    }
}

impl ArenaLeaveRoomNot {
    pub const OPCODE: u32 = 5150;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_LEAVE_ROOM_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_bytes(&self.leave_info);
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
        out.leave_info = r.read_array::<14>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaLeaveRoomNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5163: `eERC_ARENA_BANISH_USER_REQ`.
/// Kick member from arena room -> 5164.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaBanishUserReq {
    pub header: u32,
    pub target_uid: i64,
}

impl Default for ArenaBanishUserReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_uid: 0,
        }
    }
}

impl ArenaBanishUserReq {
    pub const OPCODE: u32 = 5163;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_BANISH_USER_REQ";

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

impl crate::Message for ArenaBanishUserReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5164: `eERC_ARENA_BANISH_USER_ACK`.
/// Handler (assert: jNot, struct: 14 raw bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaBanishUserAck {
    pub result: u32,
    pub banish_info: [u8; 14],
}

impl Default for ArenaBanishUserAck {
    fn default() -> Self {
        Self {
            result: 0,
            banish_info: [0u8; 14],
        }
    }
}

impl ArenaBanishUserAck {
    pub const OPCODE: u32 = 5164;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_BANISH_USER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_bytes(&self.banish_info);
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
        out.banish_info = r.read_array::<14>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaBanishUserAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5168: `eERC_ARENA_CHANGE_ROOMHOST_REQ`.
/// Change arena room host -> 5169.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaChangeRoomHostReq {
    pub header: u32,
    pub new_host_uid: i64,
}

impl Default for ArenaChangeRoomHostReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            new_host_uid: 0,
        }
    }
}

impl ArenaChangeRoomHostReq {
    pub const OPCODE: u32 = 5168;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_CHANGE_ROOMHOST_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.new_host_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.new_host_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaChangeRoomHostReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5169: `eERC_ARENA_CHANGE_ROOMHOST_ACK`.
/// Handler (assert: nChangeNewHostUID).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaChangeRoomHostAck {
    pub result: u32,
    pub new_host_uid: i64,
}

impl Default for ArenaChangeRoomHostAck {
    fn default() -> Self {
        Self {
            result: 0,
            new_host_uid: 0,
        }
    }
}

impl ArenaChangeRoomHostAck {
    pub const OPCODE: u32 = 5169;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_CHANGE_ROOMHOST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.new_host_uid);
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
        out.new_host_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaChangeRoomHostAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5172: `eERC_ARENA_START_GAME_REQ`.
/// Start arena match -> 5173.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaStartGameReq {
    pub header: u32,
}

impl Default for ArenaStartGameReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl ArenaStartGameReq {
    pub const OPCODE: u32 = 5172;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_START_GAME_REQ";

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

impl crate::Message for ArenaStartGameReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5173: `eERC_ARENA_START_GAME_ACK`.
/// Handler (assert: nRandSync >> nPlayedMapID >> mapLearnSkill >> mapSubCharInfo >> mapQuickSlot >> mapLeagueArenaCharInfo >> mapProficiency).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaStartGameAck {
    pub result: u32,
    pub rand_sync: i32,
    pub played_map_id: i32,
    // mapLearnSkill (the 5014 peer_skills reader)
    pub learn_skills: std::collections::BTreeMap<i64, std::collections::BTreeMap<u16, LearnedSkill>>,
    // mapQuickSlot (i64, quickslot vector)
    pub quick_slots: std::collections::BTreeMap<i64, Vec<QuickSlot>>,
    // mapLeagueArenaCharInfo
    pub league_infos: std::collections::BTreeMap<i64, LeagueArenaCharInfo>,
    // mapProficiency
    pub proficiencies: std::collections::BTreeMap<i64, Vec<f32>>,
}

impl Default for ArenaStartGameAck {
    fn default() -> Self {
        Self {
            result: 0,
            rand_sync: 0,
            played_map_id: 0,
            learn_skills: std::collections::BTreeMap::new(),
            quick_slots: std::collections::BTreeMap::new(),
            league_infos: std::collections::BTreeMap::new(),
            proficiencies: std::collections::BTreeMap::new(),
        }
    }
}

impl ArenaStartGameAck {
    pub const OPCODE: u32 = 5173;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_START_GAME_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.rand_sync);
        w.write_i32(self.played_map_id);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.learn_skills.len() as u32);
        for (k, v) in &self.learn_skills {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_u8(crate::jser::TAG_MAP);
            w.write_varuint((*v).len() as u32);
            for (k, v) in &(*v) {
                w.write_u8(crate::jser::TAG_PAIR);
                w.write_u16(*k);
                v.encode(w);
            }
        }
        w.write_empty_container(Some(crate::jser::TAG_MAP));
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.quick_slots.len() as u32);
        for (k, v) in &self.quick_slots {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_u8(crate::jser::TAG_VECTOR);
            w.write_varuint((*v).len() as u32);
            for item in &(*v) {
                item.encode(w);
            }
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.league_infos.len() as u32);
        for (k, v) in &self.league_infos {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.proficiencies.len() as u32);
        for (k, v) in &self.proficiencies {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_u8(crate::jser::TAG_VECTOR);
            w.write_varuint((*v).len() as u32);
            for item in &(*v) {
                w.write_f32(*item);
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
        out.result = r.read_u32()?;
        if out.result != 0 { return Ok(out); }
        out.rand_sync = r.read_i32()?;
        out.played_map_id = r.read_i32()?;
        out.learn_skills = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?))?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_MAP))?;
        out.quick_slots = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_tagged_vector(|r| Ok(QuickSlot::decode(r)?))?))?;
        out.league_infos = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(LeagueArenaCharInfo::decode(r)?))?;
        out.proficiencies = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_tagged_vector(|r| Ok(r.read_f32()?))?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaStartGameAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5179: `eERC_ARENA_FINISH_GAME_NOT`.
/// Handler (assert: vecResultInfo >> mapArenaCharInfo >> mapLeagueArenaCharInfo >> nArenaType >> nArenaMode >> sStreakWin).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaFinishGameNot {
    pub result: u32,
    // mapArenaCharInfo
    pub arena_info: std::collections::BTreeMap<i64, ArenaGradeInfo>,
    // mapLeagueArenaCharInfo
    pub league_info: std::collections::BTreeMap<i64, LeagueArenaCharInfo>,
    // nArenaType
    pub arena_type: i32,
    // nArenaMode
    pub arena_mode: i32,
    // sStreakWin
    pub streak_win: i16,
}

impl Default for ArenaFinishGameNot {
    fn default() -> Self {
        Self {
            result: 0,
            arena_info: std::collections::BTreeMap::new(),
            league_info: std::collections::BTreeMap::new(),
            arena_type: -1,
            arena_mode: -1,
            streak_win: -1,
        }
    }
}

impl ArenaFinishGameNot {
    pub const OPCODE: u32 = 5179;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_FINISH_GAME_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.arena_info.len() as u32);
        for (k, v) in &self.arena_info {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.league_info.len() as u32);
        for (k, v) in &self.league_info {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            v.encode(w);
        }
        w.write_i32(self.arena_type);
        w.write_i32(self.arena_mode);
        w.write_i16(self.streak_win);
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
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        out.arena_info = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(ArenaGradeInfo::decode(r)?))?;
        out.league_info = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(LeagueArenaCharInfo::decode(r)?))?;
        out.arena_type = r.read_i32()?;
        out.arena_mode = r.read_i32()?;
        out.streak_win = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaFinishGameNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5180: `eERC_ARENA_FINISH_GAME_REQ`.
/// Sender writes opcode 0x143C with no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaFinishGameReq {
}

impl Default for ArenaFinishGameReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl ArenaFinishGameReq {
    pub const OPCODE: u32 = 5180;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_FINISH_GAME_REQ";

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

impl crate::Message for ArenaFinishGameReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5182: `eERC_ARENA_READY_GAME_REQ`.
/// Toggle arena match ready -> 5183.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaReadyGameReq {
    pub header: u32,
    pub is_ready: bool,
}

impl Default for ArenaReadyGameReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            is_ready: true,
        }
    }
}

impl ArenaReadyGameReq {
    pub const OPCODE: u32 = 5182;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_READY_GAME_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_bool(self.is_ready);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.is_ready = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaReadyGameReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5183: `eERC_ARENA_READY_GAME_ACK`.
/// Handler (assert: nCharUID >> bIsReady).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaReadyGameAck {
    pub result: u32,
    pub char_uid: i64,
    pub is_ready: bool,
}

impl Default for ArenaReadyGameAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            is_ready: false,
        }
    }
}

impl ArenaReadyGameAck {
    pub const OPCODE: u32 = 5183;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_READY_GAME_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.char_uid);
        w.write_bool(self.is_ready);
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
        out.is_ready = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaReadyGameAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5202: `eERC_ARENA_RANDOM_MATCHING_REQUEST_REQ`.
/// Queue for arena random matching -> 5203.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaRandomMatchingRequestReq {
    pub header: u32,
    pub match_type: i32,
}

impl Default for ArenaRandomMatchingRequestReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            match_type: 1,
        }
    }
}

impl ArenaRandomMatchingRequestReq {
    pub const OPCODE: u32 = 5202;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_RANDOM_MATCHING_REQUEST_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.match_type);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.match_type = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaRandomMatchingRequestReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5203: `eERC_ARENA_RANDOM_MATCHING_REQUEST_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaRandomMatchingRequestAck {
    pub result: u32,
}

impl Default for ArenaRandomMatchingRequestAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl ArenaRandomMatchingRequestAck {
    pub const OPCODE: u32 = 5203;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_RANDOM_MATCHING_REQUEST_ACK";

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

impl crate::Message for ArenaRandomMatchingRequestAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5220: `eERC_ARENA_RANDOM_MATCHING_INIT_ACK`.
/// Handler (empty body).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaRandomMatchingInitAck {
}

impl Default for ArenaRandomMatchingInitAck {
    fn default() -> Self {
        Self {
        }
    }
}

impl ArenaRandomMatchingInitAck {
    pub const OPCODE: u32 = 5220;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_RANDOM_MATCHING_INIT_ACK";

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

impl crate::Message for ArenaRandomMatchingInitAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5226: `eERC_ARENA_SELECT_SUB_CHAR_ACK`.
/// Handler (assert: nSessionUID >> jSubCharInfo).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaSelectSubCharAck {
    pub result: u32,
    pub session_uid: i64,
    pub sub_char_info: RoomMemberInfo,
}

impl Default for ArenaSelectSubCharAck {
    fn default() -> Self {
        Self {
            result: 0,
            session_uid: 0,
            sub_char_info: RoomMemberInfo::default(),
        }
    }
}

impl ArenaSelectSubCharAck {
    pub const OPCODE: u32 = 5226;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_SELECT_SUB_CHAR_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.session_uid);
        self.sub_char_info.encode(w);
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
        out.session_uid = r.read_i64()?;
        out.sub_char_info = RoomMemberInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaSelectSubCharAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5265: `eERC_ARENA_CHANGE_ROOMCHAR_INFO_REQ`.
/// Change arena room team/ready -> 5266.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaChangeRoomCharInfoReq {
    pub header: u32,
    pub team_id: i32,
    pub is_ready: bool,
}

impl Default for ArenaChangeRoomCharInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            team_id: 0,
            is_ready: false,
        }
    }
}

impl ArenaChangeRoomCharInfoReq {
    pub const OPCODE: u32 = 5265;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_CHANGE_ROOMCHAR_INFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.team_id);
        w.write_bool(self.is_ready);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.team_id = r.read_i32()?;
        out.is_ready = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaChangeRoomCharInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// A client routine reads the i16 slot key and
/// A client routine reads this value.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaSlotInfo {
    // A client routine checks this before showing the occupant
    pub is_active: bool,
    // A client routine resolves this UID
    pub occupant_uid: i64,
}

impl Default for ArenaSlotInfo {
    fn default() -> Self {
        Self {
            is_active: true,
            occupant_uid: -1,
        }
    }
}

impl ArenaSlotInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bool(self.is_active);
        w.write_i64(self.occupant_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.is_active = r.read_bool()?;
        out.occupant_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5266: `eERC_ARENA_CHANGE_ROOMCHAR_INFO_ACK`.
/// Handler (assert: nCharUID >> nTeamID >> mapSlotInfo >> bIsReady).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaChangeRoomCharInfoAck {
    pub result: u32,
    pub char_uid: i64,
    pub team_id: i32,
    // mapSlotInfo
    pub slots: std::collections::BTreeMap<i16, ArenaSlotInfo>,
    pub is_ready: bool,
}

impl Default for ArenaChangeRoomCharInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            team_id: 0,
            slots: std::collections::BTreeMap::new(),
            is_ready: false,
        }
    }
}

impl ArenaChangeRoomCharInfoAck {
    pub const OPCODE: u32 = 5266;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_CHANGE_ROOMCHAR_INFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.char_uid);
        w.write_i32(self.team_id);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.slots.len() as u32);
        for (k, v) in &self.slots {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i16(*k);
            v.encode(w);
        }
        w.write_bool(self.is_ready);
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
        out.team_id = r.read_i32()?;
        out.slots = r.read_tagged_map(|r| Ok(r.read_i16()?), |r| Ok(ArenaSlotInfo::decode(r)?))?;
        out.is_ready = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaChangeRoomCharInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5267: `eERC_ARENA_CHANGE_SLOTCHAR_INFO_REQ`.
/// Change arena room slot -> 5268.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaChangeSlotCharInfoReq {
    pub header: u32,
    pub slot_idx: i16,
}

impl Default for ArenaChangeSlotCharInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            slot_idx: 0,
        }
    }
}

impl ArenaChangeSlotCharInfoReq {
    pub const OPCODE: u32 = 5267;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_CHANGE_SLOTCHAR_INFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.slot_idx);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.slot_idx = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaChangeSlotCharInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5268: `eERC_ARENA_CHANGE_SLOTCHAR_INFO_ACK`.
/// Handler (assert: m_spCurRoom->m_mapSlotInfo).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaChangeSlotCharInfoAck {
    pub result: u32,
    // m_mapSlotInfo
    pub slots: std::collections::BTreeMap<i16, ArenaSlotInfo>,
}

impl Default for ArenaChangeSlotCharInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            slots: std::collections::BTreeMap::new(),
        }
    }
}

impl ArenaChangeSlotCharInfoAck {
    pub const OPCODE: u32 = 5268;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_CHANGE_SLOTCHAR_INFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.slots.len() as u32);
        for (k, v) in &self.slots {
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
        out.result = r.read_u32()?;
        if out.result != 0 { return Ok(out); }
        out.slots = r.read_tagged_map(|r| Ok(r.read_i16()?), |r| Ok(ArenaSlotInfo::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaChangeSlotCharInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5276: `eERC_ARENA_TEAM_LEAVE_NOT`.
/// Handler (assert: jNotInfo, struct: 14 raw bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamLeaveNot {
    pub result: u32,
    pub not_info: [u8; 14],
}

impl Default for ArenaTeamLeaveNot {
    fn default() -> Self {
        Self {
            result: 0,
            not_info: [0u8; 14],
        }
    }
}

impl ArenaTeamLeaveNot {
    pub const OPCODE: u32 = 5276;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_TEAM_LEAVE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_bytes(&self.not_info);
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
        out.not_info = r.read_array::<14>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaTeamLeaveNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5282: `eERC_ARENA_TEAM_BANISH_REQ`.
/// Kick member from arena team -> 5283.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamBanishReq {
    pub header: u32,
    pub target_uid: i64,
}

impl Default for ArenaTeamBanishReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_uid: 0,
        }
    }
}

impl ArenaTeamBanishReq {
    pub const OPCODE: u32 = 5282;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_TEAM_BANISH_REQ";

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

impl crate::Message for ArenaTeamBanishReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5283: `eERC_ARENA_TEAM_BANISH_ACK`.
/// Handler (assert: jNotInfo, struct: 14 raw bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamBanishAck {
    pub result: u32,
    pub not_info: [u8; 14],
}

impl Default for ArenaTeamBanishAck {
    fn default() -> Self {
        Self {
            result: 0,
            not_info: [0u8; 14],
        }
    }
}

impl ArenaTeamBanishAck {
    pub const OPCODE: u32 = 5283;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_TEAM_BANISH_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_bytes(&self.not_info);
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
        out.not_info = r.read_array::<14>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaTeamBanishAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5286: `eERC_ARENA_TEAM_CHANGE_HOST_REQ`.
/// Change arena team leader -> 5287.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamChangeHostReq {
    pub header: u32,
    pub new_host_uid: i64,
}

impl Default for ArenaTeamChangeHostReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            new_host_uid: 0,
        }
    }
}

impl ArenaTeamChangeHostReq {
    pub const OPCODE: u32 = 5286;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_TEAM_CHANGE_HOST_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.new_host_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.new_host_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaTeamChangeHostReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5287: `eERC_ARENA_TEAM_CHANGE_HOST_ACK`.
/// Handler (assert: nNewHostUID).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaTeamChangeHostAck {
    pub result: u32,
    pub new_host_uid: i64,
}

impl Default for ArenaTeamChangeHostAck {
    fn default() -> Self {
        Self {
            result: 0,
            new_host_uid: 0,
        }
    }
}

impl ArenaTeamChangeHostAck {
    pub const OPCODE: u32 = 5287;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_TEAM_CHANGE_HOST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.new_host_uid);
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
        out.new_host_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaTeamChangeHostAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5301: `eERC_ARENA_CHANGE_TEAMINFO_REQ`.
/// Change arena team name/type -> 5302.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaChangeTeamInfoReq {
    pub header: u32,
    pub team_type: i32,
    pub team_name: String,
}

impl Default for ArenaChangeTeamInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            team_type: 0,
            team_name: String::new(),
        }
    }
}

impl ArenaChangeTeamInfoReq {
    pub const OPCODE: u32 = 5301;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_CHANGE_TEAMINFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.team_type);
        w.write_wstring(&self.team_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.team_type = r.read_i32()?;
        out.team_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaChangeTeamInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5302: `eERC_ARENA_CHANGE_TEAMINFO_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaChangeTeamInfoAck {
    pub result: u32,
    pub team_type: i32,
    pub team_name: String,
}

impl Default for ArenaChangeTeamInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            team_type: 0,
            team_name: String::new(),
        }
    }
}

impl ArenaChangeTeamInfoAck {
    pub const OPCODE: u32 = 5302;
    pub const CLIENT_NAME: &'static str = "eERC_ARENA_CHANGE_TEAMINFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.team_type);
        w.write_wstring(&self.team_name);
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
        out.team_type = r.read_i32()?;
        out.team_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ArenaChangeTeamInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

