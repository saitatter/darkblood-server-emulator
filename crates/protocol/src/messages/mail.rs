// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/mail.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Mailbox wire messages (eEGS_POST_*).

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::types::Item;

/// Mail header and payload (deserializer, 0x8C bytes in memory).
/// The 0x1E struct check in the reader consumes no wire byte, so no tag is written.
#[derive(Debug, Clone, PartialEq)]
pub struct PostEntry {
    // +0x00
    pub uid: i64,
    // +0x08: 0 normal, 1 system, 2 returned
    pub post_type: u8,
    // +0x09
    pub sender_uid: i64,
    // +0x11
    pub is_read: bool,
    // +0x12
    pub has_item: bool,
    // +0x13
    pub can_return: bool,
    // +0x14
    pub remain_days: i32,
    // +0x18
    pub gold: i64,
    // +0x20
    pub send_time: i64,
    // +0x28
    pub sender_name: String,
    // +0x44
    pub title: String,
    // +0x60
    pub content: String,
    // +0x7C
    pub items: Vec<Item>,
}

impl Default for PostEntry {
    fn default() -> Self {
        Self {
            uid: 0,
            post_type: 0,
            sender_uid: 0,
            is_read: false,
            has_item: false,
            can_return: true,
            remain_days: 30,
            gold: 0,
            send_time: 0,
            sender_name: String::new(),
            title: String::new(),
            content: String::new(),
            items: Vec::new(),
        }
    }
}

impl PostEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.uid);
        w.write_u8(self.post_type);
        w.write_i64(self.sender_uid);
        w.write_bool(self.is_read);
        w.write_bool(self.has_item);
        w.write_bool(self.can_return);
        w.write_i32(self.remain_days);
        w.write_i64(self.gold);
        w.write_i64(self.send_time);
        w.write_wstring(&self.sender_name);
        w.write_wstring(&self.title);
        w.write_wstring(&self.content);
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
        out.uid = r.read_i64()?;
        out.post_type = r.read_u8()?;
        out.sender_uid = r.read_i64()?;
        out.is_read = r.read_bool()?;
        out.has_item = r.read_bool()?;
        out.can_return = r.read_bool()?;
        out.remain_days = r.read_i32()?;
        out.gold = r.read_i64()?;
        out.send_time = r.read_i64()?;
        out.sender_name = r.read_wstring()?;
        out.title = r.read_wstring()?;
        out.content = r.read_wstring()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2219: `eEGS_POST_REQUEST_LIST_REQ`.
/// Sender. Observed live body: ffffff7f 00.
#[derive(Debug, Clone, PartialEq)]
pub struct PostListReq {
    pub header: u32,
    // open the mail window on reply; 0 from the login request
    pub flag: bool,
}

impl Default for PostListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            flag: false,
        }
    }
}

impl PostListReq {
    pub const OPCODE: u32 = 2219;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_REQUEST_LIST_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_bool(self.flag);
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
        out.flag = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2220: `eEGS_POST_REQUEST_LIST_ACK`.
/// Handler. Map values are read.
#[derive(Debug, Clone, PartialEq)]
pub struct PostListAck {
    pub result: u32,
    // key = mail uid
    pub inbox: std::collections::BTreeMap<i64, PostEntry>,
    // key = mail uid
    pub outbox: std::collections::BTreeMap<i64, PostEntry>,
    pub unread_count: u32,
    // echo of PostListReq.flag: 1 opens the mail page 0x44
    pub notify: bool,
}

impl Default for PostListAck {
    fn default() -> Self {
        Self {
            result: 0,
            inbox: std::collections::BTreeMap::new(),
            outbox: std::collections::BTreeMap::new(),
            unread_count: 0,
            notify: false,
        }
    }
}

impl PostListAck {
    pub const OPCODE: u32 = 2220;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_REQUEST_LIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.inbox.len() as u32);
        for (k, v) in &self.inbox {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.outbox.len() as u32);
        for (k, v) in &self.outbox {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            v.encode(w);
        }
        w.write_u32(self.unread_count);
        w.write_bool(self.notify);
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
        out.inbox = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(PostEntry::decode(r)?))?;
        out.outbox = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(PostEntry::decode(r)?))?;
        out.unread_count = r.read_u32()?;
        out.notify = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2221: `eEGS_POST_SEND_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PostSendReq {
    pub header: u32,
    pub recipient: String,
    pub title: String,
    // attached item uids
    pub items: Vec<i64>,
    // attached gold
    pub gold: i64,
    // COD price
    pub extra: i64,
    pub is_cod: bool,
}

impl Default for PostSendReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            recipient: String::new(),
            title: String::new(),
            items: Vec::new(),
            gold: 0,
            extra: 0,
            is_cod: false,
        }
    }
}

impl PostSendReq {
    pub const OPCODE: u32 = 2221;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_SEND_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.recipient);
        w.write_wstring(&self.title);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            w.write_i64(*item);
        }
        w.write_i64(self.gold);
        w.write_i64(self.extra);
        w.write_bool(self.is_cod);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.recipient = r.read_wstring()?;
        out.title = r.read_wstring()?;
        out.items = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        out.gold = r.read_i64()?;
        out.extra = r.read_i64()?;
        out.is_cod = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostSendReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2222: `eEGS_POST_SEND_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct PostSendAck {
    pub result: i32,
    // updated inventory items
    pub items: Vec<Item>,
    pub remain_gold: i64,
    pub daily_send_count: i16,
    pub max_daily_send_count: i16,
}

impl Default for PostSendAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            remain_gold: 0,
            daily_send_count: 1,
            max_daily_send_count: 30,
        }
    }
}

impl PostSendAck {
    pub const OPCODE: u32 = 2222;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_SEND_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i64(self.remain_gold);
        w.write_i16(self.daily_send_count);
        w.write_i16(self.max_daily_send_count);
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.remain_gold = r.read_i64()?;
        out.daily_send_count = r.read_i16()?;
        out.max_daily_send_count = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostSendAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2223: `eEGS_POST_READ_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PostReadReq {
    pub header: u32,
    pub mail_uid: i64,
}

impl Default for PostReadReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            mail_uid: 0,
        }
    }
}

impl PostReadReq {
    pub const OPCODE: u32 = 2223;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_READ_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.mail_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.mail_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostReadReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2224: `eEGS_POST_READ_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct PostReadAck {
    pub result: i32,
    pub mail_uid: i64,
}

impl Default for PostReadAck {
    fn default() -> Self {
        Self {
            result: 0,
            mail_uid: 0,
        }
    }
}

impl PostReadAck {
    pub const OPCODE: u32 = 2224;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_READ_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.mail_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.mail_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostReadAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2225: `eEGS_POST_GET_APPEND_ITEM_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PostGetAppendItemReq {
    pub header: u32,
    pub mail_uid: i64,
    // item record written; not decoded
    pub item_record: Vec<u8>,
}

impl Default for PostGetAppendItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            mail_uid: 0,
            item_record: Vec::new(),
        }
    }
}

impl PostGetAppendItemReq {
    pub const OPCODE: u32 = 2225;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_GET_APPEND_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.mail_uid);
        w.write_bytes(&self.item_record);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.mail_uid = r.read_i64()?;
        out.item_record = r.read_rest().to_vec();
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostGetAppendItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2226: `eEGS_POST_GET_APPEND_ITEM_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct PostGetAppendItemAck {
    pub result: i32,
    pub mail_uid: i64,
    pub gold: i64,
    pub items: Vec<Item>,
}

impl Default for PostGetAppendItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            mail_uid: 0,
            gold: 0,
            items: Vec::new(),
        }
    }
}

impl PostGetAppendItemAck {
    pub const OPCODE: u32 = 2226;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_GET_APPEND_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.mail_uid);
        w.write_i64(self.gold);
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
        out.mail_uid = r.read_i64()?;
        out.gold = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostGetAppendItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2227: `eEGS_POST_NEW_ARRIVAL_NOT`.
/// Handler. Sent as an empty body; whether the handler reads a
/// result word is unverified.
#[derive(Debug, Clone, PartialEq)]
pub struct PostNewArrivalNot {
}

impl Default for PostNewArrivalNot {
    fn default() -> Self {
        Self {
        }
    }
}

impl PostNewArrivalNot {
    pub const OPCODE: u32 = 2227;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_NEW_ARRIVAL_NOT";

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

impl crate::Message for PostNewArrivalNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2234: `eEGS_POST_RETURN_REQ`.
/// No sender recovered in research/opcode_xrefs.tsv.
#[derive(Debug, Clone, PartialEq)]
pub struct PostReturnReq {
    pub header: u32,
    pub mail_id: i64,
}

impl Default for PostReturnReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            mail_id: 0,
        }
    }
}

impl PostReturnReq {
    pub const OPCODE: u32 = 2234;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_RETURN_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.mail_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.mail_id = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostReturnReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2235: `eEGS_POST_RETURN_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct PostReturnAck {
    pub result: i32,
    pub mail_uids: Vec<i64>,
}

impl Default for PostReturnAck {
    fn default() -> Self {
        Self {
            result: 0,
            mail_uids: Vec::new(),
        }
    }
}

impl PostReturnAck {
    pub const OPCODE: u32 = 2235;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_RETURN_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.mail_uids.len() as u32);
        for item in &self.mail_uids {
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
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.mail_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostReturnAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2236: `eEGS_POST_DELETE_REQ`.
/// Sender: header, then tag 0x10 vector.
#[derive(Debug, Clone, PartialEq)]
pub struct PostDeleteReq {
    pub header: u32,
    pub mail_uids: Vec<i64>,
}

impl Default for PostDeleteReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            mail_uids: Vec::new(),
        }
    }
}

impl PostDeleteReq {
    pub const OPCODE: u32 = 2236;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_DELETE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.mail_uids.len() as u32);
        for item in &self.mail_uids {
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
        out.mail_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostDeleteReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2237: `eEGS_POST_DELETE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct PostDeleteAck {
    pub result: i32,
    pub mail_uids: Vec<i64>,
}

impl Default for PostDeleteAck {
    fn default() -> Self {
        Self {
            result: 0,
            mail_uids: Vec::new(),
        }
    }
}

impl PostDeleteAck {
    pub const OPCODE: u32 = 2237;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_DELETE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.mail_uids.len() as u32);
        for item in &self.mail_uids {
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
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.mail_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostDeleteAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2248: `eEGS_POST_GET_APPEND_AR_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PostGetAppendArReq {
    pub header: u32,
    pub mail_uid: i64,
}

impl Default for PostGetAppendArReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            mail_uid: 0,
        }
    }
}

impl PostGetAppendArReq {
    pub const OPCODE: u32 = 2248;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_GET_APPEND_AR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.mail_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.mail_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostGetAppendArReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2249: `eEGS_POST_GET_APPEND_AR_ACK`.
/// Handler (assert: nPostUID >> nCurrentAr). Updates player +0x70 gold.
#[derive(Debug, Clone, PartialEq)]
pub struct PostGetAppendArAck {
    pub result: i32,
    pub mail_uid: i64,
    pub current_ar: i64,
}

impl Default for PostGetAppendArAck {
    fn default() -> Self {
        Self {
            result: 0,
            mail_uid: 0,
            current_ar: 0,
        }
    }
}

impl PostGetAppendArAck {
    pub const OPCODE: u32 = 2249;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_GET_APPEND_AR_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.mail_uid);
        w.write_i64(self.current_ar);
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
        out.mail_uid = r.read_i64()?;
        out.current_ar = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostGetAppendArAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2252: `eEGS_POST_SAVE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct PostSaveReq {
    pub header: u32,
    pub mail_uid: i64,
}

impl Default for PostSaveReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            mail_uid: 0,
        }
    }
}

impl PostSaveReq {
    pub const OPCODE: u32 = 2252;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_SAVE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.mail_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.mail_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostSaveReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2253: `eEGS_POST_SAVE_ACK`.
/// Handler (assert: nPostUID).
#[derive(Debug, Clone, PartialEq)]
pub struct PostSaveAck {
    pub result: i32,
    pub mail_uid: i64,
}

impl Default for PostSaveAck {
    fn default() -> Self {
        Self {
            result: 0,
            mail_uid: 0,
        }
    }
}

impl PostSaveAck {
    pub const OPCODE: u32 = 2253;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_SAVE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.mail_uid);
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
        out.mail_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostSaveAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2399: `eEGS_POST_DAILY_SEND_RECOVER_NOT`.
/// Handler: writes player +0x32C and +0x32E.
#[derive(Debug, Clone, PartialEq)]
pub struct PostDailySendRecoverNot {
    pub daily_send_count: i16,
    pub max_daily_send_count: i16,
}

impl Default for PostDailySendRecoverNot {
    fn default() -> Self {
        Self {
            daily_send_count: 0,
            max_daily_send_count: 30,
        }
    }
}

impl PostDailySendRecoverNot {
    pub const OPCODE: u32 = 2399;
    pub const CLIENT_NAME: &'static str = "eEGS_POST_DAILY_SEND_RECOVER_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i16(self.daily_send_count);
        w.write_i16(self.max_daily_send_count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.daily_send_count = r.read_i16()?;
        out.max_daily_send_count = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PostDailySendRecoverNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

