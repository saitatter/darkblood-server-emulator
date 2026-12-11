// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/stalls.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Personal Shop (Player Stalls) and Broker (Marketplace).

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::types::Item;

/// Item offered in a personal stall.
#[derive(Debug, Clone, PartialEq)]
pub struct StallItem {
    pub item: Item,
    // AR price
    pub price: i64,
}

impl Default for StallItem {
    fn default() -> Self {
        Self {
            item: Item::default(),
            price: 0,
        }
    }
}

impl StallItem {
    pub fn encode(&self, w: &mut JSerWriter) {
        self.item.encode(w);
        w.write_i64(self.price);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.item = Item::decode(r)?;
        out.price = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Element of the 2340 item vector (earlier server's guess).
#[derive(Debug, Clone, PartialEq)]
pub struct StallOffer {
    pub item_uid: i64,
    pub count: i32,
    pub price: i64,
}

impl Default for StallOffer {
    fn default() -> Self {
        Self {
            item_uid: 0,
            count: 1,
            price: 0,
        }
    }
}

impl StallOffer {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.item_uid);
        w.write_i32(self.count);
        w.write_i64(self.price);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.item_uid = r.read_i64()?;
        out.count = r.read_i32()?;
        out.price = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2340: `eEGS_PERSONALSHOP_START_REQ`.
/// No sender recovered; layout is the earlier guess.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonalShopOpenReq {
    pub header: u32,
    pub title: String,
    pub items: Vec<StallOffer>,
}

impl Default for PersonalShopOpenReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            title: String::new(),
            items: Vec::new(),
        }
    }
}

impl PersonalShopOpenReq {
    pub const OPCODE: u32 = 2340;
    pub const CLIENT_NAME: &'static str = "eEGS_PERSONALSHOP_START_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_wstring(&self.title);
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
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.title = r.read_wstring()?;
        out.items = r.read_tagged_vector(|r| Ok(StallOffer::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PersonalShopOpenReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2341: `eEGS_PERSONALSHOP_START_ACK`.
/// Reader: result, jPersonalShop, title. jPersonalShop:
/// i64 owner, 6-byte address (the 5002/5004 relay reader), item vector
/// (Item + i64 price), vector<u32>, then
/// +0x2E 8 bytes, +0x36 u16, +0x38 u32, +0x3C bool, +0x3D 4 bytes.
/// The earlier layout sent a date in place of the address and a bool in place of
/// the last 4 bytes, so the client read 3 bytes of the title as shop data.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonalShopOpenAck {
    pub result: i32,
    // jPersonalShop +0x00
    pub owner_uid: i64,
    // +0x08 IPv4 + u16 port; zero = none
    pub owner_address: [u8; 6],
    // +0x0E
    pub items: Vec<StallItem>,
    // +0x38 remaining seconds (earlier guess)
    pub expire_time: i32,
    pub title: String,
}

impl Default for PersonalShopOpenAck {
    fn default() -> Self {
        Self {
            result: 0,
            owner_uid: 0,
            owner_address: [0u8; 6],
            items: Vec::new(),
            expire_time: 86400,
            title: String::new(),
        }
    }
}

impl PersonalShopOpenAck {
    pub const OPCODE: u32 = 2341;
    pub const CLIENT_NAME: &'static str = "eEGS_PERSONALSHOP_START_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.owner_uid);
        w.write_bytes(&self.owner_address);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_u64(0);
        w.write_u16(0);
        w.write_i32(self.expire_time);
        w.write_bool(true);
        w.write_u32(0);
        w.write_wstring(&self.title);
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
        out.owner_uid = r.read_i64()?;
        out.owner_address = r.read_array::<6>()?;
        out.items = r.read_tagged_vector(|r| Ok(StallItem::decode(r)?))?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        let _ = r.read_u64()?;
        let _ = r.read_u16()?;
        out.expire_time = r.read_i32()?;
        let _ = r.read_bool()?;
        let _ = r.read_u32()?;
        out.title = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PersonalShopOpenAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2342: `eEGS_PERSONALSHOP_CLOSE_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonalShopCloseReq {
    pub header: u32,
    pub owner_uid: i64,
}

impl Default for PersonalShopCloseReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            owner_uid: 0,
        }
    }
}

impl PersonalShopCloseReq {
    pub const OPCODE: u32 = 2342;
    pub const CLIENT_NAME: &'static str = "eEGS_PERSONALSHOP_CLOSE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.owner_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.owner_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PersonalShopCloseReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2343: `eEGS_PERSONALSHOP_CLOSE_ACK`.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonalShopCloseAck {
    pub result: i32,
    pub owner_uid: i64,
}

impl Default for PersonalShopCloseAck {
    fn default() -> Self {
        Self {
            result: 0,
            owner_uid: 0,
        }
    }
}

impl PersonalShopCloseAck {
    pub const OPCODE: u32 = 2343;
    pub const CLIENT_NAME: &'static str = "eEGS_PERSONALSHOP_CLOSE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.owner_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.owner_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PersonalShopCloseAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5242: `eERC_PERSONALSHOP_BUYITEM_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonalShopBuyReq {
    pub header: u32,
    pub seller_uid: i64,
    pub item_uid: i64,
    pub count: i32,
}

impl Default for PersonalShopBuyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            seller_uid: 0,
            item_uid: 0,
            count: 1,
        }
    }
}

impl PersonalShopBuyReq {
    pub const OPCODE: u32 = 5242;
    pub const CLIENT_NAME: &'static str = "eERC_PERSONALSHOP_BUYITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.seller_uid);
        w.write_i64(self.item_uid);
        w.write_i32(self.count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.seller_uid = r.read_i64()?;
        out.item_uid = r.read_i64()?;
        out.count = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PersonalShopBuyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5243: `eERC_PERSONALSHOP_BUYITEM_ACK`.
/// "vecItemOut >> jPersonalShop >> nCurrentAr".
#[derive(Debug, Clone, PartialEq)]
pub struct PersonalShopBuyAck {
    pub result: i32,
    // vecItemOut: granted or updated for the buyer
    pub items: Vec<Item>,
    // jPersonalShop (same layout as 2341)
    pub seller_uid: i64,
    // +0x08 IPv4 + u16 port
    pub seller_address: [u8; 6],
    pub stall_items: Vec<StallItem>,
    pub expire_time: i32,
    // nCurrentAr
    pub gold: i64,
}

impl Default for PersonalShopBuyAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            seller_uid: 0,
            seller_address: [0u8; 6],
            stall_items: Vec::new(),
            expire_time: 86400,
            gold: 0,
        }
    }
}

impl PersonalShopBuyAck {
    pub const OPCODE: u32 = 5243;
    pub const CLIENT_NAME: &'static str = "eERC_PERSONALSHOP_BUYITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i64(self.seller_uid);
        w.write_bytes(&self.seller_address);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.stall_items.len() as u32);
        for item in &self.stall_items {
            item.encode(w);
        }
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_u64(0);
        w.write_u16(0);
        w.write_i32(self.expire_time);
        w.write_bool(true);
        w.write_u32(0);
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
        if out.result != 0 { return Ok(out); }
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.seller_uid = r.read_i64()?;
        out.seller_address = r.read_array::<6>()?;
        out.stall_items = r.read_tagged_vector(|r| Ok(StallItem::decode(r)?))?;
        let _ = r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        let _ = r.read_u64()?;
        let _ = r.read_u16()?;
        out.expire_time = r.read_i32()?;
        let _ = r.read_bool()?;
        let _ = r.read_u32()?;
        out.gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PersonalShopBuyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6021: `eERT_PERSONALSHOP_GET_PRODUCTS_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonalShopGetProductsReq {
    pub header: u32,
    pub seller_uid: i64,
}

impl Default for PersonalShopGetProductsReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            seller_uid: 0,
        }
    }
}

impl PersonalShopGetProductsReq {
    pub const OPCODE: u32 = 6021;
    pub const CLIENT_NAME: &'static str = "eERT_PERSONALSHOP_GET_PRODUCTS_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.seller_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.seller_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PersonalShopGetProductsReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6022: `eERT_PERSONALSHOP_GET_PRODUCTS_ACK`.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonalShopGetProductsAck {
    pub result: i32,
    pub seller_uid: i64,
    pub title: String,
    pub items: Vec<StallItem>,
    pub expire_time: i32,
}

impl Default for PersonalShopGetProductsAck {
    fn default() -> Self {
        Self {
            result: 0,
            seller_uid: 0,
            title: String::new(),
            items: Vec::new(),
            expire_time: 86400,
        }
    }
}

impl PersonalShopGetProductsAck {
    pub const OPCODE: u32 = 6022;
    pub const CLIENT_NAME: &'static str = "eERT_PERSONALSHOP_GET_PRODUCTS_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.seller_uid);
        w.write_wstring(&self.title);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i32(self.expire_time);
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
        out.seller_uid = r.read_i64()?;
        out.title = r.read_wstring()?;
        out.items = r.read_tagged_vector(|r| Ok(StallItem::decode(r)?))?;
        out.expire_time = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PersonalShopGetProductsAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5250: `eERC_PERSONALSHOP_CHANGE_NOT`.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonalShopChangeNot {
    pub seller_uid: i64,
    pub title: String,
    pub item_count: i32,
}

impl Default for PersonalShopChangeNot {
    fn default() -> Self {
        Self {
            seller_uid: 0,
            title: String::new(),
            item_count: 0,
        }
    }
}

impl PersonalShopChangeNot {
    pub const OPCODE: u32 = 5250;
    pub const CLIENT_NAME: &'static str = "eERC_PERSONALSHOP_CHANGE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.seller_uid);
        w.write_wstring(&self.title);
        w.write_i32(self.item_count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.seller_uid = r.read_i64()?;
        out.title = r.read_wstring()?;
        out.item_count = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PersonalShopChangeNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5254: `eERC_PERSONALSHOP_START_NOT`.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonalShopStartNot {
    pub seller_uid: i64,
    pub title: String,
}

impl Default for PersonalShopStartNot {
    fn default() -> Self {
        Self {
            seller_uid: 0,
            title: String::new(),
        }
    }
}

impl PersonalShopStartNot {
    pub const OPCODE: u32 = 5254;
    pub const CLIENT_NAME: &'static str = "eERC_PERSONALSHOP_START_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.seller_uid);
        w.write_wstring(&self.title);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.seller_uid = r.read_i64()?;
        out.title = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PersonalShopStartNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5255: `eERC_PERSONALSHOP_CLOSE_NOT`.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonalShopCloseNot {
    pub seller_uid: i64,
}

impl Default for PersonalShopCloseNot {
    fn default() -> Self {
        Self {
            seller_uid: 0,
        }
    }
}

impl PersonalShopCloseNot {
    pub const OPCODE: u32 = 5255;
    pub const CLIENT_NAME: &'static str = "eERC_PERSONALSHOP_CLOSE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.seller_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.seller_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PersonalShopCloseNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Broker listing (earlier server's guess).
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerProduct {
    pub item: Item,
    pub price: i64,
    pub seller_name: String,
    pub expire_time: i32,
    pub unit_price: i64,
    pub listing_id: i64,
}

impl Default for BrokerProduct {
    fn default() -> Self {
        Self {
            item: Item::default(),
            price: 0,
            seller_name: String::new(),
            expire_time: 86400,
            unit_price: 0,
            listing_id: 0,
        }
    }
}

impl BrokerProduct {
    pub fn encode(&self, w: &mut JSerWriter) {
        self.item.encode(w);
        w.write_i64(self.price);
        w.write_wstring(&self.seller_name);
        w.write_i32(self.expire_time);
        w.write_i64(self.unit_price);
        w.write_i64(self.listing_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.item = Item::decode(r)?;
        out.price = r.read_i64()?;
        out.seller_name = r.read_wstring()?;
        out.expire_time = r.read_i32()?;
        out.unit_price = r.read_i64()?;
        out.listing_id = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2262: `eEGS_BROKER_LIST_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerListReq {
    pub header: u32,
    pub page: i32,
    pub category: i32,
    pub filter_name: String,
}

impl Default for BrokerListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            page: 0,
            category: 0,
            filter_name: String::new(),
        }
    }
}

impl BrokerListReq {
    pub const OPCODE: u32 = 2262;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_LIST_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.page);
        w.write_i32(self.category);
        w.write_wstring(&self.filter_name);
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
        out.category = r.read_i32()?;
        out.filter_name = r.read_wstring()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2263: `eEGS_BROKER_LIST_ACK`.
/// Reader.
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerListAck {
    pub result: i32,
    pub products: Vec<BrokerProduct>,
    pub page: i32,
    pub total_count: i32,
}

impl Default for BrokerListAck {
    fn default() -> Self {
        Self {
            result: 0,
            products: Vec::new(),
            page: 0,
            total_count: 0,
        }
    }
}

impl BrokerListAck {
    pub const OPCODE: u32 = 2263;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_LIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.products.len() as u32);
        for item in &self.products {
            item.encode(w);
        }
        w.write_i32(self.page);
        w.write_i32(self.total_count);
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
        out.products = r.read_tagged_vector(|r| Ok(BrokerProduct::decode(r)?))?;
        out.page = r.read_i32()?;
        out.total_count = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2264: `eEGS_BROKER_MYLIST_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerMyListReq {
    pub header: u32,
}

impl Default for BrokerMyListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl BrokerMyListReq {
    pub const OPCODE: u32 = 2264;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_MYLIST_REQ";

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

impl crate::Message for BrokerMyListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2265: `eEGS_BROKER_MYLIST_ACK`.
/// Reader.
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerMyListAck {
    pub result: i32,
    pub products: Vec<BrokerProduct>,
}

impl Default for BrokerMyListAck {
    fn default() -> Self {
        Self {
            result: 0,
            products: Vec::new(),
        }
    }
}

impl BrokerMyListAck {
    pub const OPCODE: u32 = 2265;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_MYLIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.products.len() as u32);
        for item in &self.products {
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
        out.products = r.read_tagged_vector(|r| Ok(BrokerProduct::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerMyListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2266: `eEGS_BROKER_REGIST_ITEM_REQ`.
/// Live capture (2026-11-26): 16 bytes (i64 item_uid, i64 price), no header.
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerRegistItemReq {
    pub header: u32,
    pub item_uid: i64,
    pub price: i64,
}

impl Default for BrokerRegistItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            price: 0,
        }
    }
}

impl BrokerRegistItemReq {
    pub const OPCODE: u32 = 2266;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_REGIST_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i64(self.price);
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
        out.price = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerRegistItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2267: `eEGS_BROKER_REGIST_ITEM_ACK`.
/// Handler -> reader: i64 cur_ar, vector<Item>, vector<BrokerProduct>.
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerRegistItemAck {
    pub result: i32,
    pub cur_ar: i64,
    pub items: Vec<Item>,
    pub my_products: Vec<BrokerProduct>,
}

impl Default for BrokerRegistItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            cur_ar: 0,
            items: Vec::new(),
            my_products: Vec::new(),
        }
    }
}

impl BrokerRegistItemAck {
    pub const OPCODE: u32 = 2267;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_REGIST_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.cur_ar);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.my_products.len() as u32);
        for item in &self.my_products {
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
        out.cur_ar = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.my_products = r.read_tagged_vector(|r| Ok(BrokerProduct::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerRegistItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2268: `eEGS_BROKER_BUY_ITEM_REQ`.
/// Sender: single i64 item_uid (8 bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerBuyItemReq {
    pub header: u32,
    pub listing_id: i64,
}

impl Default for BrokerBuyItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            listing_id: 0,
        }
    }
}

impl BrokerBuyItemReq {
    pub const OPCODE: u32 = 2268;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_BUY_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.listing_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.listing_id = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerBuyItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2269: `eEGS_BROKER_BUY_ITEM_ACK`.
/// Handler -> reader (0x28 raw bytes): +0x00 i64 cur_ar (player+0x70), +0x08 i64 item_uid.
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerBuyItemAck {
    pub result: i32,
    pub gold: i64,
    pub item_uid: i64,
}

impl Default for BrokerBuyItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            gold: 0,
            item_uid: 0,
        }
    }
}

impl BrokerBuyItemAck {
    pub const OPCODE: u32 = 2269;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_BUY_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.gold);
        w.write_i64(self.item_uid);
        w.write_bytes(&[0u8; 24]);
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
        out.gold = r.read_i64()?;
        out.item_uid = r.read_i64()?;
        let _ = r.read_array::<24>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerBuyItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2270: `eEGS_BROKER_CANCEL_REQ`.
/// Sender: single i64 item_uid (8 bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerCancelReq {
    pub header: u32,
    pub listing_id: i64,
}

impl Default for BrokerCancelReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            listing_id: 0,
        }
    }
}

impl BrokerCancelReq {
    pub const OPCODE: u32 = 2270;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_CANCEL_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.listing_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.listing_id = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerCancelReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2271: `eEGS_BROKER_CANCEL_ACK`.
/// Handler (assert: iItemUID).
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerCancelAck {
    pub result: i32,
    pub item_uid: i64,
}

impl Default for BrokerCancelAck {
    fn default() -> Self {
        Self {
            result: 0,
            item_uid: 0,
        }
    }
}

impl BrokerCancelAck {
    pub const OPCODE: u32 = 2271;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_CANCEL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.item_uid);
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
        out.item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerCancelAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2272: `eEGS_BROKER_PRICE_REQ`.
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerPriceReq {
    pub header: u32,
    pub item_id: i32,
}

impl Default for BrokerPriceReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_id: 0,
        }
    }
}

impl BrokerPriceReq {
    pub const OPCODE: u32 = 2272;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_PRICE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.item_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.item_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerPriceReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2273: `eEGS_BROKER_PRICE_ACK`.
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerPriceAck {
    pub result: i32,
    pub avg_price: i64,
    pub min_price: i64,
}

impl Default for BrokerPriceAck {
    fn default() -> Self {
        Self {
            result: 0,
            avg_price: 0,
            min_price: 0,
        }
    }
}

impl BrokerPriceAck {
    pub const OPCODE: u32 = 2273;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_PRICE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.avg_price);
        w.write_i64(self.min_price);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.avg_price = r.read_i64()?;
        out.min_price = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerPriceAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2398: `eEGS_BROKER_CHANGE_REGIST_COUNT`.
/// Handler (assert: sIncrBrokerCount >> nIncrBrokerRemainExpireTime >> tIncrBrokerExpireTime).
#[derive(Debug, Clone, PartialEq)]
pub struct BrokerChangeRegistCountNot {
    pub incr_broker_count: i16,
    pub remain_expire_time: i64,
    pub expire_time: i64,
}

impl Default for BrokerChangeRegistCountNot {
    fn default() -> Self {
        Self {
            incr_broker_count: 0,
            remain_expire_time: 0,
            expire_time: 0,
        }
    }
}

impl BrokerChangeRegistCountNot {
    pub const OPCODE: u32 = 2398;
    pub const CLIENT_NAME: &'static str = "eEGS_BROKER_CHANGE_REGIST_COUNT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i16(self.incr_broker_count);
        w.write_i64(self.remain_expire_time);
        w.write_i64(self.expire_time);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.incr_broker_count = r.read_i16()?;
        out.remain_expire_time = r.read_i64()?;
        out.expire_time = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BrokerChangeRegistCountNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2586: `eEGS_SALEBYBULK_OPTION_REQ`.
/// Sender (assert: sEquipIdx << bEnable).
#[derive(Debug, Clone, PartialEq)]
pub struct SaleByBulkOptionReq {
    pub header: u32,
    pub equip_idx: i16,
    pub enable: bool,
}

impl Default for SaleByBulkOptionReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            equip_idx: 0,
            enable: false,
        }
    }
}

impl SaleByBulkOptionReq {
    pub const OPCODE: u32 = 2586;
    pub const CLIENT_NAME: &'static str = "eEGS_SALEBYBULK_OPTION_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i16(self.equip_idx);
        w.write_bool(self.enable);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.equip_idx = r.read_i16()?;
        out.enable = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SaleByBulkOptionReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2587: `eEGS_SALEBYBULK_OPTION_ACK`.
/// Handler (assert: mapSellEquipinfo, map<i16, bool> reader).
#[derive(Debug, Clone, PartialEq)]
pub struct SaleByBulkOptionAck {
    pub result: i32,
    pub sell_equip_info: std::collections::BTreeMap<i16, bool>,
}

impl Default for SaleByBulkOptionAck {
    fn default() -> Self {
        Self {
            result: 0,
            sell_equip_info: std::collections::BTreeMap::new(),
        }
    }
}

impl SaleByBulkOptionAck {
    pub const OPCODE: u32 = 2587;
    pub const CLIENT_NAME: &'static str = "eEGS_SALEBYBULK_OPTION_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.sell_equip_info.len() as u32);
        for (k, v) in &self.sell_equip_info {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i16(*k);
            w.write_bool(*v);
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
        out.sell_equip_info = r.read_tagged_map(|r| Ok(r.read_i16()?), |r| Ok(r.read_bool()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SaleByBulkOptionAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2588: `eEGS_SALEBYBULK_REGIST_REQ`.
/// Sender (assert: nRegItemID << bIsAdd).
#[derive(Debug, Clone, PartialEq)]
pub struct SaleByBulkRegistReq {
    pub header: u32,
    pub reg_item_id: i32,
    pub is_add: bool,
}

impl Default for SaleByBulkRegistReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            reg_item_id: 0,
            is_add: false,
        }
    }
}

impl SaleByBulkRegistReq {
    pub const OPCODE: u32 = 2588;
    pub const CLIENT_NAME: &'static str = "eEGS_SALEBYBULK_REGIST_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.reg_item_id);
        w.write_bool(self.is_add);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.reg_item_id = r.read_i32()?;
        out.is_add = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SaleByBulkRegistReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2589: `eEGS_SALEBYBULK_REGIST_ACK`.
/// Handler (assert: vecCustomItemList, vector<i32> reader).
#[derive(Debug, Clone, PartialEq)]
pub struct SaleByBulkRegistAck {
    pub result: i32,
    pub custom_item_list: Vec<i32>,
}

impl Default for SaleByBulkRegistAck {
    fn default() -> Self {
        Self {
            result: 0,
            custom_item_list: Vec::new(),
        }
    }
}

impl SaleByBulkRegistAck {
    pub const OPCODE: u32 = 2589;
    pub const CLIENT_NAME: &'static str = "eEGS_SALEBYBULK_REGIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.custom_item_list.len() as u32);
        for item in &self.custom_item_list {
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
        out.custom_item_list = r.read_tagged_vector(|r| Ok(r.read_i32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SaleByBulkRegistAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

