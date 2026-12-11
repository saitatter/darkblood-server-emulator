// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/dungeon.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Dungeon domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::messages::character::CharacterWorldDetails;
use crate::messages::commerce::DateTime6;
use crate::messages::commerce::VipServiceInfo;
use crate::messages::inventory::AddedItemNotice;
use crate::messages::pets::PetInfo;
use crate::messages::skills::LearnedSkill;
use crate::types::Item;

/// Untagged jRoomInfo, reader, shared by 5002, 5004 and 2011.
/// Destinations: +0, +8, +0x2C, +0x2E, +0x30, +0x24, +0x34, +0x3C, +0x40,
/// +0x44. The find-party row filler prints UI_625 with
/// +0x2E / +0x2C as the player count, picks the status layer from +0x30
/// (1 or 2 -> "PLAY", 8 -> waiting/joinable, anything else -> "FULL") and passes
/// +0x44. Gate, map and difficulty follow the create order
/// (szRoomName << nGateID << nMapID << sMapDiff << sMaxNumUser).
#[derive(Debug, Clone, PartialEq)]
pub struct RoomInfo {
    pub room_id: i64,
    pub name: String,
    pub max_users: i16,
    pub cur_users: i16,
    // 8 waiting (Join enabled); 1/2 shown as PLAY (live); else FULL
    pub state: i32,
    pub host_uid: i64,
    pub gate_id: i32,
    pub map_id: i32,
    pub diff: i16,
}

impl Default for RoomInfo {
    fn default() -> Self {
        Self {
            room_id: 0,
            name: String::new(),
            max_users: 4,
            cur_users: 1,
            state: 8,
            host_uid: 0,
            gate_id: -1,
            map_id: -1,
            diff: -1,
        }
    }
}

impl RoomInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.room_id);
        w.write_wstring(&self.name);
        w.write_i16(self.max_users);
        w.write_i16(self.cur_users);
        w.write_i32(self.state);
        w.write_i64(self.host_uid);
        w.write_i64(0);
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
        out.room_id = r.read_i64()?;
        out.name = r.read_wstring()?;
        out.max_users = r.read_i16()?;
        out.cur_users = r.read_i16()?;
        out.state = r.read_i32()?;
        out.host_uid = r.read_i64()?;
        let _ = r.read_i64()?;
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

/// Opcode 2010: `eEGS_GET_ROOMINFOLIST_REQ`.
/// Sender: "nPage << bWait << nGateID << nMapID << sDiff" (live: page 0,
/// wait 0/1, the gate hash, -1, -1).
#[derive(Debug, Clone, PartialEq)]
pub struct RoomInfoListReq {
    pub header: u32,
    pub page: i32,
    pub wait_only: bool,
    pub gate_id: i32,
    pub map_id: i32,
    pub diff: i16,
}

impl Default for RoomInfoListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            page: 0,
            wait_only: false,
            gate_id: -1,
            map_id: -1,
            diff: -1,
        }
    }
}

impl RoomInfoListReq {
    pub const OPCODE: u32 = 2010;
    pub const CLIENT_NAME: &'static str = "eEGS_GET_ROOMINFOLIST_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.page);
        w.write_bool(self.wait_only);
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
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.page = r.read_i32()?;
        out.wait_only = r.read_bool()?;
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

impl crate::Message for RoomInfoListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2011: `eEGS_GET_ROOMINFOLIST_ACK`.
/// JUserClient handler; names from the read-failure messages:
/// nOK, m_bShowOnlyWaitRoom, m_iViewRoomPage, m_vecRoomList (0x46-byte
/// elements, reader), m_iN* (probably the page count). Each element
/// is read: a 0x1E tag check that consumes no byte, then
/// jRoomInfo, the same untagged struct as in 5002.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomInfoListAck {
    pub result: u32,
    pub show_only_wait: bool,
    pub page: i32,
    // m_vecRoomList
    pub rooms: Vec<RoomInfo>,
    pub pages: i32,
}

impl Default for RoomInfoListAck {
    fn default() -> Self {
        Self {
            result: 0,
            show_only_wait: false,
            page: 0,
            rooms: Vec::new(),
            pages: 0,
        }
    }
}

impl RoomInfoListAck {
    pub const OPCODE: u32 = 2011;
    pub const CLIENT_NAME: &'static str = "eEGS_GET_ROOMINFOLIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_bool(self.show_only_wait);
        w.write_i32(self.page);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.rooms.len() as u32);
        for item in &self.rooms {
            item.encode(w);
        }
        w.write_i32(self.pages);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.show_only_wait = r.read_bool()?;
        out.page = r.read_i32()?;
        out.rooms = r.read_tagged_vector(|r| Ok(RoomInfo::decode(r)?))?;
        out.pages = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RoomInfoListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5001: `eERC_CREATE_ROOM_REQ`.
/// Sender: CreateRoomREQ(szRoomTitle, nGateID, nDungeonID,
/// sDiff, sMaxUserCount ) writes a J-wstring, two i32s and two i16s.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateRoomReq {
    pub header: u32,
    pub name: String,
    pub gate_id: i32,
    pub map_id: i32,
    pub diff: i16,
    pub max_users: i16,
}

impl Default for CreateRoomReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            name: String::new(),
            gate_id: -1,
            map_id: -1,
            diff: -1,
            max_users: 4,
        }
    }
}

impl CreateRoomReq {
    pub const OPCODE: u32 = 5001;
    pub const CLIENT_NAME: &'static str = "eERC_CREATE_ROOM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.name);
        w.write_i32(self.gate_id);
        w.write_i32(self.map_id);
        w.write_i16(self.diff);
        w.write_i16(self.max_users);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.name = r.read_wstring()?;
        out.gate_id = r.read_i32()?;
        out.map_id = r.read_i32()?;
        out.diff = r.read_i16()?;
        out.max_users = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CreateRoomReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5002: `eERC_CREATE_ROOM_ACK`.
/// Handler: result, room info, team ID, relay endpoint.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateRoomAck {
    pub result: u32,
    pub room: RoomInfo,
    pub team_id: u32,
    // IPv4 bytes + u16 port (frontend.relay.relay_address)
    pub relay: [u8; 6],
}

impl Default for CreateRoomAck {
    fn default() -> Self {
        Self {
            result: 0,
            room: RoomInfo::default(),
            team_id: 0,
            relay: [0u8; 6],
        }
    }
}

impl CreateRoomAck {
    pub const OPCODE: u32 = 5002;
    pub const CLIENT_NAME: &'static str = "eERC_CREATE_ROOM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        self.room.encode(w);
        w.write_u32(self.team_id);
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
        if out.result != 0 { return Ok(out); }
        out.room = RoomInfo::decode(r)?;
        out.team_id = r.read_u32()?;
        out.relay = r.read_array::<6>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CreateRoomAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5003: `eERC_JOIN_ROOM_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct JoinRoomReq {
    pub header: u32,
    pub room_id: i64,
}

impl Default for JoinRoomReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            room_id: 0,
        }
    }
}

impl JoinRoomReq {
    pub const OPCODE: u32 = 5003;
    pub const CLIENT_NAME: &'static str = "eERC_JOIN_ROOM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.room_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.room_id = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for JoinRoomReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// jNetChar (0x237 bytes). Unmapped fields use constructor
/// A client routine defaults. A displacement scan of the mapped image found only the
/// reader, the copy constructors and
/// JNetUserMgr::SetUser_In{Party,Arena,Siege} touching +0x1EB, +0x1F3 and +0x20F.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomMember {
    pub character: CharacterWorldDetails,
    // +0x217 (same struct as 2711)
    pub vip: VipServiceInfo,
}

impl Default for RoomMember {
    fn default() -> Self {
        Self {
            character: crate::messages::character::CharacterWorldDetails::default(),
            vip: VipServiceInfo::default(),
        }
    }
}

impl RoomMember {
    pub fn encode(&self, w: &mut JSerWriter) {
        self.character.encode(w);
        w.write_i64(-1);
        w.write_bytes(&[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
        w.write_i64(-1);
        w.write_i64(-1);
        w.write_u32(0);
        self.vip.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.character = CharacterWorldDetails::decode(r)?;
        let _ = r.read_i64()?;
        r.expect_bytes(&[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00])?;
        let _ = r.read_i64()?;
        let _ = r.read_i64()?;
        let _ = r.read_u32()?;
        out.vip = VipServiceInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5004: `eERC_JOIN_ROOM_ACK`.
/// Handler: result, room info, host UID, roster, relay, two bools.
#[derive(Debug, Clone, PartialEq)]
pub struct JoinRoomAck {
    pub result: u32,
    pub room: RoomInfo,
    pub host_uid: i64,
    pub members: Vec<RoomMember>,
    pub relay: [u8; 6],
    // bFreeItemObtain: looting mode (5088 mode 1 = free for all, 0 = random)
    pub free_item_obtain: bool,
    // bIsAllCharSameRate (name from the read-failure text)
    pub all_char_same_rate: bool,
}

impl Default for JoinRoomAck {
    fn default() -> Self {
        Self {
            result: 0,
            room: RoomInfo::default(),
            host_uid: 0,
            members: Vec::new(),
            relay: [0u8; 6],
            free_item_obtain: true,
            all_char_same_rate: false,
        }
    }
}

impl JoinRoomAck {
    pub const OPCODE: u32 = 5004;
    pub const CLIENT_NAME: &'static str = "eERC_JOIN_ROOM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        self.room.encode(w);
        w.write_i64(self.host_uid);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.members.len() as u32);
        for item in &self.members {
            item.encode(w);
        }
        w.write_bytes(&self.relay);
        w.write_bool(self.free_item_obtain);
        w.write_bool(self.all_char_same_rate);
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
        out.room = RoomInfo::decode(r)?;
        out.host_uid = r.read_i64()?;
        out.members = r.read_tagged_vector(|r| Ok(RoomMember::decode(r)?))?;
        out.relay = r.read_array::<6>()?;
        out.free_item_obtain = r.read_bool()?;
        out.all_char_same_rate = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for JoinRoomAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5035: `eERC_JOIN_ROOM_NOT`.
/// Handler: jNetChar and bIsAllCharSameRate.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomMemberJoinedNot {
    pub member: RoomMember,
    // bIsAllCharSameRate
    pub all_char_same_rate: bool,
}

impl Default for RoomMemberJoinedNot {
    fn default() -> Self {
        Self {
            member: RoomMember::default(),
            all_char_same_rate: false,
        }
    }
}

impl RoomMemberJoinedNot {
    pub const OPCODE: u32 = 5035;
    pub const CLIENT_NAME: &'static str = "eERC_JOIN_ROOM_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        self.member.encode(w);
        w.write_bool(self.all_char_same_rate);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.member = RoomMember::decode(r)?;
        out.all_char_same_rate = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RoomMemberJoinedNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5021: `eERC_CHANGE_ROOMHOST_REQ`.
/// JAppPageGameRoom::ChangeHostREQ a client routine: refused unless m_bExistRoom
/// (+0xAC); writes one i64.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeRoomHostReq {
    pub header: u32,
    pub new_host_uid: i64,
}

impl Default for ChangeRoomHostReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            new_host_uid: 0,
        }
    }
}

impl ChangeRoomHostReq {
    pub const OPCODE: u32 = 5021;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_ROOMHOST_REQ";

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

impl crate::Message for ChangeRoomHostReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5022: `eERC_CHANGE_ROOMHOST_ACK`.
/// Game-room dispatcher -> a client routine. A nonzero result shows its text
/// and stops; on success nChangeNewHostUID becomes the room host
/// and the member's name is announced.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeRoomHostAck {
    pub result: u32,
    // nChangeNewHostUID
    pub new_host_uid: i64,
}

impl Default for ChangeRoomHostAck {
    fn default() -> Self {
        Self {
            result: 0,
            new_host_uid: 0,
        }
    }
}

impl ChangeRoomHostAck {
    pub const OPCODE: u32 = 5022;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_ROOMHOST_ACK";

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

impl crate::Message for ChangeRoomHostAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5036: `eERC_LEAVE_ROOM_NOT`.
/// Handler: result and departing character UID. A nonzero result
/// shows its text instead of removing the member.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomMemberLeftNot {
    pub result: u32,
    pub char_uid: i64,
}

impl Default for RoomMemberLeftNot {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
        }
    }
}

impl RoomMemberLeftNot {
    pub const OPCODE: u32 = 5036;
    pub const CLIENT_NAME: &'static str = "eERC_LEAVE_ROOM_NOT";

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

impl crate::Message for RoomMemberLeftNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Value of the 5044 history map.
#[derive(Debug, Clone, PartialEq)]
pub struct DungeonHistory {
    pub map_id: String,
    // m_ucDiff: highest cleared difficulty
    pub max_diff: u8,
    // with max_diff, see SelectDungeonAck
    pub cleared: u8,
}

impl Default for DungeonHistory {
    fn default() -> Self {
        Self {
            map_id: String::new(),
            max_diff: 0,
            cleared: 0,
        }
    }
}

impl DungeonHistory {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_wstring(&self.map_id);
        w.write_u8(self.max_diff);
        w.write_u8(self.cleared);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.map_id = r.read_wstring()?;
        out.max_diff = r.read_u8()?;
        out.cleared = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5044: `eERC_SELECT_DUNGEON_ACK`.
/// JUserClient handler. Result 0x94 is a special failure stored on
/// app page 9. On success the gate id goes to JAppStateDungeonGate a client routine
/// ("Invalidation in m_pjGateProp" if unknown), so it echoes the 5043 request.
/// History map: A client routine (SetDunHist) copies each entry to the
/// dungeon's gate slot; dungeons without one keep 0/0.
/// A client routine allows difficulty d when d-1 < m_ucDiff, or d-1 == m_ucDiff with
/// the flag set, and a client routine auto-selects the map with Difficult == m_ucDiff,
/// one step higher when the flag is set: the entry is the highest cleared
/// difficulty. The trailing set (gate +0x218) holds active quest ids; quest
/// variant map slots (index 4+) are offered only when the JHashString of the
/// map's QuestLink (+0x44) is in it.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectDungeonAck {
    pub result: u32,
    // dungeon id -> history
    pub dun_history: std::collections::BTreeMap<String, DungeonHistory>,
    // A client routine (gate +0x268), cleared/unlocked map codes
    pub cleared_maps: Vec<String>,
    pub gate_id: String,
    // A client routine; pass sorted unique u32 ids
    pub quest_ids: Vec<u32>,
}

impl Default for SelectDungeonAck {
    fn default() -> Self {
        Self {
            result: 0,
            dun_history: std::collections::BTreeMap::new(),
            cleared_maps: Vec::new(),
            gate_id: String::new(),
            quest_ids: Vec::new(),
        }
    }
}

impl SelectDungeonAck {
    pub const OPCODE: u32 = 5044;
    pub const CLIENT_NAME: &'static str = "eERC_SELECT_DUNGEON_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.dun_history.len() as u32);
        for (k, v) in &self.dun_history {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_wstring(&k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.cleared_maps.len() as u32);
        for item in &self.cleared_maps {
            w.write_wstring(&item);
        }
        w.write_wstring(&self.gate_id);
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.quest_ids.len() as u32);
        for item in &self.quest_ids {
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
        out.dun_history = r.read_tagged_map(|r| Ok(r.read_wstring()?), |r| Ok(DungeonHistory::decode(r)?))?;
        out.cleared_maps = r.read_tagged_set(|r| Ok(r.read_wstring()?))?;
        out.gate_id = r.read_wstring()?;
        out.quest_ids = r.read_tagged_set(|r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SelectDungeonAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5010: `eERC_CHANGE_MAPCODE_ACK`.
/// JAppStateDungeonGate vf20 -> a client routine. The map code is looked up as a map
/// property ("Invalidation in pjProp") and joined to "Data/Map/MyWork/". The
/// bool's meaning is not recovered; it echoes the trailing byte of 5009.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeMapCodeAck {
    pub result: u32,
    pub map_code: String,
    pub flag: bool,
}

impl Default for ChangeMapCodeAck {
    fn default() -> Self {
        Self {
            result: 0,
            map_code: String::new(),
            flag: false,
        }
    }
}

impl ChangeMapCodeAck {
    pub const OPCODE: u32 = 5010;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_MAPCODE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_wstring(&self.map_code);
        w.write_bool(self.flag);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.map_code = r.read_wstring()?;
        out.flag = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeMapCodeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5013: `eERC_START_GAME_REQ`.
/// Sender; captures always carry the header.
#[derive(Debug, Clone, PartialEq)]
pub struct StartGameReq {
    pub header: u32,
    pub map_code: String,
}

impl Default for StartGameReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            map_code: String::new(),
        }
    }
}

impl StartGameReq {
    pub const OPCODE: u32 = 5013;
    pub const CLIENT_NAME: &'static str = "eERC_START_GAME_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.map_code);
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
        out.map_code = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for StartGameReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5014: `eERC_START_GAME_ACK`.
/// Reader. Errors contain only the result. In gameplay state 8 the
/// handler applies peer_skills and proficiencies to every listed peer other than
/// the local character (lookup, own UID skipped).
#[derive(Debug, Clone, PartialEq)]
pub struct StartGameAck {
    pub result: u32,
    // [esp+0x54]: <= 1 plays Loading_Single.mp3, else Loading_Party.mp3
    pub player_count: u16,
    // -> AppPage(9)+0xB8 -> JAppStateGamePlay +0x174; A client routine adds it before srand/rand
    pub rand_seed: u32,
    pub map_code: String,
    // A client routine; char UID -> learned skills, applied
    pub peer_skills: std::collections::BTreeMap<i64, std::collections::BTreeMap<u16, LearnedSkill>>,
    // A client routine; key meaning and consumer not recovered (sent empty)
    pub pets: std::collections::BTreeMap<i64, PetInfo>,
    // A client routine (char_uid -> proficiency exp vector)
    pub proficiencies: std::collections::BTreeMap<i64, Vec<f32>>,
    // A client routine
    pub item_updates: Vec<Item>,
}

impl Default for StartGameAck {
    fn default() -> Self {
        Self {
            result: 0,
            player_count: 0,
            rand_seed: 0,
            map_code: String::new(),
            peer_skills: std::collections::BTreeMap::new(),
            pets: std::collections::BTreeMap::new(),
            proficiencies: std::collections::BTreeMap::new(),
            item_updates: Vec::new(),
        }
    }
}

impl StartGameAck {
    pub const OPCODE: u32 = 5014;
    pub const CLIENT_NAME: &'static str = "eERC_START_GAME_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u16(self.player_count);
        w.write_u32(self.rand_seed);
        w.write_wstring(&self.map_code);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.peer_skills.len() as u32);
        for (k, v) in &self.peer_skills {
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
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.pets.len() as u32);
        for (k, v) in &self.pets {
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
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.item_updates.len() as u32);
        for item in &self.item_updates {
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
        out.player_count = r.read_u16()?;
        out.rand_seed = r.read_u32()?;
        out.map_code = r.read_wstring()?;
        out.peer_skills = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?))?;
        out.pets = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(PetInfo::decode(r)?))?;
        out.proficiencies = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_tagged_vector(|r| Ok(r.read_f32()?))?))?;
        out.item_updates = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for StartGameAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5095: `eERC_CHANGE_DUNGEON_LAYER_NOT`.
/// JAppStateGamePlay::Initialize -> sender; captures always carry the
/// header. layer_net_id is (jhash(map_code) << 32) | layer_id.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeDungeonLayerNot {
    pub header: u32,
    pub layer_net_id: i64,
}

impl Default for ChangeDungeonLayerNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            layer_net_id: 0,
        }
    }
}

impl ChangeDungeonLayerNot {
    pub const OPCODE: u32 = 5095;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_DUNGEON_LAYER_NOT";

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
        let hdr = r.read_u32()?;
        if hdr != REQUEST_HEADER { return Err(WireError::InvalidHeader(hdr)); }
        out.header = hdr;
        out.layer_net_id = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeDungeonLayerNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5063: `eERC_MONSTER_DEAD_REQ`.
/// JUserClient::MonsterDeadREQ a client routine; captures always carry the header.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterDeadReq {
    pub header: u32,
    pub monster_id: u32,
    pub param: u32,
}

impl Default for MonsterDeadReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            monster_id: 0,
            param: 0,
        }
    }
}

impl MonsterDeadReq {
    pub const OPCODE: u32 = 5063;
    pub const CLIENT_NAME: &'static str = "eERC_MONSTER_DEAD_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.monster_id);
        w.write_u32(self.param);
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
        out.monster_id = r.read_u32()?;
        out.param = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterDeadReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2422: `eEGS_ACTIVE_WARFLAG_REQ`.
/// A client routine -> sender; captures always carry the header.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveWarFlagReq {
    pub header: u32,
    pub war_flag_id: u32,
}

impl Default for ActiveWarFlagReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            war_flag_id: 0,
        }
    }
}

impl ActiveWarFlagReq {
    pub const OPCODE: u32 = 2422;
    pub const CLIENT_NAME: &'static str = "eEGS_ACTIVE_WARFLAG_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.war_flag_id);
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
        out.war_flag_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ActiveWarFlagReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5093: `eERC_GAMEPLAY_DIE_CHAR_REQ`.
/// Sender; captures have both forms (21 or 25 bytes). Client
/// assert text: GamePlayDieCharREQ( pjUnit->GetNetID(), false,
/// pjMyUserInfo->m_nLayerID, (int)m_vPosition.x, (int)m_vPosition.y ).
#[derive(Debug, Clone, PartialEq)]
pub struct GameplayDieCharReq {
    pub header: u32,
    pub char_uid: i64,
    pub bDie: bool,
    pub layer_id: i32,
    // current position, truncated to int
    pub x: i32,
    pub y: i32,
}

impl Default for GameplayDieCharReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
            bDie: true,
            layer_id: 0,
            x: 0,
            y: 0,
        }
    }
}

impl GameplayDieCharReq {
    pub const OPCODE: u32 = 5093;
    pub const CLIENT_NAME: &'static str = "eERC_GAMEPLAY_DIE_CHAR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.char_uid);
        w.write_bool(self.bDie);
        w.write_i32(self.layer_id);
        w.write_i32(self.x);
        w.write_i32(self.y);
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
        out.bDie = r.read_bool()?;
        out.layer_id = r.read_i32()?;
        out.x = r.read_i32()?;
        out.y = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GameplayDieCharReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5094: `eERC_GAMEPLAY_DIE_CHAR_ACK`.
/// Handler (assembly-checked). char_uid is compared with the own UID
/// ; with bDie set and the own UID the handler opens page 0x6B
/// . The rebirth coins are read only when bDie is 0 and
/// char_uid is the own UID (the revive case).
/// Field names from the client's read assert: nFromCharUID >> nToCharUID >>
/// bDie >> nLayerID >> nX >> nY >> sCurPartyRebirthLimit (>> sRebirthCoin).
/// The handler converts nX/nY to float and passes them, which
/// places the revived unit, so they must carry a real position.
#[derive(Debug, Clone, PartialEq)]
pub struct GameplayDieCharAck {
    pub result: u32,
    // nFromCharUID
    pub char_uid: i64,
    // nToCharUID
    pub other_uid: i64,
    pub bDie: bool,
    pub layer_id: i32,
    pub x: i32,
    pub y: i32,
    // sCurPartyRebirthLimit; semantics not recovered
    pub party_rebirth_limit: u16,
    pub rebirth_coin: u16,
}

impl Default for GameplayDieCharAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            other_uid: 0,
            bDie: true,
            layer_id: 0,
            x: 0,
            y: 0,
            party_rebirth_limit: 0,
            rebirth_coin: 0,
        }
    }
}

impl GameplayDieCharAck {
    pub const OPCODE: u32 = 5094;
    pub const CLIENT_NAME: &'static str = "eERC_GAMEPLAY_DIE_CHAR_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_i64(self.char_uid);
        w.write_i64(self.other_uid);
        w.write_bool(self.bDie);
        w.write_i32(self.layer_id);
        w.write_i32(self.x);
        w.write_i32(self.y);
        w.write_u16(self.party_rebirth_limit);
        if !self.bDie {
            w.write_u16(self.rebirth_coin);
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
        out.char_uid = r.read_i64()?;
        out.other_uid = r.read_i64()?;
        out.bDie = r.read_bool()?;
        out.layer_id = r.read_i32()?;
        out.x = r.read_i32()?;
        out.y = r.read_i32()?;
        out.party_rebirth_limit = r.read_u16()?;
        if !out.bDie {
            out.rebirth_coin = r.read_u16()?;
        }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GameplayDieCharAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2448: `eEGS_DAILY_REBIRTH_COIN_USE_REQ`.
/// Sender. A claim of free daily rebirth coins, not a revive. 0 is
/// the daily claim: the sender refuses locally when player +0x7E (received) >= 3
/// (UI_2659) or +0x7C (owned) >= 3 (UI_2646). 1 is a PC-bang variant.
/// Observed live: ffffff7f 00.
#[derive(Debug, Clone, PartialEq)]
pub struct DailyRebirthCoinUseReq {
    pub header: u32,
    pub coin_type: u8,
}

impl Default for DailyRebirthCoinUseReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            coin_type: 0,
        }
    }
}

impl DailyRebirthCoinUseReq {
    pub const OPCODE: u32 = 2448;
    pub const CLIENT_NAME: &'static str = "eEGS_DAILY_REBIRTH_COIN_USE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(self.coin_type);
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
        out.coin_type = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DailyRebirthCoinUseReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2449: `eEGS_DAILY_REBIRTH_COIN_USE_ACK`.
/// On_eEGS_DAILY_REBIRTH_COIN_USE_ACK a client routine. The ack does not change the
/// owned coin count; 2286 does.
#[derive(Debug, Clone, PartialEq)]
pub struct DailyRebirthCoinUseAck {
    pub result: i32,
    // -> player +0x7E
    pub daily_recv_cnt: u16,
    // passed to page 0x12 a client routine
    pub pcbang_coin_remain: u32,
}

impl Default for DailyRebirthCoinUseAck {
    fn default() -> Self {
        Self {
            result: 0,
            daily_recv_cnt: 1,
            pcbang_coin_remain: 5,
        }
    }
}

impl DailyRebirthCoinUseAck {
    pub const OPCODE: u32 = 2449;
    pub const CLIENT_NAME: &'static str = "eEGS_DAILY_REBIRTH_COIN_USE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u16(self.daily_recv_cnt);
        w.write_u32(self.pcbang_coin_remain);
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
        out.daily_recv_cnt = r.read_u16()?;
        out.pcbang_coin_remain = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DailyRebirthCoinUseAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5090: `eERC_CHOICE_REWARD_PARTYRANK_REQ`.
/// Sender; captures always carry the header.
#[derive(Debug, Clone, PartialEq)]
pub struct ChoiceRewardPartyRankReq {
    pub header: u32,
    pub card_index: i32,
}

impl Default for ChoiceRewardPartyRankReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            card_index: 0,
        }
    }
}

impl ChoiceRewardPartyRankReq {
    pub const OPCODE: u32 = 5090;
    pub const CLIENT_NAME: &'static str = "eERC_CHOICE_REWARD_PARTYRANK_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.card_index);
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
        out.card_index = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChoiceRewardPartyRankReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5091: `eERC_CHOICE_REWARD_PARTYRANK_ACK`.
/// On_opcode_5091 a client routine. The 12-byte block is
/// the AddedItemNotice struct of 2092. The handler passes only +0 and +6 on to
/// A client routine; the chest display a client routine looks +0 up as an item
/// and shows +6 as "xN" when >= 2. Refusals sent by the server exit.
/// Result 294 (JERI_DUN_REWARD_00) carries the whole chest: the client opens it
/// and shows UI_3329 (sent via mail).
#[derive(Debug, Clone, PartialEq)]
pub struct ChoiceRewardPartyRankAck {
    pub result: i32,
    // nChoiceCharUID
    pub char_uid: i64,
    // +0 item code
    pub item_id: u32,
    // +4 (2092 passes it); unused by 5091
    pub quality: u16,
    // +6
    pub count: u16,
    // nBoxType
    pub box_type: i32,
    // nBoxCost
    pub box_cost: i32,
    // read when char_uid is the local player
    pub items: Vec<Item>,
    // new player gold (+0x70)
    pub gold: i64,
}

impl Default for ChoiceRewardPartyRankAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            item_id: 0,
            quality: 0,
            count: 1,
            box_type: 0,
            box_cost: 0,
            items: Vec::new(),
            gold: 0,
        }
    }
}

impl ChoiceRewardPartyRankAck {
    pub const OPCODE: u32 = 5091;
    pub const CLIENT_NAME: &'static str = "eERC_CHOICE_REWARD_PARTYRANK_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 && self.result != 294 { return; }
        w.write_i64(self.char_uid);
        w.write_u32(self.item_id);
        w.write_u16(self.quality);
        w.write_u16(self.count);
        w.write_u32(0);
        w.write_i32(self.box_type);
        w.write_i32(self.box_cost);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i64(self.gold);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        if out.result != 0 && out.result != 294 { return Ok(out); }
        out.char_uid = r.read_i64()?;
        out.item_id = r.read_u32()?;
        out.quality = r.read_u16()?;
        out.count = r.read_u16()?;
        let _ = r.read_u32()?;
        out.box_type = r.read_i32()?;
        out.box_cost = r.read_i32()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChoiceRewardPartyRankAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2085: `eEGS_CHANGE_DUNGEON_PENALTY_NOT`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeDungeonPenaltyNot {
    pub in_dungeon: bool,
    pub is_penalty: bool,
    pub penalty_level: i16,
    pub penalty_id: i32,
    pub duration: i32,
}

impl Default for ChangeDungeonPenaltyNot {
    fn default() -> Self {
        Self {
            in_dungeon: false,
            is_penalty: false,
            penalty_level: 0,
            penalty_id: 0,
            duration: 0,
        }
    }
}

impl ChangeDungeonPenaltyNot {
    pub const OPCODE: u32 = 2085;
    pub const CLIENT_NAME: &'static str = "eEGS_CHANGE_DUNGEON_PENALTY_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bool(self.in_dungeon);
        w.write_bool(self.is_penalty);
        w.write_i16(self.penalty_level);
        w.write_i32(self.penalty_id);
        w.write_i32(self.duration);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.in_dungeon = r.read_bool()?;
        out.is_penalty = r.read_bool()?;
        out.penalty_level = r.read_i16()?;
        out.penalty_id = r.read_i32()?;
        out.duration = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeDungeonPenaltyNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5005: `eERC_LEAVE_ROOM_REQ`.
/// Sender; captured bodies are empty.
#[derive(Debug, Clone, PartialEq)]
pub struct LeaveRoomReq {
}

impl Default for LeaveRoomReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl LeaveRoomReq {
    pub const OPCODE: u32 = 5005;
    pub const CLIENT_NAME: &'static str = "eERC_LEAVE_ROOM_REQ";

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

impl crate::Message for LeaveRoomReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5006: `eERC_LEAVE_ROOM_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct LeaveRoomAck {
    pub result: i32,
}

impl Default for LeaveRoomAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl LeaveRoomAck {
    pub const OPCODE: u32 = 5006;
    pub const CLIENT_NAME: &'static str = "eERC_LEAVE_ROOM_ACK";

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

impl crate::Message for LeaveRoomAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5017: `eERC_FINISH_GAME_REQ`.
/// Sender (assert): bVictory << mapPartyScoreList <<
/// mapPartyDPS << nTotalMosterHP << vecUnderling << nInner.
/// Captures carry no header. Tail is parsed defensively in handle_finish_game.
#[derive(Debug, Clone, PartialEq)]
pub struct FinishGameReq {
    pub is_clear: bool,
    pub tail: Vec<u8>,
}

impl Default for FinishGameReq {
    fn default() -> Self {
        Self {
            is_clear: true,
            tail: Vec::new(),
        }
    }
}

impl FinishGameReq {
    pub const OPCODE: u32 = 5017;
    pub const CLIENT_NAME: &'static str = "eERC_FINISH_GAME_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bool(self.is_clear);
        w.write_bytes(&self.tail);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.is_clear = r.read_bool()?;
        out.tail = r.read_rest().to_vec();
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FinishGameReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// mapSingleReward value in 5018: raw 40-byte block (a client routine reads 0x28
/// bytes). A client routine copies it to JResultDirect +0x74 (result page 0x1B, +0xD4).
/// The stylish/demolition/damage gauges come from party member data.
#[derive(Debug, Clone, PartialEq)]
pub struct SingleReward {
    // +0x04 "num_total"
    pub total: i32,
    // +0x08 explist row 1, shown as value / 100.0 after "X"
    pub rate_a: i32,
    // +0x0C explist row 2
    pub rate_b: i32,
    // +0x10 explist row 0 text
    pub exp: i32,
    // +0x14 bonusexplist row 0 (blue text when != 0)
    pub bonus_exp: i32,
    // +0x18 final num_total after bonus step
    pub final_total_exp: i32,
    // +0x20: A client routine adds this many "extra_box" entries; keep small
    pub extra_box_count: i32,
    // +0x24 individual rank 0=D..6=SSS (Lua_OnChecked_5 @:530)
    pub rank: i32,
}

impl Default for SingleReward {
    fn default() -> Self {
        Self {
            total: 0,
            rate_a: 100,
            rate_b: 100,
            exp: 0,
            bonus_exp: 0,
            final_total_exp: 0,
            extra_box_count: 0,
            rank: 0,
        }
    }
}

impl SingleReward {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(0);
        w.write_i32(self.total);
        w.write_i32(self.rate_a);
        w.write_i32(self.rate_b);
        w.write_i32(self.exp);
        w.write_i32(self.bonus_exp);
        w.write_i32(self.final_total_exp);
        w.write_i32(0);
        w.write_i32(self.extra_box_count);
        w.write_i32(self.rank);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        let _ = r.read_i32()?;
        out.total = r.read_i32()?;
        out.rate_a = r.read_i32()?;
        out.rate_b = r.read_i32()?;
        out.exp = r.read_i32()?;
        out.bonus_exp = r.read_i32()?;
        out.final_total_exp = r.read_i32()?;
        let _ = r.read_i32()?;
        out.extra_box_count = r.read_i32()?;
        out.rank = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5018: `eERC_FINISH_GAME_ACK`.
/// Handler: reads rewards/rank block when (is_clear || is_citadel)
/// ; normal dungeon fail ignores trailing bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct FinishGameAck {
    pub result: u32,
    // dungeon clear / victory
    pub is_clear: bool,
    pub map_code: String,
    // bSamePerson
    pub flag: bool,
    // mapGuildPersonCnt: A client routine (u32, i64), sent empty
    pub guild_person_counts: std::collections::BTreeMap<u32, i64>,
    // mapSingleReward: char uid -> block
    pub rewards: std::collections::BTreeMap<i64, SingleReward>,
    // nPartyRankFirst
    pub rank_first: i32,
    // nPartyRankFinal
    pub rank_final: i32,
    // nBoxGrade
    pub box_grade: i32,
    // nExtraBoxCost
    pub extra_box_cost: i32,
    // vecBonusMonster: A client routine (u32 elements), sent empty
    pub bonus_monsters: Vec<u32>,
}

impl Default for FinishGameAck {
    fn default() -> Self {
        Self {
            result: 0,
            is_clear: true,
            map_code: String::new(),
            flag: false,
            guild_person_counts: std::collections::BTreeMap::new(),
            rewards: std::collections::BTreeMap::new(),
            rank_first: 1,
            rank_final: 1,
            box_grade: 1,
            extra_box_cost: 0,
            bonus_monsters: Vec::new(),
        }
    }
}

impl FinishGameAck {
    pub const OPCODE: u32 = 5018;
    pub const CLIENT_NAME: &'static str = "eERC_FINISH_GAME_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_bool(self.is_clear);
        w.write_wstring(&self.map_code);
        w.write_bool(self.flag);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.guild_person_counts.len() as u32);
        for (k, v) in &self.guild_person_counts {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_i64(*v);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.rewards.len() as u32);
        for (k, v) in &self.rewards {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            v.encode(w);
        }
        w.write_i32(self.rank_first);
        w.write_i32(self.rank_final);
        w.write_i32(self.box_grade);
        w.write_i32(self.extra_box_cost);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.bonus_monsters.len() as u32);
        for item in &self.bonus_monsters {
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
        out.is_clear = r.read_bool()?;
        out.map_code = r.read_wstring()?;
        out.flag = r.read_bool()?;
        out.guild_person_counts = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i64()?))?;
        out.rewards = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(SingleReward::decode(r)?))?;
        out.rank_first = r.read_i32()?;
        out.rank_final = r.read_i32()?;
        out.box_grade = r.read_i32()?;
        out.extra_box_cost = r.read_i32()?;
        out.bonus_monsters = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FinishGameAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5060: `eERC_ROOM_MEM_INFO_REQ`.
/// Sent when a Find party row is clicked: GetRoomMemberInfoREQ(
/// m_vecRoomList\[iChildIdx\].m_nRoomUID ). Live: ffffff7f + i64 room uid.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomMemInfoReq {
    pub header: u32,
    pub room_uid: i64,
}

impl Default for RoomMemInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            room_uid: 0,
        }
    }
}

impl RoomMemInfoReq {
    pub const OPCODE: u32 = 5060;
    pub const CLIENT_NAME: &'static str = "eERC_ROOM_MEM_INFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.room_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.room_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RoomMemInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// 5061 member entry: A client routine checks tag 0x1E without a byte, then reader
/// A client routine. Names from the Find party member row:
/// SquareUID +0, CharUID +8, CharNick +0x14, Class +0x30, CharLevel +0x33.
/// Stress gauge a client routine (row filler): max = property 0x67, plus
/// 0x68 when a client routine holds, plus 0x69 when flags & 2, plus a further bonus
/// when stress_bonus is set; stress >= max greys the row and shows UI_2356.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomMemberInfo {
    pub square_uid: i64,
    pub char_uid: i64,
    // +0x10; bit 0x2 adds property 0x69 to the max stress
    pub flags: u32,
    pub name: String,
    pub char_class: u8,
    // +0x31, current stress shown as stress/max
    pub stress: i16,
    pub level: u8,
    // +0x8E, adds+4 minus the base to the max stress
    pub stress_bonus: bool,
}

impl Default for RoomMemberInfo {
    fn default() -> Self {
        Self {
            square_uid: 0,
            char_uid: 0,
            flags: 0,
            name: String::new(),
            char_class: 0,
            stress: 0,
            level: 0,
            stress_bonus: false,
        }
    }
}

impl RoomMemberInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.square_uid);
        w.write_i64(self.char_uid);
        w.write_u32(self.flags);
        w.write_wstring(&self.name);
        w.write_u8(self.char_class);
        w.write_i16(self.stress);
        w.write_u8(self.level);
        w.write_i64(0);
        w.write_i64(0);
        w.write_bytes(&[0u8; 74]);
        w.write_bool(self.stress_bonus);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.square_uid = r.read_i64()?;
        out.char_uid = r.read_i64()?;
        out.flags = r.read_u32()?;
        out.name = r.read_wstring()?;
        out.char_class = r.read_u8()?;
        out.stress = r.read_i16()?;
        out.level = r.read_u8()?;
        let _ = r.read_i64()?;
        let _ = r.read_i64()?;
        let _ = r.read_array::<74>()?;
        out.stress_bonus = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5061: `eERC_ROOM_MEM_INFO_ACK`.
/// JUserClient::OneERC_ROOM_MEM_INFO_ACK a client routine: result peek, then jAck
/// : i32 result, i64 room uid, two tagged vectors.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomMemInfoAck {
    pub result: u32,
    pub room_uid: i64,
    // +0xC, a client routine (0xA6-byte elements)
    pub members: Vec<RoomMemberInfo>,
}

impl Default for RoomMemInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            room_uid: 0,
            members: Vec::new(),
        }
    }
}

impl RoomMemInfoAck {
    pub const OPCODE: u32 = 5061;
    pub const CLIENT_NAME: &'static str = "eERC_ROOM_MEM_INFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.room_uid);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.members.len() as u32);
        for item in &self.members {
            item.encode(w);
        }
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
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
        out.room_uid = r.read_i64()?;
        out.members = r.read_tagged_vector(|r| Ok(RoomMemberInfo::decode(r)?))?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RoomMemInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5047: `eERC_REQUEST_JOIN_ROOM_REQ`.
/// View party info "Join": RequestJoinRoomREQ( nRoomUID ). Live: ffffff7f + i64.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestJoinRoomReq {
    pub header: u32,
    pub room_uid: i64,
}

impl Default for RequestJoinRoomReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            room_uid: 0,
        }
    }
}

impl RequestJoinRoomReq {
    pub const OPCODE: u32 = 5047;
    pub const CLIENT_NAME: &'static str = "eERC_REQUEST_JOIN_ROOM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.room_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.room_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RequestJoinRoomReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5048: `eERC_REQUEST_JOIN_ROOM_ACK`.
/// Sent to the room host. GameRoom page dispatcher (case 46) ->
/// A client routine: result, "nRoomUID >> jReqChar" (jReqChar, the
/// 5061 member struct), then a confirmation popup for the host.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestJoinRoomAck {
    pub result: u32,
    pub room_uid: i64,
    pub requester: RoomMemberInfo,
}

impl Default for RequestJoinRoomAck {
    fn default() -> Self {
        Self {
            result: 0,
            room_uid: 0,
            requester: RoomMemberInfo::default(),
        }
    }
}

impl RequestJoinRoomAck {
    pub const OPCODE: u32 = 5048;
    pub const CLIENT_NAME: &'static str = "eERC_REQUEST_JOIN_ROOM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.room_uid);
        self.requester.encode(w);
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
        out.room_uid = r.read_i64()?;
        out.requester = RoomMemberInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RequestJoinRoomAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5011: `eERC_CHANGE_ROOMINFO_REQ`.
/// Party info OK. Sender writes a whole jRoomInfo
/// : room UID, title, max users (control 2), gate, map and
/// difficulty; the caller stores gate/map/diff in its own room (+0x3C/+0x40/+0x44)
/// first. Live 2026-11-21: cur_users, state and the two i64s are uninitialised.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeRoomInfoReq {
    pub header: u32,
    pub room: RoomInfo,
}

impl Default for ChangeRoomInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            room: RoomInfo::default(),
        }
    }
}

impl ChangeRoomInfoReq {
    pub const OPCODE: u32 = 5011;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_ROOMINFO_REQ";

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
        out.room = RoomInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeRoomInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5012: `eERC_CHANGE_ROOMINFO_ACK`.
/// Handler (dispatch): u32 result (0 = ok), then the room
/// info. Copies only max users (+0x2C) and the title (+8) into the
/// party page room; gate/map/diff are not applied. The client waits for it with
/// input locked, so a missing reply froze it.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeRoomInfoAck {
    pub result: u32,
    pub room: RoomInfo,
}

impl Default for ChangeRoomInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            room: RoomInfo::default(),
        }
    }
}

impl ChangeRoomInfoAck {
    pub const OPCODE: u32 = 5012;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_ROOMINFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        self.room.encode(w);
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
        out.room = RoomInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeRoomInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5088: `eERC_CHANGE_ITEM_OBTAIN_REQ`.
/// Looting mode button. Sender (0x13E0), caller: one bool,
/// 1 when the control reads unchecked after its own click toggle. Which value is
/// random and which free looting is not recovered.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeItemObtainReq {
    pub header: u32,
    pub mode: bool,
}

impl Default for ChangeItemObtainReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            mode: false,
        }
    }
}

impl ChangeItemObtainReq {
    pub const OPCODE: u32 = 5088;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_ITEM_OBTAIN_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_bool(self.mode);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.mode = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeItemObtainReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5089: `eERC_CHANGE_ITEM_OBTAIN_ACK`.
/// Handler (dispatch case 0x13E1). It starts with
/// A client routine, which reads an i32 result and returns -1 when the read fails;
/// anything but 0 takes the error path. A bool-only body therefore never reached
/// the checkbox (live trace 2026-11-21: not called). Then one bool: the
/// page stores (value != 1) at +0xB4 and a client routine checks the box when +0xB4 == 1.
/// Live trace 2026-11-21: the control flips itself before a client routine reads it, so
/// the button sends 1 after an inverse ack every time. Echoing the request leaves
/// the box opposite to it, and the next click sends the other mode.
/// A client routine prints UI_1468 "Random looting" when +0xB4 != 0 and UI_1467 "Free for
/// all" otherwise: mode 0 = random looting, mode 1 = free for all.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeItemObtainAck {
    pub result: i32,
    pub mode: bool,
}

impl Default for ChangeItemObtainAck {
    fn default() -> Self {
        Self {
            result: 0,
            mode: false,
        }
    }
}

impl ChangeItemObtainAck {
    pub const OPCODE: u32 = 5089;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_ITEM_OBTAIN_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_bool(self.mode);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.mode = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeItemObtainAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2110: `eEGS_INCREASING_STATUS_NOT`.
/// Handler: 8 x i16 bonus stat points written to player +0x110..+0x11E.
#[derive(Debug, Clone, PartialEq)]
pub struct IncreasingStatusNot {
    pub stat_0: i16,
    pub stat_1: i16,
    pub stat_2: i16,
    pub stat_3: i16,
    pub stat_4: i16,
    pub stat_5: i16,
    pub stat_6: i16,
    pub stat_7: i16,
}

impl Default for IncreasingStatusNot {
    fn default() -> Self {
        Self {
            stat_0: 0,
            stat_1: 0,
            stat_2: 0,
            stat_3: 0,
            stat_4: 0,
            stat_5: 0,
            stat_6: 0,
            stat_7: 0,
        }
    }
}

impl IncreasingStatusNot {
    pub const OPCODE: u32 = 2110;
    pub const CLIENT_NAME: &'static str = "eEGS_INCREASING_STATUS_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i16(self.stat_0);
        w.write_i16(self.stat_1);
        w.write_i16(self.stat_2);
        w.write_i16(self.stat_3);
        w.write_i16(self.stat_4);
        w.write_i16(self.stat_5);
        w.write_i16(self.stat_6);
        w.write_i16(self.stat_7);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.stat_0 = r.read_i16()?;
        out.stat_1 = r.read_i16()?;
        out.stat_2 = r.read_i16()?;
        out.stat_3 = r.read_i16()?;
        out.stat_4 = r.read_i16()?;
        out.stat_5 = r.read_i16()?;
        out.stat_6 = r.read_i16()?;
        out.stat_7 = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for IncreasingStatusNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2288: `eEGS_DUNGEON_EXP_BONUS_FINISH_NOT`.
/// Handler (empty body). 2288/2301 belong to a timed dungeon bonus-EXP
/// buff that the server does not implement yet.
#[derive(Debug, Clone, PartialEq)]
pub struct DungeonExpBonusFinishNot {
}

impl Default for DungeonExpBonusFinishNot {
    fn default() -> Self {
        Self {
        }
    }
}

impl DungeonExpBonusFinishNot {
    pub const OPCODE: u32 = 2288;
    pub const CLIENT_NAME: &'static str = "eEGS_DUNGEON_EXP_BONUS_FINISH_NOT";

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

impl crate::Message for DungeonExpBonusFinishNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2301: `eEGS_DUNGEON_BONUS_EXP_CHANGE_NOT`.
/// Handler (assert: fDunBonusExpRate >> nDunBonusExpRemainTime).
#[derive(Debug, Clone, PartialEq)]
pub struct DungeonBonusExpChangeNot {
    pub bonus_exp_rate: f32,
    pub remain_time: i64,
}

impl Default for DungeonBonusExpChangeNot {
    fn default() -> Self {
        Self {
            bonus_exp_rate: 0.0,
            remain_time: 0,
        }
    }
}

impl DungeonBonusExpChangeNot {
    pub const OPCODE: u32 = 2301;
    pub const CLIENT_NAME: &'static str = "eEGS_DUNGEON_BONUS_EXP_CHANGE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_f32(self.bonus_exp_rate);
        w.write_i64(self.remain_time);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.bonus_exp_rate = r.read_f32()?;
        out.remain_time = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DungeonBonusExpChangeNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2318: `eEGS_DAILY_DUN_ENTER_COUNT_UPDATE_NOT`.
/// Handler (assert: mapDailyDunEnterCount, pair reader).
#[derive(Debug, Clone, PartialEq)]
pub struct DailyDunEnterCountUpdateNot {
    pub enter_counts: std::collections::BTreeMap<u32, i16>,
}

impl Default for DailyDunEnterCountUpdateNot {
    fn default() -> Self {
        Self {
            enter_counts: std::collections::BTreeMap::new(),
        }
    }
}

impl DailyDunEnterCountUpdateNot {
    pub const OPCODE: u32 = 2318;
    pub const CLIENT_NAME: &'static str = "eEGS_DAILY_DUN_ENTER_COUNT_UPDATE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.enter_counts.len() as u32);
        for (k, v) in &self.enter_counts {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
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
        out.enter_counts = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i16()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DailyDunEnterCountUpdateNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2418: `eEGS_SERVERBUFF_ADD_NOT`.
/// Handler (assert: mapNewBuffList).
#[derive(Debug, Clone, PartialEq)]
pub struct ServerBuffAddNot {
    // mapNewBuffList
    pub new_buffs: std::collections::BTreeMap<u32, Vec<u32>>,
}

impl Default for ServerBuffAddNot {
    fn default() -> Self {
        Self {
            new_buffs: std::collections::BTreeMap::new(),
        }
    }
}

impl ServerBuffAddNot {
    pub const OPCODE: u32 = 2418;
    pub const CLIENT_NAME: &'static str = "eEGS_SERVERBUFF_ADD_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.new_buffs.len() as u32);
        for (k, v) in &self.new_buffs {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_u8(crate::jser::TAG_SET);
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
        out.new_buffs = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_tagged_set(|r| Ok(r.read_u32()?))?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ServerBuffAddNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2419: `eEGS_SERVERBUFF_DELETE_NOT`.
/// Handler (assert: mapEndBuffList).
#[derive(Debug, Clone, PartialEq)]
pub struct ServerBuffDeleteNot {
    // mapEndBuffList
    pub end_buffs: std::collections::BTreeMap<u32, Vec<u32>>,
}

impl Default for ServerBuffDeleteNot {
    fn default() -> Self {
        Self {
            end_buffs: std::collections::BTreeMap::new(),
        }
    }
}

impl ServerBuffDeleteNot {
    pub const OPCODE: u32 = 2419;
    pub const CLIENT_NAME: &'static str = "eEGS_SERVERBUFF_DELETE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.end_buffs.len() as u32);
        for (k, v) in &self.end_buffs {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_u8(crate::jser::TAG_SET);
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
        out.end_buffs = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_tagged_set(|r| Ok(r.read_u32()?))?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ServerBuffDeleteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2421: `eEGS_MONSTER_DEAD_NOT`.
/// Handler (assert: nDeadMobID >> strMapID >> nSlotID). It discards the
/// fields and only sets byte +0x44 singleton; no
/// reader was found near its 17 callers, so the server does not send it yet.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterDeadNot {
    pub dead_mob_id: i32,
    pub map_id: String,
    pub slot_id: i32,
}

impl Default for MonsterDeadNot {
    fn default() -> Self {
        Self {
            dead_mob_id: 0,
            map_id: String::new(),
            slot_id: 0,
        }
    }
}

impl MonsterDeadNot {
    pub const OPCODE: u32 = 2421;
    pub const CLIENT_NAME: &'static str = "eEGS_MONSTER_DEAD_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.dead_mob_id);
        w.write_wstring(&self.map_id);
        w.write_i32(self.slot_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.dead_mob_id = r.read_i32()?;
        out.map_id = r.read_wstring()?;
        out.slot_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterDeadNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2443: `eEGS_DAILY_DUN_CLEAR_COUNT_UPDATE_NOT`.
/// Handler (assert: mapDailyDunClearCount, pair reader).
#[derive(Debug, Clone, PartialEq)]
pub struct DailyDunClearCountUpdateNot {
    pub clear_counts: std::collections::BTreeMap<u32, i16>,
}

impl Default for DailyDunClearCountUpdateNot {
    fn default() -> Self {
        Self {
            clear_counts: std::collections::BTreeMap::new(),
        }
    }
}

impl DailyDunClearCountUpdateNot {
    pub const OPCODE: u32 = 2443;
    pub const CLIENT_NAME: &'static str = "eEGS_DAILY_DUN_CLEAR_COUNT_UPDATE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.clear_counts.len() as u32);
        for (k, v) in &self.clear_counts {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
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
        out.clear_counts = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_i16()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DailyDunClearCountUpdateNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// 32-byte element of 2517 vecKeepBuffChange: A client routine ->
/// A client routine (i64, i64, i64, 8 bytes; ctor: uid -1, rest 0).
#[derive(Debug, Clone, PartialEq)]
pub struct KeepBuffChange {
    // +0x00 map key; 2518 removes by this UID
    pub uid: i64,
    // +0x08 the handler sets +0x10 = now_ms + this
    pub remain_ms: i64,
    // +0x10 overwritten by the client with now_ms + remain_ms
    pub end_time_ms: i64,
}

impl Default for KeepBuffChange {
    fn default() -> Self {
        Self {
            uid: -1,
            remain_ms: 0,
            end_time_ms: 0,
        }
    }
}

impl KeepBuffChange {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.uid);
        w.write_i64(self.remain_ms);
        w.write_i64(self.end_time_ms);
        w.write_u64(0);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.uid = r.read_i64()?;
        out.remain_ms = r.read_i64()?;
        out.end_time_ms = r.read_i64()?;
        let _ = r.read_u64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// jKeepCooltimeInfo, reader (applied, map
/// keyed by +0). The earlier raw\[24\] layout was too short.
#[derive(Debug, Clone, PartialEq)]
pub struct KeepCooltimeInfo {
    // +0x00 map key
    pub cooltime_id: u32,
}

impl Default for KeepCooltimeInfo {
    fn default() -> Self {
        Self {
            cooltime_id: 0,
        }
    }
}

impl KeepCooltimeInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.cooltime_id);
        w.write_astring(&String::new());
        w.write_i64(0);
        w.write_f32(0.0);
        w.write_f32(0.0);
        w.write_u64(0);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.cooltime_id = r.read_u32()?;
        let _ = r.read_astring()?;
        let _ = r.read_i64()?;
        let _ = r.read_f32()?;
        let _ = r.read_f32()?;
        let _ = r.read_u64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2517: `eEGS_KEEP_BUFF_INSERT_NOT`.
/// Handler (assert: vecKeepBuffChange >> jKeepCooltimeInfo).
#[derive(Debug, Clone, PartialEq)]
pub struct KeepBuffInsertNot {
    // vecKeepBuffChange
    pub changes: Vec<KeepBuffChange>,
    // jKeepCooltimeInfo
    pub cooltime: KeepCooltimeInfo,
}

impl Default for KeepBuffInsertNot {
    fn default() -> Self {
        Self {
            changes: Vec::new(),
            cooltime: KeepCooltimeInfo::default(),
        }
    }
}

impl KeepBuffInsertNot {
    pub const OPCODE: u32 = 2517;
    pub const CLIENT_NAME: &'static str = "eEGS_KEEP_BUFF_INSERT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.changes.len() as u32);
        for item in &self.changes {
            item.encode(w);
        }
        self.cooltime.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.changes = r.read_tagged_vector(|r| Ok(KeepBuffChange::decode(r)?))?;
        out.cooltime = KeepCooltimeInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for KeepBuffInsertNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2518: `eEGS_KEEP_BUFF_DELETE_NOT`.
/// Handler (assert: vecKeepBuffUIDDelete).
#[derive(Debug, Clone, PartialEq)]
pub struct KeepBuffDeleteNot {
    pub keep_buff_uids: Vec<i64>,
}

impl Default for KeepBuffDeleteNot {
    fn default() -> Self {
        Self {
            keep_buff_uids: Vec::new(),
        }
    }
}

impl KeepBuffDeleteNot {
    pub const OPCODE: u32 = 2518;
    pub const CLIENT_NAME: &'static str = "eEGS_KEEP_BUFF_DELETE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.keep_buff_uids.len() as u32);
        for item in &self.keep_buff_uids {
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
        out.keep_buff_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for KeepBuffDeleteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2519: `eEGS_KEEP_BUFF_CLEAR_NOT`.
/// Handler (empty body).
#[derive(Debug, Clone, PartialEq)]
pub struct KeepBuffClearNot {
}

impl Default for KeepBuffClearNot {
    fn default() -> Self {
        Self {
        }
    }
}

impl KeepBuffClearNot {
    pub const OPCODE: u32 = 2519;
    pub const CLIENT_NAME: &'static str = "eEGS_KEEP_BUFF_CLEAR_NOT";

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

impl crate::Message for KeepBuffClearNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2520: `eEGS_KEEP_COOLTIME_DELETE_NOT`.
/// Handler (assert: vecExpireCooltimeList).
#[derive(Debug, Clone, PartialEq)]
pub struct KeepCooltimeDeleteNot {
    pub expire_cooltime_list: Vec<i32>,
}

impl Default for KeepCooltimeDeleteNot {
    fn default() -> Self {
        Self {
            expire_cooltime_list: Vec::new(),
        }
    }
}

impl KeepCooltimeDeleteNot {
    pub const OPCODE: u32 = 2520;
    pub const CLIENT_NAME: &'static str = "eEGS_KEEP_COOLTIME_DELETE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.expire_cooltime_list.len() as u32);
        for item in &self.expire_cooltime_list {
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
        out.expire_cooltime_list = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for KeepCooltimeDeleteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2521: `eEGS_KEEP_COOLTIME_CLEAR_NOT`.
/// Handler (empty body).
#[derive(Debug, Clone, PartialEq)]
pub struct KeepCooltimeClearNot {
}

impl Default for KeepCooltimeClearNot {
    fn default() -> Self {
        Self {
        }
    }
}

impl KeepCooltimeClearNot {
    pub const OPCODE: u32 = 2521;
    pub const CLIENT_NAME: &'static str = "eEGS_KEEP_COOLTIME_CLEAR_NOT";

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

impl crate::Message for KeepCooltimeClearNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2585: `eEGS_TREASURE_COUNT_CHANGE_NOT`.
/// Handler (assert: iAvailableCnt).
#[derive(Debug, Clone, PartialEq)]
pub struct TreasureCountChangeNot {
    pub available_count: i32,
}

impl Default for TreasureCountChangeNot {
    fn default() -> Self {
        Self {
            available_count: 0,
        }
    }
}

impl TreasureCountChangeNot {
    pub const OPCODE: u32 = 2585;
    pub const CLIENT_NAME: &'static str = "eEGS_TREASURE_COUNT_CHANGE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.available_count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.available_count = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TreasureCountChangeNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// 8-byte element of vecFishingInfo: A client routine
/// (u32, 4 bytes; locals preset to -1 / 0). A client routine copies the list to
/// JAppPageFishing +0xE0; no reader of that vector was found in the page.
#[derive(Debug, Clone, PartialEq)]
pub struct ServerBuffFishingInfo {
}

impl Default for ServerBuffFishingInfo {
    fn default() -> Self {
        Self {
        }
    }
}

impl ServerBuffFishingInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(4294967295);
        w.write_f32(0.0);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        let _ = r.read_u32()?;
        let _ = r.read_f32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2641: `eEGS_SERVERBUFF_ADDITION_FISHING_NOT`.
/// Handler (assert: vecFishingInfo).
#[derive(Debug, Clone, PartialEq)]
pub struct ServerBuffAdditionFishingNot {
    // vecFishingInfo
    pub fishing_infos: Vec<ServerBuffFishingInfo>,
}

impl Default for ServerBuffAdditionFishingNot {
    fn default() -> Self {
        Self {
            fishing_infos: Vec::new(),
        }
    }
}

impl ServerBuffAdditionFishingNot {
    pub const OPCODE: u32 = 2641;
    pub const CLIENT_NAME: &'static str = "eEGS_SERVERBUFF_ADDITION_FISHING_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.fishing_infos.len() as u32);
        for item in &self.fishing_infos {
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
        out.fishing_infos = r.read_tagged_vector(|r| Ok(ServerBuffFishingInfo::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ServerBuffAdditionFishingNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2704: `eEGS_CLEAR_USAGELIMIT_NOT`.
/// Handler (empty body).
#[derive(Debug, Clone, PartialEq)]
pub struct ClearUsageLimitNot {
}

impl Default for ClearUsageLimitNot {
    fn default() -> Self {
        Self {
        }
    }
}

impl ClearUsageLimitNot {
    pub const OPCODE: u32 = 2704;
    pub const CLIENT_NAME: &'static str = "eEGS_CLEAR_USAGELIMIT_NOT";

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

impl crate::Message for ClearUsageLimitNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5052: `eERC_AGAIN_SELECT_DUNGEON_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct AgainSelectDungeonReq {
    pub header: u32,
}

impl Default for AgainSelectDungeonReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl AgainSelectDungeonReq {
    pub const OPCODE: u32 = 5052;
    pub const CLIENT_NAME: &'static str = "eERC_AGAIN_SELECT_DUNGEON_REQ";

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

impl crate::Message for AgainSelectDungeonReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5053: `eERC_AGAIN_SELECT_DUNGEON_ACK`.
/// Handler (assert: mapMaxDunHistory >> setMinCitadelHistory >> strGateID >> setPerformingQuest).
#[derive(Debug, Clone, PartialEq)]
pub struct AgainSelectDungeonAck {
    pub result: u32,
    pub history: std::collections::BTreeMap<String, DungeonHistory>,
    pub min_citadel_history: Vec<String>,
    pub gate_id: String,
    // setPerformingQuest: u32 quest id hashes (h32 accepts values >= 2^31)
    pub active_quests: Vec<u32>,
}

impl Default for AgainSelectDungeonAck {
    fn default() -> Self {
        Self {
            result: 0,
            history: std::collections::BTreeMap::new(),
            min_citadel_history: Vec::new(),
            gate_id: String::new(),
            active_quests: Vec::new(),
        }
    }
}

impl AgainSelectDungeonAck {
    pub const OPCODE: u32 = 5053;
    pub const CLIENT_NAME: &'static str = "eERC_AGAIN_SELECT_DUNGEON_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.history.len() as u32);
        for (k, v) in &self.history {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_wstring(&k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.min_citadel_history.len() as u32);
        for item in &self.min_citadel_history {
            w.write_wstring(&item);
        }
        w.write_wstring(&self.gate_id);
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.active_quests.len() as u32);
        for item in &self.active_quests {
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
        out.history = r.read_tagged_map(|r| Ok(r.read_wstring()?), |r| Ok(DungeonHistory::decode(r)?))?;
        out.min_citadel_history = r.read_tagged_set(|r| Ok(r.read_wstring()?))?;
        out.gate_id = r.read_wstring()?;
        out.active_quests = r.read_tagged_set(|r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AgainSelectDungeonAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5136: `eERC_FAIL_DUNGEON_ENTER_ITEM_NOT`.
/// Handler (assert: nFailCharUID).
#[derive(Debug, Clone, PartialEq)]
pub struct FailDungeonEnterItemNot {
    pub fail_char_uid: i64,
}

impl Default for FailDungeonEnterItemNot {
    fn default() -> Self {
        Self {
            fail_char_uid: 0,
        }
    }
}

impl FailDungeonEnterItemNot {
    pub const OPCODE: u32 = 5136;
    pub const CLIENT_NAME: &'static str = "eERC_FAIL_DUNGEON_ENTER_ITEM_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.fail_char_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.fail_char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FailDungeonEnterItemNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5222: `eERC_FAIL_DUNGEON_ENTER_LIMIT_NOT`.
/// Handler (assert: nFailCharUID).
#[derive(Debug, Clone, PartialEq)]
pub struct FailDungeonEnterLimitNot {
    pub fail_char_uid: i64,
}

impl Default for FailDungeonEnterLimitNot {
    fn default() -> Self {
        Self {
            fail_char_uid: 0,
        }
    }
}

impl FailDungeonEnterLimitNot {
    pub const OPCODE: u32 = 5222;
    pub const CLIENT_NAME: &'static str = "eERC_FAIL_DUNGEON_ENTER_LIMIT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.fail_char_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.fail_char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FailDungeonEnterLimitNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5236: `eERC_TRAINING_JOIN_ROOM_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct TrainingJoinRoomReq {
    pub header: u32,
}

impl Default for TrainingJoinRoomReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl TrainingJoinRoomReq {
    pub const OPCODE: u32 = 5236;
    pub const CLIENT_NAME: &'static str = "eERC_TRAINING_JOIN_ROOM_REQ";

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

impl crate::Message for TrainingJoinRoomReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5237: `eERC_TRAINING_JOIN_ROOM_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct TrainingJoinRoomAck {
    pub result: u32,
}

impl Default for TrainingJoinRoomAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl TrainingJoinRoomAck {
    pub const OPCODE: u32 = 5237;
    pub const CLIENT_NAME: &'static str = "eERC_TRAINING_JOIN_ROOM_ACK";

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

impl crate::Message for TrainingJoinRoomAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5238: `eERC_TRAINING_LEAVE_ROOM_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct TrainingLeaveRoomReq {
    pub header: u32,
}

impl Default for TrainingLeaveRoomReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl TrainingLeaveRoomReq {
    pub const OPCODE: u32 = 5238;
    pub const CLIENT_NAME: &'static str = "eERC_TRAINING_LEAVE_ROOM_REQ";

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

impl crate::Message for TrainingLeaveRoomReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5239: `eERC_TRAINING_LEAVE_ROOM_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct TrainingLeaveRoomAck {
    pub result: u32,
}

impl Default for TrainingLeaveRoomAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl TrainingLeaveRoomAck {
    pub const OPCODE: u32 = 5239;
    pub const CLIENT_NAME: &'static str = "eERC_TRAINING_LEAVE_ROOM_ACK";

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

impl crate::Message for TrainingLeaveRoomAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5240: `eERC_MONSTER_REGEN_REQ`.
/// Sender (assert: nRegenMobID << nSlotID).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterRegenReq {
    pub header: u32,
    pub regen_mob_id: i32,
    pub slot_id: i32,
}

impl Default for MonsterRegenReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            regen_mob_id: 0,
            slot_id: 0,
        }
    }
}

impl MonsterRegenReq {
    pub const OPCODE: u32 = 5240;
    pub const CLIENT_NAME: &'static str = "eERC_MONSTER_REGEN_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.regen_mob_id);
        w.write_i32(self.slot_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.regen_mob_id = r.read_i32()?;
        out.slot_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MonsterRegenReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5241: `eERC_MONSTER_REGEN_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterRegenAck {
    pub result: u32,
}

impl Default for MonsterRegenAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl MonsterRegenAck {
    pub const OPCODE: u32 = 5241;
    pub const CLIENT_NAME: &'static str = "eERC_MONSTER_REGEN_ACK";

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

impl crate::Message for MonsterRegenAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5326: `eERC_FAIL_DUNGEON_HACKDOUBT_NOT`.
/// Handler (assert: nHackDoubtCharUID).
#[derive(Debug, Clone, PartialEq)]
pub struct FailDungeonHackDoubtNot {
    pub hack_doubt_char_uid: i64,
}

impl Default for FailDungeonHackDoubtNot {
    fn default() -> Self {
        Self {
            hack_doubt_char_uid: 0,
        }
    }
}

impl FailDungeonHackDoubtNot {
    pub const OPCODE: u32 = 5326;
    pub const CLIENT_NAME: &'static str = "eERC_FAIL_DUNGEON_HACKDOUBT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.hack_doubt_char_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.hack_doubt_char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FailDungeonHackDoubtNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5342: `eERC_TREASURE_FIND_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct TreasureFindReq {
    pub header: u32,
    pub treasure_id: i32,
}

impl Default for TreasureFindReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            treasure_id: 0,
        }
    }
}

impl TreasureFindReq {
    pub const OPCODE: u32 = 5342;
    pub const CLIENT_NAME: &'static str = "eERC_TREASURE_FIND_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.treasure_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.treasure_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TreasureFindReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5343: `eERC_TREASURE_FIND_ACK`.
/// Handler (assert: vecItemOut >> bSuccess).
#[derive(Debug, Clone, PartialEq)]
pub struct TreasureFindAck {
    pub result: u32,
    pub items: Vec<Item>,
    pub success: bool,
}

impl Default for TreasureFindAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            success: true,
        }
    }
}

impl TreasureFindAck {
    pub const OPCODE: u32 = 5343;
    pub const CLIENT_NAME: &'static str = "eERC_TREASURE_FIND_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_bool(self.success);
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
        out.success = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TreasureFindAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2289: `eEGS_CRONOS_TAKE_REWARD_REQ`.
/// Attendance (Cronos) reward request -> 2290.
#[derive(Debug, Clone, PartialEq)]
pub struct CronosRewardReq {
    pub header: u32,
    pub index: i32,
    pub reward_select: i32,
}

impl Default for CronosRewardReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            index: 0,
            reward_select: 0,
        }
    }
}

impl CronosRewardReq {
    pub const OPCODE: u32 = 2289;
    pub const CLIENT_NAME: &'static str = "eEGS_CRONOS_TAKE_REWARD_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.index);
        w.write_i32(self.reward_select);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.index = r.read_i32()?;
        out.reward_select = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CronosRewardReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2290: `eEGS_CRONOS_TAKE_REWARD_ACK`.
/// Handler (assert: jInfo >> vecItem >> iIndex >> iRewardSelect).
#[derive(Debug, Clone, PartialEq)]
pub struct CronosRewardAck {
    pub result: u32,
    // A client routine
    pub info: [u8; 28],
    pub items: Vec<Item>,
    pub index: i32,
    pub reward_select: i32,
}

impl Default for CronosRewardAck {
    fn default() -> Self {
        Self {
            result: 0,
            info: [0u8; 28],
            items: Vec::new(),
            index: 0,
            reward_select: 0,
        }
    }
}

impl CronosRewardAck {
    pub const OPCODE: u32 = 2290;
    pub const CLIENT_NAME: &'static str = "eEGS_CRONOS_TAKE_REWARD_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_bytes(&self.info);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i32(self.index);
        w.write_i32(self.reward_select);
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
        out.info = r.read_array::<28>()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.index = r.read_i32()?;
        out.reward_select = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CronosRewardAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2291: `eEGS_CRONOS_UPDATE_DATA_NOT`.
/// Handler (assert: m_jToday >> m_mapDailyInfo >> m_jDataLimit >> m_iCountFrom >> nGMTMinute).
#[derive(Debug, Clone, PartialEq)]
pub struct CronosCalendarNot {
    // A client routine
    pub today: [u8; 12],
    // m_mapDailyInfo: date -> entry
    pub daily_info: std::collections::BTreeMap<[u8; 12], [u8; 28]>,
    // A client routine
    pub data_limit: [u8; 12],
    pub count_from: i32,
    pub gmt_minute: i32,
}

impl Default for CronosCalendarNot {
    fn default() -> Self {
        Self {
            today: [0u8; 12],
            daily_info: std::collections::BTreeMap::new(),
            data_limit: [0u8; 12],
            count_from: 0,
            gmt_minute: 0,
        }
    }
}

impl CronosCalendarNot {
    pub const OPCODE: u32 = 2291;
    pub const CLIENT_NAME: &'static str = "eEGS_CRONOS_UPDATE_DATA_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bytes(&self.today);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.daily_info.len() as u32);
        for (k, v) in &self.daily_info {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_bytes(k.as_slice());
            w.write_bytes(v.as_slice());
        }
        w.write_bytes(&self.data_limit);
        w.write_i32(self.count_from);
        w.write_i32(self.gmt_minute);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.today = r.read_array::<12>()?;
        out.daily_info = r.read_tagged_map(|r| Ok(r.read_array::<12>()?), |r| Ok(r.read_array::<28>()?))?;
        out.data_limit = r.read_array::<12>()?;
        out.count_from = r.read_i32()?;
        out.gmt_minute = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CronosCalendarNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2292: `eEGS_CHEAT_CRONOS_INSERT_REQ`.
/// Attendance info request -> 2293.
#[derive(Debug, Clone, PartialEq)]
pub struct CronosInfoReq {
    pub header: u32,
}

impl Default for CronosInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CronosInfoReq {
    pub const OPCODE: u32 = 2292;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_CRONOS_INSERT_REQ";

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

impl crate::Message for CronosInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2293: `eEGS_CHEAT_CRONOS_INSERT_ACK`.
/// Handler (assert: jInfo).
#[derive(Debug, Clone, PartialEq)]
pub struct CronosInfoAck {
    pub result: u32,
    // A client routine
    pub info: [u8; 28],
}

impl Default for CronosInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            info: [0u8; 28],
        }
    }
}

impl CronosInfoAck {
    pub const OPCODE: u32 = 2293;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_CRONOS_INSERT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_bytes(&self.info);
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
        out.info = r.read_array::<28>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CronosInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2294: `eEGS_CHEAT_CRONOS_DELETE_REQ`.
/// Attendance date request -> 2295.
#[derive(Debug, Clone, PartialEq)]
pub struct CronosDateReq {
    pub header: u32,
}

impl Default for CronosDateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CronosDateReq {
    pub const OPCODE: u32 = 2294;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_CRONOS_DELETE_REQ";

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

impl crate::Message for CronosDateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2295: `eEGS_CHEAT_CRONOS_DELETE_ACK`.
/// Handler (assert: jDate).
#[derive(Debug, Clone, PartialEq)]
pub struct CronosDateAck {
    pub result: u32,
    // A client routine
    pub date: [u8; 12],
}

impl Default for CronosDateAck {
    fn default() -> Self {
        Self {
            result: 0,
            date: [0u8; 12],
        }
    }
}

impl CronosDateAck {
    pub const OPCODE: u32 = 2295;
    pub const CLIENT_NAME: &'static str = "eEGS_CHEAT_CRONOS_DELETE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_bytes(&self.date);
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
        out.date = r.read_array::<12>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CronosDateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2296: `eEGS_CRONOS_TODAY_TIME_REQ`.
/// Attendance today login time request -> 2297.
#[derive(Debug, Clone, PartialEq)]
pub struct CronosTodayTimeReq {
    pub header: u32,
}

impl Default for CronosTodayTimeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CronosTodayTimeReq {
    pub const OPCODE: u32 = 2296;
    pub const CLIENT_NAME: &'static str = "eEGS_CRONOS_TODAY_TIME_REQ";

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

impl crate::Message for CronosTodayTimeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2297: `eEGS_CRONOS_TODAY_TIME_ACK`.
/// Handler (assert: m_nTodayLoginSecond).
#[derive(Debug, Clone, PartialEq)]
pub struct CronosTodayTimeAck {
    pub result: u32,
    pub today_login_second: i32,
}

impl Default for CronosTodayTimeAck {
    fn default() -> Self {
        Self {
            result: 0,
            today_login_second: 0,
        }
    }
}

impl CronosTodayTimeAck {
    pub const OPCODE: u32 = 2297;
    pub const CLIENT_NAME: &'static str = "eEGS_CRONOS_TODAY_TIME_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.today_login_second);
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
        out.today_login_second = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CronosTodayTimeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2298: `eEGS_CRONOS_UPDATE_TODAY_NOT`.
/// Handler (assert: jInfo).
#[derive(Debug, Clone, PartialEq)]
pub struct CronosDailyUpdateNot {
    // A client routine
    pub info: [u8; 28],
}

impl Default for CronosDailyUpdateNot {
    fn default() -> Self {
        Self {
            info: [0u8; 28],
        }
    }
}

impl CronosDailyUpdateNot {
    pub const OPCODE: u32 = 2298;
    pub const CLIENT_NAME: &'static str = "eEGS_CRONOS_UPDATE_TODAY_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bytes(&self.info);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.info = r.read_array::<28>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CronosDailyUpdateNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2299: `eEGS_CRONOS_STAMP_REQ`.
/// Attendance stamp request -> 2300.
#[derive(Debug, Clone, PartialEq)]
pub struct CronosStampReq {
    pub header: u32,
}

impl Default for CronosStampReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl CronosStampReq {
    pub const OPCODE: u32 = 2299;
    pub const CLIENT_NAME: &'static str = "eEGS_CRONOS_STAMP_REQ";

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

impl crate::Message for CronosStampReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2300: `eEGS_CRONOS_STAMP_ACK`.
/// Handler (assert: mapInfo >> vecItem >> nItemID).
#[derive(Debug, Clone, PartialEq)]
pub struct CronosStampAck {
    pub result: u32,
    // mapInfo: same date -> entry layout as 2291
    pub daily_info: std::collections::BTreeMap<[u8; 12], [u8; 28]>,
    pub items: Vec<Item>,
    pub item_id: i32,
}

impl Default for CronosStampAck {
    fn default() -> Self {
        Self {
            result: 0,
            daily_info: std::collections::BTreeMap::new(),
            items: Vec::new(),
            item_id: 0,
        }
    }
}

impl CronosStampAck {
    pub const OPCODE: u32 = 2300;
    pub const CLIENT_NAME: &'static str = "eEGS_CRONOS_STAMP_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.daily_info.len() as u32);
        for (k, v) in &self.daily_info {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_bytes(k.as_slice());
            w.write_bytes(v.as_slice());
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i32(self.item_id);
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
        out.daily_info = r.read_tagged_map(|r| Ok(r.read_array::<12>()?), |r| Ok(r.read_array::<28>()?))?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.item_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CronosStampAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Explore status record, reader (2655).
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreInfo {
    pub explore_time: i16,
    pub state: u8,
    pub complete_date: [u8; 12],
    pub rewarded: bool,
    pub area_id: i32,
}

impl Default for ExploreInfo {
    fn default() -> Self {
        Self {
            explore_time: 0,
            state: 0,
            complete_date: [0u8; 12],
            rewarded: false,
            area_id: 0,
        }
    }
}

impl ExploreInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i16(self.explore_time);
        w.write_u8(self.state);
        w.write_bytes(&self.complete_date);
        w.write_bool(self.rewarded);
        w.write_i32(self.area_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.explore_time = r.read_i16()?;
        out.state = r.read_u8()?;
        out.complete_date = r.read_array::<12>()?;
        out.rewarded = r.read_bool()?;
        out.area_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2651: `eEGS_EXPLORE_START_REQ`.
/// Start explore request -> 2652.
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreStartReq {
    pub header: u32,
    pub char_uid: i64,
    pub explore_time: i16,
}

impl Default for ExploreStartReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
            explore_time: 0,
        }
    }
}

impl ExploreStartReq {
    pub const OPCODE: u32 = 2651;
    pub const CLIENT_NAME: &'static str = "eEGS_EXPLORE_START_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.char_uid);
        w.write_i16(self.explore_time);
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
        out.explore_time = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ExploreStartReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2652: `eEGS_EXPLORE_START_ACK`.
/// Handler (assert: nExploreCharUID >> tExploreCompleteDate >> sExploreTime >> vecItemOut >> sStress).
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreStartAck {
    pub result: u32,
    pub explore_char_uid: i64,
    pub complete_date: [u8; 12],
    pub explore_time: i16,
    pub items: Vec<Item>,
    pub stress: i16,
}

impl Default for ExploreStartAck {
    fn default() -> Self {
        Self {
            result: 0,
            explore_char_uid: 0,
            complete_date: [0u8; 12],
            explore_time: 0,
            items: Vec::new(),
            stress: 0,
        }
    }
}

impl ExploreStartAck {
    pub const OPCODE: u32 = 2652;
    pub const CLIENT_NAME: &'static str = "eEGS_EXPLORE_START_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.explore_char_uid);
        w.write_bytes(&self.complete_date);
        w.write_i16(self.explore_time);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i16(self.stress);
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
        out.explore_char_uid = r.read_i64()?;
        out.complete_date = r.read_array::<12>()?;
        out.explore_time = r.read_i16()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.stress = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ExploreStartAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2653: `eEGS_EXPLORE_CANCEL_REQ`.
/// Cancel explore request -> 2654.
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreCancelReq {
    pub header: u32,
    pub explore_char_uid: i64,
}

impl Default for ExploreCancelReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            explore_char_uid: 0,
        }
    }
}

impl ExploreCancelReq {
    pub const OPCODE: u32 = 2653;
    pub const CLIENT_NAME: &'static str = "eEGS_EXPLORE_CANCEL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.explore_char_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.explore_char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ExploreCancelReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2654: `eEGS_EXPLORE_CANCEL_ACK`.
/// Handler (assert: nExploreCharUID >> mapReward).
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreCancelAck {
    pub result: u32,
    pub explore_char_uid: i64,
    // mapReward: A client routine (i64 key, 12-byte item block); key meaning not recovered
    pub rewards: std::collections::BTreeMap<i64, AddedItemNotice>,
}

impl Default for ExploreCancelAck {
    fn default() -> Self {
        Self {
            result: 0,
            explore_char_uid: 0,
            rewards: std::collections::BTreeMap::new(),
        }
    }
}

impl ExploreCancelAck {
    pub const OPCODE: u32 = 2654;
    pub const CLIENT_NAME: &'static str = "eEGS_EXPLORE_CANCEL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.explore_char_uid);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.rewards.len() as u32);
        for (k, v) in &self.rewards {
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
        out.explore_char_uid = r.read_i64()?;
        out.rewards = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(AddedItemNotice::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ExploreCancelAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2655: `eEGS_EXPLORE_COMPLETE_NOT`.
/// Handler (assert: nCompleteCharUID >> jExplore >> mapReward).
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreCompleteNot {
    pub complete_char_uid: i64,
    pub explore: ExploreInfo,
    // mapReward: A client routine (i64 key, 12-byte item block); key meaning not recovered
    pub rewards: std::collections::BTreeMap<i64, AddedItemNotice>,
}

impl Default for ExploreCompleteNot {
    fn default() -> Self {
        Self {
            complete_char_uid: 0,
            explore: ExploreInfo::default(),
            rewards: std::collections::BTreeMap::new(),
        }
    }
}

impl ExploreCompleteNot {
    pub const OPCODE: u32 = 2655;
    pub const CLIENT_NAME: &'static str = "eEGS_EXPLORE_COMPLETE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.complete_char_uid);
        self.explore.encode(w);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.rewards.len() as u32);
        for (k, v) in &self.rewards {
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
        out.complete_char_uid = r.read_i64()?;
        out.explore = ExploreInfo::decode(r)?;
        out.rewards = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(AddedItemNotice::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ExploreCompleteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2656: `eEGS_EXPLORE_GET_REWARD_REQ`.
/// Claim explore reward request -> 2657.
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreGetRewardReq {
    pub header: u32,
    pub reward_uid: i64,
}

impl Default for ExploreGetRewardReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            reward_uid: 0,
        }
    }
}

impl ExploreGetRewardReq {
    pub const OPCODE: u32 = 2656;
    pub const CLIENT_NAME: &'static str = "eEGS_EXPLORE_GET_REWARD_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.reward_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.reward_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ExploreGetRewardReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2657: `eEGS_EXPLORE_GET_REWARD_ACK`.
/// Handler (assert: nRewardUID >> vecItemOut).
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreGetRewardAck {
    pub result: u32,
    pub reward_uid: i64,
    pub items: Vec<Item>,
}

impl Default for ExploreGetRewardAck {
    fn default() -> Self {
        Self {
            result: 0,
            reward_uid: 0,
            items: Vec::new(),
        }
    }
}

impl ExploreGetRewardAck {
    pub const OPCODE: u32 = 2657;
    pub const CLIENT_NAME: &'static str = "eEGS_EXPLORE_GET_REWARD_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.reward_uid);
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
        out.reward_uid = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ExploreGetRewardAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2662: `eEGS_EXPLORE_CANCEL_BY_USERUID_REQ`.
/// Cancel explore by user UID -> 2663.
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreCancelByUserUidReq {
    pub header: u32,
    pub explore_char_uid: i64,
}

impl Default for ExploreCancelByUserUidReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            explore_char_uid: 0,
        }
    }
}

impl ExploreCancelByUserUidReq {
    pub const OPCODE: u32 = 2662;
    pub const CLIENT_NAME: &'static str = "eEGS_EXPLORE_CANCEL_BY_USERUID_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.explore_char_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.explore_char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ExploreCancelByUserUidReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2663: `eEGS_EXPLORE_CANCEL_BY_USERUID_ACK`.
/// Handler (assert: nExploreCharUID >> mapReward).
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreCancelByUserUidAck {
    pub result: u32,
    pub explore_char_uid: i64,
    // mapReward: A client routine (i64 key, 12-byte item block); key meaning not recovered
    pub rewards: std::collections::BTreeMap<i64, AddedItemNotice>,
}

impl Default for ExploreCancelByUserUidAck {
    fn default() -> Self {
        Self {
            result: 0,
            explore_char_uid: 0,
            rewards: std::collections::BTreeMap::new(),
        }
    }
}

impl ExploreCancelByUserUidAck {
    pub const OPCODE: u32 = 2663;
    pub const CLIENT_NAME: &'static str = "eEGS_EXPLORE_CANCEL_BY_USERUID_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.explore_char_uid);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.rewards.len() as u32);
        for (k, v) in &self.rewards {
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
        out.explore_char_uid = r.read_i64()?;
        out.rewards = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(AddedItemNotice::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ExploreCancelByUserUidAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5358: `eERC_EXPLORE_JOIN_REQ`.
/// Enter Forest of Oblivion (Explore mode); live capture has empty body.
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreJoinReq {
}

impl Default for ExploreJoinReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl ExploreJoinReq {
    pub const OPCODE: u32 = 5358;
    pub const CLIENT_NAME: &'static str = "eERC_EXPLORE_JOIN_REQ";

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

impl crate::Message for ExploreJoinReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5359: `eERC_EXPLORE_JOIN_ACK`.
/// Handler (assert a client routine: mapExplorePoint >> mapExploreRewardList
/// >> mapSendStressinfo >> sTotalMaxStress): opens page 0x9B and transitions to
/// eAS_Explore (Forest of Oblivion). Map keys are i64; their meaning is not recovered.
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreJoinAck {
    pub result: u32,
    // mapExplorePoint: A client routine (i64, u32)
    pub explore_points: std::collections::BTreeMap<i64, u32>,
    // mapExploreRewardList: A client routine
    pub explore_rewards: std::collections::BTreeMap<i64, std::collections::BTreeMap<i64, AddedItemNotice>>,
    // mapSendStressinfo: A client routine (i64, u16)
    pub send_stress: std::collections::BTreeMap<i64, u16>,
    // sTotalMaxStress
    pub total_max_stress: u16,
}

impl Default for ExploreJoinAck {
    fn default() -> Self {
        Self {
            result: 0,
            explore_points: std::collections::BTreeMap::new(),
            explore_rewards: std::collections::BTreeMap::new(),
            send_stress: std::collections::BTreeMap::new(),
            total_max_stress: 0,
        }
    }
}

impl ExploreJoinAck {
    pub const OPCODE: u32 = 5359;
    pub const CLIENT_NAME: &'static str = "eERC_EXPLORE_JOIN_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.explore_points.len() as u32);
        for (k, v) in &self.explore_points {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_u32(*v);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.explore_rewards.len() as u32);
        for (k, v) in &self.explore_rewards {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_u8(crate::jser::TAG_MAP);
            w.write_varuint((*v).len() as u32);
            for (k, v) in &(*v) {
                w.write_u8(crate::jser::TAG_PAIR);
                w.write_i64(*k);
                v.encode(w);
            }
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.send_stress.len() as u32);
        for (k, v) in &self.send_stress {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_u16(*v);
        }
        w.write_u16(self.total_max_stress);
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
        out.explore_points = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_u32()?))?;
        out.explore_rewards = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(AddedItemNotice::decode(r)?))?))?;
        out.send_stress = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_u16()?))?;
        out.total_max_stress = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ExploreJoinAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5360: `eERC_EXPLORE_LEAVE_REQ`.
/// Leave Forest of Oblivion (Explore mode).
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreLeaveReq {
}

impl Default for ExploreLeaveReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl ExploreLeaveReq {
    pub const OPCODE: u32 = 5360;
    pub const CLIENT_NAME: &'static str = "eERC_EXPLORE_LEAVE_REQ";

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

impl crate::Message for ExploreLeaveReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5361: `eERC_EXPLORE_LEAVE_ACK`.
/// Handler: transitions back to eAS_SquarePlay.
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreLeaveAck {
    pub result: u32,
}

impl Default for ExploreLeaveAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl ExploreLeaveAck {
    pub const OPCODE: u32 = 5361;
    pub const CLIENT_NAME: &'static str = "eERC_EXPLORE_LEAVE_ACK";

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

impl crate::Message for ExploreLeaveAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Dungeon clear rank record, reader (2540 / 5229).
#[derive(Debug, Clone, PartialEq)]
pub struct DungeonClearRankInfo {
    pub rank_uid: i64,
    pub map_id: i32,
    pub clear_time: i32,
    pub rank: i32,
    pub score: i32,
    pub leader_uid: i64,
    pub party_count: i32,
    pub comment: String,
    pub param: i32,
    pub clear_date: [u8; 12],
}

impl Default for DungeonClearRankInfo {
    fn default() -> Self {
        Self {
            rank_uid: 0,
            map_id: 0,
            clear_time: 0,
            rank: 0,
            score: 0,
            leader_uid: 0,
            party_count: 0,
            comment: String::new(),
            param: 0,
            clear_date: [0u8; 12],
        }
    }
}

impl DungeonClearRankInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.rank_uid);
        w.write_i32(self.map_id);
        w.write_i32(self.clear_time);
        w.write_i32(self.rank);
        w.write_i32(self.score);
        w.write_i64(self.leader_uid);
        w.write_i32(self.party_count);
        w.write_wstring(&self.comment);
        w.write_i32(self.param);
        w.write_empty_container(Some(crate::jser::TAG_MAP));
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_bytes(&self.clear_date);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.rank_uid = r.read_i64()?;
        out.map_id = r.read_i32()?;
        out.clear_time = r.read_i32()?;
        out.rank = r.read_i32()?;
        out.score = r.read_i32()?;
        out.leader_uid = r.read_i64()?;
        out.party_count = r.read_i32()?;
        out.comment = r.read_wstring()?;
        out.param = r.read_i32()?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_MAP))?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        out.clear_date = r.read_array::<12>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2539: `eEGS_CLEAR_RANK_HISTORY_INFO_REQ`.
/// Clear rank history request -> 2540.
#[derive(Debug, Clone, PartialEq)]
pub struct ClearRankHistoryInfoReq {
    pub header: u32,
    pub map_id: i32,
    pub page: i32,
}

impl Default for ClearRankHistoryInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            map_id: 0,
            page: 0,
        }
    }
}

impl ClearRankHistoryInfoReq {
    pub const OPCODE: u32 = 2539;
    pub const CLIENT_NAME: &'static str = "eEGS_CLEAR_RANK_HISTORY_INFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.map_id);
        w.write_i32(self.page);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.map_id = r.read_i32()?;
        out.page = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ClearRankHistoryInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2540: `eEGS_CLEAR_RANK_HISTORY_INFO_ACK`.
/// Handler (assert: tStartTime >> m_nCurPage >> nMapID >> vecClearRankInfo >> jDungeonClearRankInfo).
#[derive(Debug, Clone, PartialEq)]
pub struct ClearRankHistoryInfoAck {
    pub result: u32,
    pub start_time: i64,
    pub cur_page: i32,
    pub map_id: i32,
    pub rank_infos: Vec<DungeonClearRankInfo>,
    pub my_rank_info: DungeonClearRankInfo,
}

impl Default for ClearRankHistoryInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            start_time: 0,
            cur_page: 0,
            map_id: 0,
            rank_infos: Vec::new(),
            my_rank_info: DungeonClearRankInfo::default(),
        }
    }
}

impl ClearRankHistoryInfoAck {
    pub const OPCODE: u32 = 2540;
    pub const CLIENT_NAME: &'static str = "eEGS_CLEAR_RANK_HISTORY_INFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.start_time);
        w.write_i32(self.cur_page);
        w.write_i32(self.map_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.rank_infos.len() as u32);
        for item in &self.rank_infos {
            item.encode(w);
        }
        self.my_rank_info.encode(w);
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
        out.start_time = r.read_i64()?;
        out.cur_page = r.read_i32()?;
        out.map_id = r.read_i32()?;
        out.rank_infos = r.read_tagged_vector(|r| Ok(DungeonClearRankInfo::decode(r)?))?;
        out.my_rank_info = DungeonClearRankInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ClearRankHistoryInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Citadel ranking cell per map (value of CitadelRankInfo.clears).
#[derive(Debug, Clone, PartialEq)]
pub struct CitadelMapClear {
    // low byte picks the cell colour
    pub grade: u32,
    // shown as m'ss"cc and summed into the row total
    pub clear_time_ms: u32,
    // meaning not recovered; the final round is sent
    pub round: u32,
    pub clear_date: DateTime6,
}

impl Default for CitadelMapClear {
    fn default() -> Self {
        Self {
            grade: 0,
            clear_time_ms: 0,
            round: 0,
            clear_date: DateTime6::default(),
        }
    }
}

impl CitadelMapClear {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.grade);
        w.write_u32(self.clear_time_ms);
        w.write_u32(self.round);
        self.clear_date.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.grade = r.read_u32()?;
        out.clear_time_ms = r.read_u32()?;
        out.round = r.read_u32()?;
        out.clear_date = DateTime6::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Citadel speed ranking row (5377 / 2696), 0x7F bytes in client memory.
#[derive(Debug, Clone, PartialEq)]
pub struct CitadelRankInfo {
    // +0x00
    pub rank: i32,
    // +0x04: 0 shows "New", equal "-", else an up/down change
    pub prev_rank: i32,
    // +0x08: highlights the viewer's own row
    pub char_uid: i64,
    // +0x10: compared with a client value before highlighting, not recovered
    pub u10: i32,
    // +0x14 not recovered
    pub u14: i64,
    // +0x1C (hypothesis)
    pub char_class: u8,
    // +0x1D (hypothesis)
    pub level: u8,
    // +0x1E character name
    pub name: String,
    // +0x3A (hypothesis)
    pub guild_name: String,
    // +0x56 (hypothesis: the 5380 comment)
    pub comment: String,
    // +0x72 not recovered
    pub flag: bool,
    // +0x73: citadel map hash -> best clear, one column per header
    pub clears: std::collections::BTreeMap<u32, CitadelMapClear>,
}

impl Default for CitadelRankInfo {
    fn default() -> Self {
        Self {
            rank: 0,
            prev_rank: 0,
            char_uid: 0,
            u10: 0,
            u14: 0,
            char_class: 0,
            level: 0,
            name: String::new(),
            guild_name: String::new(),
            comment: String::new(),
            flag: false,
            clears: std::collections::BTreeMap::new(),
        }
    }
}

impl CitadelRankInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.rank);
        w.write_i32(self.prev_rank);
        w.write_i64(self.char_uid);
        w.write_i32(self.u10);
        w.write_i64(self.u14);
        w.write_u8(self.char_class);
        w.write_u8(self.level);
        w.write_wstring(&self.name);
        w.write_wstring(&self.guild_name);
        w.write_wstring(&self.comment);
        w.write_bool(self.flag);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.clears.len() as u32);
        for (k, v) in &self.clears {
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
        out.rank = r.read_i32()?;
        out.prev_rank = r.read_i32()?;
        out.char_uid = r.read_i64()?;
        out.u10 = r.read_i32()?;
        out.u14 = r.read_i64()?;
        out.char_class = r.read_u8()?;
        out.level = r.read_u8()?;
        out.name = r.read_wstring()?;
        out.guild_name = r.read_wstring()?;
        out.comment = r.read_wstring()?;
        out.flag = r.read_bool()?;
        out.clears = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(CitadelMapClear::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5376: `eERC_CLEAR_CITADEL_RANK_INFO_REQ`.
/// Citadel ranking page request -> 5377.
#[derive(Debug, Clone, PartialEq)]
pub struct ClearCitadelRankInfoReq {
    pub header: u32,
    pub page: i32,
}

impl Default for ClearCitadelRankInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            page: 0,
        }
    }
}

impl ClearCitadelRankInfoReq {
    pub const OPCODE: u32 = 5376;
    pub const CLIENT_NAME: &'static str = "eERC_CLEAR_CITADEL_RANK_INFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.page);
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
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ClearCitadelRankInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5377: `eERC_CLEAR_CITADEL_RANK_INFO_ACK`.
/// Citadel ranking page (handled by the ranking page itself).
#[derive(Debug, Clone, PartialEq)]
pub struct ClearCitadelRankInfoAck {
    pub result: u32,
    pub cur_page: i32,
    pub ranks: Vec<CitadelRankInfo>,
    pub my_rank: CitadelRankInfo,
}

impl Default for ClearCitadelRankInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            cur_page: 0,
            ranks: Vec::new(),
            my_rank: CitadelRankInfo::default(),
        }
    }
}

impl ClearCitadelRankInfoAck {
    pub const OPCODE: u32 = 5377;
    pub const CLIENT_NAME: &'static str = "eERC_CLEAR_CITADEL_RANK_INFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.cur_page);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.ranks.len() as u32);
        for item in &self.ranks {
            item.encode(w);
        }
        self.my_rank.encode(w);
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
        out.cur_page = r.read_i32()?;
        out.ranks = r.read_tagged_vector(|r| Ok(CitadelRankInfo::decode(r)?))?;
        out.my_rank = CitadelRankInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ClearCitadelRankInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2695: `eEGS_CLEAR_CITADEL_RANK_HISTORY_INFO_REQ`.
/// Previous citadel ranking page request -> 2696.
#[derive(Debug, Clone, PartialEq)]
pub struct ClearCitadelRankHistoryInfoReq {
    pub header: u32,
    pub page: i32,
}

impl Default for ClearCitadelRankHistoryInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            page: 0,
        }
    }
}

impl ClearCitadelRankHistoryInfoReq {
    pub const OPCODE: u32 = 2695;
    pub const CLIENT_NAME: &'static str = "eEGS_CLEAR_CITADEL_RANK_HISTORY_INFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.page);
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
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ClearCitadelRankHistoryInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2696: `eEGS_CLEAR_CITADEL_RANK_HISTORY_INFO_ACK`.
/// Previous citadel ranking page.
#[derive(Debug, Clone, PartialEq)]
pub struct ClearCitadelRankHistoryInfoAck {
    pub result: u32,
    pub start_time: i64,
    pub cur_page: i32,
    pub ranks: Vec<CitadelRankInfo>,
    pub my_rank: CitadelRankInfo,
}

impl Default for ClearCitadelRankHistoryInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            start_time: 0,
            cur_page: 0,
            ranks: Vec::new(),
            my_rank: CitadelRankInfo::default(),
        }
    }
}

impl ClearCitadelRankHistoryInfoAck {
    pub const OPCODE: u32 = 2696;
    pub const CLIENT_NAME: &'static str = "eEGS_CLEAR_CITADEL_RANK_HISTORY_INFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.start_time);
        w.write_i32(self.cur_page);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.ranks.len() as u32);
        for item in &self.ranks {
            item.encode(w);
        }
        self.my_rank.encode(w);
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
        out.start_time = r.read_i64()?;
        out.cur_page = r.read_i32()?;
        out.ranks = r.read_tagged_vector(|r| Ok(CitadelRankInfo::decode(r)?))?;
        out.my_rank = CitadelRankInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ClearCitadelRankHistoryInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5380: `eERC_CLEAR_CITADEL_RANK_ADD_COMMENT_REQ`.
/// Ranking comment from the citadel ranking page; no reply handler was found.
#[derive(Debug, Clone, PartialEq)]
pub struct ClearCitadelRankAddCommentReq {
    pub header: u32,
    pub comment: String,
}

impl Default for ClearCitadelRankAddCommentReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            comment: String::new(),
        }
    }
}

impl ClearCitadelRankAddCommentReq {
    pub const OPCODE: u32 = 5380;
    pub const CLIENT_NAME: &'static str = "eERC_CLEAR_CITADEL_RANK_ADD_COMMENT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.comment);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.comment = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ClearCitadelRankAddCommentReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5228: `eERC_CLEAR_RANK_INFO_REQ`.
/// Clear rank info request -> 5229.
#[derive(Debug, Clone, PartialEq)]
pub struct ClearRankInfoReq {
    pub header: u32,
    pub map_id: i32,
    pub page: i32,
}

impl Default for ClearRankInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            map_id: 0,
            page: 0,
        }
    }
}

impl ClearRankInfoReq {
    pub const OPCODE: u32 = 5228;
    pub const CLIENT_NAME: &'static str = "eERC_CLEAR_RANK_INFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.map_id);
        w.write_i32(self.page);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.map_id = r.read_i32()?;
        out.page = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ClearRankInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5229: `eERC_CLEAR_RANK_INFO_ACK`.
/// Handler (assert: m_nCurPage >> nMapID >> vecClearRankInfo >> jDungeonClearRankInfo).
#[derive(Debug, Clone, PartialEq)]
pub struct ClearRankInfoAck {
    pub result: u32,
    pub cur_page: i32,
    pub map_id: i32,
    pub rank_infos: Vec<DungeonClearRankInfo>,
    pub my_rank_info: DungeonClearRankInfo,
}

impl Default for ClearRankInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            cur_page: 0,
            map_id: 0,
            rank_infos: Vec::new(),
            my_rank_info: DungeonClearRankInfo::default(),
        }
    }
}

impl ClearRankInfoAck {
    pub const OPCODE: u32 = 5229;
    pub const CLIENT_NAME: &'static str = "eERC_CLEAR_RANK_INFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.cur_page);
        w.write_i32(self.map_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.rank_infos.len() as u32);
        for item in &self.rank_infos {
            item.encode(w);
        }
        self.my_rank_info.encode(w);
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
        out.cur_page = r.read_i32()?;
        out.map_id = r.read_i32()?;
        out.rank_infos = r.read_tagged_vector(|r| Ok(DungeonClearRankInfo::decode(r)?))?;
        out.my_rank_info = DungeonClearRankInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ClearRankInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

