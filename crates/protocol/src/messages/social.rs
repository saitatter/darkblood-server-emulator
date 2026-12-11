// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/social.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Social domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::messages::character::CharacterWorldDetails;
use crate::messages::dungeon::RoomMemberInfo;
use crate::messages::guild::GuildSkillEntry;
use crate::messages::skills::LearnedSkill;
use crate::types::Item;

/// Friend struct, reader (2140 and the 2132 map).
/// UI layout verified in Lua_OnUpdateFriendList (.c:2026):
/// +0x24 class, +0x25 level, +0x26 square_id (Page_SquareList lookup -> "Channel 1"),
/// +0x2E memo, +0x52 is_online (gray "Offline" when false).
#[derive(Debug, Clone, PartialEq)]
pub struct FriendEntry {
    // +0x00 char uid
    pub uid: i64,
    // +0x08
    pub name: String,
    // +0x24
    pub char_class: u8,
    // +0x25
    pub level: u8,
    // +0x26: square_id looked up in Page_SquareList; -1 offline
    pub location: i64,
    // +0x2E: friend memo/comment
    pub memo: String,
    // +0x52: online flag (filters "online only" & toggles "Offline")
    pub is_online: bool,
}

impl Default for FriendEntry {
    fn default() -> Self {
        Self {
            uid: 0,
            name: String::new(),
            char_class: 0,
            level: 1,
            location: -1,
            memo: String::new(),
            is_online: true,
        }
    }
}

impl FriendEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.uid);
        w.write_wstring(&self.name);
        w.write_u8(self.char_class);
        w.write_u8(self.level);
        w.write_i64(self.location);
        w.write_wstring(&self.memo);
        w.write_i64(0);
        w.write_bool(self.is_online);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.uid = r.read_i64()?;
        out.name = r.read_wstring()?;
        out.char_class = r.read_u8()?;
        out.level = r.read_u8()?;
        out.location = r.read_i64()?;
        out.memo = r.read_wstring()?;
        let _ = r.read_i64()?;
        out.is_online = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2132: `eEGS_FRIEND_LIST_REQUEST_ACK`.
/// Reader: map, key i64 uid.
#[derive(Debug, Clone, PartialEq)]
pub struct FriendListAck {
    pub result: u32,
    pub friends: std::collections::BTreeMap<i64, FriendEntry>,
}

impl Default for FriendListAck {
    fn default() -> Self {
        Self {
            result: 0,
            friends: std::collections::BTreeMap::new(),
        }
    }
}

impl FriendListAck {
    pub const OPCODE: u32 = 2132;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_LIST_REQUEST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.friends.len() as u32);
        for (k, v) in &self.friends {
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
        out.friends = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(FriendEntry::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2139: `eEGS_FRIEND_LIST_ADD_REQ`.
/// Sender. Live: ffffff7f + J-wstring name ("Mage1").
#[derive(Debug, Clone, PartialEq)]
pub struct FriendListAddReq {
    pub header: u32,
    pub char_name: String,
}

impl Default for FriendListAddReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_name: String::new(),
        }
    }
}

impl FriendListAddReq {
    pub const OPCODE: u32 = 2139;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_LIST_ADD_REQ";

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
        let hdr = r.read_u32()?;
        if hdr != REQUEST_HEADER { return Err(WireError::InvalidHeader(hdr)); }
        out.header = hdr;
        out.char_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendListAddReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2140: `eEGS_FRIEND_LIST_ADD_ACK`.
/// On_eEGS_FRIEND_LIST_ADD_ACK a client routine. 0xCE: not found; 0x1A5
/// another error. On success the client adds the entry to its list.
#[derive(Debug, Clone, PartialEq)]
pub struct FriendListAddAck {
    pub result: i32,
    pub friend: FriendEntry,
}

impl Default for FriendListAddAck {
    fn default() -> Self {
        Self {
            result: (0xCE_u32) as i32,
            friend: FriendEntry::default(),
        }
    }
}

impl FriendListAddAck {
    pub const OPCODE: u32 = 2140;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_LIST_ADD_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        self.friend.encode(w);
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
        out.friend = FriendEntry::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendListAddAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2135: `eEGS_FRIEND_LIST_DELETE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct FriendListDeleteReq {
    pub header: u32,
    pub char_uid: i64,
}

impl Default for FriendListDeleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
        }
    }
}

impl FriendListDeleteReq {
    pub const OPCODE: u32 = 2135;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_LIST_DELETE_REQ";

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

impl crate::Message for FriendListDeleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2136: `eEGS_FRIEND_LIST_DELETE_ACK`.
/// On_eEGS_FRIEND_LIST_DELETE_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct FriendListDeleteAck {
    pub result: i32,
    pub char_uid: i64,
}

impl Default for FriendListDeleteAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
        }
    }
}

impl FriendListDeleteAck {
    pub const OPCODE: u32 = 2136;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_LIST_DELETE_ACK";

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

impl crate::Message for FriendListDeleteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2133: `eEGS_FRIEND_LIST_UPDATE_REQ`.
/// Sender: A client routine uid, J-wstring comment.
#[derive(Debug, Clone, PartialEq)]
pub struct FriendListUpdateReq {
    pub header: u32,
    pub char_uid: i64,
    pub comment: String,
}

impl Default for FriendListUpdateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
            comment: String::new(),
        }
    }
}

impl FriendListUpdateReq {
    pub const OPCODE: u32 = 2133;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_LIST_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.char_uid);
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
        out.char_uid = r.read_i64()?;
        out.comment = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendListUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2134: `eEGS_FRIEND_LIST_UPDATE_ACK`.
/// On_eEGS_FRIEND_LIST_UPDATE_ACK a client routine: reads i32 result, i64 uid,
/// J-wstring memo, then updates JFriendMgr.
#[derive(Debug, Clone, PartialEq)]
pub struct FriendListUpdateAck {
    pub result: i32,
    pub char_uid: i64,
    pub comment: String,
}

impl Default for FriendListUpdateAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            comment: String::new(),
        }
    }
}

impl FriendListUpdateAck {
    pub const OPCODE: u32 = 2134;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_LIST_UPDATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.char_uid);
        w.write_wstring(&self.comment);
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
        out.comment = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendListUpdateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5118: `eERC_FRIEND_MY_CONNECTION_NOT`.
/// Handler (nFriendUID >> bSystemNotice >> nSquareUID >> nLayerNetID).
#[derive(Debug, Clone, PartialEq)]
pub struct FriendMyConnectionNot {
    pub char_uid: i64,
    pub show_system_notice: bool,
    pub square_uid: i64,
    pub layer_net_id: i64,
}

impl Default for FriendMyConnectionNot {
    fn default() -> Self {
        Self {
            char_uid: 0,
            show_system_notice: true,
            square_uid: 0,
            layer_net_id: 0,
        }
    }
}

impl FriendMyConnectionNot {
    pub const OPCODE: u32 = 5118;
    pub const CLIENT_NAME: &'static str = "eERC_FRIEND_MY_CONNECTION_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_uid);
        w.write_bool(self.show_system_notice);
        w.write_i64(self.square_uid);
        w.write_i64(self.layer_net_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.char_uid = r.read_i64()?;
        out.show_system_notice = r.read_bool()?;
        out.square_uid = r.read_i64()?;
        out.layer_net_id = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendMyConnectionNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5119: `eERC_FRIEND_MY_DISCONNECTION_NOT`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct FriendMyDisconnectionNot {
    pub char_uid: i64,
    pub notify: bool,
}

impl Default for FriendMyDisconnectionNot {
    fn default() -> Self {
        Self {
            char_uid: 0,
            notify: true,
        }
    }
}

impl FriendMyDisconnectionNot {
    pub const OPCODE: u32 = 5119;
    pub const CLIENT_NAME: &'static str = "eERC_FRIEND_MY_DISCONNECTION_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_uid);
        w.write_bool(self.notify);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.char_uid = r.read_i64()?;
        out.notify = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendMyDisconnectionNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5015: `eERC_CHANGE_TEAM_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeTeamReq {
    pub header: u32,
    pub team_id: i32,
}

impl Default for ChangeTeamReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            team_id: 0,
        }
    }
}

impl ChangeTeamReq {
    pub const OPCODE: u32 = 5015;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_TEAM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.team_id);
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
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeTeamReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5016: `eERC_CHANGE_TEAM_ACK`.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeTeamAck {
    pub result: i32,
    pub team_id: i32,
}

impl Default for ChangeTeamAck {
    fn default() -> Self {
        Self {
            result: 0,
            team_id: 0,
        }
    }
}

impl ChangeTeamAck {
    pub const OPCODE: u32 = 5016;
    pub const CLIENT_NAME: &'static str = "eERC_CHANGE_TEAM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i32(self.team_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.team_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeTeamAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// jChatInfo +0x55 sub-struct. Filled only by
/// JAppPagePaint::SendMsg: page +0x165 flag, +0xD8 4-byte vector,
/// +0xE8 byte vector (drawn picture sent through chat).
#[derive(Debug, Clone, PartialEq)]
pub struct ChatPaint {
    // +0x55
    pub has_paint: bool,
    // +0x66 (4-byte elements)
    pub paint_words: Vec<u32>,
    // +0x56 (u8 elements)
    pub paint_bytes: Vec<u8>,
}

impl Default for ChatPaint {
    fn default() -> Self {
        Self {
            has_paint: false,
            paint_words: Vec::new(),
            paint_bytes: Vec::new(),
        }
    }
}

impl ChatPaint {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bool(self.has_paint);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.paint_words.len() as u32);
        for item in &self.paint_words {
            w.write_u32(*item);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.paint_bytes.len() as u32);
        for item in &self.paint_bytes {
            w.write_u8(*item);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.has_paint = r.read_bool()?;
        out.paint_words = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.paint_bytes = r.read_tagged_vector(|r| Ok(r.read_u8()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5040: `eERC_CHAT_REQ`.
/// JUserClient::ChatREQ a client routine writes jChatInfo (a client routine; assert
/// "jEvt.Write() << jChatInfo"). Captures carry no header:
/// normal: 01 80 80 8a "/bags" 00 1080 1080 01000000 ff...
/// whisper: 02 90 "Warrior1" 80 8a "sadad" 00 1080 1080 01000000 ff...
/// Field order verified: +0x01 is target, +0x1D is sender.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatReq {
    pub channel: u8,
    // m_strNickTo
    pub target: String,
    // m_strNick
    pub sender: String,
    // m_strMsg
    pub message: String,
    pub paint: ChatPaint,
    // +0x76, set from the server list page
    pub server_key: u32,
    // +0x7A, same jChatInfo field checked by 5041 display
    pub sender_square_uid: i64,
    // +0x82 item link CharUID (-1 from the client; the server fills it in 5041)
    pub link_char_uid: i64,
    // +0x8A UID of the linked item (live: 9 = Hunter2's Ihppa0000, "[HP Potion for training]")
    pub linked_item_uid: i64,
    // +0x92 item link ItemInfoID (-1 from the client)
    pub item_info_id: i32,
}

impl Default for ChatReq {
    fn default() -> Self {
        Self {
            channel: 0,
            target: String::new(),
            sender: String::new(),
            message: String::new(),
            paint: ChatPaint::default(),
            server_key: 1,
            sender_square_uid: -1,
            link_char_uid: -1,
            linked_item_uid: -1,
            item_info_id: -1,
        }
    }
}

impl ChatReq {
    pub const OPCODE: u32 = 5040;
    pub const CLIENT_NAME: &'static str = "eERC_CHAT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(self.channel);
        w.write_wstring(&self.target);
        w.write_wstring(&self.sender);
        w.write_wstring(&self.message);
        self.paint.encode(w);
        w.write_u32(self.server_key);
        w.write_i64(self.sender_square_uid);
        w.write_i64(self.link_char_uid);
        w.write_i64(self.linked_item_uid);
        w.write_i32(self.item_info_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.channel = r.read_u8()?;
        out.target = r.read_wstring()?;
        out.sender = r.read_wstring()?;
        out.message = r.read_wstring()?;
        out.paint = ChatPaint::decode(r)?;
        out.server_key = r.read_u32()?;
        out.sender_square_uid = r.read_i64()?;
        out.link_char_uid = r.read_i64()?;
        out.linked_item_uid = r.read_i64()?;
        out.item_info_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChatReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5041: `eERC_CHAT_ACK`.
/// Handler (bool + 2 vectors + 5 ints).
/// Display a client routine reads sender from +0x1D and target from +0x01.
/// Item links (display): when +0x92 != -1 the line gets the attributes
/// CharUID = +0x82 and ItemInfoID = +0x92; a click sends them as 6028
/// (nItemInfoID, nTargetCharUID).
#[derive(Debug, Clone, PartialEq)]
pub struct ChatAck {
    pub result: i32,
    pub channel: u8,
    pub target: String,
    pub sender: String,
    pub message: String,
    // +0x55 paint data, echoed from the 5040 request
    pub paint: ChatPaint,
    // +0x76; must match local player's server key (0x1F) for whispers
    pub server_key: i32,
    // +0x7A; bits 54-58 checked (else "(Other server)")
    pub sender_square_uid: i64,
    // +0x82
    pub link_char_uid: i64,
    // +0x8A (echoed)
    pub linked_item_uid: i64,
    // +0x92 (-1 = no item link)
    pub item_info_id: i32,
}

impl Default for ChatAck {
    fn default() -> Self {
        Self {
            result: 0,
            channel: 0,
            target: String::new(),
            sender: "System".to_owned(),
            message: String::new(),
            paint: ChatPaint::default(),
            server_key: 31,
            sender_square_uid: (0x07C0000000000001_u64) as i64,
            link_char_uid: -1,
            linked_item_uid: -1,
            item_info_id: -1,
        }
    }
}

impl ChatAck {
    pub const OPCODE: u32 = 5041;
    pub const CLIENT_NAME: &'static str = "eERC_CHAT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(self.channel);
        w.write_wstring(&self.target);
        w.write_wstring(&self.sender);
        w.write_wstring(&self.message);
        self.paint.encode(w);
        w.write_i32(self.server_key);
        w.write_i64(self.sender_square_uid);
        w.write_i64(self.link_char_uid);
        w.write_i64(self.linked_item_uid);
        w.write_i32(self.item_info_id);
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
        out.channel = r.read_u8()?;
        out.target = r.read_wstring()?;
        out.sender = r.read_wstring()?;
        out.message = r.read_wstring()?;
        out.paint = ChatPaint::decode(r)?;
        out.server_key = r.read_i32()?;
        out.sender_square_uid = r.read_i64()?;
        out.link_char_uid = r.read_i64()?;
        out.linked_item_uid = r.read_i64()?;
        out.item_info_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChatAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2128: `eEGS_USE_SPEAKER_ITEM_REQ`.
/// Sender: A client routine, J-wstring, a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct UseSpeakerItemReq {
    pub header: u32,
    pub speaker_uid: i64,
    pub message: String,
    pub target_uid: i64,
}

impl Default for UseSpeakerItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            speaker_uid: 0,
            message: String::new(),
            target_uid: 0,
        }
    }
}

impl UseSpeakerItemReq {
    pub const OPCODE: u32 = 2128;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_SPEAKER_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.speaker_uid);
        w.write_wstring(&self.message);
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
        out.speaker_uid = r.read_i64()?;
        out.message = r.read_wstring()?;
        out.target_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseSpeakerItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2129: `eEGS_USE_SPEAKER_ITEM_ACK`.
/// On_eEGS_USE_SPEAKER_ITEM_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct UseSpeakerItemAck {
    pub result: i32,
    // nItemUID
    pub speaker_uid: i64,
    // vecItem (assert: nItemUID >> vecItem)
    pub items: Vec<Item>,
}

impl Default for UseSpeakerItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            speaker_uid: 0,
            items: Vec::new(),
        }
    }
}

impl UseSpeakerItemAck {
    pub const OPCODE: u32 = 2129;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_SPEAKER_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.speaker_uid);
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
        out.speaker_uid = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseSpeakerItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2121: `eEGS_CONTRACT_UPDATE_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct ContractUpdateReq {
    pub header: u32,
    // nContractID
    pub contract_id: i32,
}

impl Default for ContractUpdateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            contract_id: 0,
        }
    }
}

impl ContractUpdateReq {
    pub const OPCODE: u32 = 2121;
    pub const CLIENT_NAME: &'static str = "eEGS_CONTRACT_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.contract_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.contract_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ContractUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2122: `eEGS_CONTRACT_UPDATE_ACK`.
/// On_eEGS_CONTRACT_UPDATE_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct ContractUpdateAck {
    pub result: i32,
    pub contract_id: i32,
}

impl Default for ContractUpdateAck {
    fn default() -> Self {
        Self {
            result: 0,
            contract_id: 0,
        }
    }
}

impl ContractUpdateAck {
    pub const OPCODE: u32 = 2122;
    pub const CLIENT_NAME: &'static str = "eEGS_CONTRACT_UPDATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i32(self.contract_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.contract_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ContractUpdateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6011: `eERT_REQUEST_CHAR_INFO_REQ`.
/// Sender: bool is_other, i64 target_char_uid, i64 requester_uid.
/// Live 2026-11-21 (View Info on Knight1 from Warrior1): 01 | 1 | 2.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestCharInfoReq {
    pub header: u32,
    pub is_other: bool,
    pub char_uid: i64,
    pub requester_uid: i64,
}

impl Default for RequestCharInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            is_other: false,
            char_uid: 0,
            requester_uid: 0,
        }
    }
}

impl RequestCharInfoReq {
    pub const OPCODE: u32 = 6011;
    pub const CLIENT_NAME: &'static str = "eERT_REQUEST_CHAR_INFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_bool(self.is_other);
        w.write_i64(self.char_uid);
        w.write_i64(self.requester_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.is_other = r.read_bool()?;
        out.char_uid = r.read_i64()?;
        out.requester_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RequestCharInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// League Arena character record, reader (ctor, consumer +).
/// Displayed by JAppPageArenaMatch::UpdateSeasonInfo and stat UI.
#[derive(Debug, Clone, PartialEq)]
pub struct LeagueArenaCharInfo {
    // +0x00 Elo rating (default 0x514 -> JUser+0x288)
    pub rating: i32,
    // +0x04 float MMR (default = 1300.0f)
    pub rating_float: f32,
    // +0x08 nLeagueArenaSeasonStatExp (100k/pt -> JUser+0x28C)
    pub season_stat_exp: i32,
    // +0x0C spent league points (cur = max(0, total - used) -> JUser+0x27C)
    pub used_league_point: i32,
    // +0x10 daily league points earned (JUser+0x280)
    pub daily_league_point: i32,
    // +0x14 bonus daily league points under 2x buff (JUser+0x284)
    pub daily_league_point_bonus: i32,
    // +0x18 total league points earned
    pub total_league_point: i32,
    // +0x1C league stat reset count (MB_ArenaMatch_StatClear -> JUser+0x290)
    pub stat_reset_count: i32,
    // +0x20 league rank (-1 = unranked -> JUser+0x278)
    pub rank: i32,
    // A client routine +0x00 (+0x24 -> JUser+0x2A4)
    pub win_count: i32,
    // +0x04 (+0x28 -> JUser+0x2A8)
    pub lose_count: i32,
    // +0x08 (+0x2C -> JUser+0x2AC; win+lose+draw < 10 = placement)
    pub draw_count: i32,
    // +0x0C (+0x30 -> JUser+0x2B0)
    pub win_streak: i32,
    // +0x44 (keys 0..14 -> JUser+0x2C8[15])
    pub season_stats: std::collections::BTreeMap<u32, u16>,
}

impl Default for LeagueArenaCharInfo {
    fn default() -> Self {
        Self {
            rating: 1300,
            rating_float: 1300.0,
            season_stat_exp: 0,
            used_league_point: 0,
            daily_league_point: 0,
            daily_league_point_bonus: 0,
            total_league_point: 0,
            stat_reset_count: 0,
            rank: -1,
            win_count: 0,
            lose_count: 0,
            draw_count: 0,
            win_streak: 0,
            season_stats: std::collections::BTreeMap::new(),
        }
    }
}

impl LeagueArenaCharInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.rating);
        w.write_f32(self.rating_float);
        w.write_i32(self.season_stat_exp);
        w.write_i32(self.used_league_point);
        w.write_i32(self.daily_league_point);
        w.write_i32(self.daily_league_point_bonus);
        w.write_i32(self.total_league_point);
        w.write_i32(self.stat_reset_count);
        w.write_i32(self.rank);
        w.write_i32(self.win_count);
        w.write_i32(self.lose_count);
        w.write_i32(self.draw_count);
        w.write_i32(self.win_streak);
        w.write_bytes(&[0u8; 16]);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.season_stats.len() as u32);
        for (k, v) in &self.season_stats {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u32(*k);
            w.write_u16(*v);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.rating = r.read_i32()?;
        out.rating_float = r.read_f32()?;
        out.season_stat_exp = r.read_i32()?;
        out.used_league_point = r.read_i32()?;
        out.daily_league_point = r.read_i32()?;
        out.daily_league_point_bonus = r.read_i32()?;
        out.total_league_point = r.read_i32()?;
        out.stat_reset_count = r.read_i32()?;
        out.rank = r.read_i32()?;
        out.win_count = r.read_i32()?;
        out.lose_count = r.read_i32()?;
        out.draw_count = r.read_i32()?;
        out.win_streak = r.read_i32()?;
        let _ = r.read_array::<16>()?;
        out.season_stats = r.read_tagged_map(|r| Ok(r.read_u32()?), |r| Ok(r.read_u16()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 6012: `eERT_REQUEST_CHAR_INFO_ACK`.
/// Handler (assert a client routine: bInfoUICall >> jInfo >> vecItemOut >>
/// vecPassiveSkillOut >> vecUseGuildSkill >> jLeagueArenaCharInfo >> vecProficiency).
#[derive(Debug, Clone, PartialEq)]
pub struct RequestCharInfoAck {
    pub result: i32,
    // bInfoUICall
    pub is_other: bool,
    // jInfo
    pub character: CharacterWorldDetails,
    // vecItemOut
    pub items: Vec<Item>,
    // vecPassiveSkillOut
    pub passive_skills: Vec<LearnedSkill>,
    // vecUseGuildSkill
    pub guild_skills: Vec<GuildSkillEntry>,
    // jLeagueArenaCharInfo
    pub league_arena: LeagueArenaCharInfo,
    // vecProficiency (10 floats for SetProficiency)
    pub proficiencies: Vec<f32>,
}

impl Default for RequestCharInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            is_other: true,
            character: crate::messages::character::CharacterWorldDetails::default(),
            items: Vec::new(),
            passive_skills: Vec::new(),
            guild_skills: Vec::new(),
            league_arena: LeagueArenaCharInfo::default(),
            proficiencies: Vec::new(),
        }
    }
}

impl RequestCharInfoAck {
    pub const OPCODE: u32 = 6012;
    pub const CLIENT_NAME: &'static str = "eERT_REQUEST_CHAR_INFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_bool(self.is_other);
        self.character.encode(w);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.passive_skills.len() as u32);
        for item in &self.passive_skills {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.guild_skills.len() as u32);
        for item in &self.guild_skills {
            item.encode(w);
        }
        self.league_arena.encode(w);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.proficiencies.len() as u32);
        for item in &self.proficiencies {
            w.write_f32(*item);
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
        out.is_other = r.read_bool()?;
        out.character = CharacterWorldDetails::decode(r)?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.passive_skills = r.read_tagged_vector(|r| Ok(LearnedSkill::decode(r)?))?;
        out.guild_skills = r.read_tagged_vector(|r| Ok(GuildSkillEntry::decode(r)?))?;
        out.league_arena = LeagueArenaCharInfo::decode(r)?;
        out.proficiencies = r.read_tagged_vector(|r| Ok(r.read_f32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RequestCharInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6028: `eERT_REQUEST_ITEM_INFO_REQ`.
/// JUserClient::RequestItemInfoREQ a client routine (assert: nItemInfoID << nTargetCharUID
/// << GetMyCharUID()).
#[derive(Debug, Clone, PartialEq)]
pub struct RequestItemInfoReq {
    pub header: u32,
    // nItemInfoID
    pub item_info_id: u32,
    // nTargetCharUID
    pub target_char_uid: i64,
    // the sender's own char UID
    pub requester_uid: i64,
}

impl Default for RequestItemInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_info_id: 0,
            target_char_uid: 0,
            requester_uid: 0,
        }
    }
}

impl RequestItemInfoReq {
    pub const OPCODE: u32 = 6028;
    pub const CLIENT_NAME: &'static str = "eERT_REQUEST_ITEM_INFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.item_info_id);
        w.write_i64(self.target_char_uid);
        w.write_i64(self.requester_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.item_info_id = r.read_u32()?;
        out.target_char_uid = r.read_i64()?;
        out.requester_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RequestItemInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6029: `eERT_REQUEST_ITEM_INFO_ACK`.
/// Handler (assert: nCharUID >> jIteminfo): result, char UID, then a
/// full item record. The earlier 16 zero bytes were too short.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestItemInfoAck {
    pub result: i32,
    // nCharUID
    pub char_uid: i64,
    // jIteminfo
    pub item: Item,
}

impl Default for RequestItemInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            item: Item::default(),
        }
    }
}

impl RequestItemInfoAck {
    pub const OPCODE: u32 = 6029;
    pub const CLIENT_NAME: &'static str = "eERT_REQUEST_ITEM_INFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.char_uid);
        self.item.encode(w);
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
        out.char_uid = r.read_i64()?;
        out.item = Item::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RequestItemInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2024: `eEGS_GET_INVITELIST_REQ`.
/// Find user search. Sender; field names from its
/// asserts: nHighLevel >= nLowLevel, nPageNum >= 0, ucJob <= eCK_Max and
/// nSquareUID / iLayerNetID. Live 2026-11-21: 1, 2, 0, 7, -1, square 1.
#[derive(Debug, Clone, PartialEq)]
pub struct GetInviteListReq {
    pub header: u32,
    pub low_level: i32,
    pub high_level: i32,
    pub page: i32,
    // 7 in the live capture (all classes, unverified)
    pub job: u8,
    pub layer_net_id: i64,
    pub square_uid: i64,
}

impl Default for GetInviteListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            low_level: 0,
            high_level: 0,
            page: 0,
            job: 0,
            layer_net_id: -1,
            square_uid: 0,
        }
    }
}

impl GetInviteListReq {
    pub const OPCODE: u32 = 2024;
    pub const CLIENT_NAME: &'static str = "eEGS_GET_INVITELIST_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.low_level);
        w.write_i32(self.high_level);
        w.write_i32(self.page);
        w.write_u8(self.job);
        w.write_i64(self.layer_net_id);
        w.write_i64(self.square_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.low_level = r.read_i32()?;
        out.high_level = r.read_i32()?;
        out.page = r.read_i32()?;
        out.job = r.read_u8()?;
        out.layer_net_id = r.read_i64()?;
        out.square_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GetInviteListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2025: `eEGS_GET_INVITELIST_ACK`.
/// Handler: i32 result, then vecInviteList (tag 0x10, elements read by
/// A client routine, the 0xA6-byte member struct of 5061).
#[derive(Debug, Clone, PartialEq)]
pub struct GetInviteListAck {
    pub result: i32,
    pub users: Vec<RoomMemberInfo>,
}

impl Default for GetInviteListAck {
    fn default() -> Self {
        Self {
            result: 0,
            users: Vec::new(),
        }
    }
}

impl GetInviteListAck {
    pub const OPCODE: u32 = 2025;
    pub const CLIENT_NAME: &'static str = "eEGS_GET_INVITELIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.users.len() as u32);
        for item in &self.users {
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
        out.users = r.read_tagged_vector(|r| Ok(RoomMemberInfo::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GetInviteListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2119: `eEGS_ALARM_UPDATE_REQ`.
/// Sender: 2-byte type, then a tag 0x10 vector
/// (writer; elements assumed to match the ack's u32 reader).
#[derive(Debug, Clone, PartialEq)]
pub struct AlarmUpdateReq {
    pub header: u32,
    pub alarm_type: i16,
    pub values: Vec<i32>,
}

impl Default for AlarmUpdateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            alarm_type: 0,
            values: Vec::new(),
        }
    }
}

impl AlarmUpdateReq {
    pub const OPCODE: u32 = 2119;
    pub const CLIENT_NAME: &'static str = "eEGS_ALARM_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.alarm_type);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.values.len() as u32);
        for item in &self.values {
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
        out.alarm_type = r.read_i16()?;
        out.values = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AlarmUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2120: `eEGS_ALARM_UPDATE_ACK`.
/// Handler (assert: sType >> vecValue; vector reader).
#[derive(Debug, Clone, PartialEq)]
pub struct AlarmUpdateAck {
    pub result: i32,
    pub alarm_type: i16,
    pub values: Vec<i32>,
}

impl Default for AlarmUpdateAck {
    fn default() -> Self {
        Self {
            result: 0,
            alarm_type: 0,
            values: Vec::new(),
        }
    }
}

impl AlarmUpdateAck {
    pub const OPCODE: u32 = 2120;
    pub const CLIENT_NAME: &'static str = "eEGS_ALARM_UPDATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i16(self.alarm_type);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.values.len() as u32);
        for item in &self.values {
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
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.alarm_type = r.read_i16()?;
        out.values = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AlarmUpdateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2354: `eEGS_CHAT_NOTIFY_REQ`.
/// Sender: chat report/notification.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatNotifyReq {
    pub header: u32,
    pub char_uid: i64,
    pub category: i32,
    pub target_name: String,
    pub message: String,
    pub timestamp: i64,
}

impl Default for ChatNotifyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
            category: 0,
            target_name: String::new(),
            message: String::new(),
            timestamp: 0,
        }
    }
}

impl ChatNotifyReq {
    pub const OPCODE: u32 = 2354;
    pub const CLIENT_NAME: &'static str = "eEGS_CHAT_NOTIFY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.char_uid);
        w.write_i32(self.category);
        w.write_wstring(&self.target_name);
        w.write_wstring(&self.message);
        w.write_i64(self.timestamp);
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
        out.category = r.read_i32()?;
        out.target_name = r.read_wstring()?;
        out.message = r.read_wstring()?;
        out.timestamp = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChatNotifyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2355: `eEGS_CHAT_NOTIFY_ACK`.
/// Reply to 2354 (no dedicated client handler in handler_map.txt).
#[derive(Debug, Clone, PartialEq)]
pub struct ChatNotifyAck {
    pub result: i32,
}

impl Default for ChatNotifyAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl ChatNotifyAck {
    pub const OPCODE: u32 = 2355;
    pub const CLIENT_NAME: &'static str = "eEGS_CHAT_NOTIFY_ACK";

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

impl crate::Message for ChatNotifyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2570: `eEGS_FRIEND_BLOCK_LIST_REQUEST_ACK`.
/// eEGS_FRIEND_BLOCK_LIST_REQUEST_ACK, handler (assert: mapFriendBlockList).
/// Same map reader as 2132 (i64 key -> FriendEntry).
/// Earlier named GuildOrAttendanceAck in the guild schema.
#[derive(Debug, Clone, PartialEq)]
pub struct FriendBlockListRequestAck {
    pub result: u32,
    // mapFriendBlockList
    pub block_list: std::collections::BTreeMap<i64, FriendEntry>,
}

impl Default for FriendBlockListRequestAck {
    fn default() -> Self {
        Self {
            result: 0,
            block_list: std::collections::BTreeMap::new(),
        }
    }
}

impl FriendBlockListRequestAck {
    pub const OPCODE: u32 = 2570;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_BLOCK_LIST_REQUEST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.block_list.len() as u32);
        for (k, v) in &self.block_list {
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
        out.block_list = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(FriendEntry::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendBlockListRequestAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Block list entry, reader (2566).
#[derive(Debug, Clone, PartialEq)]
pub struct FriendBlockEntry {
    // +0x00 char uid
    pub uid: i64,
    // +0x08
    pub name: String,
    // +0x24
    pub char_class: u8,
    // +0x25
    pub level: u8,
    // +0x26
    pub memo: String,
}

impl Default for FriendBlockEntry {
    fn default() -> Self {
        Self {
            uid: 0,
            name: String::new(),
            char_class: 0,
            level: 1,
            memo: String::new(),
        }
    }
}

impl FriendBlockEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.uid);
        w.write_wstring(&self.name);
        w.write_u8(self.char_class);
        w.write_u8(self.level);
        w.write_wstring(&self.memo);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.uid = r.read_i64()?;
        out.name = r.read_wstring()?;
        out.char_class = r.read_u8()?;
        out.level = r.read_u8()?;
        out.memo = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2565: `eEGS_FRIEND_BLOCK_LIST_ADD_REQ`.
/// Sender (assert: strFriendBlockNick).
#[derive(Debug, Clone, PartialEq)]
pub struct FriendBlockListAddReq {
    pub header: u32,
    pub char_name: String,
}

impl Default for FriendBlockListAddReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_name: String::new(),
        }
    }
}

impl FriendBlockListAddReq {
    pub const OPCODE: u32 = 2565;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_BLOCK_LIST_ADD_REQ";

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

impl crate::Message for FriendBlockListAddReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2566: `eEGS_FRIEND_BLOCK_LIST_ADD_ACK`.
/// Handler (assert: jFriendBlockInfo, reader).
#[derive(Debug, Clone, PartialEq)]
pub struct FriendBlockListAddAck {
    pub result: i32,
    pub block: FriendBlockEntry,
}

impl Default for FriendBlockListAddAck {
    fn default() -> Self {
        Self {
            result: (0xCF_u32) as i32,
            block: FriendBlockEntry::default(),
        }
    }
}

impl FriendBlockListAddAck {
    pub const OPCODE: u32 = 2566;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_BLOCK_LIST_ADD_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        self.block.encode(w);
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
        out.block = FriendBlockEntry::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendBlockListAddAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2567: `eEGS_FRIEND_BLOCK_LIST_DELETE_REQ`.
/// Sender (assert: nFriendBlockUID).
#[derive(Debug, Clone, PartialEq)]
pub struct FriendBlockListDeleteReq {
    pub header: u32,
    pub char_uid: i64,
}

impl Default for FriendBlockListDeleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
        }
    }
}

impl FriendBlockListDeleteReq {
    pub const OPCODE: u32 = 2567;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_BLOCK_LIST_DELETE_REQ";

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

impl crate::Message for FriendBlockListDeleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2568: `eEGS_FRIEND_BLOCK_LIST_DELETE_ACK`.
/// Handler (assert: nFriendBlockUID).
#[derive(Debug, Clone, PartialEq)]
pub struct FriendBlockListDeleteAck {
    pub result: i32,
    pub char_uid: i64,
}

impl Default for FriendBlockListDeleteAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
        }
    }
}

impl FriendBlockListDeleteAck {
    pub const OPCODE: u32 = 2568;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_BLOCK_LIST_DELETE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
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
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendBlockListDeleteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2571: `eEGS_FRIEND_BLOCK_LIST_UPDATE_REQ`.
/// Sender (assert: pjBlockInfo->m_nCharUID << strBlockMemo).
#[derive(Debug, Clone, PartialEq)]
pub struct FriendBlockListUpdateReq {
    pub header: u32,
    pub char_uid: i64,
    pub memo: String,
}

impl Default for FriendBlockListUpdateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            char_uid: 0,
            memo: String::new(),
        }
    }
}

impl FriendBlockListUpdateReq {
    pub const OPCODE: u32 = 2571;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_BLOCK_LIST_UPDATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.char_uid);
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
        out.char_uid = r.read_i64()?;
        out.memo = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendBlockListUpdateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2572: `eEGS_FRIEND_BLOCK_LIST_UPDATE_ACK`.
/// Handler (assert: nFriendBlockUID >> strBlockMemo).
#[derive(Debug, Clone, PartialEq)]
pub struct FriendBlockListUpdateAck {
    pub result: i32,
    pub char_uid: i64,
    pub memo: String,
}

impl Default for FriendBlockListUpdateAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            memo: String::new(),
        }
    }
}

impl FriendBlockListUpdateAck {
    pub const OPCODE: u32 = 2572;
    pub const CLIENT_NAME: &'static str = "eEGS_FRIEND_BLOCK_LIST_UPDATE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.char_uid);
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
        out.char_uid = r.read_i64()?;
        out.memo = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FriendBlockListUpdateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2693: `eEGS_WATCH_EVENTSEEN_REQ`.
/// Request for 2694 (no sender recovered in build).
#[derive(Debug, Clone, PartialEq)]
pub struct WatchEventSeenReq {
    pub header: u32,
}

impl Default for WatchEventSeenReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl WatchEventSeenReq {
    pub const OPCODE: u32 = 2693;
    pub const CLIENT_NAME: &'static str = "eEGS_WATCH_EVENTSEEN_REQ";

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

impl crate::Message for WatchEventSeenReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2694: `eEGS_WATCH_EVENTSEEN_ACK`.
/// Handler (reads u32 result only).
#[derive(Debug, Clone, PartialEq)]
pub struct WatchEventSeenAck {
    pub result: i32,
}

impl Default for WatchEventSeenAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl WatchEventSeenAck {
    pub const OPCODE: u32 = 2694;
    pub const CLIENT_NAME: &'static str = "eEGS_WATCH_EVENTSEEN_ACK";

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

impl crate::Message for WatchEventSeenAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5007: `eERC_BANISH_USER_REQ`.
/// Sender (assert: nForceLeaveUser). Room host kicks a member.
#[derive(Debug, Clone, PartialEq)]
pub struct BanishUserReq {
    pub header: u32,
    pub target_uid: i64,
}

impl Default for BanishUserReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_uid: 0,
        }
    }
}

impl BanishUserReq {
    pub const OPCODE: u32 = 5007;
    pub const CLIENT_NAME: &'static str = "eERC_BANISH_USER_REQ";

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

impl crate::Message for BanishUserReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5008: `eERC_BANISH_USER_ACK`.
/// Handler (assert: nLeaveUserUID). Broadcast to room and kicked user.
#[derive(Debug, Clone, PartialEq)]
pub struct BanishUserAck {
    pub result: i32,
    pub leave_user_uid: i64,
}

impl Default for BanishUserAck {
    fn default() -> Self {
        Self {
            result: 0,
            leave_user_uid: 0,
        }
    }
}

impl BanishUserAck {
    pub const OPCODE: u32 = 5008;
    pub const CLIENT_NAME: &'static str = "eERC_BANISH_USER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.leave_user_uid);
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
        out.leave_user_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BanishUserAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6018: `eERT_REQUEST_CHAR_INFO_BY_NICK_REQ`.
/// Sender (assert: strTargetNick << GetMyCharUID << nDBUID).
#[derive(Debug, Clone, PartialEq)]
pub struct RequestCharInfoByNickReq {
    pub header: u32,
    pub target_nick: String,
    pub my_char_uid: i64,
    pub db_uid: i64,
}

impl Default for RequestCharInfoByNickReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_nick: String::new(),
            my_char_uid: 0,
            db_uid: 0,
        }
    }
}

impl RequestCharInfoByNickReq {
    pub const OPCODE: u32 = 6018;
    pub const CLIENT_NAME: &'static str = "eERT_REQUEST_CHAR_INFO_BY_NICK_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.target_nick);
        w.write_i64(self.my_char_uid);
        w.write_i64(self.db_uid);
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
        out.my_char_uid = r.read_i64()?;
        out.db_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RequestCharInfoByNickReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

