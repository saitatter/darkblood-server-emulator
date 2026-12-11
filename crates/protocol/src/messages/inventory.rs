// SPDX-License-Identifier: AGPL-3.0-only
// DO NOT EDIT — generated from schemas/inventory.jsch by darkblood-codegen.
#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]
//! Dark Blood protocol wire messages - Inventory domain.

use crate::jser::{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError};
use crate::messages::skills::LearnedSkill;
use crate::messages::skills::QuickSlot;
use crate::types::Bag;
use crate::types::Item;

/// Dropped item (0x1A bytes, ctor, reader). The element
/// reader checks tag 0x1E without a byte. The client places the drop
/// at the source monster (5064 header id), so no position is sent.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemDropEntry {
    // +0
    pub drop_uid: u32,
    // +4 item code (jhash)
    pub item_id: u32,
    // +8 (ctor 0; passed to item name formatter)
    pub quality: u16,
    // +10 (ctor 0xFFFF; passed to as the amount)
    pub count: u16,
    // +0xE (checked by for loot rights)
    pub owner_uids: Vec<i64>,
}

impl Default for ItemDropEntry {
    fn default() -> Self {
        Self {
            drop_uid: 0,
            item_id: 0,
            quality: 0,
            count: 1,
            owner_uids: Vec::new(),
        }
    }
}

impl ItemDropEntry {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.drop_uid);
        w.write_u32(self.item_id);
        w.write_u16(self.quality);
        w.write_u16(self.count);
        w.write_u8(crate::jser::TAG_SET);
        w.write_varuint(self.owner_uids.len() as u32);
        for item in &self.owner_uids {
            w.write_i64(*item);
        }
        w.write_u16(0xFFFF);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.drop_uid = r.read_u32()?;
        out.item_id = r.read_u32()?;
        out.quality = r.read_u16()?;
        out.count = r.read_u16()?;
        out.owner_uids = r.read_tagged_set(|r| Ok(r.read_i64()?))?;
        let _ = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 5064: `eERC_DROP_ITEM_NOT`.
/// JUserClient::On_eERC_DROP_ITEM_NOT a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct DropItemNot {
    // 5063 instance id of the monster
    pub source_id: u32,
    pub drops: Vec<ItemDropEntry>,
}

impl Default for DropItemNot {
    fn default() -> Self {
        Self {
            source_id: 0,
            drops: Vec::new(),
        }
    }
}

impl DropItemNot {
    pub const OPCODE: u32 = 5064;
    pub const CLIENT_NAME: &'static str = "eERC_DROP_ITEM_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.source_id);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.drops.len() as u32);
        for item in &self.drops {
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
        out.source_id = r.read_u32()?;
        out.drops = r.read_tagged_vector(|r| Ok(ItemDropEntry::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DropItemNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2026: `eEGS_OPEN_BAG_REQ`.
/// Sent: uid of the bag item being equipped.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenBagReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for OpenBagReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl OpenBagReq {
    pub const OPCODE: u32 = 2026;
    pub const CLIENT_NAME: &'static str = "eEGS_OPEN_BAG_REQ";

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
        let hdr = r.read_u32()?;
        if hdr != REQUEST_HEADER { return Err(WireError::InvalidHeader(hdr)); }
        out.header = hdr;
        out.item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for OpenBagReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2027: `eEGS_OPEN_BAG_ACK`.
/// Handler (dispatch): result (nonzero: error popup), then
/// the implicit bag struct read (as the 2007 bag vector). The client
/// inserts it with a client routine; A client routine then finds the cell whose item uid
/// equals the bag id, so the bag id is the bag item's uid.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenBagAck {
    pub result: u32,
    pub bag: Bag,
}

impl Default for OpenBagAck {
    fn default() -> Self {
        Self {
            result: 0,
            bag: Bag::default(),
        }
    }
}

impl OpenBagAck {
    pub const OPCODE: u32 = 2027;
    pub const CLIENT_NAME: &'static str = "eEGS_OPEN_BAG_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.result);
        if self.result != 0 { return; }
        self.bag.encode(w);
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
        out.bag = Bag::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for OpenBagAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2028: `eEGS_CLOSE_BAG_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct CloseBagReq {
    pub header: u32,
    pub bag_id: i64,
}

impl Default for CloseBagReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            bag_id: 0,
        }
    }
}

impl CloseBagReq {
    pub const OPCODE: u32 = 2028;
    pub const CLIENT_NAME: &'static str = "eEGS_CLOSE_BAG_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.bag_id);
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
        out.bag_id = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CloseBagReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2029: `eEGS_CLOSE_BAG_ACK`.
/// Handler (page dispatch): jInsertBagItem >> vecBagInfo.
#[derive(Debug, Clone, PartialEq)]
pub struct CloseBagAck {
    pub result: i32,
    pub bag_item: Item,
    pub bags: Vec<Bag>,
}

impl Default for CloseBagAck {
    fn default() -> Self {
        Self {
            result: 0,
            bag_item: Item::default(),
            bags: Vec::new(),
        }
    }
}

impl CloseBagAck {
    pub const OPCODE: u32 = 2029;
    pub const CLIENT_NAME: &'static str = "eEGS_CLOSE_BAG_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        self.bag_item.encode(w);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.bags.len() as u32);
        for item in &self.bags {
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
        out.bag_item = Item::decode(r)?;
        out.bags = r.read_tagged_vector(|r| Ok(Bag::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for CloseBagAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2036: `eEGS_DRAG_ITEM_REQ`.
/// JUserClient::DragItemREQ. Captures carry no header.
#[derive(Debug, Clone, PartialEq)]
pub struct DragItemReq {
    pub item_uid: i64,
    pub to_container: i64,
    pub to_slot: i32,
}

impl Default for DragItemReq {
    fn default() -> Self {
        Self {
            item_uid: 0,
            to_container: 0,
            to_slot: 0,
        }
    }
}

impl DragItemReq {
    pub const OPCODE: u32 = 2036;
    pub const CLIENT_NAME: &'static str = "eEGS_DRAG_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.item_uid);
        w.write_i64(self.to_container);
        w.write_i32(self.to_slot);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.item_uid = r.read_i64()?;
        out.to_container = r.read_i64()?;
        out.to_slot = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DragItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2037: `eEGS_DRAG_ITEM_ACK`.
/// On_eEGS_DRAG_ITEM_ACK a client routine. Also sent unsolicited for inventory changes.
#[derive(Debug, Clone, PartialEq)]
pub struct DragItemAck {
    pub result: i32,
    pub items: Vec<Item>,
}

impl Default for DragItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl DragItemAck {
    pub const OPCODE: u32 = 2037;
    pub const CLIENT_NAME: &'static str = "eEGS_DRAG_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DragItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2038: `eEGS_USE_ITEM_REQ`.
/// Senders. Live (2026-11-17): ffffff7f, i64 uid, i32 count.
#[derive(Debug, Clone, PartialEq)]
pub struct UseItemReq {
    pub header: u32,
    pub item_uid: i64,
    pub use_count: i32,
}

impl Default for UseItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            use_count: 1,
        }
    }
}

impl UseItemReq {
    pub const OPCODE: u32 = 2038;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i32(self.use_count);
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
        out.item_uid = r.read_i64()?;
        out.use_count = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2039: `eEGS_USE_ITEM_ACK`.
/// On_opcode_2039 a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct UseItemAck {
    pub result: i32,
    // vecItem
    pub items: Vec<Item>,
    // nItemID
    pub item_id: u32,
    // nUseCount
    pub use_count: i32,
}

impl Default for UseItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            item_id: 0,
            use_count: 1,
        }
    }
}

impl UseItemAck {
    pub const OPCODE: u32 = 2039;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_u32(self.item_id);
        w.write_i32(self.use_count);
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
        out.item_id = r.read_u32()?;
        out.use_count = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// 10-byte dye choice of the 2210 request. Live skin dye: part 0, effect -1,
/// color 0xFF945A4C (ARGB); Premium weapon dye: part 1, effect 0x1ADCF3FC.
/// part is the coloring page's selected part (page +0x22C), effect its optional
/// effect hash (page +0x228, -1 = none; ItemTip "Optional effects also apply").
/// The stored block (DyeBlock: item +0x0C, hair, skin) swaps effect and colour.
#[derive(Debug, Clone, PartialEq)]
pub struct DyeInfo {
    pub part: u16,
    pub effect: i32,
    pub color: u32,
}

impl Default for DyeInfo {
    fn default() -> Self {
        Self {
            part: 0,
            effect: -1,
            color: 0,
        }
    }
}

impl DyeInfo {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u16(self.part);
        w.write_i32(self.effect);
        w.write_u32(self.color);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.part = r.read_u16()?;
        out.effect = r.read_i32()?;
        out.color = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// 10-byte stored dye block: part, ARGB colour at +2, effect
/// at +6. AdjustDyeingToMesh colours hair (+0x4C), skin (+0x56) and
/// item parts from +2 (alpha 0 = undyed); the coloring page reads
/// +6 of an already dyed part.
#[derive(Debug, Clone, PartialEq)]
pub struct DyeBlock {
    pub part: u16,
    pub color: u32,
    pub effect: u32,
}

impl Default for DyeBlock {
    fn default() -> Self {
        Self {
            part: 0,
            color: 0,
            effect: 0xFFFFFFFF,
        }
    }
}

impl DyeBlock {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u16(self.part);
        w.write_u32(self.color);
        w.write_u32(self.effect);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.part = r.read_u16()?;
        out.color = r.read_u32()?;
        out.effect = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2210: `eEGS_USE_DYEING_ITEM_REQ`.
/// Sent from JAppPageColoring::DecideColor. Captures
/// carry no header. Live: 2800000000000000 ffffffffffffffff 0000 ffffffff 4c5a94ff 00.
#[derive(Debug, Clone, PartialEq)]
pub struct UseDyeingItemReq {
    // nDyeingItemUID
    pub dye_uid: i64,
    // nTargetItemUID (-1 for skin)
    pub target_uid: i64,
    pub dye: DyeInfo,
    // meaning not recovered
    pub flag: bool,
}

impl Default for UseDyeingItemReq {
    fn default() -> Self {
        Self {
            dye_uid: 0,
            target_uid: -1,
            dye: DyeInfo::default(),
            flag: false,
        }
    }
}

impl UseDyeingItemReq {
    pub const OPCODE: u32 = 2210;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_DYEING_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.dye_uid);
        w.write_i64(self.target_uid);
        self.dye.encode(w);
        w.write_bool(self.flag);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.dye_uid = r.read_i64()?;
        out.target_uid = r.read_i64()?;
        out.dye = DyeInfo::decode(r)?;
        out.flag = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseDyeingItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2211: `eEGS_USE_DYEING_ITEM_ACK`.
/// Coloring page dispatch a client routine. Without this reply the client
/// waits on 2211 and then drops the connection.
#[derive(Debug, Clone, PartialEq)]
pub struct UseDyeingItemAck {
    pub result: i32,
    // A client routine copies it onto hair (2) / skin (3)
    pub dye: DyeBlock,
    // A client routine
    pub items: Vec<Item>,
}

impl Default for UseDyeingItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            dye: DyeBlock::default(),
            items: Vec::new(),
        }
    }
}

impl UseDyeingItemAck {
    pub const OPCODE: u32 = 2211;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_DYEING_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        self.dye.encode(w);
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
        out.dye = DyeBlock::decode(r)?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseDyeingItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2044: `eEGS_ASSIGN_QUICKSLOT_REQ`.
/// Sender. Live: ffffff7f 01 01 9a010000 ffff..ff. Reading from offset 0
/// (without the header) stored type/slot 255.
#[derive(Debug, Clone, PartialEq)]
pub struct AssignQuickslotReq {
    pub header: u32,
    // ucType
    pub slot_type: u8,
    // ucSlotNum
    pub slot_num: u8,
    // nRefID
    pub ref_id: i32,
    // nRefUID
    pub ref_uid: i64,
}

impl Default for AssignQuickslotReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            slot_type: 0,
            slot_num: 0,
            ref_id: 0,
            ref_uid: 0,
        }
    }
}

impl AssignQuickslotReq {
    pub const OPCODE: u32 = 2044;
    pub const CLIENT_NAME: &'static str = "eEGS_ASSIGN_QUICKSLOT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(self.slot_type);
        w.write_u8(self.slot_num);
        w.write_i32(self.ref_id);
        w.write_i64(self.ref_uid);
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
        out.slot_type = r.read_u8()?;
        out.slot_num = r.read_u8()?;
        out.ref_id = r.read_i32()?;
        out.ref_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AssignQuickslotReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2045: `eEGS_ASSIGN_QUICKSLOT_ACK`.
/// On_eEGS_ASSIGN_QUICKSLOT_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct AssignQuickslotAck {
    pub result: i32,
    pub slot_type: u8,
    pub slot_num: u8,
    pub ref_id: i32,
    pub ref_uid: i64,
}

impl Default for AssignQuickslotAck {
    fn default() -> Self {
        Self {
            result: 0,
            slot_type: 0,
            slot_num: 0,
            ref_id: 0,
            ref_uid: 0,
        }
    }
}

impl AssignQuickslotAck {
    pub const OPCODE: u32 = 2045;
    pub const CLIENT_NAME: &'static str = "eEGS_ASSIGN_QUICKSLOT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u8(self.slot_type);
        w.write_u8(self.slot_num);
        w.write_i32(self.ref_id);
        w.write_i64(self.ref_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.slot_type = r.read_u8()?;
        out.slot_num = r.read_u8()?;
        out.ref_id = r.read_i32()?;
        out.ref_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AssignQuickslotAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2042: `eEGS_EQUIP_ITEM_REQ`.
/// Live (right-click equip, 2026-11-17): ffffff7f, i64 uid, i32 slot (-1 = pick by item).
#[derive(Debug, Clone, PartialEq)]
pub struct EquipItemReq {
    pub header: u32,
    pub item_uid: i64,
    pub equip_slot: i32,
}

impl Default for EquipItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            equip_slot: 0,
        }
    }
}

impl EquipItemReq {
    pub const OPCODE: u32 = 2042;
    pub const CLIENT_NAME: &'static str = "eEGS_EQUIP_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i32(self.equip_slot);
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
        out.item_uid = r.read_i64()?;
        out.equip_slot = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for EquipItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2043: `eEGS_EQUIP_ITEM_ACK`.
/// On_eEGS_EQUIP_ITEM_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct EquipItemAck {
    pub result: i32,
    pub items: Vec<Item>,
}

impl Default for EquipItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl EquipItemAck {
    pub const OPCODE: u32 = 2043;
    pub const CLIENT_NAME: &'static str = "eEGS_EQUIP_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for EquipItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2040: `eEGS_DELETE_ITEM_REQ`.
/// Sender: A client routine uid, a client routine amount.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteItemReq {
    pub header: u32,
    // nItemUID
    pub item_uid: i64,
    // nAmount
    pub amount: i32,
}

impl Default for DeleteItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            amount: 0,
        }
    }
}

impl DeleteItemReq {
    pub const OPCODE: u32 = 2040;
    pub const CLIENT_NAME: &'static str = "eEGS_DELETE_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i32(self.amount);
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
        out.item_uid = r.read_i64()?;
        out.amount = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DeleteItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2041: `eEGS_DELETE_ITEM_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteItemAck {
    pub result: i32,
    // nDeletedItemUID
    pub item_uid: i64,
    // nDelAmount
    pub del_amount: i32,
}

impl Default for DeleteItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            item_uid: 0,
            del_amount: 0,
        }
    }
}

impl DeleteItemAck {
    pub const OPCODE: u32 = 2041;
    pub const CLIENT_NAME: &'static str = "eEGS_DELETE_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.item_uid);
        w.write_i32(self.del_amount);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.item_uid = r.read_i64()?;
        out.del_amount = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DeleteItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2030: `eEGS_SWITCH_BAG_REQ`.
/// Sender: two a client routine values.
#[derive(Debug, Clone, PartialEq)]
pub struct SwitchBagReq {
    pub header: u32,
    // sIndexFrom
    pub from_index: u16,
    // sIndexTo
    pub to_index: u16,
}

impl Default for SwitchBagReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            from_index: 0,
            to_index: 0,
        }
    }
}

impl SwitchBagReq {
    pub const OPCODE: u32 = 2030;
    pub const CLIENT_NAME: &'static str = "eEGS_SWITCH_BAG_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u16(self.from_index);
        w.write_u16(self.to_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.from_index = r.read_u16()?;
        out.to_index = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SwitchBagReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2031: `eEGS_SWITCH_BAG_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct SwitchBagAck {
    pub result: i32,
    pub from_index: u16,
    pub to_index: u16,
}

impl Default for SwitchBagAck {
    fn default() -> Self {
        Self {
            result: 0,
            from_index: 0,
            to_index: 0,
        }
    }
}

impl SwitchBagAck {
    pub const OPCODE: u32 = 2031;
    pub const CLIENT_NAME: &'static str = "eEGS_SWITCH_BAG_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u16(self.from_index);
        w.write_u16(self.to_index);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.from_index = r.read_u16()?;
        out.to_index = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SwitchBagAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2046: `eEGS_SWITCH_QUCIKSLOT_REQ`.
/// Sender. Live: ffffff7f 01 02 02. Reading from offset 0 decoded
/// 255/255/255 and the dragged quickslots vanished.
#[derive(Debug, Clone, PartialEq)]
pub struct SwitchQuickslotReq {
    pub header: u32,
    // ucType
    pub slot_type: u8,
    // ucSlotNumFrom
    pub from_slot: u8,
    // ucSlotNumTo
    pub to_slot: u8,
}

impl Default for SwitchQuickslotReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            slot_type: 0,
            from_slot: 0,
            to_slot: 0,
        }
    }
}

impl SwitchQuickslotReq {
    pub const OPCODE: u32 = 2046;
    pub const CLIENT_NAME: &'static str = "eEGS_SWITCH_QUCIKSLOT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(self.slot_type);
        w.write_u8(self.from_slot);
        w.write_u8(self.to_slot);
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
        out.slot_type = r.read_u8()?;
        out.from_slot = r.read_u8()?;
        out.to_slot = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SwitchQuickslotReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2047: `eEGS_SWITCH_QUCIKSLOT_ACK`.
/// On_eEGS_SWITCH_QUCIKSLOT_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct SwitchQuickslotAck {
    pub result: i32,
    pub slot_type: u8,
    pub from_slot: u8,
    pub to_slot: u8,
}

impl Default for SwitchQuickslotAck {
    fn default() -> Self {
        Self {
            result: 0,
            slot_type: 0,
            from_slot: 0,
            to_slot: 0,
        }
    }
}

impl SwitchQuickslotAck {
    pub const OPCODE: u32 = 2047;
    pub const CLIENT_NAME: &'static str = "eEGS_SWITCH_QUCIKSLOT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u8(self.slot_type);
        w.write_u8(self.from_slot);
        w.write_u8(self.to_slot);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.slot_type = r.read_u8()?;
        out.from_slot = r.read_u8()?;
        out.to_slot = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for SwitchQuickslotAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2048: `eEGS_CHANGE_BAG_PROPERTY_REQ`.
/// Sender: A client routine uid, a client routine property.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeBagPropertyReq {
    pub header: u32,
    // nBagUID
    pub bag_uid: i64,
    // ucProperty
    pub property: u8,
}

impl Default for ChangeBagPropertyReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            bag_uid: 0,
            property: 0,
        }
    }
}

impl ChangeBagPropertyReq {
    pub const OPCODE: u32 = 2048;
    pub const CLIENT_NAME: &'static str = "eEGS_CHANGE_BAG_PROPERTY_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.bag_uid);
        w.write_u8(self.property);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.bag_uid = r.read_i64()?;
        out.property = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeBagPropertyReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2049: `eEGS_CHANGE_BAG_PROPERTY_ACK`.
/// On_eEGS_CHANGE_BAG_PROPERTY_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeBagPropertyAck {
    pub result: i32,
    pub bag_uid: i64,
    pub property: u8,
}

impl Default for ChangeBagPropertyAck {
    fn default() -> Self {
        Self {
            result: 0,
            bag_uid: 0,
            property: 0,
        }
    }
}

impl ChangeBagPropertyAck {
    pub const OPCODE: u32 = 2049;
    pub const CLIENT_NAME: &'static str = "eEGS_CHANGE_BAG_PROPERTY_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.bag_uid);
        w.write_u8(self.property);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.bag_uid = r.read_i64()?;
        out.property = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeBagPropertyAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2032: `eEGS_CHANGE_BAG_NAME_REQ`.
/// No sender recovered; the name keeps the earlier raw UTF-16 form.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeBagNameReq {
    pub header: u32,
    pub bag_uid: i64,
    pub name: String,
}

impl Default for ChangeBagNameReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            bag_uid: 0,
            name: String::new(),
        }
    }
}

impl ChangeBagNameReq {
    pub const OPCODE: u32 = 2032;
    pub const CLIENT_NAME: &'static str = "eEGS_CHANGE_BAG_NAME_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.bag_uid);
        w.write_wrest(&self.name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.bag_uid = r.read_i64()?;
        out.name = r.read_wrest()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeBagNameReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2033: `eEGS_CHANGE_BAG_NAME_ACK`.
/// On_eEGS_CHANGE_BAG_NAME_ACK a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeBagNameAck {
    pub result: i32,
    pub bag_uid: i64,
    // null-terminated UTF-16 as sent so far; reader not checked
    pub name: String,
}

impl Default for ChangeBagNameAck {
    fn default() -> Self {
        Self {
            result: 0,
            bag_uid: 0,
            name: String::new(),
        }
    }
}

impl ChangeBagNameAck {
    pub const OPCODE: u32 = 2033;
    pub const CLIENT_NAME: &'static str = "eEGS_CHANGE_BAG_NAME_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.bag_uid);
        w.write_wstring_z(&self.name);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.bag_uid = r.read_i64()?;
        out.name = r.read_wstring_z()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ChangeBagNameAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2145: `eEGS_DURABILITY_REPAIR_REQ`.
/// Sender writes map<i64,f32> (item_uid -> current/target durability).
#[derive(Debug, Clone, PartialEq)]
pub struct DurabilityRepairReq {
    pub header: u32,
    pub repair_items: std::collections::BTreeMap<i64, f32>,
}

impl Default for DurabilityRepairReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            repair_items: std::collections::BTreeMap::new(),
        }
    }
}

impl DurabilityRepairReq {
    pub const OPCODE: u32 = 2145;
    pub const CLIENT_NAME: &'static str = "eEGS_DURABILITY_REPAIR_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.repair_items.len() as u32);
        for (k, v) in &self.repair_items {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_f32(*v);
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
        out.repair_items = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_f32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DurabilityRepairReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2146: `eEGS_DURABILITY_REPAIR_ACK`.
/// On_eEGS_DURABILITY_REPAIR_ACK a client routine: mapRepairItem >> nCurAr.
/// Map reader reads (i64 item_uid, f32 durability).
#[derive(Debug, Clone, PartialEq)]
pub struct DurabilityRepairAck {
    pub result: i32,
    pub repaired_items: std::collections::BTreeMap<i64, f32>,
    pub remain_gold: i64,
}

impl Default for DurabilityRepairAck {
    fn default() -> Self {
        Self {
            result: 0,
            repaired_items: std::collections::BTreeMap::new(),
            remain_gold: 0,
        }
    }
}

impl DurabilityRepairAck {
    pub const OPCODE: u32 = 2146;
    pub const CLIENT_NAME: &'static str = "eEGS_DURABILITY_REPAIR_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.repaired_items.len() as u32);
        for (k, v) in &self.repaired_items {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_f32(*v);
        }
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
        out.repaired_items = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_f32()?))?;
        out.remain_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DurabilityRepairAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2154: `eEGS_DURABILITY_REPAIR_BY_ITEM_REQ`.
/// Sender writes map<i64,f32> + i64 repair_item_uid.
#[derive(Debug, Clone, PartialEq)]
pub struct DurabilityRepairByItemReq {
    pub header: u32,
    pub repair_items: std::collections::BTreeMap<i64, f32>,
    pub repair_item_uid: i64,
}

impl Default for DurabilityRepairByItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            repair_items: std::collections::BTreeMap::new(),
            repair_item_uid: 0,
        }
    }
}

impl DurabilityRepairByItemReq {
    pub const OPCODE: u32 = 2154;
    pub const CLIENT_NAME: &'static str = "eEGS_DURABILITY_REPAIR_BY_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.repair_items.len() as u32);
        for (k, v) in &self.repair_items {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_f32(*v);
        }
        w.write_i64(self.repair_item_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.repair_items = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_f32()?))?;
        out.repair_item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DurabilityRepairByItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2115: `eEGS_ITEM_UPGRADE_REQ`.
/// Sender: three a client routine values.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemUpgradeReq {
    pub header: u32,
    // nTargetItemUID
    pub target_uid: i64,
    // nCatalystItemUID
    pub catalyst_uid: i64,
    // nProtectItemUID
    pub protect_uid: i64,
}

impl Default for ItemUpgradeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_uid: 0,
            catalyst_uid: 0,
            protect_uid: 0,
        }
    }
}

impl ItemUpgradeReq {
    pub const OPCODE: u32 = 2115;
    pub const CLIENT_NAME: &'static str = "eEGS_ITEM_UPGRADE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.target_uid);
        w.write_i64(self.catalyst_uid);
        w.write_i64(self.protect_uid);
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
        out.catalyst_uid = r.read_i64()?;
        out.protect_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ItemUpgradeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2116: `eEGS_ITEM_UPGRADE_ACK`.
/// On_eEGS_ITEM_UPGRADE_ACK a client routine. A nonzero result ends the flow without
/// inventory structs.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemUpgradeAck {
    pub result: i32,
}

impl Default for ItemUpgradeAck {
    fn default() -> Self {
        Self {
            result: 1,
        }
    }
}

impl ItemUpgradeAck {
    pub const OPCODE: u32 = 2116;
    pub const CLIENT_NAME: &'static str = "eEGS_ITEM_UPGRADE_ACK";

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

impl crate::Message for ItemUpgradeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2143: `eEGS_DURABILITY_CHANGE_REQ`.
/// Sender writes map<i64,f32> (item_uid -> new durability).
/// Live captures have both prefixed (0x7FFFFFFF) and bare forms.
#[derive(Debug, Clone, PartialEq)]
pub struct DurabilityChangeReq {
    pub header: u32,
    pub durabilities: std::collections::BTreeMap<i64, f32>,
}

impl Default for DurabilityChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            durabilities: std::collections::BTreeMap::new(),
        }
    }
}

impl DurabilityChangeReq {
    pub const OPCODE: u32 = 2143;
    pub const CLIENT_NAME: &'static str = "eEGS_DURABILITY_CHANGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.durabilities.len() as u32);
        for (k, v) in &self.durabilities {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_i64(*k);
            w.write_f32(*v);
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
        out.durabilities = r.read_tagged_map(|r| Ok(r.read_i64()?), |r| Ok(r.read_f32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DurabilityChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2144: `eEGS_DURABILITY_CHANGE_ACK`.
/// On_eEGS_DURABILITY_CHANGE_ACK a client routine: vecChangeItem (vector<i64>).
#[derive(Debug, Clone, PartialEq)]
pub struct DurabilityChangeAck {
    pub result: i32,
    pub changed_item_uids: Vec<i64>,
}

impl Default for DurabilityChangeAck {
    fn default() -> Self {
        Self {
            result: 0,
            changed_item_uids: Vec::new(),
        }
    }
}

impl DurabilityChangeAck {
    pub const OPCODE: u32 = 2144;
    pub const CLIENT_NAME: &'static str = "eEGS_DURABILITY_CHANGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.changed_item_uids.len() as u32);
        for item in &self.changed_item_uids {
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
        out.changed_item_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DurabilityChangeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2254: `eEGS_MAGICENCHANT_ENCHANT_REQ`.
/// Sender writes two a client routine values (the earlier decoder read three).
#[derive(Debug, Clone, PartialEq)]
pub struct MagicEnchantEnchantReq {
    pub header: u32,
    pub item_uid: i64,
    pub catalyst_uid: i64,
}

impl Default for MagicEnchantEnchantReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            catalyst_uid: 0,
        }
    }
}

impl MagicEnchantEnchantReq {
    pub const OPCODE: u32 = 2254;
    pub const CLIENT_NAME: &'static str = "eEGS_MAGICENCHANT_ENCHANT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i64(self.catalyst_uid);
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
        out.catalyst_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MagicEnchantEnchantReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2255: `eEGS_MAGICENCHANT_ENCHANT_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct MagicEnchantEnchantAck {
    pub result: i32,
    pub items: Vec<Item>,
    pub gold: i64,
}

impl Default for MagicEnchantEnchantAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            gold: 0,
        }
    }
}

impl MagicEnchantEnchantAck {
    pub const OPCODE: u32 = 2255;
    pub const CLIENT_NAME: &'static str = "eEGS_MAGICENCHANT_ENCHANT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MagicEnchantEnchantAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2256: `eEGS_MAGICENCHANT_ERASE_OPTION_REQ`.
/// Sender: item UID and nEnchantID from the removal dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct MagicEnchantEraseOptionReq {
    pub header: u32,
    pub item_uid: i64,
    pub enchant_id: i32,
}

impl Default for MagicEnchantEraseOptionReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            enchant_id: 0,
        }
    }
}

impl MagicEnchantEraseOptionReq {
    pub const OPCODE: u32 = 2256;
    pub const CLIENT_NAME: &'static str = "eEGS_MAGICENCHANT_ERASE_OPTION_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i32(self.enchant_id);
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
        out.enchant_id = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MagicEnchantEraseOptionReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2257: `eEGS_MAGICENCHANT_ERASE_OPTION_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct MagicEnchantEraseOptionAck {
    pub result: i32,
    pub items: Vec<Item>,
    pub gold: i64,
}

impl Default for MagicEnchantEraseOptionAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            gold: 0,
        }
    }
}

impl MagicEnchantEraseOptionAck {
    pub const OPCODE: u32 = 2257;
    pub const CLIENT_NAME: &'static str = "eEGS_MAGICENCHANT_ERASE_OPTION_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MagicEnchantEraseOptionAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2258: `eEGS_MAGICENCHANT_EXPEND_SLOT_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct MagicEnchantExpendSlotReq {
    pub header: u32,
    pub item_uid: i64,
    pub stone_uid: i64,
}

impl Default for MagicEnchantExpendSlotReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            stone_uid: 0,
        }
    }
}

impl MagicEnchantExpendSlotReq {
    pub const OPCODE: u32 = 2258;
    pub const CLIENT_NAME: &'static str = "eEGS_MAGICENCHANT_EXPEND_SLOT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i64(self.stone_uid);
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
        out.stone_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MagicEnchantExpendSlotReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2259: `eEGS_MAGICENCHANT_EXPEND_SLOT_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct MagicEnchantExpendSlotAck {
    pub result: i32,
    pub items: Vec<Item>,
}

impl Default for MagicEnchantExpendSlotAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl MagicEnchantExpendSlotAck {
    pub const OPCODE: u32 = 2259;
    pub const CLIENT_NAME: &'static str = "eEGS_MAGICENCHANT_EXPEND_SLOT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MagicEnchantExpendSlotAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2284: `eEGS_RANDOM_ITEM_UPGRADE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct RandomItemUpgradeReq {
    pub header: u32,
    pub item_uid: i64,
    pub stone_uid: i64,
}

impl Default for RandomItemUpgradeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            stone_uid: 0,
        }
    }
}

impl RandomItemUpgradeReq {
    pub const OPCODE: u32 = 2284;
    pub const CLIENT_NAME: &'static str = "eEGS_RANDOM_ITEM_UPGRADE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i64(self.stone_uid);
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
        out.stone_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RandomItemUpgradeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2285: `eEGS_RANDOM_ITEM_UPGRADE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct RandomItemUpgradeAck {
    pub result: i32,
    pub items: Vec<Item>,
}

impl Default for RandomItemUpgradeAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl RandomItemUpgradeAck {
    pub const OPCODE: u32 = 2285;
    pub const CLIENT_NAME: &'static str = "eEGS_RANDOM_ITEM_UPGRADE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RandomItemUpgradeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2672: `eEGS_FIX_ITEM_UPGRADE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct FixItemUpgradeReq {
    pub header: u32,
    pub item_uid: i64,
    pub stone_uid: i64,
}

impl Default for FixItemUpgradeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            stone_uid: 0,
        }
    }
}

impl FixItemUpgradeReq {
    pub const OPCODE: u32 = 2672;
    pub const CLIENT_NAME: &'static str = "eEGS_FIX_ITEM_UPGRADE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i64(self.stone_uid);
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
        out.stone_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FixItemUpgradeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2673: `eEGS_FIX_ITEM_UPGRADE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct FixItemUpgradeAck {
    pub result: i32,
    pub items: Vec<Item>,
}

impl Default for FixItemUpgradeAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl FixItemUpgradeAck {
    pub const OPCODE: u32 = 2673;
    pub const CLIENT_NAME: &'static str = "eEGS_FIX_ITEM_UPGRADE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for FixItemUpgradeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5065: `eERC_PICK_UP_ITEM_REQ`.
/// JUserClient::PickUpItemREQ: drop uid
/// . Captures always carry the header.
#[derive(Debug, Clone, PartialEq)]
pub struct PickUpItemReq {
    pub header: u32,
    pub drop_uid: u32,
}

impl Default for PickUpItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            drop_uid: 0,
        }
    }
}

impl PickUpItemReq {
    pub const OPCODE: u32 = 5065;
    pub const CLIENT_NAME: &'static str = "eERC_PICK_UP_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_u32(self.drop_uid);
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
        out.drop_uid = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PickUpItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5066: `eERC_PICK_UP_ITEM_ACK`.
#[derive(Debug, Clone, PartialEq)]
pub struct PickUpItemAck {
    pub result: i32,
}

impl Default for PickUpItemAck {
    fn default() -> Self {
        Self {
            result: 0,
        }
    }
}

impl PickUpItemAck {
    pub const OPCODE: u32 = 5066;
    pub const CLIENT_NAME: &'static str = "eERC_PICK_UP_ITEM_ACK";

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

impl crate::Message for PickUpItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5068: `eERC_PICK_UP_ITEM_RESULT_ACK`.
/// Global handler: result, picker character UID (lookup),
/// then the drop struct. The handler removes the drop from
/// the floor and prints the pick-up message; inventory changes come
/// separately (unsolicited 2037).
#[derive(Debug, Clone, PartialEq)]
pub struct PickUpItemResultAck {
    pub result: i32,
    pub picker_uid: i64,
    pub drop: ItemDropEntry,
}

impl Default for PickUpItemResultAck {
    fn default() -> Self {
        Self {
            result: 0,
            picker_uid: 0,
            drop: ItemDropEntry { drop_uid: 0, item_id: 0xFFFFFFFF, count: 0, ..Default::default() },
        }
    }
}

impl PickUpItemResultAck {
    pub const OPCODE: u32 = 5068;
    pub const CLIENT_NAME: &'static str = "eERC_PICK_UP_ITEM_RESULT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.picker_uid);
        self.drop.encode(w);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.picker_uid = r.read_i64()?;
        out.drop = ItemDropEntry::decode(r)?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for PickUpItemResultAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 5114: `eERC_GET_DROP_AR_NOT`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct GetDropArNot {
    pub result: i32,
    pub gold: i32,
    pub drop_id: i32,
    pub picker_uid: i64,
}

impl Default for GetDropArNot {
    fn default() -> Self {
        Self {
            result: 0,
            gold: 0,
            drop_id: 0,
            picker_uid: 0,
        }
    }
}

impl GetDropArNot {
    pub const OPCODE: u32 = 5114;
    pub const CLIENT_NAME: &'static str = "eERC_GET_DROP_AR_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i32(self.gold);
        w.write_i32(self.drop_id);
        w.write_i64(self.picker_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.result = r.read_i32()?;
        out.gold = r.read_i32()?;
        out.drop_id = r.read_i32()?;
        out.picker_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for GetDropArNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2338: `eEGS_ITEM_SPIRIT_CHANGE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemSpiritChangeReq {
    pub header: u32,
    pub item_uid: i64,
    pub spirit_item_uid: i64,
}

impl Default for ItemSpiritChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            spirit_item_uid: 0,
        }
    }
}

impl ItemSpiritChangeReq {
    pub const OPCODE: u32 = 2338;
    pub const CLIENT_NAME: &'static str = "eEGS_ITEM_SPIRIT_CHANGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i64(self.spirit_item_uid);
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
        out.spirit_item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ItemSpiritChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2339: `eEGS_ITEM_SPIRIT_CHANGE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemSpiritChangeAck {
    pub result: i32,
    pub spirit_uid: i64,
    pub items: Vec<Item>,
}

impl Default for ItemSpiritChangeAck {
    fn default() -> Self {
        Self {
            result: 0,
            spirit_uid: 0,
            items: Vec::new(),
        }
    }
}

impl ItemSpiritChangeAck {
    pub const OPCODE: u32 = 2339;
    pub const CLIENT_NAME: &'static str = "eEGS_ITEM_SPIRIT_CHANGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        w.write_i64(self.spirit_uid);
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
        out.spirit_uid = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ItemSpiritChangeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2362: `eEGS_AVATAR_ZAM_INSERT_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarZamInsertReq {
    pub header: u32,
    pub avatar_item_uid: i64,
    pub zam_item_uid: i64,
}

impl Default for AvatarZamInsertReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            avatar_item_uid: 0,
            zam_item_uid: 0,
        }
    }
}

impl AvatarZamInsertReq {
    pub const OPCODE: u32 = 2362;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_ZAM_INSERT_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.avatar_item_uid);
        w.write_i64(self.zam_item_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.avatar_item_uid = r.read_i64()?;
        out.zam_item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AvatarZamInsertReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2363: `eEGS_AVATAR_ZAM_INSERT_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarZamInsertAck {
    pub result: i32,
    pub updated_items: Vec<Item>,
}

impl Default for AvatarZamInsertAck {
    fn default() -> Self {
        Self {
            result: 0,
            updated_items: Vec::new(),
        }
    }
}

impl AvatarZamInsertAck {
    pub const OPCODE: u32 = 2363;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_ZAM_INSERT_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.updated_items.len() as u32);
        for item in &self.updated_items {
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
        out.updated_items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AvatarZamInsertAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2364: `eEGS_AVATAR_ZAM_ERASE_REQ`.
/// Sender: nTargetItemUID << nZamItemID.
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarZamEraseReq {
    pub header: u32,
    pub avatar_item_uid: i64,
    pub zam_item_id: u32,
}

impl Default for AvatarZamEraseReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            avatar_item_uid: 0,
            zam_item_id: 0,
        }
    }
}

impl AvatarZamEraseReq {
    pub const OPCODE: u32 = 2364;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_ZAM_ERASE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.avatar_item_uid);
        w.write_u32(self.zam_item_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.avatar_item_uid = r.read_i64()?;
        out.zam_item_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AvatarZamEraseReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2365: `eEGS_AVATAR_ZAM_ERASE_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarZamEraseAck {
    pub result: i32,
    pub updated_items: Vec<Item>,
}

impl Default for AvatarZamEraseAck {
    fn default() -> Self {
        Self {
            result: 0,
            updated_items: Vec::new(),
        }
    }
}

impl AvatarZamEraseAck {
    pub const OPCODE: u32 = 2365;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_ZAM_ERASE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.updated_items.len() as u32);
        for item in &self.updated_items {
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
        out.updated_items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AvatarZamEraseAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2250: `eEGS_DIVIDE_ITEM_REQ`.
/// Sender writes its arguments in order: two a client routine (i64), a client routine
/// (i32), a client routine (i16). Inventory caller passes the source item UID,
/// the destination bag id, the free cell (-1 when none) and the
/// amount (16-bit, > 0 and below the stack). Live: 9, 3, 3, 1 = split 1 of item 9
/// into bag 3 cell 3.
#[derive(Debug, Clone, PartialEq)]
pub struct DivideItemReq {
    pub header: u32,
    pub source_item_uid: i64,
    // destination bag id
    pub dest_container: i64,
    // free cell picked by the client
    pub dest_slot: i32,
    // amount moved to the new stack
    pub count: i16,
}

impl Default for DivideItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            source_item_uid: 0,
            dest_container: 0,
            dest_slot: 0,
            count: 1,
        }
    }
}

impl DivideItemReq {
    pub const OPCODE: u32 = 2250;
    pub const CLIENT_NAME: &'static str = "eEGS_DIVIDE_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.source_item_uid);
        w.write_i64(self.dest_container);
        w.write_i32(self.dest_slot);
        w.write_i16(self.count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.source_item_uid = r.read_i64()?;
        out.dest_container = r.read_i64()?;
        out.dest_slot = r.read_i32()?;
        out.count = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DivideItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2251: `eEGS_DIVIDE_ITEM_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct DivideItemAck {
    pub result: i32,
    pub items: Vec<Item>,
}

impl Default for DivideItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl DivideItemAck {
    pub const OPCODE: u32 = 2251;
    pub const CLIENT_NAME: &'static str = "eEGS_DIVIDE_ITEM_ACK";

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

impl crate::Message for DivideItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// 12-byte element of 2092 vecItemAdd (ctor, reader,
/// consumer a client routine chat obtain notice).
#[derive(Debug, Clone, PartialEq)]
pub struct AddedItemNotice {
    // +0
    pub item_id: u32,
    // +4 passed
    pub quality: u16,
    // +6 passed
    pub count: u16,
}

impl Default for AddedItemNotice {
    fn default() -> Self {
        Self {
            item_id: 0,
            quality: 0,
            count: 1,
        }
    }
}

impl AddedItemNotice {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.item_id);
        w.write_u16(self.quality);
        w.write_u16(self.count);
        w.write_u32(0);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.item_id = r.read_u32()?;
        out.quality = r.read_u16()?;
        out.count = r.read_u16()?;
        let _ = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

/// Opcode 2092: `eEGS_INVENTORY_UPDATED_NOT`.
/// Handler: vecItemAdd >> vecItemInfo.
#[derive(Debug, Clone, PartialEq)]
pub struct InventoryUpdatedNot {
    pub added_notices: Vec<AddedItemNotice>,
    pub items: Vec<Item>,
}

impl Default for InventoryUpdatedNot {
    fn default() -> Self {
        Self {
            added_notices: Vec::new(),
            items: Vec::new(),
        }
    }
}

impl InventoryUpdatedNot {
    pub const OPCODE: u32 = 2092;
    pub const CLIENT_NAME: &'static str = "eEGS_INVENTORY_UPDATED_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.added_notices.len() as u32);
        for item in &self.added_notices {
            item.encode(w);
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
        out.added_notices = r.read_tagged_vector(|r| Ok(AddedItemNotice::decode(r)?))?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for InventoryUpdatedNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2321: `eEGS_ITEM_REMAIN_TIME_NOT`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemRemainTimeNot {
    pub item_uid: i64,
    pub remain_seconds: i64,
}

impl Default for ItemRemainTimeNot {
    fn default() -> Self {
        Self {
            item_uid: 0,
            remain_seconds: 0,
        }
    }
}

impl ItemRemainTimeNot {
    pub const OPCODE: u32 = 2321;
    pub const CLIENT_NAME: &'static str = "eEGS_ITEM_REMAIN_TIME_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.item_uid);
        w.write_i64(self.remain_seconds);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.item_uid = r.read_i64()?;
        out.remain_seconds = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ItemRemainTimeNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2322: `eEGS_ITEM_DELETE_NOT`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemDeleteNot {
    pub item_uid: i64,
}

impl Default for ItemDeleteNot {
    fn default() -> Self {
        Self {
            item_uid: 0,
        }
    }
}

impl ItemDeleteNot {
    pub const OPCODE: u32 = 2322;
    pub const CLIENT_NAME: &'static str = "eEGS_ITEM_DELETE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.item_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ItemDeleteNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2196: `eEGS_RANDOMBOX_RESULT_ITEM_NOT`.
/// Handler (assert: nItemID >> sAmount >> bSelect) -> a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct RandomboxResultItemNot {
    pub result: i32,
    pub item_code: i32,
    pub count: i16,
    // bSelect: True populates Page_RandomBox popup; False prints chat only
    pub is_jackpot: bool,
}

impl Default for RandomboxResultItemNot {
    fn default() -> Self {
        Self {
            result: 0,
            item_code: 0,
            count: 1,
            is_jackpot: false,
        }
    }
}

impl RandomboxResultItemNot {
    pub const OPCODE: u32 = 2196;
    pub const CLIENT_NAME: &'static str = "eEGS_RANDOMBOX_RESULT_ITEM_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.item_code);
        w.write_i16(self.count);
        w.write_bool(self.is_jackpot);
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
        out.item_code = r.read_i32()?;
        out.count = r.read_i16()?;
        out.is_jackpot = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RandomboxResultItemNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2461: `eEGS_DEPOT_SLOT_EXTEND_REQ`.
/// Sender (not in the xref table).
#[derive(Debug, Clone, PartialEq)]
pub struct DepotSlotExtendReq {
    pub header: u32,
    // nExtendItemUID
    pub item_uid: i64,
    // sSlotIndex
    pub slot_index: i16,
}

impl Default for DepotSlotExtendReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            slot_index: 0,
        }
    }
}

impl DepotSlotExtendReq {
    pub const OPCODE: u32 = 2461;
    pub const CLIENT_NAME: &'static str = "eEGS_DEPOT_SLOT_EXTEND_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_i16(self.slot_index);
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
        out.slot_index = r.read_i16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DepotSlotExtendReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2462: `eEGS_DEPOT_SLOT_EXTEND_ACK`.
/// Handler.
#[derive(Debug, Clone, PartialEq)]
pub struct DepotSlotExtendAck {
    pub result: i32,
    // sSlotIndex
    pub slot_index: i16,
    // tExtendExpireTime
    pub expire_time: i64,
    // A client routine
    pub items: Vec<Item>,
}

impl Default for DepotSlotExtendAck {
    fn default() -> Self {
        Self {
            result: 0,
            slot_index: 0,
            expire_time: 0,
            items: Vec::new(),
        }
    }
}

impl DepotSlotExtendAck {
    pub const OPCODE: u32 = 2462;
    pub const CLIENT_NAME: &'static str = "eEGS_DEPOT_SLOT_EXTEND_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i16(self.slot_index);
        w.write_i64(self.expire_time);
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
        out.slot_index = r.read_i16()?;
        out.expire_time = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DepotSlotExtendAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2147: `eEGS_SEAL_ITEM_REQ`.
/// Sender (JAppPageSealing).
#[derive(Debug, Clone, PartialEq)]
pub struct SealItemReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for SealItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl SealItemReq {
    pub const OPCODE: u32 = 2147;
    pub const CLIENT_NAME: &'static str = "eEGS_SEAL_ITEM_REQ";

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

impl crate::Message for SealItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2148: `eEGS_SEAL_ITEM_ACK`.
/// Handler (JAppPageSealing::OneEGS_SEAL_ITEM_ACK).
#[derive(Debug, Clone, PartialEq)]
pub struct SealItemAck {
    pub result: i32,
    // A client routine
    pub items: Vec<Item>,
}

impl Default for SealItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl SealItemAck {
    pub const OPCODE: u32 = 2148;
    pub const CLIENT_NAME: &'static str = "eEGS_SEAL_ITEM_ACK";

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

impl crate::Message for SealItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2287: `eEGS_NOT_ENOUGH_INVEN_SPACE_NOT`.
/// Handler: vecNotEnoughInven (vector<h32>).
#[derive(Debug, Clone, PartialEq)]
pub struct NotEnoughInvenSpaceNot {
    pub item_ids: Vec<u32>,
}

impl Default for NotEnoughInvenSpaceNot {
    fn default() -> Self {
        Self {
            item_ids: Vec::new(),
        }
    }
}

impl NotEnoughInvenSpaceNot {
    pub const OPCODE: u32 = 2287;
    pub const CLIENT_NAME: &'static str = "eEGS_NOT_ENOUGH_INVEN_SPACE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.item_ids.len() as u32);
        for item in &self.item_ids {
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
        out.item_ids = r.read_tagged_vector(|r| Ok(r.read_u32()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for NotEnoughInvenSpaceNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2408: `eEGS_AVATAR_ZAM_MERGE_REQ`.
/// Sender: three a client routine values.
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarZamMergeReq {
    pub header: u32,
    pub zam1_uid: i64,
    pub zam2_uid: i64,
    pub catalyst_uid: i64,
}

impl Default for AvatarZamMergeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            zam1_uid: 0,
            zam2_uid: 0,
            catalyst_uid: 0,
        }
    }
}

impl AvatarZamMergeReq {
    pub const OPCODE: u32 = 2408;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_ZAM_MERGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.zam1_uid);
        w.write_i64(self.zam2_uid);
        w.write_i64(self.catalyst_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.zam1_uid = r.read_i64()?;
        out.zam2_uid = r.read_i64()?;
        out.catalyst_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AvatarZamMergeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2409: `eEGS_AVATAR_ZAM_MERGE_ACK`.
/// Handler: vecItemOut >> nResultZamID.
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarZamMergeAck {
    pub result: i32,
    // A client routine
    pub items: Vec<Item>,
    pub result_zam_id: u32,
}

impl Default for AvatarZamMergeAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            result_zam_id: 0,
        }
    }
}

impl AvatarZamMergeAck {
    pub const OPCODE: u32 = 2409;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_ZAM_MERGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_u32(self.result_zam_id);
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
        out.result_zam_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AvatarZamMergeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2428: `eEGS_USE_SELECTED_SKILL_CHANGE_ITEM_REQ`.
/// Sender: A client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct UseSelectedSkillChangeItemReq {
    pub header: u32,
    pub item_uid: i64,
    pub skill_index: u16,
    pub skill_level: u8,
}

impl Default for UseSelectedSkillChangeItemReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
            skill_index: 0,
            skill_level: 0,
        }
    }
}

impl UseSelectedSkillChangeItemReq {
    pub const OPCODE: u32 = 2428;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_SELECTED_SKILL_CHANGE_ITEM_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.item_uid);
        w.write_u16(self.skill_index);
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
        out.item_uid = r.read_i64()?;
        out.skill_index = r.read_u16()?;
        out.skill_level = r.read_u8()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseSelectedSkillChangeItemReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2429: `eEGS_USE_SELECTED_SKILL_CHANGE_ITEM_ACK`.
/// Handler: nMarginAP >> mapLearnSkill >> vecItemOut >> vecQuickSlot.
#[derive(Debug, Clone, PartialEq)]
pub struct UseSelectedSkillChangeItemAck {
    pub result: i32,
    pub margin_ap: i32,
    pub learned_skills: std::collections::BTreeMap<u16, LearnedSkill>,
    // A client routine
    pub items: Vec<Item>,
    pub quickslots: Vec<QuickSlot>,
}

impl Default for UseSelectedSkillChangeItemAck {
    fn default() -> Self {
        Self {
            result: 0,
            margin_ap: 0,
            learned_skills: std::collections::BTreeMap::new(),
            items: Vec::new(),
            quickslots: Vec::new(),
        }
    }
}

impl UseSelectedSkillChangeItemAck {
    pub const OPCODE: u32 = 2429;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_SELECTED_SKILL_CHANGE_ITEM_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i32(self.margin_ap);
        w.write_u8(crate::jser::TAG_MAP);
        w.write_varuint(self.learned_skills.len() as u32);
        for (k, v) in &self.learned_skills {
            w.write_u8(crate::jser::TAG_PAIR);
            w.write_u16(*k);
            v.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.quickslots.len() as u32);
        for item in &self.quickslots {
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
        out.margin_ap = r.read_i32()?;
        out.learned_skills = r.read_tagged_map(|r| Ok(r.read_u16()?), |r| Ok(LearnedSkill::decode(r)?))?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.quickslots = r.read_tagged_vector(|r| Ok(QuickSlot::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseSelectedSkillChangeItemAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2432: `eEGS_AVATAR_MERGE_REQ`.
/// Sender (JAppPageAvatarMerge): three a client routine + a client routine.
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarMergeReq {
    pub header: u32,
    pub merge_item_uid: i64,
    pub avatar1_uid: i64,
    pub avatar2_uid: i64,
    pub merge_option: i32,
}

impl Default for AvatarMergeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            merge_item_uid: 0,
            avatar1_uid: 0,
            avatar2_uid: 0,
            merge_option: 0,
        }
    }
}

impl AvatarMergeReq {
    pub const OPCODE: u32 = 2432;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_MERGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.merge_item_uid);
        w.write_i64(self.avatar1_uid);
        w.write_i64(self.avatar2_uid);
        w.write_i32(self.merge_option);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.merge_item_uid = r.read_i64()?;
        out.avatar1_uid = r.read_i64()?;
        out.avatar2_uid = r.read_i64()?;
        out.merge_option = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AvatarMergeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2433: `eEGS_AVATAR_MERGE_ACK`.
/// Handler (JAppPageAvatarMerge::OneEGS_AVATAR_MERGE_ACK):
/// vecItemOut >> nResultAvatarUID >> vecZamID (vector<i64>).
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarMergeAck {
    pub result: i32,
    // A client routine
    pub items: Vec<Item>,
    pub result_avatar_uid: i64,
    pub zam_uids: Vec<i64>,
}

impl Default for AvatarMergeAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            result_avatar_uid: 0,
            zam_uids: Vec::new(),
        }
    }
}

impl AvatarMergeAck {
    pub const OPCODE: u32 = 2433;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_MERGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i64(self.result_avatar_uid);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.zam_uids.len() as u32);
        for item in &self.zam_uids {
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
        out.result_avatar_uid = r.read_i64()?;
        out.zam_uids = r.read_tagged_vector(|r| Ok(r.read_i64()?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AvatarMergeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2543: `eEGS_AVATAR_CHANGER_REQ`.
/// Sender (JAppPageAvatarChange): four a client routine values.
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarChangerReq {
    pub header: u32,
    pub changer_item_uid: i64,
    pub target_avatar_uid: i64,
    pub material_uid: i64,
    pub extra_uid: i64,
}

impl Default for AvatarChangerReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            changer_item_uid: 0,
            target_avatar_uid: 0,
            material_uid: 0,
            extra_uid: -1,
        }
    }
}

impl AvatarChangerReq {
    pub const OPCODE: u32 = 2543;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_CHANGER_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.changer_item_uid);
        w.write_i64(self.target_avatar_uid);
        w.write_i64(self.material_uid);
        w.write_i64(self.extra_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.changer_item_uid = r.read_i64()?;
        out.target_avatar_uid = r.read_i64()?;
        out.material_uid = r.read_i64()?;
        out.extra_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AvatarChangerReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2544: `eEGS_AVATAR_CHANGER_ACK`.
/// Handler (JAppPageAvatarChange::OneEGS_AVATAR_CHANGER_ACK):
/// vecItemOut >> nTargetItemUID >> nResultItemID.
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarChangerAck {
    pub result: i32,
    // A client routine
    pub items: Vec<Item>,
    pub target_item_uid: i64,
    pub result_item_id: u32,
}

impl Default for AvatarChangerAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            target_item_uid: 0,
            result_item_id: 0,
        }
    }
}

impl AvatarChangerAck {
    pub const OPCODE: u32 = 2544;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_CHANGER_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i64(self.target_item_uid);
        w.write_u32(self.result_item_id);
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
        out.target_item_uid = r.read_i64()?;
        out.result_item_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AvatarChangerAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2545: `eEGS_ITEM_DECOMPOSE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemDecomposeReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for ItemDecomposeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl ItemDecomposeReq {
    pub const OPCODE: u32 = 2545;
    pub const CLIENT_NAME: &'static str = "eEGS_ITEM_DECOMPOSE_REQ";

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

impl crate::Message for ItemDecomposeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2546: `eEGS_ITEM_DECOMPOSE_ACK`.
/// Handler (OneEGS_ITEM_DECOMPOSE_ACK).
#[derive(Debug, Clone, PartialEq)]
pub struct ItemDecomposeAck {
    pub result: i32,
    // A client routine
    pub items: Vec<Item>,
}

impl Default for ItemDecomposeAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl ItemDecomposeAck {
    pub const OPCODE: u32 = 2546;
    pub const CLIENT_NAME: &'static str = "eEGS_ITEM_DECOMPOSE_ACK";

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

impl crate::Message for ItemDecomposeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2547: `eEGS_RANDOM_OPTION_CHANGE_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct RandomOptionChangeReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for RandomOptionChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl RandomOptionChangeReq {
    pub const OPCODE: u32 = 2547;
    pub const CLIENT_NAME: &'static str = "eEGS_RANDOM_OPTION_CHANGE_REQ";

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

impl crate::Message for RandomOptionChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2548: `eEGS_RANDOM_OPTION_CHANGE_ACK`.
/// Handler: nTargetItemUID >> vecOutItem >> nCurrentAr.
#[derive(Debug, Clone, PartialEq)]
pub struct RandomOptionChangeAck {
    pub result: i32,
    pub target_item_uid: i64,
    // A client routine
    pub items: Vec<Item>,
    pub current_gold: i64,
}

impl Default for RandomOptionChangeAck {
    fn default() -> Self {
        Self {
            result: 0,
            target_item_uid: 0,
            items: Vec::new(),
            current_gold: 0,
        }
    }
}

impl RandomOptionChangeAck {
    pub const OPCODE: u32 = 2548;
    pub const CLIENT_NAME: &'static str = "eEGS_RANDOM_OPTION_CHANGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.target_item_uid);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i64(self.current_gold);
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
        out.target_item_uid = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.current_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RandomOptionChangeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2573: `eEGS_USE_ITEM_LEAGUE_POINT_ADD_REQ`.
/// Sender.
#[derive(Debug, Clone, PartialEq)]
pub struct UseItemLeaguePointAddReq {
    pub header: u32,
    pub item_uid: i64,
}

impl Default for UseItemLeaguePointAddReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            item_uid: 0,
        }
    }
}

impl UseItemLeaguePointAddReq {
    pub const OPCODE: u32 = 2573;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_ITEM_LEAGUE_POINT_ADD_REQ";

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

impl crate::Message for UseItemLeaguePointAddReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2574: `eEGS_USE_ITEM_LEAGUE_POINT_ADD_ACK`.
/// Handler: vecItem >> nLeaguePoint.
#[derive(Debug, Clone, PartialEq)]
pub struct UseItemLeaguePointAddAck {
    pub result: i32,
    // A client routine
    pub items: Vec<Item>,
    pub league_point: i32,
}

impl Default for UseItemLeaguePointAddAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            league_point: 0,
        }
    }
}

impl UseItemLeaguePointAddAck {
    pub const OPCODE: u32 = 2574;
    pub const CLIENT_NAME: &'static str = "eEGS_USE_ITEM_LEAGUE_POINT_ADD_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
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
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.league_point = r.read_i32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for UseItemLeaguePointAddAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2583: `eEGS_RAREAVATAR_CHANGE_LOOK_REQ`.
/// Sender (JAppPageRareAvatarChange): two a client routine values.
#[derive(Debug, Clone, PartialEq)]
pub struct RareAvatarChangeLookReq {
    pub header: u32,
    pub target_avatar_uid: i64,
    pub look_item_uid: i64,
}

impl Default for RareAvatarChangeLookReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_avatar_uid: 0,
            look_item_uid: -1,
        }
    }
}

impl RareAvatarChangeLookReq {
    pub const OPCODE: u32 = 2583;
    pub const CLIENT_NAME: &'static str = "eEGS_RAREAVATAR_CHANGE_LOOK_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.target_avatar_uid);
        w.write_i64(self.look_item_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.target_avatar_uid = r.read_i64()?;
        out.look_item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RareAvatarChangeLookReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2584: `eEGS_RAREAVATAR_CHANGE_LOOK_ACK`.
/// Handler (JAppPageRareAvatarChange::OneEGS_RAREAVATAR_CHANGE_LOOK_ACK):
/// nTargetItemUID >> vecItemOut.
#[derive(Debug, Clone, PartialEq)]
pub struct RareAvatarChangeLookAck {
    pub result: i32,
    pub target_item_uid: i64,
    // A client routine
    pub items: Vec<Item>,
}

impl Default for RareAvatarChangeLookAck {
    fn default() -> Self {
        Self {
            result: 0,
            target_item_uid: 0,
            items: Vec::new(),
        }
    }
}

impl RareAvatarChangeLookAck {
    pub const OPCODE: u32 = 2584;
    pub const CLIENT_NAME: &'static str = "eEGS_RAREAVATAR_CHANGE_LOOK_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.target_item_uid);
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
        out.target_item_uid = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for RareAvatarChangeLookAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2592: `eEGS_BAG_CHANGE_SELL_ENABLE_REQ`.
/// i64 bag id, bool selling enabled for the bag (no header word).
#[derive(Debug, Clone, PartialEq)]
pub struct BagChangeSellEnableReq {
    pub bag_id: i64,
    pub enabled: bool,
}

impl Default for BagChangeSellEnableReq {
    fn default() -> Self {
        Self {
            bag_id: 0,
            enabled: false,
        }
    }
}

impl BagChangeSellEnableReq {
    pub const OPCODE: u32 = 2592;
    pub const CLIENT_NAME: &'static str = "eEGS_BAG_CHANGE_SELL_ENABLE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.bag_id);
        w.write_bool(self.enabled);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.bag_id = r.read_i64()?;
        out.enabled = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BagChangeSellEnableReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2593: `eEGS_BAG_CHANGE_SELL_ENABLE_ACK`.
/// Handler (JAppPageGameMenuInventory): nBagUID >> bEnble.
#[derive(Debug, Clone, PartialEq)]
pub struct BagChangeSellEnableAck {
    pub result: i32,
    pub bag_uid: i64,
    pub enabled: bool,
}

impl Default for BagChangeSellEnableAck {
    fn default() -> Self {
        Self {
            result: 0,
            bag_uid: 0,
            enabled: false,
        }
    }
}

impl BagChangeSellEnableAck {
    pub const OPCODE: u32 = 2593;
    pub const CLIENT_NAME: &'static str = "eEGS_BAG_CHANGE_SELL_ENABLE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.bag_uid);
        w.write_bool(self.enabled);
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
        out.bag_uid = r.read_i64()?;
        out.enabled = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for BagChangeSellEnableAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2597: `eEGS_AVATAR_ZAM_SEPARATE_REQ`.
/// Sender: nTargetItemUID << nZamID << nUseItemID.
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarZamSeparateReq {
    pub header: u32,
    pub target_item_uid: i64,
    pub zam_id: u32,
    pub use_item_id: u32,
}

impl Default for AvatarZamSeparateReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_item_uid: 0,
            zam_id: 0,
            use_item_id: 0,
        }
    }
}

impl AvatarZamSeparateReq {
    pub const OPCODE: u32 = 2597;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_ZAM_SEPARATE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.target_item_uid);
        w.write_u32(self.zam_id);
        w.write_u32(self.use_item_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.target_item_uid = r.read_i64()?;
        out.zam_id = r.read_u32()?;
        out.use_item_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for AvatarZamSeparateReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2598: `eEGS_AVATAR_ZAM_SEPARATE_ACK`.
/// Handler (OneEGS_AVATAR_ZAM_SEPARATE_ACK).
#[derive(Debug, Clone, PartialEq)]
pub struct AvatarZamSeparateAck {
    pub result: i32,
    // A client routine
    pub items: Vec<Item>,
}

impl Default for AvatarZamSeparateAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
        }
    }
}

impl AvatarZamSeparateAck {
    pub const OPCODE: u32 = 2598;
    pub const CLIENT_NAME: &'static str = "eEGS_AVATAR_ZAM_SEPARATE_ACK";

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

impl crate::Message for AvatarZamSeparateAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2620: `eEGS_MARK_ITEM_ACTIVE_NOT`.
/// Handler: sBaseCnt >> sBonusCnt.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkItemActiveNot {
    pub base_count: u16,
    pub bonus_count: u16,
}

impl Default for MarkItemActiveNot {
    fn default() -> Self {
        Self {
            base_count: 0,
            bonus_count: 0,
        }
    }
}

impl MarkItemActiveNot {
    pub const OPCODE: u32 = 2620;
    pub const CLIENT_NAME: &'static str = "eEGS_MARK_ITEM_ACTIVE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u16(self.base_count);
        w.write_u16(self.bonus_count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.base_count = r.read_u16()?;
        out.bonus_count = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MarkItemActiveNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2621: `eEGS_MARK_TAB_ACTIVE_NOT`.
/// Handler: bActiveMark.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkTabActiveNot {
    pub active_mark: bool,
}

impl Default for MarkTabActiveNot {
    fn default() -> Self {
        Self {
            active_mark: false,
        }
    }
}

impl MarkTabActiveNot {
    pub const OPCODE: u32 = 2621;
    pub const CLIENT_NAME: &'static str = "eEGS_MARK_TAB_ACTIVE_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_bool(self.active_mark);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.active_mark = r.read_bool()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MarkTabActiveNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2629: `eEGS_ITEM_CLASS_SMELTING_REQ`.
/// Sender: nUseItemUID << nGetItemID.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemClassSmeltingReq {
    pub header: u32,
    pub use_item_uid: i64,
    pub get_item_id: u32,
}

impl Default for ItemClassSmeltingReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            use_item_uid: 0,
            get_item_id: 0,
        }
    }
}

impl ItemClassSmeltingReq {
    pub const OPCODE: u32 = 2629;
    pub const CLIENT_NAME: &'static str = "eEGS_ITEM_CLASS_SMELTING_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.use_item_uid);
        w.write_u32(self.get_item_id);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.use_item_uid = r.read_i64()?;
        out.get_item_id = r.read_u32()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ItemClassSmeltingReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2630: `eEGS_ITEM_CLASS_SMELTING_ACK`.
/// Handler: vecItemOut >> nCurrentAr.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemClassSmeltingAck {
    pub result: i32,
    // A client routine
    pub items: Vec<Item>,
    pub current_gold: i64,
}

impl Default for ItemClassSmeltingAck {
    fn default() -> Self {
        Self {
            result: 0,
            items: Vec::new(),
            current_gold: 0,
        }
    }
}

impl ItemClassSmeltingAck {
    pub const OPCODE: u32 = 2630;
    pub const CLIENT_NAME: &'static str = "eEGS_ITEM_CLASS_SMELTING_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i64(self.current_gold);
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
        out.current_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for ItemClassSmeltingAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2701: `eEGS_MARK_OPTION_CHANGE_REQ`.
/// Sender (JAppPageMarkOptionChange): two a client routine values.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkOptionChangeReq {
    pub header: u32,
    pub target_item_uid: i64,
    pub catalyst_item_uid: i64,
}

impl Default for MarkOptionChangeReq {
    fn default() -> Self {
        Self {
            header: REQUEST_HEADER,
            target_item_uid: 0,
            catalyst_item_uid: 0,
        }
    }
}

impl MarkOptionChangeReq {
    pub const OPCODE: u32 = 2701;
    pub const CLIENT_NAME: &'static str = "eEGS_MARK_OPTION_CHANGE_REQ";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.header);
        w.write_i64(self.target_item_uid);
        w.write_i64(self.catalyst_item_uid);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        if r.peek(4) == REQUEST_HEADER_BYTES { out.header = r.read_u32()?; }
        out.target_item_uid = r.read_i64()?;
        out.catalyst_item_uid = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MarkOptionChangeReq {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2702: `eEGS_MARK_OPTION_CHANGE_ACK`.
/// Handler (JAppPageMarkOptionChange::OneEGS_MARK_OPTION_CHANGE_ACK):
/// nTargetItemUID >> vecItemOut >> nCurAr.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkOptionChangeAck {
    pub result: i32,
    pub target_item_uid: i64,
    // A client routine
    pub items: Vec<Item>,
    pub current_gold: i64,
}

impl Default for MarkOptionChangeAck {
    fn default() -> Self {
        Self {
            result: 0,
            target_item_uid: 0,
            items: Vec::new(),
            current_gold: 0,
        }
    }
}

impl MarkOptionChangeAck {
    pub const OPCODE: u32 = 2702;
    pub const CLIENT_NAME: &'static str = "eEGS_MARK_OPTION_CHANGE_ACK";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i32(self.result);
        if self.result != 0 { return; }
        w.write_i64(self.target_item_uid);
        w.write_u8(crate::jser::TAG_VECTOR);
        w.write_varuint(self.items.len() as u32);
        for item in &self.items {
            item.encode(w);
        }
        w.write_i64(self.current_gold);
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
        out.target_item_uid = r.read_i64()?;
        out.items = r.read_tagged_vector(|r| Ok(Item::decode(r)?))?;
        out.current_gold = r.read_i64()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for MarkOptionChangeAck {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

/// Opcode 2703: `eEGS_DECREASE_USAGELIMIT_NOT`.
/// Handler: nGroupID >> sUsageCount.
#[derive(Debug, Clone, PartialEq)]
pub struct DecreaseUsageLimitNot {
    pub group_id: u32,
    pub usage_count: u16,
}

impl Default for DecreaseUsageLimitNot {
    fn default() -> Self {
        Self {
            group_id: 0,
            usage_count: 0,
        }
    }
}

impl DecreaseUsageLimitNot {
    pub const OPCODE: u32 = 2703;
    pub const CLIENT_NAME: &'static str = "eEGS_DECREASE_USAGELIMIT_NOT";

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u32(self.group_id);
        w.write_u16(self.usage_count);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = JSerWriter::new();
        self.encode(&mut w);
        w.into_bytes()
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let mut out = Self::default();
        out.group_id = r.read_u32()?;
        out.usage_count = r.read_u16()?;
        Ok(out)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        let mut r = JSerReader::new(data);
        Self::decode(&mut r)
    }
}

impl crate::Message for DecreaseUsageLimitNot {
    const OPCODE: u32 = Self::OPCODE;

    fn to_bytes(&self) -> Vec<u8> {
        Self::to_bytes(self)
    }

    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {
        Self::from_bytes(data)
    }
}

