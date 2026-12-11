// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/commerce.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Commerce domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::types::Item;

/// 32-byte store record (raw copy), found by item hash a client routine.
/// Fields read by the shop UI (flags, disable, buy).
/// Build with darkblood.games.handlers.commerce.store_record.
#[derive(Debug, Clone, PartialEq)]
pub struct StoreRecord {
    // +0x00 jhash(item id)
    pub item_hash: u32,
    // +0x04 AR price: flag 1 when it exceeds player gold (+0x70)
    pub price: u32,
    // +0x08 parent_pvppoint; compared to player +0x268 (flag 2)
    pub pvp_point_price: u32,
    // +0x0C parent_leaguepoint; compared to player +0x27C (flag 4)
    pub league_point_price: i32,
    // +0x18: 0 disables the item ("JERI_STOREMAXNUM_00"); -1 unlimited
    pub stock: i16,
    // +0x1A: -1 uses the item's stack size (dict +0x19E)
    pub max_buy_count: i16,
}

impl Default for StoreRecord {
    fn default() -> Self {
        Self {
            item_hash: 0,
            price: 0,
            pvp_point_price: 0,
            league_point_price: 0,
            stock: -1,
            max_buy_count: -1,
        }
    }
}

impl StoreRecord {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.item_hash);
        w.write_u32(self.price);
        w.write_u32(self.pvp_point_price);
        w.write_i32(self.league_point_price);
        w.write_bytes(&[0u8; 8]);
        w.write_i16(self.stock);
        w.write_i16(self.max_buy_count);
        w.write_bytes(&[0u8; 4]);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.item_hash = r.read_u32()?;
        out.price = r.read_u32()?;
        out.pvp_point_price = r.read_u32()?;
        out.league_point_price = r.read_i32()?;
        let _ = r.read_array::<8>()?;
        out.stock = r.read_i16()?;
        out.max_buy_count = r.read_i16()?;
        let _ = r.read_array::<4>()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Repurchase entry, reader: Item, i32 price, i64 sell time
/// (2070 sends one flat; 2066 vecRePur and 2591 vecReItem send lists).
#[derive(Debug, Clone, PartialEq)]
pub struct RepurchaseItem {
    // +0x00..+0xE3
    pub item: Item,
    // +0xE4: AR price shown in the Repurchase tab
    pub price: i32,
    // +0xF0: sell timestamp (Unix seconds as sent by 2070)
    pub sell_time: i64,
}

impl Default for RepurchaseItem {
    fn default() -> Self {
        Self {
            item: Item::default(),
            price: 0,
            sell_time: 0,
        }
    }
}

impl RepurchaseItem {
    pub fn encode(&self, w: &mut JSerWriter) {
        self.item.encode(w);
        w.write_i32(self.price);
        w.write_i64(self.sell_time);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.item = Item::decode(r)?;
        out.price = r.read_i32()?;
        out.sell_time = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2065: `eEGS_GET_STORE_INFO_REQ`.
/// ffffff7f + u32 NPC id (hash).
#[derive(Debug, Clone, PartialEq)]
pub struct GetStoreInfoReq {
    pub header: u32,
    pub npc_id: u32,
}

impl Default for GetStoreInfoReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            npc_id: 0,
        }
    }
}

impl GetStoreInfoReq {
    pub const OPCODE: u32 = 2065;
    pub const CLIENT_NAME: &'static str = "eEGS_GET_STORE_INFO_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.npc_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.npc_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GetStoreInfoReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2066: `eEGS_GET_STORE_INFO_ACK`.
/// Handler. Draft schema from tools/extract_schemas.py.
#[derive(Debug, Clone, PartialEq)]
pub struct StoreInfoAck {
    pub result: u32,
    // stored at store window +0xCC (NPC id echoed, assumption)
    pub npc_id: u32,
    pub records: Vec<StoreRecord>,
    // vecRePur (assert: nNPCID >> vecGoods >> vecRePur)
    pub repurchase: Vec<RepurchaseItem>,
}

impl Default for StoreInfoAck {
    fn default() -> Self {
        Self {
            result: 0,
            npc_id: 0,
            records: Vec::new(),
            repurchase: Vec::new(),
        }
    }
}

impl StoreInfoAck {
    pub const OPCODE: u32 = 2066;
    pub const CLIENT_NAME: &'static str = "eEGS_GET_STORE_INFO_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u32(self.npc_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.records.len() as u32);
        for item in &self.records {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.repurchase.len() as u32);
        for item in &self.repurchase {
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
        out.npc_id = r.read_u32()?;
        out.records = r.read_tagged_vector(|r| Ok(StoreRecord::decode(r)?))?;
        out.repurchase = r.read_tagged_vector(|r| Ok(RepurchaseItem::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for StoreInfoAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2370: `eEGS_BILLING_GET_CURRENT_CASH_ACK`.
/// Case: result, implicit struct (reader
/// A client routine, stored at +0x124) logged as cash and mileage.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrentCashAck {
    pub result: u32,
    pub cash: i64,
    pub mileage: u32,
}

impl Default for CurrentCashAck {
    fn default() -> Self {
        Self {
            result: 0,
            cash: 0,
            mileage: 0,
        }
    }
}

impl CurrentCashAck {
    pub const OPCODE: u32 = 2370;
    pub const CLIENT_NAME: &'static str = "eEGS_BILLING_GET_CURRENT_CASH_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_i64(self.cash);
        w.write_u32(self.mileage);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.cash = r.read_i64()?;
        out.mileage = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CurrentCashAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2067: `eEGS_BUY_ITEM_REQ`.
/// Sender: A client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct BuyItemReq {
    pub header: u32,
    // NPC id
    pub store_id: i32,
    pub item_id: i32,
    pub count: u16,
}

impl Default for BuyItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            store_id: 0,
            item_id: 0,
            count: 1,
        }
    }
}

impl BuyItemReq {
    pub const OPCODE: u32 = 2067;
    pub const CLIENT_NAME: &'static str = "eEGS_BUY_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.store_id);
        w.write_i32(self.item_id);
        w.write_u16(self.count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.store_id = r.read_i32()?;
        out.item_id = r.read_i32()?;
        out.count = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BuyItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2068: `eEGS_BUY_ITEM_ACK`.
/// On_eEGS_BUY_ITEM_ACK a client routine.
/// Assert a client routine: jModifyGoods >> nNPCID >> nCurAr >> vecItem >> nItemID >> sItemNum >> nCurPvPPoint >> nCurLeaguePoint.
#[derive(Debug, Clone, PartialEq)]
pub struct BuyItemAck {
    pub result: i32,
    // jModifyGoods: StoreRecord bytes
    pub store_record: [u8; 32],
    // nNPCID
    pub npc_id: u32,
    // nCurAr: player gold, written to +0x70
    pub gold: i64,
    // vecItem
    pub items: Vec<Item>,
    // nItemID: jhash(item_code), looked up (0 crashes!)
    pub item_id: u32,
    // sItemNum: bought count
    pub item_num: u16,
    // nCurPvPPoint, written to +0x268
    pub pvp_point: i64,
    // nCurLeaguePoint, written to +0x27C
    pub league_point: i32,
}

impl Default for BuyItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            store_record: [0u8; 32],
            npc_id: 0,
            gold: 0,
            items: Vec::new(),
            item_id: 0,
            item_num: 0,
            pvp_point: 0,
            league_point: 0,
        }
    }
}

impl BuyItemAck {
    pub const OPCODE: u32 = 2068;
    pub const CLIENT_NAME: &'static str = "eEGS_BUY_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_bytes(&self.store_record);
        w.write_u32(self.npc_id);
        w.write_i64(self.gold);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_u32(self.item_id);
        w.write_u16(self.item_num);
        w.write_i64(self.pvp_point);
        w.write_i32(self.league_point);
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
        out.store_record = r.read_array::<32>()?;
        out.npc_id = r.read_u32()?;
        out.gold = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.item_id = r.read_u32()?;
        out.item_num = r.read_u16()?;
        out.pvp_point = r.read_i64()?;
        out.league_point = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BuyItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2069: `eEGS_SELL_ITEM_REQ`.
/// Sender. Live (2026-11-17): ffffff7f, i32 npc id, i64 item uid, u16 count.
#[derive(Debug, Clone, PartialEq)]
pub struct SellItemReq {
    pub header: u32,
    pub npc_id: i32,
    pub item_uid: i64,
    pub count: u16,
}

impl Default for SellItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            npc_id: 0,
            item_uid: 0,
            count: 1,
        }
    }
}

impl SellItemReq {
    pub const OPCODE: u32 = 2069;
    pub const CLIENT_NAME: &'static str = "eEGS_SELL_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i32(self.npc_id);
        w.write_i64(self.item_uid);
        w.write_u16(self.count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.npc_id = r.read_i32()?;
        out.item_uid = r.read_i64()?;
        out.count = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SellItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2070: `eEGS_SELL_ITEM_ACK`.
/// On_eEGS_SELL_ITEM_ACK a client routine; RepurchaseItem reader.
#[derive(Debug, Clone, PartialEq)]
pub struct SellItemAck {
    pub result: i32,
    // A client routine
    pub items: Vec<Item>,
    // player gold, written to +0x70
    pub gold: i64,
    // RepurchaseItem a client routine (+0x00..+0xE3)
    pub repurchase_item: Item,
    // +0xE4: AR price displayed in Repurchase tab
    pub repurchase_price: i32,
    // +0xF0: sell timestamp
    pub sell_time: i64,
    // A client routine: UIDs removed from Repurchase list
    pub expired_uids: Vec<i64>,
}

impl Default for SellItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            gold: 0,
            repurchase_item: Item::default(),
            repurchase_price: 0,
            sell_time: 0,
            expired_uids: Vec::new(),
        }
    }
}

impl SellItemAck {
    pub const OPCODE: u32 = 2070;
    pub const CLIENT_NAME: &'static str = "eEGS_SELL_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i64(self.gold);
        self.repurchase_item.encode(w);
        w.write_i32(self.repurchase_price);
        w.write_i64(self.sell_time);
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.expired_uids.len() as u32);
        for item in &self.expired_uids {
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.gold = r.read_i64()?;
        out.repurchase_item = Item::decode(r)?;
        out.repurchase_price = r.read_i32()?;
        out.sell_time = r.read_i64()?;
        out.expired_uids = r.read_tagged_set(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SellItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2071: `eEGS_REPURCHASE_ITEM_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct RepurchaseItemReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for RepurchaseItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl RepurchaseItemReq {
    pub const OPCODE: u32 = 2071;
    pub const CLIENT_NAME: &'static str = "eEGS_REPURCHASE_ITEM_REQ";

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

impl crate::Message for RepurchaseItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2072: `eEGS_REPURCHASE_ITEM_ACK`.
/// On_eEGS_REPURCHASE_ITEM_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct RepurchaseItemAck {
    pub result: i32,
    // nRepurchaseItemUID removed from Repurchase list
    pub item_uid: i64,
    // A client routine: restored item(s)
    pub items: Vec<Item>,
    // player gold after paying repurchase_price (+0x70)
    pub gold: i64,
}

impl Default for RepurchaseItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            item_uid: 0,
            items: Vec::new(),
            gold: 0,
        }
    }
}

impl RepurchaseItemAck {
    pub const OPCODE: u32 = 2072;
    pub const CLIENT_NAME: &'static str = "eEGS_REPURCHASE_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.item_uid);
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
        if out.result != 0 { return Ok(out); }
        out.item_uid = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RepurchaseItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2086: `eEGS_BUY_LIFE_WATER_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct BuyLifeWaterReq {
    pub header: u32,
    // bLifeWater
    pub flag: bool,
}

impl Default for BuyLifeWaterReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            flag: true,
        }
    }
}

impl BuyLifeWaterReq {
    pub const OPCODE: u32 = 2086;
    pub const CLIENT_NAME: &'static str = "eEGS_BUY_LIFE_WATER_REQ";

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
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.flag = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BuyLifeWaterReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2087: `eEGS_BUY_LIFE_WATER_ACK`.
/// On_eEGS_BUY_LIFE_WATER_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct BuyLifeWaterAck {
    pub result: i32,
    pub flag: bool,
    pub remain_currency: i64,
}

impl Default for BuyLifeWaterAck {
    fn default() -> Self {
        Self {
            result: 0,
            flag: true,
            remain_currency: 0,
        }
    }
}

impl BuyLifeWaterAck {
    pub const OPCODE: u32 = 2087;
    pub const CLIENT_NAME: &'static str = "eEGS_BUY_LIFE_WATER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_bool(self.flag);
        w.write_i64(self.remain_currency);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.flag = r.read_bool()?;
        out.remain_currency = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BuyLifeWaterAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5069: `eERC_REQUEST_TRADE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestTradeReq {
    pub header: u32,
    pub target_uid: i64,
}

impl Default for RequestTradeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_uid: 0,
        }
    }
}

impl RequestTradeReq {
    pub const OPCODE: u32 = 5069;
    pub const CLIENT_NAME: &'static str = "eERC_REQUEST_TRADE_REQ";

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

impl crate::Message for RequestTradeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5070: `eERC_REQUEST_TRADE_ACK`.
/// Handler (assert: nRequestCharUID >> strRequestCharNick >> ucLevel >> ucJob).
#[derive(Debug, Clone, PartialEq)]
pub struct RequestTradeAck {
    pub result: i32,
    // nRequestCharUID
    pub target_uid: i64,
    // strRequestCharNick
    pub target_name: String,
    // ucLevel
    pub level: u8,
    // ucJob
    pub job: u8,
}

impl Default for RequestTradeAck {
    fn default() -> Self {
        Self {
            result: 0,
            target_uid: 0,
            target_name: String::new(),
            level: 0,
            job: 0,
        }
    }
}

impl RequestTradeAck {
    pub const OPCODE: u32 = 5070;
    pub const CLIENT_NAME: &'static str = "eERC_REQUEST_TRADE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.target_uid);
        w.write_wstring(&self.target_name);
        w.write_u8(self.level);
        w.write_u8(self.job);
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
        out.target_uid = r.read_i64()?;
        out.target_name = r.read_wstring()?;
        out.level = r.read_u8()?;
        out.job = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RequestTradeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5071: `eERC_ACCEPT_REQUEST_TRADE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct AcceptRequestTradeReq {
    pub header: u32,
    pub source_uid: i64,
}

impl Default for AcceptRequestTradeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            source_uid: 0,
        }
    }
}

impl AcceptRequestTradeReq {
    pub const OPCODE: u32 = 5071;
    pub const CLIENT_NAME: &'static str = "eERC_ACCEPT_REQUEST_TRADE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.source_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.source_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AcceptRequestTradeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5072: `eERC_ACCEPT_REQUEST_TRADE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct AcceptRequestTradeAck {
    pub result: i32,
    pub source_uid: i64,
    pub target_uid: i64,
}

impl Default for AcceptRequestTradeAck {
    fn default() -> Self {
        Self {
            result: 0,
            source_uid: 0,
            target_uid: 0,
        }
    }
}

impl AcceptRequestTradeAck {
    pub const OPCODE: u32 = 5072;
    pub const CLIENT_NAME: &'static str = "eERC_ACCEPT_REQUEST_TRADE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.source_uid);
        w.write_i64(self.target_uid);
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
        out.source_uid = r.read_i64()?;
        out.target_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AcceptRequestTradeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5073: `eERC_CANCEL_TRADE_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct CancelTradeReq {
}

impl Default for CancelTradeReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl CancelTradeReq {
    pub const OPCODE: u32 = 5073;
    pub const CLIENT_NAME: &'static str = "eERC_CANCEL_TRADE_REQ";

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

impl crate::Message for CancelTradeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5074: `eERC_CANCEL_TRADE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct CancelTradeAck {
    pub result: i32,
    pub items: Vec<Item>,
    pub cur_ar: i64,
}

impl Default for CancelTradeAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            cur_ar: 0,
        }
    }
}

impl CancelTradeAck {
    pub const OPCODE: u32 = 5074;
    pub const CLIENT_NAME: &'static str = "eERC_CANCEL_TRADE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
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
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.cur_ar = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CancelTradeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5075: `eERC_INSERT_TRADE_ITEM_REQ`.
/// Sender: A client routine uid, a client routine (2 bytes; the earlier decoder read 4).
#[derive(Debug, Clone, PartialEq)]
pub struct InsertTradeItemReq {
    pub header: u32,
    pub item_uid: i64,
    pub slot: u16,
}

impl Default for InsertTradeItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            slot: 0,
        }
    }
}

impl InsertTradeItemReq {
    pub const OPCODE: u32 = 5075;
    pub const CLIENT_NAME: &'static str = "eERC_INSERT_TRADE_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_u16(self.slot);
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
        out.slot = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for InsertTradeItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5076: `eERC_INSERT_TRADE_ITEM_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct InsertTradeItemAck {
    pub result: i32,
    pub items: Vec<Item>,
}

impl Default for InsertTradeItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl InsertTradeItemAck {
    pub const OPCODE: u32 = 5076;
    pub const CLIENT_NAME: &'static str = "eERC_INSERT_TRADE_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for InsertTradeItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5077: `eERC_DELETE_TRADE_ITEM_REQ`.
/// Sender: ItemUID and the return bag selected.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteTradeItemReq {
    pub header: u32,
    pub item_uid: i64,
    pub destination_bag_id: i64,
}

impl Default for DeleteTradeItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            destination_bag_id: 0,
        }
    }
}

impl DeleteTradeItemReq {
    pub const OPCODE: u32 = 5077;
    pub const CLIENT_NAME: &'static str = "eERC_DELETE_TRADE_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i64(self.destination_bag_id);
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
        out.destination_bag_id = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DeleteTradeItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5078: `eERC_DELETE_TRADE_ITEM_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteTradeItemAck {
    pub result: i32,
    pub items: Vec<Item>,
}

impl Default for DeleteTradeItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl DeleteTradeItemAck {
    pub const OPCODE: u32 = 5078;
    pub const CLIENT_NAME: &'static str = "eERC_DELETE_TRADE_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DeleteTradeItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5079: `eERC_UPDATE_TRADE_AR_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateTradeArReq {
    pub header: u32,
    pub gold: i64,
}

impl Default for UpdateTradeArReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            gold: 0,
        }
    }
}

impl UpdateTradeArReq {
    pub const OPCODE: u32 = 5079;
    pub const CLIENT_NAME: &'static str = "eERC_UPDATE_TRADE_AR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.gold);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UpdateTradeArReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5080: `eERC_UPDATE_TRADE_AR_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateTradeArAck {
    pub result: i32,
    pub gold: i64,
    pub char_uid: i64,
}

impl Default for UpdateTradeArAck {
    fn default() -> Self {
        Self {
            result: 0,
            gold: 0,
            char_uid: 0,
        }
    }
}

impl UpdateTradeArAck {
    pub const OPCODE: u32 = 5080;
    pub const CLIENT_NAME: &'static str = "eERC_UPDATE_TRADE_AR_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.gold);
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
        out.gold = r.read_i64()?;
        out.char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UpdateTradeArAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5081: `eERC_ACCEPT_TRADE_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct AcceptTradeReq {
}

impl Default for AcceptTradeReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl AcceptTradeReq {
    pub const OPCODE: u32 = 5081;
    pub const CLIENT_NAME: &'static str = "eERC_ACCEPT_TRADE_REQ";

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

impl crate::Message for AcceptTradeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5082: `eERC_ACCEPT_TRADE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct AcceptTradeAck {
    pub result: i32,
    pub char_uid: i64,
    pub both_locked: bool,
    pub finally_accept_uid: i64,
}

impl Default for AcceptTradeAck {
    fn default() -> Self {
        Self {
            result: 0,
            char_uid: 0,
            both_locked: false,
            finally_accept_uid: 0,
        }
    }
}

impl AcceptTradeAck {
    pub const OPCODE: u32 = 5082;
    pub const CLIENT_NAME: &'static str = "eERC_ACCEPT_TRADE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.char_uid);
        w.write_bool(self.both_locked);
        if self.both_locked {
            w.write_i64(self.finally_accept_uid);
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
        out.char_uid = r.read_i64()?;
        out.both_locked = r.read_bool()?;
        if out.both_locked {
            out.finally_accept_uid = r.read_i64()?;
        }
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AcceptTradeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5083: `eERC_FINALLY_ACCEPT_TRADE_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct FinallyAcceptTradeReq {
}

impl Default for FinallyAcceptTradeReq {
    fn default() -> Self {
        Self {
        }
    }
}

impl FinallyAcceptTradeReq {
    pub const OPCODE: u32 = 5083;
    pub const CLIENT_NAME: &'static str = "eERC_FINALLY_ACCEPT_TRADE_REQ";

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

impl crate::Message for FinallyAcceptTradeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5084: `eERC_FINALLY_ACCEPT_TRADE_ACK`.
#[derive(Debug, Clone, PartialEq)]
pub struct FinallyAcceptTradeAck {
    pub result: i32,
}

impl Default for FinallyAcceptTradeAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl FinallyAcceptTradeAck {
    pub const OPCODE: u32 = 5084;
    pub const CLIENT_NAME: &'static str = "eERC_FINALLY_ACCEPT_TRADE_ACK";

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

impl crate::Message for FinallyAcceptTradeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2228: `eEGS_DEPOT_SAVE_AR_REQ`.
/// Sender: depot_uid (selected depot char UID), gold (AR amount).
#[derive(Debug, Clone, PartialEq)]
pub struct DepotSaveArReq {
    pub header: u32,
    pub depot_uid: i64,
    pub gold: i64,
}

impl Default for DepotSaveArReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            depot_uid: 0,
            gold: 0,
        }
    }
}

impl DepotSaveArReq {
    pub const OPCODE: u32 = 2228;
    pub const CLIENT_NAME: &'static str = "eEGS_DEPOT_SAVE_AR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.depot_uid);
        w.write_i64(self.gold);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.depot_uid = r.read_i64()?;
        out.gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DepotSaveArReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2229: `eEGS_DEPOT_SAVE_AR_ACK`.
/// Handler. Assert a client routine: mapCurDepotAr >> nCurAr.
#[derive(Debug, Clone, PartialEq)]
pub struct DepotSaveArAck {
    pub result: i32,
    // mapCurDepotAr: depot_uid -> stored AR
    pub depot_ar: std::collections::BTreeMap<i64, i64>,
    // nCurAr: remaining player AR (+0x70)
    pub new_gold: i64,
}

impl Default for DepotSaveArAck {
    fn default() -> Self {
        Self {
            result: 0,
            depot_ar: std::collections::BTreeMap::new(),
            new_gold: 0,
        }
    }
}

impl DepotSaveArAck {
    pub const OPCODE: u32 = 2229;
    pub const CLIENT_NAME: &'static str = "eEGS_DEPOT_SAVE_AR_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.depot_ar.len() as u32);
        for (k, v) in &self.depot_ar {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_i64(*v);
        }
        w.write_i64(self.new_gold);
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
        out.depot_ar = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_i64()?))?;
        out.new_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DepotSaveArAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2230: `eEGS_DEPOT_LOAD_AR_REQ`.
/// Sender: depot_uid (selected depot char UID), gold (AR amount).
#[derive(Debug, Clone, PartialEq)]
pub struct DepotLoadArReq {
    pub header: u32,
    pub depot_uid: i64,
    pub gold: i64,
}

impl Default for DepotLoadArReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            depot_uid: 0,
            gold: 0,
        }
    }
}

impl DepotLoadArReq {
    pub const OPCODE: u32 = 2230;
    pub const CLIENT_NAME: &'static str = "eEGS_DEPOT_LOAD_AR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.depot_uid);
        w.write_i64(self.gold);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.depot_uid = r.read_i64()?;
        out.gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DepotLoadArReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2231: `eEGS_DEPOT_LOAD_AR_ACK`.
/// Handler. Assert a client routine: mapCurDepotAr >> nCurAr.
#[derive(Debug, Clone, PartialEq)]
pub struct DepotLoadArAck {
    pub result: i32,
    // mapCurDepotAr: depot_uid -> stored AR
    pub depot_ar: std::collections::BTreeMap<i64, i64>,
    // nCurAr: updated player AR (+0x70)
    pub new_gold: i64,
}

impl Default for DepotLoadArAck {
    fn default() -> Self {
        Self {
            result: 0,
            depot_ar: std::collections::BTreeMap::new(),
            new_gold: 0,
        }
    }
}

impl DepotLoadArAck {
    pub const OPCODE: u32 = 2231;
    pub const CLIENT_NAME: &'static str = "eEGS_DEPOT_LOAD_AR_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.depot_ar.len() as u32);
        for (k, v) in &self.depot_ar {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_i64(*v);
        }
        w.write_i64(self.new_gold);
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
        out.depot_ar = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_i64()?))?;
        out.new_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DepotLoadArAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2712: `eEGS_BILLING_STEAM_INIT_BUY_ITEM_NOT`.
/// Sender Lua_BuyItem a client routine: SteamID (ISteamUser vf08), vector of ProductID
/// (writer; DictCash:LoadProductList in item_cash.lua).
/// Live: ffffff7f 0100000001001001 10 81 20010000 (product 288).
#[derive(Debug, Clone, PartialEq)]
pub struct SteamInitBuyItemNot {
    pub header: u32,
    pub steam_id: u64,
    pub product_ids: Vec<u32>,
}

impl Default for SteamInitBuyItemNot {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            steam_id: 0,
            product_ids: Vec::new(),
        }
    }
}

impl SteamInitBuyItemNot {
    pub const OPCODE: u32 = 2712;
    pub const CLIENT_NAME: &'static str = "eEGS_BILLING_STEAM_INIT_BUY_ITEM_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u64(self.steam_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.product_ids.len() as u32);
        for item in &self.product_ids {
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
        let hdr = r.read_u32()?;
        if hdr != REQUEST_HEADER { return Err(WireError::InvalidHeader(hdr)); }
        out.header = hdr;
        out.steam_id = r.read_u64()?;
        out.product_ids = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SteamInitBuyItemNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2714: `eEGS_BILLING_STEAM_FINALIZE_BUY_ITEM_ACK`.
/// JAppPageCashshop vf20 -> a client routine
/// (assert: jEvt.Read >> vecCashItemOut >> bFailExist >> bAuthorized).
#[derive(Debug, Clone, PartialEq)]
pub struct SteamFinalizeBuyItemAck {
    pub result: u32,
    // vecCashItemOut: the whole Premium inventory (ProductIDs), replaces inventory +0x38
    pub cash_items: Vec<u32>,
    // bFailExist: selects the result message text
    pub fail_exist: bool,
    // bAuthorized: refreshes inventory/cash views and shows the purchase message
    pub authorized: bool,
}

impl Default for SteamFinalizeBuyItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            cash_items: Vec::new(),
            fail_exist: false,
            authorized: true,
        }
    }
}

impl SteamFinalizeBuyItemAck {
    pub const OPCODE: u32 = 2714;
    pub const CLIENT_NAME: &'static str = "eEGS_BILLING_STEAM_FINALIZE_BUY_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.cash_items.len() as u32);
        for item in &self.cash_items {
            w.write_u32(*item);
        }
        w.write_bool(self.fail_exist);
        w.write_bool(self.authorized);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_u32()?;
        out.cash_items = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.fail_exist = r.read_bool()?;
        out.authorized = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SteamFinalizeBuyItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2392: `eEGS_BILLING_GET_ITEMLIST_REQ`.
/// eEGS_BILLING_GET_ITEMLIST_REQ. No sender found in this build (no push of
/// 0x958); the body is not recovered and is ignored.
#[derive(Debug, Clone, PartialEq)]
pub struct BillingGetItemListReq {
    pub header: u32,
}

impl Default for BillingGetItemListReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl BillingGetItemListReq {
    pub const OPCODE: u32 = 2392;
    pub const CLIENT_NAME: &'static str = "eEGS_BILLING_GET_ITEMLIST_REQ";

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

impl crate::Message for BillingGetItemListReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2393: `eEGS_BILLING_GET_ITEMLIST_ACK`.
/// JAppPageGameMenuInventory::OneEGS_BILLING_GET_ITEMLIST_ACK a client routine
/// (assert: jEvt.Read >> vecCashItemOut) -> a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct BillingGetItemListAck {
    pub result: u32,
    // vecCashItemOut: Premium inventory ProductIDs
    pub cash_items: Vec<u32>,
}

impl Default for BillingGetItemListAck {
    fn default() -> Self {
        Self {
            result: 0,
            cash_items: Vec::new(),
        }
    }
}

impl BillingGetItemListAck {
    pub const OPCODE: u32 = 2393;
    pub const CLIENT_NAME: &'static str = "eEGS_BILLING_GET_ITEMLIST_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.cash_items.len() as u32);
        for item in &self.cash_items {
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
        out.cash_items = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BillingGetItemListAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2394: `eEGS_BILLING_USE_ITEM_REQ`.
/// JAppPageGameMenuInventory::UnlockCashItemOK a client routine (assert a client routine:
/// SendPacket( eEGS_BILLING_USE_ITEM_REQ ).Add() << m_nUnlockCashID, writer
/// A client routine = 4 bytes). UnlockCashItem a client routine sets m_nUnlockCashID
/// (+0xE4) from the clicked Premium cell's "ProductID" attribute and asks
/// UI_2420 (one-way move) or, +0x68 >= 1, UI_QA_180.
#[derive(Debug, Clone, PartialEq)]
pub struct BillingUseItemReq {
    pub header: u32,
    pub product_id: u32,
}

impl Default for BillingUseItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            product_id: 0,
        }
    }
}

impl BillingUseItemReq {
    pub const OPCODE: u32 = 2394;
    pub const CLIENT_NAME: &'static str = "eEGS_BILLING_USE_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.product_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.product_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BillingUseItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2395: `eEGS_BILLING_USE_ITEM_ACK`.
/// JAppPageGameMenuInventory::OneEGS_BILLING_USE_ITEM_ACK a client routine (assert
/// A client routine: jEvt.Read >> vecCashItemOut >> vecItemOut). A non-zero result
/// shows its error text and reads nothing else.
#[derive(Debug, Clone, PartialEq)]
pub struct BillingUseItemAck {
    pub result: u32,
    // vecCashItemOut: the remaining Premium inventory
    pub cash_items: Vec<u32>,
    // vecItemOut: inserted with a client routine (0xE4 bytes each)
    pub items: Vec<Item>,
}

impl Default for BillingUseItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            cash_items: Vec::new(),
            items: Vec::new(),
        }
    }
}

impl BillingUseItemAck {
    pub const OPCODE: u32 = 2395;
    pub const CLIENT_NAME: &'static str = "eEGS_BILLING_USE_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.cash_items.len() as u32);
        for item in &self.cash_items {
            w.write_u32(*item);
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
        out.cash_items = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BillingUseItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2243: `eEGS_DEPOT_SHARE_EXPIRE_TIME_GET_ACK`.
/// Handler (assert: mapShareTime, map<i64, i64> reader).
#[derive(Debug, Clone, PartialEq)]
pub struct DepotShareExpireTimeGetAck {
    pub result: u32,
    pub share_times: std::collections::BTreeMap<i64, i64>,
}

impl Default for DepotShareExpireTimeGetAck {
    fn default() -> Self {
        Self {
            result: 0,
            share_times: std::collections::BTreeMap::new(),
        }
    }
}

impl DepotShareExpireTimeGetAck {
    pub const OPCODE: u32 = 2243;
    pub const CLIENT_NAME: &'static str = "eEGS_DEPOT_SHARE_EXPIRE_TIME_GET_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.share_times.len() as u32);
        for (k, v) in &self.share_times {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_i64(*v);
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
        out.share_times = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DepotShareExpireTimeGetAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2400: `eEGS_DEPOT_SHARE_EXPIRE_TIME_ADD_NOT`.
/// Handler (assert: tCurShareDepotExpireTime >> sAddDay >> mapShareExpireTime).
#[derive(Debug, Clone, PartialEq)]
pub struct DepotShareExpireTimeAddNot {
    pub cur_expire_time: i64,
    pub add_day: i16,
    pub share_expire_times: std::collections::BTreeMap<i64, i64>,
}

impl Default for DepotShareExpireTimeAddNot {
    fn default() -> Self {
        Self {
            cur_expire_time: 0,
            add_day: 0,
            share_expire_times: std::collections::BTreeMap::new(),
        }
    }
}

impl DepotShareExpireTimeAddNot {
    pub const OPCODE: u32 = 2400;
    pub const CLIENT_NAME: &'static str = "eEGS_DEPOT_SHARE_EXPIRE_TIME_ADD_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.cur_expire_time);
        w.write_i16(self.add_day);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.share_expire_times.len() as u32);
        for (k, v) in &self.share_expire_times {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_i64(*v);
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.cur_expire_time = r.read_i64()?;
        out.add_day = r.read_i16()?;
        out.share_expire_times = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DepotShareExpireTimeAddNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2401: `eEGS_DEPOT_SIZE_INCREASE_NOT`.
/// Handler (assert: ucCurDBAddDepotCount).
#[derive(Debug, Clone, PartialEq)]
pub struct DepotSizeIncreaseNot {
    pub result: u32,
    pub cur_db_add_depot_count: u8,
}

impl Default for DepotSizeIncreaseNot {
    fn default() -> Self {
        Self {
            result: 0,
            cur_db_add_depot_count: 0,
        }
    }
}

impl DepotSizeIncreaseNot {
    pub const OPCODE: u32 = 2401;
    pub const CLIENT_NAME: &'static str = "eEGS_DEPOT_SIZE_INCREASE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u8(self.cur_db_add_depot_count);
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
        out.cur_db_add_depot_count = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DepotSizeIncreaseNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Struct (writer) / the reader: up to 5 u8 style slots + 2 i32.
#[derive(Debug, Clone, PartialEq)]
pub struct BeautyShopInfo {
    pub style_slots: Vec<u8>,
    pub style_param1: i32,
    pub style_param2: i32,
}

impl Default for BeautyShopInfo {
    fn default() -> Self {
        Self {
            style_slots: Vec::new(),
            style_param1: 0,
            style_param2: 0,
        }
    }
}

impl BeautyShopInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_varuint(self.style_slots.len() as u32);
        for item in &self.style_slots {
            w.write_u8(*item);
        }
        w.write_i32(self.style_param1);
        w.write_i32(self.style_param2);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.style_slots = r.read_vector(|r| Ok(r.read_u8()?))?;
        out.style_param1 = r.read_i32()?;
        out.style_param2 = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2416: `eEGS_BEAUTYSHOP_CARE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct BeautyShopCareReq {
    pub header: u32,
    pub info: BeautyShopInfo,
}

impl Default for BeautyShopCareReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            info: BeautyShopInfo::default(),
        }
    }
}

impl BeautyShopCareReq {
    pub const OPCODE: u32 = 2416;
    pub const CLIENT_NAME: &'static str = "eEGS_BEAUTYSHOP_CARE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        self.info.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.info = BeautyShopInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BeautyShopCareReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2417: `eEGS_BEAUTYSHOP_CARE_ACK`.
/// Handler (assert: jBeautyshop >> nCurAr >> vecItemOut).
#[derive(Debug, Clone, PartialEq)]
pub struct BeautyShopCareAck {
    pub result: i32,
    pub info: BeautyShopInfo,
    pub cur_ar: i64,
    pub items: Vec<Item>,
}

impl Default for BeautyShopCareAck {
    fn default() -> Self {
        Self {
            result: 0,
            info: BeautyShopInfo::default(),
            cur_ar: 0,
            items: Vec::new(),
        }
    }
}

impl BeautyShopCareAck {
    pub const OPCODE: u32 = 2417;
    pub const CLIENT_NAME: &'static str = "eEGS_BEAUTYSHOP_CARE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        self.info.encode(w);
        w.write_i64(self.cur_ar);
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
        out.info = BeautyShopInfo::decode(r)?;
        out.cur_ar = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BeautyShopCareAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2590: `eEGS_SELL_ITEM_ALL_REQ`.
/// Sender writes no fields.
#[derive(Debug, Clone, PartialEq)]
pub struct SellItemAllReq {
    pub header: u32,
}

impl Default for SellItemAllReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl SellItemAllReq {
    pub const OPCODE: u32 = 2590;
    pub const CLIENT_NAME: &'static str = "eEGS_SELL_ITEM_ALL_REQ";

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

impl crate::Message for SellItemAllReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2591: `eEGS_SELL_ITEM_ALL_ACK`.
/// Handler (assert: vecItemOut >> nCurAr >> vecReItem >> setDelItem).
#[derive(Debug, Clone, PartialEq)]
pub struct SellItemAllAck {
    pub result: i32,
    pub items: Vec<Item>,
    pub cur_ar: i64,
    // vecReItem
    pub repurchase: Vec<RepurchaseItem>,
    // setDelItem
    pub deleted_item_uids: Vec<i64>,
}

impl Default for SellItemAllAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            cur_ar: 0,
            repurchase: Vec::new(),
            deleted_item_uids: Vec::new(),
        }
    }
}

impl SellItemAllAck {
    pub const OPCODE: u32 = 2591;
    pub const CLIENT_NAME: &'static str = "eEGS_SELL_ITEM_ALL_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i64(self.cur_ar);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.repurchase.len() as u32);
        for item in &self.repurchase {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.deleted_item_uids.len() as u32);
        for item in &self.deleted_item_uids {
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.cur_ar = r.read_i64()?;
        out.repurchase = r.read_tagged_vector(|r| Ok(RepurchaseItem::decode(r)?))?;
        out.deleted_item_uids = r.read_tagged_set(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SellItemAllAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Reader: six 16-bit fields. The jNetChar constructor
/// and the 2711 global reset default them to 2010-01-01 00:00:00.
#[derive(Debug, Clone, PartialEq)]
pub struct DateTime6 {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
}

impl Default for DateTime6 {
    fn default() -> Self {
        Self {
            year: 2010,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
        }
    }
}

impl DateTime6 {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u16(self.year);
        w.write_u16(self.month);
        w.write_u16(self.day);
        w.write_u16(self.hour);
        w.write_u16(self.minute);
        w.write_u16(self.second);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.year = r.read_u16()?;
        out.month = r.read_u16()?;
        out.day = r.read_u16()?;
        out.hour = r.read_u16()?;
        out.minute = r.read_u16()?;
        out.second = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Reader: start, end, grade (0x1C bytes). 2711 stores it in the
/// global; jNetChar (5004/5035 members) carries it at +0x217.
#[derive(Debug, Clone, PartialEq)]
pub struct VipServiceInfo {
    pub start_time: DateTime6,
    pub end_time: DateTime6,
    // 0 = no VIP service
    pub vip_grade: i32,
}

impl Default for VipServiceInfo {
    fn default() -> Self {
        Self {
            start_time: DateTime6::default(),
            end_time: DateTime6::default(),
            vip_grade: 0,
        }
    }
}

impl VipServiceInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        self.start_time.encode(w);
        self.end_time.encode(w);
        w.write_i32(self.vip_grade);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.start_time = DateTime6::decode(r)?;
        out.end_time = DateTime6::decode(r)?;
        out.vip_grade = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2711: `eEGS_VIP_SERVICE_INFO_NOT`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct VipServiceInfoNot {
    pub info: VipServiceInfo,
}

impl Default for VipServiceInfoNot {
    fn default() -> Self {
        Self {
            info: VipServiceInfo::default(),
        }
    }
}

impl VipServiceInfoNot {
    pub const OPCODE: u32 = 2711;
    pub const CLIENT_NAME: &'static str = "eEGS_VIP_SERVICE_INFO_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        self.info.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.info = VipServiceInfo::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for VipServiceInfoNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2721: `eEGS_STEAM_BUY_PACKAGE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct SteamBuyPackageReq {
    pub header: u32,
    pub package_id: u32,
}

impl Default for SteamBuyPackageReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            package_id: 0,
        }
    }
}

impl SteamBuyPackageReq {
    pub const OPCODE: u32 = 2721;
    pub const CLIENT_NAME: &'static str = "eEGS_STEAM_BUY_PACKAGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.package_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.package_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SteamBuyPackageReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2722: `eEGS_STEAM_BUY_PACKAGE_ACK`.
/// Reply to 2721.
#[derive(Debug, Clone, PartialEq)]
pub struct SteamBuyPackageAck {
    pub result: u32,
}

impl Default for SteamBuyPackageAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl SteamBuyPackageAck {
    pub const OPCODE: u32 = 2722;
    pub const CLIENT_NAME: &'static str = "eEGS_STEAM_BUY_PACKAGE_ACK";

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

impl crate::Message for SteamBuyPackageAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5085: `eERC_CANCEL_ACCEPT_TRADE_NOT`.
/// Handler (assert: nCharUID).
#[derive(Debug, Clone, PartialEq)]
pub struct CancelAcceptTradeNot {
    pub char_uid: i64,
}

impl Default for CancelAcceptTradeNot {
    fn default() -> Self {
        Self {
            char_uid: 0,
        }
    }
}

impl CancelAcceptTradeNot {
    pub const OPCODE: u32 = 5085;
    pub const CLIENT_NAME: &'static str = "eERC_CANCEL_ACCEPT_TRADE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.char_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CancelAcceptTradeNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 6010: `eERT_TRADE_RESULT_NOT`.
/// Handler (assert: vecItem >> nCurAr).
#[derive(Debug, Clone, PartialEq)]
pub struct TradeResultNot {
    pub result: i32,
    pub items: Vec<Item>,
    pub cur_ar: i64,
}

impl Default for TradeResultNot {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            cur_ar: 0,
        }
    }
}

impl TradeResultNot {
    pub const OPCODE: u32 = 6010;
    pub const CLIENT_NAME: &'static str = "eERT_TRADE_RESULT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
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
        out.result = r.read_i32()?;
        if out.result != 0 { return Ok(out); }
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.cur_ar = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for TradeResultNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2386: `eEGS_ROULETTE_ROLL_DICE_REQ`.
/// Roll roulette dice request.
#[derive(Debug, Clone, PartialEq)]
pub struct RouletteRollDiceReq {
    pub header: u32,
    pub count: i32,
}

impl Default for RouletteRollDiceReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            count: 1,
        }
    }
}

impl RouletteRollDiceReq {
    pub const OPCODE: u32 = 2386;
    pub const CLIENT_NAME: &'static str = "eEGS_ROULETTE_ROLL_DICE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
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
        out.count = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RouletteRollDiceReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2387: `eEGS_ROULETTE_ROLL_DICE_ACK`.
/// Handler (implicit struct 0x1E + struct reader).
/// reward_id = jhash(roulette.lua entry ID, e.g. "moneyreward6" / "itemreward12").
#[derive(Debug, Clone, PartialEq)]
pub struct RouletteRollDiceAck {
    pub result: u32,
    pub reward_id: u32,
    // 0 = AR share of jackpot, 1 = item
    pub reward_type: i32,
    // AR share (0.01..0.99) when reward_type == 0
    pub reward_rate: f32,
    // updated jackpot pool
    pub jackpot_ar: i64,
    // reward count / extra param
    pub reward_count: i32,
    // AR won when reward_type == 0
    pub reward_ar: i64,
    // A client routine: item IDs when reward_type == 1
    pub reward_items: Vec<String>,
    // broadcast/jackpot notice flag
    pub notify: bool,
    // updated player AR / timestamp
    pub cur_ar: i64,
}

impl Default for RouletteRollDiceAck {
    fn default() -> Self {
        Self {
            result: 0,
            reward_id: 0,
            reward_type: 0,
            reward_rate: 0.0,
            jackpot_ar: 0,
            reward_count: 0,
            reward_ar: 0,
            reward_items: Vec::new(),
            notify: false,
            cur_ar: 0,
        }
    }
}

impl RouletteRollDiceAck {
    pub const OPCODE: u32 = 2387;
    pub const CLIENT_NAME: &'static str = "eEGS_ROULETTE_ROLL_DICE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        w.write_u32(self.reward_id);
        w.write_i32(self.reward_type);
        w.write_f32(self.reward_rate);
        w.write_i64(self.jackpot_ar);
        w.write_i32(self.reward_count);
        w.write_i64(self.reward_ar);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.reward_items.len() as u32);
        for item in &self.reward_items {
            w.write_wstring(&item);
        }
        w.write_bool(self.notify);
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
        out.reward_id = r.read_u32()?;
        out.reward_type = r.read_i32()?;
        out.reward_rate = r.read_f32()?;
        out.jackpot_ar = r.read_i64()?;
        out.reward_count = r.read_i32()?;
        out.reward_ar = r.read_i64()?;
        out.reward_items = r.read_tagged_vector(|r| Ok(r.read_wstring()?))?;
        out.notify = r.read_bool()?;
        out.cur_ar = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RouletteRollDiceAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2388: `eEGS_ROULETTE_NOTICE_REQ`.
/// Roulette notice request.
#[derive(Debug, Clone, PartialEq)]
pub struct RouletteNoticeReq {
    pub header: u32,
}

impl Default for RouletteNoticeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
        }
    }
}

impl RouletteNoticeReq {
    pub const OPCODE: u32 = 2388;
    pub const CLIENT_NAME: &'static str = "eEGS_ROULETTE_NOTICE_REQ";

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

impl crate::Message for RouletteNoticeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2389: `eEGS_ROULETTE_POINT_INSERT_NOT`.
/// Handler (assert: jRouletteCharInfo,: 4 raw bytes f32 -> player+0x328).
#[derive(Debug, Clone, PartialEq)]
pub struct RoulettePointInsertNot {
    pub roulette_points: f32,
}

impl Default for RoulettePointInsertNot {
    fn default() -> Self {
        Self {
            roulette_points: 0.0,
        }
    }
}

impl RoulettePointInsertNot {
    pub const OPCODE: u32 = 2389;
    pub const CLIENT_NAME: &'static str = "eEGS_ROULETTE_POINT_INSERT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_f32(self.roulette_points);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.roulette_points = r.read_f32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RoulettePointInsertNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2463: `eEGS_DEPOT_SLOT_EXTEND_EXPIRE_NOT`.
/// Handler (assert: nCharUID >> sDepotIndex).
#[derive(Debug, Clone, PartialEq)]
pub struct DepotSlotExtendExpireNot {
    pub char_uid: i64,
    pub depot_index: i16,
}

impl Default for DepotSlotExtendExpireNot {
    fn default() -> Self {
        Self {
            char_uid: 0,
            depot_index: 0,
        }
    }
}

impl DepotSlotExtendExpireNot {
    pub const OPCODE: u32 = 2463;
    pub const CLIENT_NAME: &'static str = "eEGS_DEPOT_SLOT_EXTEND_EXPIRE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.char_uid);
        w.write_i16(self.depot_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.char_uid = r.read_i64()?;
        out.depot_index = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DepotSlotExtendExpireNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2530: `eEGS_STORAGE_SHARE_REQ`.
/// Share storage request.
#[derive(Debug, Clone, PartialEq)]
pub struct StorageShareReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for StorageShareReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl StorageShareReq {
    pub const OPCODE: u32 = 2530;
    pub const CLIENT_NAME: &'static str = "eEGS_STORAGE_SHARE_REQ";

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

impl crate::Message for StorageShareReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2531: `eEGS_STORAGE_SHARE_ACK`.
/// Handler (assert: vecItem).
#[derive(Debug, Clone, PartialEq)]
pub struct StorageShareAck {
    pub result: u32,
    pub items: Vec<Item>,
}

impl Default for StorageShareAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl StorageShareAck {
    pub const OPCODE: u32 = 2531;
    pub const CLIENT_NAME: &'static str = "eEGS_STORAGE_SHARE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for StorageShareAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2622: `eEGS_CASH_PAINT_EXPIRE_NOT`.
/// Handler (empty body).
#[derive(Debug, Clone, PartialEq)]
pub struct CashPaintExpireNot {
}

impl Default for CashPaintExpireNot {
    fn default() -> Self {
        Self {
        }
    }
}

impl CashPaintExpireNot {
    pub const OPCODE: u32 = 2622;
    pub const CLIENT_NAME: &'static str = "eEGS_CASH_PAINT_EXPIRE_NOT";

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

impl crate::Message for CashPaintExpireNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2623: `eEGS_CASH_PAINT_ACTIVE_NOT`.
/// Handler (assert: nExtendTime >> sAddDay >> nItemID).
#[derive(Debug, Clone, PartialEq)]
pub struct CashPaintActiveNot {
    pub extend_time: i64,
    pub add_day: i16,
    pub item_id: i32,
}

impl Default for CashPaintActiveNot {
    fn default() -> Self {
        Self {
            extend_time: 0,
            add_day: 0,
            item_id: 0,
        }
    }
}

impl CashPaintActiveNot {
    pub const OPCODE: u32 = 2623;
    pub const CLIENT_NAME: &'static str = "eEGS_CASH_PAINT_ACTIVE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.extend_time);
        w.write_i16(self.add_day);
        w.write_i32(self.item_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.extend_time = r.read_i64()?;
        out.add_day = r.read_i16()?;
        out.item_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CashPaintActiveNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

