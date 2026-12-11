// SPDX-License-Identifier: AGPL-3.0-only
//! Town economy state: personal stalls and NPC repurchase lists.

use darkblood_database::ItemRecord;

/// One item offered in a personal stall (the item stays in the seller's bags until sold).
#[derive(Clone, Debug)]
pub struct StallItem {
    pub item_uid: i64,
    pub count: u16,
    pub price: i64,
    /// Snapshot of the item when the stall opened (code, durability, upgrade, quality).
    pub record: ItemRecord,
}

/// An open personal stall.
#[derive(Clone, Debug)]
pub struct PersonalStall {
    pub owner_uid: i64,
    pub owner_name: String,
    pub title: String,
    pub items: Vec<StallItem>,
    pub square_id: u32,
    pub opened_at: i64,
    pub expire_seconds: i32,
}

/// An item sold to an NPC that can be bought back: `(record as sold, price, sold at)`.
pub type RepurchaseEntry = (ItemRecord, i64, i64);
