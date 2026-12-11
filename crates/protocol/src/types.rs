// SPDX-License-Identifier: AGPL-3.0-only
//! Shared hand-written wire entity types referenced by `schemas/*.jsch` via `extern` / `import`.

use crate::hashing::jhash;
use crate::jser::{JSerReader, JSerWriter, WireError};

/// Town `SquareID`s the client can enter.
pub const SQUARE_IDS: [&str; 4] = ["Act1", "Act2", "ArenaLobby", "Act4"];

/// Default starting town square (`Act1`).
pub const DEFAULT_SQUARE: &str = "Act1";
/// Default starting town layer (`0`).
pub const DEFAULT_LAYER: u32 = 0;

/// Container ID treated as worn equipment.
pub const EQUIPPED_CONTAINER: i64 = 1;
/// Container ID handled by `JDepotMgr` (skipped by inventory).
pub const DEPOT_CONTAINER: i64 = 2;
/// Owner sentinel used in incremental item updates (`2037`, `2039`, `2043`, rewards, shop).
pub const UPDATE_OWNER: i64 = -1;

/// `u64 nJoinLayerNetID`: high dword = `jhash(square)`, low dword = `layer`.
pub fn layer_net_id(square: &str, layer: u32) -> u64 {
    (u64::from(jhash(square)) << 32) | u64::from(layer)
}

/// Default `layer_net_id("Act1", 0)` used by schema defaults.
pub fn default_layer_net_id() -> u64 {
    layer_net_id(DEFAULT_SQUARE, DEFAULT_LAYER)
}

/// Item dye block (10 bytes: `u16 part`, `u32 color`, `u32 effect`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDye {
    pub part: u16,
    pub color: u32,
    pub effect: u32,
}

impl Default for ItemDye {
    fn default() -> Self {
        Self {
            part: 0xffff,
            color: 0xffff_ffff,
            effect: 0xffff_ffff,
        }
    }
}

impl ItemDye {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u16(self.part);
        w.write_u32(self.color);
        w.write_u32(self.effect);
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        Ok(Self {
            part: r.read_u16()?,
            color: r.read_u32()?,
            effect: r.read_u32()?,
        })
    }
}

/// Wire representation of an `Item` struct (`0xE4` bytes in client memory).
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub code: String,
    pub code_hash: Option<u32>,
    pub uid: i64,
    pub owner: i64,
    pub container: i64,
    pub slot: u8,
    pub count: u16,
    pub durability: f32,
    pub upgrade: u16,
    pub quality: u16,
    pub dyes: Vec<ItemDye>,
    /// `+0x20 MagicSlotNum`: magic enchant slots (equipment) or gem sockets (costumes).
    /// The tooltip and the enchant/gem pages only open when it is above 0.
    pub magic_slots: u16,
    /// `+0x22 MagicEnchantOpt`: `(enchant id hash, value)` per filled enchant slot.
    pub magic_opts: Vec<(u32, f32)>,
    pub rand_attrs: Vec<u32>,
    /// `+0x53 AvatarZamID`: item hashes of the gems inserted in a costume.
    pub avatar_zams: Vec<u32>,
    pub mark_advan_id: u32,
    pub mark_advan_rate: f32,
    pub mark_penal_id: u32,
    pub mark_penal_rate: f32,
}

impl Default for Item {
    fn default() -> Self {
        Self {
            code: String::new(),
            code_hash: None,
            uid: 0,
            owner: -1,
            container: -1,
            slot: 0,
            count: 1,
            durability: 100.0,
            upgrade: 0xffff,
            quality: 0,
            dyes: Vec::new(),
            magic_slots: 0xffff,
            magic_opts: Vec::new(),
            rand_attrs: Vec::new(),
            avatar_zams: Vec::new(),
            mark_advan_id: 0xffff_ffff,
            mark_advan_rate: -1.0,
            mark_penal_id: 0xffff_ffff,
            mark_penal_rate: -1.0,
        }
    }
}

impl Item {
    /// Zero-count item record that clears an equipment or bag cell on the client.
    pub fn vacated_slot(container: i64, slot: u8, owner: i64) -> Self {
        Self {
            code: String::new(),
            code_hash: None,
            uid: 0,
            owner,
            container,
            slot,
            count: 0,
            ..Self::default()
        }
    }

    pub fn effective_hash(&self) -> u32 {
        if let Some(h) = self.code_hash {
            return h;
        }
        if self.code.is_empty() {
            0xffff_ffff
        } else {
            jhash(&self.code)
        }
    }

    pub fn encode(&self, w: &mut JSerWriter) {
        // +0x0C Dyeing_out/in (untagged array)
        w.write_varuint(self.dyes.len() as u32);
        for d in &self.dyes {
            d.encode(w);
        }
        // +0x6B Dyeing_out/in_Look (empty array)
        w.write_empty_container(None);
        // +0 Amount, +2 UpgStep, +4 Quality, +7 Durability, +6 RCHold
        w.write_u16(self.count);
        w.write_u16(self.upgrade);
        w.write_u16(self.quality);
        w.write_f32(self.durability);
        w.write_bool(false);
        // +0x20 MagicSlotNum, +0x22 MagicEnchantOpt (8-byte entries)
        w.write_u16(self.magic_slots);
        w.write_tagged_vector(&self.magic_opts, |w, &(id, value)| {
            w.write_u32(id);
            w.write_f32(value);
        });
        // +0x32 random attributes
        w.write_tagged_vector(&self.rand_attrs, |w, &v| w.write_u32(v));
        // +0x97, +0x9B, +0xA3, bool, vector, +0x53, +0x63, +0x67
        w.write_u32(0);
        w.write_i64(0);
        w.write_i64(0);
        // +0x42 Spirit (bool, vector), +0x53 AvatarZamID
        w.write_bool(false);
        w.write_empty_container(Some(crate::jser::TAG_VECTOR));
        w.write_tagged_vector(&self.avatar_zams, |w, &v| w.write_u32(v));
        w.write_i32(-1);
        w.write_i32(-1);
        // +0x7F..+0x8B rune mark options
        w.write_u32(self.mark_advan_id);
        w.write_f32(self.mark_advan_rate);
        w.write_u32(self.mark_penal_id);
        w.write_f32(self.mark_penal_rate);
        // +0x8F, +0x93, +0x0B
        w.write_i32(-1);
        w.write_i32(-1);
        w.write_u8(0);
        // +0xAB owner, uid, code hash, container, slot, +0xC8 wstring
        w.write_i64(self.owner);
        let wire_uid = if self.code.is_empty() && self.code_hash.is_none() {
            -1
        } else {
            self.uid
        };
        w.write_i64(wire_uid);
        w.write_u32(self.effective_hash());
        w.write_i64(self.container);
        w.write_u8(self.slot);
        w.write_wstring("");
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        let dyes = r.read_vector(ItemDye::decode)?;
        let _look_dyes = r.read_vector(ItemDye::decode)?;
        let count = r.read_u16()?;
        let upgrade = r.read_u16()?;
        let quality = r.read_u16()?;
        let durability = r.read_f32()?;
        let _rc_hold = r.read_bool()?;
        let magic_slots = r.read_u16()?;
        let magic_opts = r.read_tagged_vector(|r| Ok((r.read_u32()?, r.read_f32()?)))?;
        let rand_attrs = r.read_tagged_vector(JSerReader::read_u32)?;
        let _u97 = r.read_u32()?;
        let _i9b = r.read_i64()?;
        let _ia3 = r.read_i64()?;
        let _b = r.read_bool()?;
        r.read_empty_container(Some(crate::jser::TAG_VECTOR))?;
        let avatar_zams = r.read_tagged_vector(JSerReader::read_u32)?;
        let _i63 = r.read_i32()?;
        let _i67 = r.read_i32()?;
        let mark_advan_id = r.read_u32()?;
        let mark_advan_rate = r.read_f32()?;
        let mark_penal_id = r.read_u32()?;
        let mark_penal_rate = r.read_f32()?;
        let _i8f = r.read_i32()?;
        let _i93 = r.read_i32()?;
        let _u0b = r.read_u8()?;
        let owner = r.read_i64()?;
        let uid = r.read_i64()?;
        let hash = r.read_u32()?;
        let container = r.read_i64()?;
        let slot = r.read_u8()?;
        let _extra = r.read_wstring()?;

        Ok(Self {
            code: String::new(),
            code_hash: if hash == 0xffff_ffff {
                None
            } else {
                Some(hash)
            },
            uid,
            owner,
            container,
            slot,
            count,
            durability,
            upgrade,
            quality,
            dyes,
            magic_slots,
            magic_opts,
            rand_attrs,
            avatar_zams,
            mark_advan_id,
            mark_advan_rate,
            mark_penal_id,
            mark_penal_rate,
        })
    }
}

/// Container entry of the 2007 bag vector (`0x2F` bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bag {
    pub bag_id: i64,
    pub code: i32,
    pub name: String,
    pub b28: u8,
    pub b29: u8,
    pub w2a: u16,
    pub f2c: bool,
    pub f2d: bool,
    pub f2e: bool,
}

impl Default for Bag {
    fn default() -> Self {
        Self {
            bag_id: -1,
            code: -1,
            name: String::new(),
            b28: 0,
            b29: 0,
            w2a: 0xffff,
            f2c: false,
            f2d: false,
            f2e: true,
        }
    }
}

impl Bag {
    pub fn with_code_str(bag_id: i64, code: &str) -> Self {
        Self {
            bag_id,
            code: jhash(code) as i32,
            ..Self::default()
        }
    }

    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_i64(self.bag_id);
        w.write_i32(self.code);
        w.write_wstring(&self.name);
        w.write_u8(self.b28);
        w.write_u8(self.b29);
        w.write_u16(self.w2a);
        w.write_bool(self.f2c);
        w.write_bool(self.f2d);
        w.write_bool(self.f2e);
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        Ok(Self {
            bag_id: r.read_i64()?,
            code: r.read_i32()?,
            name: r.read_wstring()?,
            b28: r.read_u8()?,
            b29: r.read_u8()?,
            w2a: r.read_u16()?,
            f2c: r.read_bool()?,
            f2d: r.read_bool()?,
            f2e: r.read_bool()?,
        })
    }
}

/// Active quest map entry carried in `2007` (`pairs<ActiveQuest>`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveQuest {
    pub quest_id: u32,
    pub uid: i64,
    pub tracked: bool,
    pub counters: Vec<i32>,
    pub start_time: i64,
}

impl Default for ActiveQuest {
    fn default() -> Self {
        Self {
            quest_id: 0,
            uid: 1,
            tracked: true,
            counters: Vec::new(),
            start_time: 0,
        }
    }
}

impl ActiveQuest {
    pub fn encode(&self, w: &mut JSerWriter) {
        w.write_u8(crate::jser::TAG_PAIR);
        w.write_i32(self.quest_id as i32);
        w.write_i64(self.uid);
        w.write_i64(self.start_time);
        w.write_i32(self.quest_id as i32);
        w.write_bool(self.tracked);
        let slice = &self.counters[..self.counters.len().min(5)];
        w.write_varuint(slice.len() as u32);
        for &c in slice {
            w.write_i32(c);
        }
    }

    pub fn encode_entry(&self, w: &mut JSerWriter) {
        self.encode(w);
    }

    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {
        r.expect_tag(crate::jser::TAG_PAIR)?;
        let quest_id = r.read_i32()? as u32;
        let uid = r.read_i64()?;
        let start_time = r.read_i64()?;
        let _quest_id2 = r.read_i32()?;
        let tracked = r.read_bool()?;
        let counters = r.read_vector(JSerReader::read_i32)?;
        Ok(Self {
            quest_id,
            uid,
            tracked,
            counters,
            start_time,
        })
    }
}
