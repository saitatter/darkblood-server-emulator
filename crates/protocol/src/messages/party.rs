// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/party.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood wire messages - Party and Spatial Movement domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};

/// Opcode 5092: `eERC_INVITE_USE_NICK_REQ`.
/// Sender; live: ffffff7f 8a 4d00610067006500 3100 -> "Mage1".
/// The sender waits for no reply; the result reuses 5050.
#[derive(Debug, Clone, PartialEq)]
pub struct InviteUseNickReq {
    pub header: u32,
    pub name: String,
}

impl Default for InviteUseNickReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            name: String::new(),
        }
    }
}

impl InviteUseNickReq {
    pub const OPCODE: u32 = 5092;
    pub const CLIENT_NAME: &'static str = "eERC_INVITE_USE_NICK_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.name);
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
        out.name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for InviteUseNickReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5049: `eERC_INVITE_REQ`.
/// Senders: A client routine.
/// Live 2026-11-21: the first i64 is the target's square UID (key 31 | square id,
/// 0x07C0000000000001); the last is the target character id (2 for Warrior1), as in
/// Lua_OnBtn_Party_Accept (nSquareUID, nCharUID). Using the first made every invite fail.
#[derive(Debug, Clone, PartialEq)]
pub struct PartyInviteReq {
    pub header: u32,
    pub target_square_uid: i64,
    // true in JUserClient::InviteREQ, false in AcceptJoinRoomREQ
    pub is_invite: bool,
    pub target_uid: i64,
}

impl Default for PartyInviteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_square_uid: 0,
            is_invite: false,
            target_uid: 0,
        }
    }
}

impl PartyInviteReq {
    pub const OPCODE: u32 = 5049;
    pub const CLIENT_NAME: &'static str = "eERC_INVITE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.target_square_uid);
        w.write_bool(self.is_invite);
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
        out.target_square_uid = r.read_i64()?;
        out.is_invite = r.read_bool()?;
        out.target_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PartyInviteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5050: `eERC_INVITE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct PartyInviteAck {
    pub result: i32,
}

impl Default for PartyInviteAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl PartyInviteAck {
    pub const OPCODE: u32 = 5050;
    pub const CLIENT_NAME: &'static str = "eERC_INVITE_ACK";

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

impl crate::Message for PartyInviteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5051: `eERC_INVITE_NOT`.
/// Handler. Reader: bool, host summary, room
/// UID, room name, gate, map and difficulty. Room fields use the client's
/// constructor defaults, including the 74-byte block read.
/// The request list stores the room UID as nInviteRoomUID; Accept
/// calls JoinRoomREQ(nInviteRoomUID, nHostSquareUID, nHostCharUID) = a client routine,
/// which sends 5003 for a room UID > 0 and 5054 otherwise. It refuses with
/// JERI_ALREADY_JOIN_CHAR while the GameRoom page +0xAC flag is set.
#[derive(Debug, Clone, PartialEq)]
pub struct PartyInviteNot {
    // host summary (RoomMemberInfo layout)
    pub inviter_square_uid: i64,
    pub inviter_uid: i64,
    // +0x10 RoomMemberInfo flags: bit 0x2 adds property 0x69 to the max stress
    pub inviter_flags: u32,
    pub inviter_name: String,
    pub inviter_class: u8,
    // +0x31: inviter's current stress (gauge; -1 showed "-1/330")
    pub inviter_stress: i16,
    pub inviter_level: u8,
    // +0x8E RoomMemberInfo bool: adds a further max-stress bonus
    pub inviter_stress_bonus: u8,
    // +0x90 nInviteRoomUID
    pub room_uid: i64,
    // +0x98
    pub room_name: String,
    // +0xB4
    pub gate_id: i32,
    // +0xB8
    pub map_id: i32,
    // +0xBC
    pub diff: i16,
}

impl Default for PartyInviteNot {
    fn default() -> Self {
        Self {
            inviter_square_uid: 1,
            inviter_uid: 0,
            inviter_flags: 0,
            inviter_name: String::new(),
            inviter_class: 0,
            inviter_stress: 0,
            inviter_level: 0,
            inviter_stress_bonus: 0,
            room_uid: 0,
            room_name: String::new(),
            gate_id: -1,
            map_id: -1,
            diff: -1,
        }
    }
}

impl PartyInviteNot {
    pub const OPCODE: u32 = 5051;
    pub const CLIENT_NAME: &'static str = "eERC_INVITE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bool(false);
        w.write_i64(self.inviter_square_uid);
        w.write_i64(self.inviter_uid);
        w.write_u32(self.inviter_flags);
        w.write_wstring(&self.inviter_name);
        w.write_u8(self.inviter_class);
        w.write_i16(self.inviter_stress);
        w.write_u8(self.inviter_level);
        w.write_i64(-1);
        w.write_i64(-1);
        w.write_bytes(&[0u8; 74]);
        w.write_u8(self.inviter_stress_bonus);
        w.write_i64(self.room_uid);
        w.write_wstring(&self.room_name);
        w.write_i32(self.gate_id);
        w.write_i32(self.map_id);
        w.write_i16(self.diff);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        let _ = r.read_bool()?;
        out.inviter_square_uid = r.read_i64()?;
        out.inviter_uid = r.read_i64()?;
        out.inviter_flags = r.read_u32()?;
        out.inviter_name = r.read_wstring()?;
        out.inviter_class = r.read_u8()?;
        out.inviter_stress = r.read_i16()?;
        out.inviter_level = r.read_u8()?;
        let _ = r.read_i64()?;
        let _ = r.read_i64()?;
        let _ = r.read_array::<74>()?;
        out.inviter_stress_bonus = r.read_u8()?;
        out.room_uid = r.read_i64()?;
        out.room_name = r.read_wstring()?;
        out.gate_id = r.read_i32()?;
        out.map_id = r.read_i32()?;
        out.diff = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PartyInviteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5054: `eERC_ACCEPT_INVITE_REQ`.
/// Sender: host square UID, then host UID.
#[derive(Debug, Clone, PartialEq)]
pub struct PartyAcceptInviteReq {
    pub header: u32,
    pub host_square_uid: i64,
    pub host_uid: i64,
}

impl Default for PartyAcceptInviteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            host_square_uid: 0,
            host_uid: 0,
        }
    }
}

impl PartyAcceptInviteReq {
    pub const OPCODE: u32 = 5054;
    pub const CLIENT_NAME: &'static str = "eERC_ACCEPT_INVITE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.host_square_uid);
        w.write_i64(self.host_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.host_square_uid = r.read_i64()?;
        out.host_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PartyAcceptInviteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5055: `eERC_ACCEPT_INVITE_ACK`.
/// No client handler in handler_map.txt.
#[derive(Debug, Clone, PartialEq)]
pub struct PartyAcceptInviteAck {
    pub result: i32,
}

impl Default for PartyAcceptInviteAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl PartyAcceptInviteAck {
    pub const OPCODE: u32 = 5055;
    pub const CLIENT_NAME: &'static str = "eERC_ACCEPT_INVITE_ACK";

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

impl crate::Message for PartyAcceptInviteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5056: `eERC_ACCEPT_INVITE_NOT`.
/// No client handler in handler_map.txt; layout is the earlier server's guess.
#[derive(Debug, Clone, PartialEq)]
pub struct PartyAcceptInviteNot {
    pub party_id: i32,
    pub member_uid: i64,
    pub is_leader: bool,
    pub member_name: String,
}

impl Default for PartyAcceptInviteNot {
    fn default() -> Self {
        Self {
            party_id: 0,
            member_uid: 0,
            is_leader: false,
            member_name: String::new(),
        }
    }
}

impl PartyAcceptInviteNot {
    pub const OPCODE: u32 = 5056;
    pub const CLIENT_NAME: &'static str = "eERC_ACCEPT_INVITE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.party_id);
        w.write_i64(self.member_uid);
        w.write_bool(self.is_leader);
        w.write_wstring(&self.member_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.party_id = r.read_i32()?;
        out.member_uid = r.read_i64()?;
        out.is_leader = r.read_bool()?;
        out.member_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PartyAcceptInviteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Party member state; not tied to a recovered reader.
#[derive(Debug, Clone, PartialEq)]
pub struct PartyMemberInfo {
    pub char_id: i64,
    pub char_class: u8,
    pub level: u8,
    pub hp: u32,
    pub max_hp: u32,
    pub is_leader: bool,
    pub char_name: String,
}

impl Default for PartyMemberInfo {
    fn default() -> Self {
        Self {
            char_id: 0,
            char_class: 0,
            level: 1,
            hp: 1000,
            max_hp: 1000,
            is_leader: false,
            char_name: String::new(),
        }
    }
}

impl PartyMemberInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_id);
        w.write_u8(self.char_class);
        w.write_u8(self.level);
        w.write_i32(0);
        w.write_u32(self.hp);
        w.write_u32(self.max_hp);
        w.write_bool(self.is_leader);
        w.write_wstring(&self.char_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.char_id = r.read_i64()?;
        out.char_class = r.read_u8()?;
        out.level = r.read_u8()?;
        let _ = r.read_i32()?;
        out.hp = r.read_u32()?;
        out.max_hp = r.read_u32()?;
        out.is_leader = r.read_bool()?;
        out.char_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Party roster; no opcode assigned.
#[derive(Debug, Clone, PartialEq)]
pub struct PartyInfoNot {
    pub party_id: i32,
    pub leader_uid: i64,
    pub members: Vec<PartyMemberInfo>,
}

impl Default for PartyInfoNot {
    fn default() -> Self {
        Self {
            party_id: 0,
            leader_uid: 0,
            members: Vec::new(),
        }
    }
}

impl PartyInfoNot {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.party_id);
        w.write_i64(self.leader_uid);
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
        out.party_id = r.read_i32()?;
        out.leader_uid = r.read_i64()?;
        out.members = r.read_tagged_vector(|r| Ok(PartyMemberInfo::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2356: `eEGS_GUIDE_WAITLIST_UPDATE_REQ`.
/// Sender (vector<i32> writer).
#[derive(Debug, Clone, PartialEq)]
pub struct GuideWaitlistUpdateReq {
    pub header: u32,
    pub guide_ids: Vec<i32>,
}

impl Default for GuideWaitlistUpdateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            guide_ids: Vec::new(),
        }
    }
}

impl GuideWaitlistUpdateReq {
    pub const OPCODE: u32 = 2356;
    pub const CLIENT_NAME: &'static str = "eEGS_GUIDE_WAITLIST_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.guide_ids.len() as u32);
        for item in &self.guide_ids {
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
        out.guide_ids = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuideWaitlistUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2357: `eEGS_GUIDE_WAITLIST_UPDATE_ACK`.
/// Reply to 2356.
#[derive(Debug, Clone, PartialEq)]
pub struct GuideWaitlistUpdateAck {
    pub result: i32,
}

impl Default for GuideWaitlistUpdateAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuideWaitlistUpdateAck {
    pub const OPCODE: u32 = 2357;
    pub const CLIENT_NAME: &'static str = "eEGS_GUIDE_WAITLIST_UPDATE_ACK";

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

impl crate::Message for GuideWaitlistUpdateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2359: `eEGS_GUIDE_BEGINNER_UPDATE_ACK`.
/// Reply to beginner guide update.
#[derive(Debug, Clone, PartialEq)]
pub struct GuideBeginnerUpdateAck {
    pub result: i32,
}

impl Default for GuideBeginnerUpdateAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuideBeginnerUpdateAck {
    pub const OPCODE: u32 = 2359;
    pub const CLIENT_NAME: &'static str = "eEGS_GUIDE_BEGINNER_UPDATE_ACK";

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

impl crate::Message for GuideBeginnerUpdateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2360: `eEGS_GUIDE_DONELIST_UPDATE_REQ`.
/// Sender (vector<i32> writer).
#[derive(Debug, Clone, PartialEq)]
pub struct GuideDonelistUpdateReq {
    pub header: u32,
    pub guide_ids: Vec<i32>,
}

impl Default for GuideDonelistUpdateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            guide_ids: Vec::new(),
        }
    }
}

impl GuideDonelistUpdateReq {
    pub const OPCODE: u32 = 2360;
    pub const CLIENT_NAME: &'static str = "eEGS_GUIDE_DONELIST_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.guide_ids.len() as u32);
        for item in &self.guide_ids {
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
        out.guide_ids = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GuideDonelistUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2361: `eEGS_GUIDE_DONELIST_UPDATE_ACK`.
/// Reply to 2360.
#[derive(Debug, Clone, PartialEq)]
pub struct GuideDonelistUpdateAck {
    pub result: i32,
}

impl Default for GuideDonelistUpdateAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl GuideDonelistUpdateAck {
    pub const OPCODE: u32 = 2361;
    pub const CLIENT_NAME: &'static str = "eEGS_GUIDE_DONELIST_UPDATE_ACK";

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

impl crate::Message for GuideDonelistUpdateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2648: `eEGS_TEACHING_STRESS_REWARD_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingStressRewardReq {
    pub header: u32,
    pub reward_idx: i16,
}

impl Default for TeachingStressRewardReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            reward_idx: 0,
        }
    }
}

impl TeachingStressRewardReq {
    pub const OPCODE: u32 = 2648;
    pub const CLIENT_NAME: &'static str = "eEGS_TEACHING_STRESS_REWARD_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.reward_idx);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.reward_idx = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TeachingStressRewardReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2649: `eEGS_TEACHING_STRESS_REWARD_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingStressRewardAck {
    pub result: i32,
}

impl Default for TeachingStressRewardAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl TeachingStressRewardAck {
    pub const OPCODE: u32 = 2649;
    pub const CLIENT_NAME: &'static str = "eEGS_TEACHING_STRESS_REWARD_ACK";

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

impl crate::Message for TeachingStressRewardAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Mentor/student history entry, reader (2650).
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingHistoryEntry {
    // +0x00
    pub char_uid: i64,
    // +0x08
    pub name: String,
    // +0x24
    pub char_class: u8,
    // +0x25
    pub is_mentor: bool,
    // +0x28
    pub level: u8,
    // +0x47 (6x u16 Y/M/D/H/M/S)
    pub start_time: [u8; 12],
    // +0x53 (6x u16 Y/M/D/H/M/S)
    pub end_time: [u8; 12],
    // +0x26
    pub state: u8,
    // +0x27
    pub grad_flag: u8,
    // +0x29
    pub stress_point: i16,
    // +0x2B
    pub memo: String,
}

impl Default for TeachingHistoryEntry {
    fn default() -> Self {
        Self {
            char_uid: 0,
            name: String::new(),
            char_class: 0,
            is_mentor: false,
            level: 1,
            start_time: [0u8; 12],
            end_time: [0u8; 12],
            state: 0,
            grad_flag: 0,
            stress_point: 0,
            memo: String::new(),
        }
    }
}

impl TeachingHistoryEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_uid);
        w.write_wstring(&self.name);
        w.write_u8(self.char_class);
        w.write_bool(self.is_mentor);
        w.write_u8(self.level);
        w.write_bytes(&self.start_time);
        w.write_bytes(&self.end_time);
        w.write_u8(self.state);
        w.write_u8(self.grad_flag);
        w.write_i16(self.stress_point);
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
        out.name = r.read_wstring()?;
        out.char_class = r.read_u8()?;
        out.is_mentor = r.read_bool()?;
        out.level = r.read_u8()?;
        out.start_time = r.read_array::<12>()?;
        out.end_time = r.read_array::<12>()?;
        out.state = r.read_u8()?;
        out.grad_flag = r.read_u8()?;
        out.stress_point = r.read_i16()?;
        out.memo = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2650: `eEGS_TEACHING_GET_HISTORY_NOT`.
/// Handler (assert: vecTeachHistory, vector reader).
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingGetHistoryNot {
    pub history: Vec<TeachingHistoryEntry>,
}

impl Default for TeachingGetHistoryNot {
    fn default() -> Self {
        Self {
            history: Vec::new(),
        }
    }
}

impl TeachingGetHistoryNot {
    pub const OPCODE: u32 = 2650;
    pub const CLIENT_NAME: &'static str = "eEGS_TEACHING_GET_HISTORY_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.history.len() as u32);
        for item in &self.history {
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
        out.history = r.read_tagged_vector(|r| Ok(TeachingHistoryEntry::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TeachingGetHistoryNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2658: `eEGS_TEACHING_GRADUATION_REWARD_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingGraduationRewardReq {
    pub header: u32,
    pub reward_idx: i16,
    pub mentor_name: String,
    pub student_name: String,
}

impl Default for TeachingGraduationRewardReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            reward_idx: 0,
            mentor_name: String::new(),
            student_name: String::new(),
        }
    }
}

impl TeachingGraduationRewardReq {
    pub const OPCODE: u32 = 2658;
    pub const CLIENT_NAME: &'static str = "eEGS_TEACHING_GRADUATION_REWARD_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.reward_idx);
        w.write_wstring(&self.mentor_name);
        w.write_wstring(&self.student_name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.reward_idx = r.read_i16()?;
        out.mentor_name = r.read_wstring()?;
        out.student_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TeachingGraduationRewardReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2659: `eEGS_TEACHING_GRADUATION_REWARD_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingGraduationRewardAck {
    pub result: i32,
}

impl Default for TeachingGraduationRewardAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl TeachingGraduationRewardAck {
    pub const OPCODE: u32 = 2659;
    pub const CLIENT_NAME: &'static str = "eEGS_TEACHING_GRADUATION_REWARD_ACK";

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

impl crate::Message for TeachingGraduationRewardAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5130: `eERC_SUMMON_ACKNOWLEDGE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct SummonAcknowledgeReq {
    pub header: u32,
    pub accept: bool,
}

impl Default for SummonAcknowledgeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            accept: false,
        }
    }
}

impl SummonAcknowledgeReq {
    pub const OPCODE: u32 = 5130;
    pub const CLIENT_NAME: &'static str = "eERC_SUMMON_ACKNOWLEDGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_bool(self.accept);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.accept = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SummonAcknowledgeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5131: `eERC_SUMMON_ACKNOWLEDGE_ACK`.
/// Reply to 5130.
#[derive(Debug, Clone, PartialEq)]
pub struct SummonAcknowledgeAck {
    pub result: i32,
}

impl Default for SummonAcknowledgeAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl SummonAcknowledgeAck {
    pub const OPCODE: u32 = 5131;
    pub const CLIENT_NAME: &'static str = "eERC_SUMMON_ACKNOWLEDGE_ACK";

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

impl crate::Message for SummonAcknowledgeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5356: `eERC_TEACHING_SUMMON_ACCEPT_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingSummonAcceptReq {
    pub header: u32,
    pub accept: bool,
}

impl Default for TeachingSummonAcceptReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            accept: false,
        }
    }
}

impl TeachingSummonAcceptReq {
    pub const OPCODE: u32 = 5356;
    pub const CLIENT_NAME: &'static str = "eERC_TEACHING_SUMMON_ACCEPT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_bool(self.accept);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.accept = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TeachingSummonAcceptReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5357: `eERC_TEACHING_SUMMON_ACCEPT_ACK`.
/// Handler (assert: bAnswer >> strNick).
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingSummonAcceptAck {
    pub result: i32,
    pub answer: bool,
    pub nick: String,
}

impl Default for TeachingSummonAcceptAck {
    fn default() -> Self {
        Self {
            result: 0,
            answer: false,
            nick: String::new(),
        }
    }
}

impl TeachingSummonAcceptAck {
    pub const OPCODE: u32 = 5357;
    pub const CLIENT_NAME: &'static str = "eERC_TEACHING_SUMMON_ACCEPT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_bool(self.answer);
        w.write_wstring(&self.nick);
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
        out.answer = r.read_bool()?;
        out.nick = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TeachingSummonAcceptAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6030: `eERT_TEACHING_DELETE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingDeleteReq {
    pub header: u32,
    pub target_uid: i64,
}

impl Default for TeachingDeleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_uid: 0,
        }
    }
}

impl TeachingDeleteReq {
    pub const OPCODE: u32 = 6030;
    pub const CLIENT_NAME: &'static str = "eERT_TEACHING_DELETE_REQ";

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

impl crate::Message for TeachingDeleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6031: `eERT_TEACHING_DELETE_ACK`.
/// Handler (assert: strNick >> bRequest).
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingDeleteAck {
    pub result: i32,
    pub nick: String,
    pub is_request: bool,
}

impl Default for TeachingDeleteAck {
    fn default() -> Self {
        Self {
            result: 0,
            nick: String::new(),
            is_request: false,
        }
    }
}

impl TeachingDeleteAck {
    pub const OPCODE: u32 = 6031;
    pub const CLIENT_NAME: &'static str = "eERT_TEACHING_DELETE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_wstring(&self.nick);
        w.write_bool(self.is_request);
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
        out.nick = r.read_wstring()?;
        out.is_request = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TeachingDeleteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6032: `eERT_TEACHING_SUMMON_REQUEST_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingSummonRequestReq {
    pub header: u32,
    pub target_nick: String,
    pub pos_x: f32,
    pub pos_y: f32,
}

impl Default for TeachingSummonRequestReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_nick: String::new(),
            pos_x: 0.0,
            pos_y: 0.0,
        }
    }
}

impl TeachingSummonRequestReq {
    pub const OPCODE: u32 = 6032;
    pub const CLIENT_NAME: &'static str = "eERT_TEACHING_SUMMON_REQUEST_REQ";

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

impl crate::Message for TeachingSummonRequestReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6033: `eERT_TEACHING_SUMMON_REQUEST_ACK`.
/// Handler (assert: strNick >> fPosX >> fPosY >> nLayerNetID >> nChannel).
#[derive(Debug, Clone, PartialEq)]
pub struct TeachingSummonRequestAck {
    pub result: i32,
    pub nick: String,
    pub pos_x: f32,
    pub pos_y: f32,
    pub layer_net_id: i64,
    pub channel: i64,
}

impl Default for TeachingSummonRequestAck {
    fn default() -> Self {
        Self {
            result: 0,
            nick: String::new(),
            pos_x: 0.0,
            pos_y: 0.0,
            layer_net_id: 0,
            channel: 1,
        }
    }
}

impl TeachingSummonRequestAck {
    pub const OPCODE: u32 = 6033;
    pub const CLIENT_NAME: &'static str = "eERT_TEACHING_SUMMON_REQUEST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_wstring(&self.nick);
        w.write_f32(self.pos_x);
        w.write_f32(self.pos_y);
        w.write_i64(self.layer_net_id);
        w.write_i64(self.channel);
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
        out.nick = r.read_wstring()?;
        out.pos_x = r.read_f32()?;
        out.pos_y = r.read_f32()?;
        out.layer_net_id = r.read_i64()?;
        out.channel = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TeachingSummonRequestAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

