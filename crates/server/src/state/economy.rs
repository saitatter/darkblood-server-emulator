// SPDX-License-Identifier: AGPL-3.0-only
//! Active town economy sessions: personal stalls and two-player trades.

/// Active personal stall in town.
#[derive(Clone, Debug)]
pub struct PersonalStall {
    pub owner_id: i64,
    pub owner_name: String,
    pub title: String,
    pub square: String,
    pub layer: u32,
    pub items: Vec<(i64, i64)>, // (item_uid, price)
}

/// Active two-player trade session.
#[derive(Clone, Debug)]
pub struct TradeSession {
    pub id: i64,
    pub initiator_id: i64,
    pub target_id: i64,
    pub initiator_gold: i64,
    pub target_gold: i64,
    pub initiator_items: Vec<i64>,
    pub target_items: Vec<i64>,
    pub initiator_locked: bool,
    pub target_locked: bool,
    pub initiator_confirmed: bool,
    pub target_confirmed: bool,
}
