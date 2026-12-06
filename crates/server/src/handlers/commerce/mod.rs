// SPDX-License-Identifier: AGPL-3.0-only
//! Commerce: NPC stores, Cash Shop balance, Depot AR, two-player atomic Trade, Personal Stalls, and Broker.

use std::collections::BTreeMap;
use std::sync::Arc;

use darkblood_database::ItemRecord;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::commerce::{
    AcceptRequestTradeAck, AcceptRequestTradeReq, AcceptTradeAck, BuyItemAck, BuyItemReq,
    CancelTradeAck, CurrentCashAck, DepotLoadArAck, DepotLoadArReq, DepotSaveArAck, DepotSaveArReq,
    FinallyAcceptTradeAck, GetStoreInfoReq, RequestTradeAck, RequestTradeReq, SellItemAck,
    SellItemReq, StoreInfoAck, StoreRecord, UpdateTradeArAck, UpdateTradeArReq,
};
use darkblood_protocol::messages::fishing::FishingStartAck;
use darkblood_protocol::messages::inventory::{AssignQuickslotAck, DragItemAck};
use darkblood_protocol::messages::stalls::{
    BrokerListAck, BrokerProduct, PersonalShopCloseAck, PersonalShopOpenAck, PersonalShopOpenReq,
};
use darkblood_protocol::proudnet::relay_address;
use darkblood_protocol::types::{Item, UPDATE_OWNER};

use crate::state::{PersonalStall, ServerState, TradeSession};
use crate::transport::GameSession;

pub const OPCODE_CURRENT_CASH_REQ: u32 = 2369;

/// `2369` Billing get current cash -> `2370 CurrentCashAck`.
pub fn handle_current_cash(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let account = sess.account.as_deref().unwrap_or("OfflinePlayer");
    let cash = state
        .db
        .ensure_account(account)
        .map(|a| a.cash)
        .unwrap_or(0);
    let ack = CurrentCashAck {
        result: 0,
        cash,
        ..Default::default()
    };
    sess.handle
        .send_event(CurrentCashAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2065 GetStoreInfoReq` -> `2066 StoreInfoAck`.
pub fn handle_store_info(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let Ok(req) = GetStoreInfoReq::from_bytes(body) else {
        return;
    };
    let mut records = Vec::new();
    if let Some(store_name) = state.game_data.economy.stores_by_hash.get(&req.npc_id)
        && let Some(entries) = state.game_data.economy.stores.get(store_name)
    {
        for e in entries {
            let price = state
                .game_data
                .items
                .fields
                .get(&e.item_code)
                .map(|f| f.buy_price.max(0) as u32)
                .unwrap_or(100);
            records.push(StoreRecord {
                item_hash: jhash(&e.item_code),
                price,
                stock: e.count,
                max_buy_count: -1,
                ..Default::default()
            });
        }
    }
    let ack = StoreInfoAck {
        result: 0,
        npc_id: req.npc_id,
        records,
        repurchase: Vec::new(),
    };
    sess.handle
        .send_event(StoreInfoAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2067 BuyItemReq` -> `2068 BuyItemAck`.
pub fn handle_buy_item(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, BuyItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let count = req.count.max(1);
    let Some(code) = state.game_data.items.resolve_hash(req.item_id as u32) else {
        let ack = BuyItemAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(BuyItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let unit_price = state
        .game_data
        .items
        .fields
        .get(code)
        .map(|f| f.buy_price.max(0))
        .unwrap_or(0);
    let total_cost = unit_price.saturating_mul(i64::from(count));
    if ch.gold < total_cost {
        let ack = BuyItemAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(BuyItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    let mut inv_bags: Vec<_> = ch.bags.iter().filter(|b| b.bag_id != 1).collect();
    inv_bags.sort_by_key(|b| b.slot);
    let mut free_cell = None;
    'outer: for b in &inv_bags {
        let cap = b.capacity.max(5);
        for s in 0..cap {
            if !ch
                .items
                .iter()
                .any(|i| i.container == b.bag_id && i.slot == s)
            {
                free_cell = Some((b.bag_id, s));
                break 'outer;
            }
        }
    }
    let Some((container, slot)) = free_cell else {
        let ack = BuyItemAck {
            result: 52, // INVEN_FULL
            ..Default::default()
        };
        sess.handle
            .send_event(BuyItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    ch.gold -= total_cost;
    let uid = ch.alloc_item_uid();
    let rec = ItemRecord {
        uid,
        code: code.to_owned(),
        container,
        slot,
        count,
        durability: state.game_data.items.max_durability(code),
        upgrade: 0xffff,
        quality: 0,
        rand_attrs: Vec::new(),
        dyes: Vec::new(),
    };
    let wire = rec.to_wire(UPDATE_OWNER);
    ch.items.push(rec);
    let _ = state.db.save_character(&ch);

    let ack = BuyItemAck {
        result: 0,
        npc_id: req.store_id as u32,
        gold: ch.gold,
        items: vec![wire],
        ..Default::default()
    };
    sess.handle
        .send_event(BuyItemAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2069 SellItemReq` -> `2070 SellItemAck` (+ clears UID-bound quickslots when sold out).
pub fn handle_sell_item(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, SellItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(idx) = ch.items.iter().position(|i| i.uid == req.item_uid) else {
        let ack = SellItemAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(SellItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    let sell_count = req.count.max(1).min(ch.items[idx].count);
    let unit_price = state
        .game_data
        .items
        .fields
        .get(&ch.items[idx].code)
        .map(|f| f.sell_price.max(0))
        .unwrap_or(1);
    let gain = unit_price.saturating_mul(i64::from(sell_count));
    ch.gold += gain;

    let whole_stack = ch.items[idx].count <= sell_count;
    let mut sold_record = ch.items[idx].clone();
    sold_record.count = sell_count;
    if !whole_stack {
        sold_record.uid = ch.alloc_item_uid();
    }

    let mut cleared_slots = Vec::new();
    let wire_update = if whole_stack {
        let removed = ch.items.remove(idx);
        cleared_slots = ch
            .quickslots
            .iter()
            .filter(|q| q.ref_uid == removed.uid)
            .map(|q| (q.kind, q.slot))
            .collect();
        ch.quickslots.retain(|q| q.ref_uid != removed.uid);
        Item::vacated_slot(removed.container, removed.slot, UPDATE_OWNER)
    } else {
        ch.items[idx].count -= sell_count;
        ch.items[idx].to_wire(UPDATE_OWNER)
    };
    let _ = state.db.save_character(&ch);

    let sell_time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    // On_eEGS_SELL_ITEM_ACK looks up repurchase_item's item_id and dereferences it unconditionally.
    let ack = SellItemAck {
        result: 0,
        items: vec![wire_update],
        gold: ch.gold,
        repurchase_item: sold_record.to_wire(0),
        repurchase_price: gain.min(i64::from(i32::MAX)) as i32,
        sell_time,
        expired_uids: Vec::new(),
    };
    sess.handle
        .send_event(SellItemAck::OPCODE, &ack.to_bytes(), corr);

    if !cleared_slots.is_empty() {
        for (kind, slot) in cleared_slots {
            let q_ack = AssignQuickslotAck {
                result: 0,
                slot_type: kind,
                slot_num: slot,
                ref_id: -1,
                ref_uid: -1,
            };
            sess.handle
                .send_event(AssignQuickslotAck::OPCODE, &q_ack.to_bytes(), 0);
        }
        let refresh = DragItemAck {
            result: 0,
            items: Vec::new(),
        };
        sess.handle
            .send_event(DragItemAck::OPCODE, &refresh.to_bytes(), 0);
    }
}

/// `2228 DepotSaveArReq` -> `2229 DepotSaveArAck`.
pub fn handle_depot_save_ar(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DepotSaveArReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Ok(mut acc) = state.db.ensure_account(&ch.account) else {
        return;
    };
    const MAX_WIRE_AR: i64 = i32::MAX as i64;
    if req.depot_uid != char_id
        || req.gold <= 0
        || ch.gold < req.gold
        || acc
            .depot_ar
            .checked_add(req.gold)
            .is_none_or(|v| v > MAX_WIRE_AR)
    {
        let ack = DepotSaveArAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(DepotSaveArAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    ch.gold -= req.gold;
    acc.depot_ar += req.gold;
    let _ = state.db.save_character(&ch);
    let _ = state.db.save_account(&acc);

    let mut map = BTreeMap::new();
    map.insert(req.depot_uid, acc.depot_ar);
    let ack = DepotSaveArAck {
        result: 0,
        depot_ar: map,
        new_gold: ch.gold,
    };
    sess.handle
        .send_event(DepotSaveArAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2230 DepotLoadArReq` -> `2231 DepotLoadArAck`.
pub fn handle_depot_load_ar(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DepotLoadArReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Ok(mut acc) = state.db.ensure_account(&ch.account) else {
        return;
    };
    const MAX_WIRE_AR: i64 = i32::MAX as i64;
    if req.depot_uid != char_id
        || req.gold <= 0
        || acc.depot_ar < req.gold
        || ch
            .gold
            .checked_add(req.gold)
            .is_none_or(|v| v > MAX_WIRE_AR)
    {
        let ack = DepotLoadArAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(DepotLoadArAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    acc.depot_ar -= req.gold;
    ch.gold += req.gold;
    let _ = state.db.save_account(&acc);
    let _ = state.db.save_character(&ch);

    let mut map = BTreeMap::new();
    map.insert(req.depot_uid, acc.depot_ar);
    let ack = DepotLoadArAck {
        result: 0,
        depot_ar: map,
        new_gold: ch.gold,
    };
    sess.handle
        .send_event(DepotLoadArAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5069 RequestTradeReq` -> `5070 RequestTradeAck`.
pub fn handle_trade_request(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, RequestTradeReq::from_bytes(body)) else {
        return;
    };
    let Some(target) = state.db.get_character(req.target_uid).ok().flatten() else {
        let ack = RequestTradeAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(RequestTradeAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let trade_id = state.alloc_uid();
    state.trades.lock().insert(
        trade_id,
        TradeSession {
            id: trade_id,
            initiator_id: char_id,
            target_id: target.id,
            initiator_gold: 0,
            target_gold: 0,
            initiator_items: Vec::new(),
            target_items: Vec::new(),
            initiator_locked: false,
            target_locked: false,
            initiator_confirmed: false,
            target_confirmed: false,
        },
    );
    let ack = RequestTradeAck {
        result: 0,
        target_uid: target.id,
        target_name: target.name,
        level: target.level as u8,
        job: target.char_class,
    };
    let bytes = ack.to_bytes();
    sess.handle
        .send_event(RequestTradeAck::OPCODE, &bytes, corr);
    state.send_to_char(target.id, RequestTradeAck::OPCODE, &bytes);
}

/// `5071 AcceptRequestTradeReq` -> `5072 AcceptRequestTradeAck`.
pub fn handle_trade_accept_request(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, AcceptRequestTradeReq::from_bytes(body)) else {
        return;
    };
    let ack = AcceptRequestTradeAck {
        result: 0,
        source_uid: req.source_uid,
        target_uid: char_id,
    };
    let bytes = ack.to_bytes();
    sess.handle
        .send_event(AcceptRequestTradeAck::OPCODE, &bytes, corr);
    state.send_to_char(req.source_uid, AcceptRequestTradeAck::OPCODE, &bytes);
}

/// `5079 UpdateTradeArReq` -> `5080 UpdateTradeArAck`.
pub fn handle_trade_update_ar(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, UpdateTradeArReq::from_bytes(body)) else {
        return;
    };
    let peer = {
        let mut trades = state.trades.lock();
        let Some(tr) = trades
            .values_mut()
            .find(|t| t.initiator_id == char_id || t.target_id == char_id)
        else {
            return;
        };
        if tr.initiator_id == char_id {
            tr.initiator_gold = req.gold.max(0);
            tr.target_id
        } else {
            tr.target_gold = req.gold.max(0);
            tr.initiator_id
        }
    };
    let ack = UpdateTradeArAck {
        result: 0,
        gold: req.gold.max(0),
        char_uid: char_id,
    };
    let bytes = ack.to_bytes();
    sess.handle
        .send_event(UpdateTradeArAck::OPCODE, &bytes, corr);
    state.send_to_char(peer, UpdateTradeArAck::OPCODE, &bytes);
}

/// `5081 AcceptTradeReq` -> `5082 AcceptTradeAck`.
pub fn handle_trade_lock(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let (peer, both) = {
        let mut trades = state.trades.lock();
        let Some(tr) = trades
            .values_mut()
            .find(|t| t.initiator_id == char_id || t.target_id == char_id)
        else {
            return;
        };
        let p = if tr.initiator_id == char_id {
            tr.initiator_locked = true;
            tr.target_id
        } else {
            tr.target_locked = true;
            tr.initiator_id
        };
        (p, tr.initiator_locked && tr.target_locked)
    };
    let ack = AcceptTradeAck {
        result: 0,
        char_uid: char_id,
        both_locked: both,
        finally_accept_uid: if both { char_id } else { 0 },
    };
    let bytes = ack.to_bytes();
    sess.handle.send_event(AcceptTradeAck::OPCODE, &bytes, corr);
    state.send_to_char(peer, AcceptTradeAck::OPCODE, &bytes);
}

/// `5083 FinallyAcceptTradeReq` -> `5084 FinallyAcceptTradeAck` (atomic gold settlement).
pub fn handle_trade_confirm(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let settled = {
        let mut trades = state.trades.lock();
        let key = trades
            .iter_mut()
            .find(|(_, t)| t.initiator_id == char_id || t.target_id == char_id)
            .map(|(&k, t)| {
                if t.initiator_id == char_id {
                    t.initiator_confirmed = true;
                } else {
                    t.target_confirmed = true;
                }
                (k, t.initiator_confirmed && t.target_confirmed)
            });
        match key {
            Some((k, true)) => trades.remove(&k),
            _ => None,
        }
    };

    if let Some(tr) = settled
        && let (Ok(Some(mut a)), Ok(Some(mut b))) = (
            state.db.get_character(tr.initiator_id),
            state.db.get_character(tr.target_id),
        )
        && a.gold >= tr.initiator_gold
        && b.gold >= tr.target_gold
    {
        a.gold = a.gold - tr.initiator_gold + tr.target_gold;
        b.gold = b.gold - tr.target_gold + tr.initiator_gold;
        let _ = state.db.save_characters_atomic(&[&a, &b]);
        let ack = FinallyAcceptTradeAck { result: 0 };
        let bytes = ack.to_bytes();
        state.send_to_char(tr.initiator_id, FinallyAcceptTradeAck::OPCODE, &bytes);
        state.send_to_char(tr.target_id, FinallyAcceptTradeAck::OPCODE, &bytes);
        return;
    }

    let ack = FinallyAcceptTradeAck { result: 0 };
    sess.handle
        .send_event(FinallyAcceptTradeAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5073 CancelTradeReq` -> `5074 CancelTradeAck`.
pub fn handle_trade_cancel(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let peer = {
        let mut trades = state.trades.lock();
        let key = trades
            .iter()
            .find(|(_, t)| t.initiator_id == char_id || t.target_id == char_id)
            .map(|(&k, _)| k);
        key.and_then(|k| trades.remove(&k)).map(|t| {
            if t.initiator_id == char_id {
                t.target_id
            } else {
                t.initiator_id
            }
        })
    };
    let ack = CancelTradeAck {
        result: 0,
        ..Default::default()
    };
    let bytes = ack.to_bytes();
    sess.handle.send_event(CancelTradeAck::OPCODE, &bytes, corr);
    if let Some(p) = peer {
        state.send_to_char(p, CancelTradeAck::OPCODE, &bytes);
    }
}

/// `2340 PersonalShopOpenReq` -> `2341 PersonalShopOpenAck`.
pub fn handle_stall_open(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, PersonalShopOpenReq::from_bytes(body)) else {
        return;
    };
    let (name, square, layer) = state
        .online
        .read()
        .get(&char_id)
        .map(|p| (p.name.clone(), p.square.clone(), p.layer))
        .unwrap_or_else(|| (String::new(), "Act1".to_owned(), 0));
    state.stalls.lock().insert(
        char_id,
        PersonalStall {
            owner_id: char_id,
            owner_name: name,
            title: req.title.clone(),
            square,
            layer,
            items: Vec::new(),
        },
    );
    let ack = PersonalShopOpenAck {
        result: 0,
        owner_uid: char_id,
        owner_address: relay_address(state.relay_port),
        title: req.title,
        ..Default::default()
    };
    sess.handle
        .send_event(PersonalShopOpenAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2342 PersonalShopCloseReq` -> `2343 PersonalShopCloseAck`.
pub fn handle_stall_close(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    state.stalls.lock().remove(&char_id);
    let ack = PersonalShopCloseAck {
        result: 0,
        owner_uid: char_id,
    };
    sess.handle
        .send_event(PersonalShopCloseAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2262 BrokerListReq` -> `2263 BrokerListAck`.
pub fn handle_broker_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let listings = state.db.list_broker().unwrap_or_default();
    let products: Vec<BrokerProduct> = listings
        .iter()
        .map(|l| BrokerProduct {
            item: l.item.to_wire(l.seller_id),
            price: l.price,
            seller_name: l.seller_name.clone(),
            ..Default::default()
        })
        .collect();
    let total_count = products.len() as i32;
    let ack = BrokerListAck {
        result: 0,
        products,
        page: 0,
        total_count,
    };
    sess.handle
        .send_event(BrokerListAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2523 FishingStartReq` -> `2524 FishingStartAck`.
pub fn handle_fishing_start(sess: &mut GameSession, corr: u64) {
    let ack = FishingStartAck { result: 0 };
    sess.handle
        .send_event(FishingStartAck::OPCODE, &ack.to_bytes(), corr);
}

pub const OPCODE_STEAM_FINALIZE_BUY_REQ: u32 = 2713;

/// `2712 SteamInitBuyItemNot` -> store purchased ProductIDs in the account's Premium inventory
/// (`cash_items`) and reply `2714 SteamFinalizeBuyItemAck` with the full list (matching Python).
pub fn handle_steam_init_buy(state: &Arc<ServerState>, sess: &mut GameSession, body: &[u8]) {
    use darkblood_protocol::messages::commerce::{SteamFinalizeBuyItemAck, SteamInitBuyItemNot};

    let Ok(req) = SteamInitBuyItemNot::from_bytes(body) else {
        return;
    };
    let Some(account_name) = sess.account.clone() else {
        return;
    };
    if sess.char_id.is_none() {
        let ack = SteamFinalizeBuyItemAck {
            result: 1,
            cash_items: Vec::new(),
            fail_exist: true,
            authorized: false,
        };
        sess.handle
            .send_event(SteamFinalizeBuyItemAck::OPCODE, &ack.to_bytes(), 0);
        return;
    }

    let valid = !req.product_ids.is_empty()
        && req.product_ids.iter().all(|pid| {
            state
                .game_data
                .economy
                .cash_shop
                .contains_key(&(*pid as i32))
        });
    if !valid {
        let cash_items = state
            .db
            .ensure_account(&account_name)
            .map(|a| a.cash_items)
            .unwrap_or_default();
        let ack = SteamFinalizeBuyItemAck {
            result: 442,
            cash_items,
            fail_exist: true,
            authorized: false,
        };
        sess.handle
            .send_event(SteamFinalizeBuyItemAck::OPCODE, &ack.to_bytes(), 0);
        return;
    }

    let mut acc = match state.db.ensure_account(&account_name) {
        Ok(a) => a,
        Err(_) => return,
    };
    acc.cash_items.extend_from_slice(&req.product_ids);
    let _ = state.db.save_account(&acc);

    let ack = SteamFinalizeBuyItemAck {
        result: 0,
        cash_items: acc.cash_items,
        fail_exist: false,
        authorized: true,
    };
    sess.handle
        .send_event(SteamFinalizeBuyItemAck::OPCODE, &ack.to_bytes(), 0);
}

/// `2713` Steam finalize buy -> `2714 SteamFinalizeBuyItemAck`.
pub fn handle_steam_finalize_buy(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::commerce::SteamFinalizeBuyItemAck;
    let cash_items = sess
        .account
        .as_deref()
        .and_then(|a| state.db.ensure_account(a).ok())
        .map(|a| a.cash_items)
        .unwrap_or_default();
    let ack = SteamFinalizeBuyItemAck {
        result: 0,
        cash_items,
        fail_exist: false,
        authorized: false,
    };
    sess.handle
        .send_event(SteamFinalizeBuyItemAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2392 BillingGetItemListReq` -> `2393 BillingGetItemListAck` (account Premium inventory).
pub fn handle_billing_get_item_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::commerce::BillingGetItemListAck;
    let cash_items = sess
        .account
        .as_deref()
        .and_then(|a| state.db.ensure_account(a).ok())
        .map(|a| a.cash_items)
        .unwrap_or_default();
    let ack = BillingGetItemListAck {
        result: 0,
        cash_items,
    };
    sess.handle
        .send_event(BillingGetItemListAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2394 BillingUseItemReq` -> move a ProductID from Premium inventory into the character's bags
/// and reply `2395 BillingUseItemAck`.
pub fn handle_billing_use_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::commerce::{BillingUseItemAck, BillingUseItemReq};

    let (Some(char_id), Some(account_name), Ok(req)) = (
        sess.char_id,
        sess.account.clone(),
        BillingUseItemReq::from_bytes(body),
    ) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        let ack = BillingUseItemAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(BillingUseItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let Ok(mut acc) = state.db.ensure_account(&account_name) else {
        return;
    };
    let Some(pos) = acc.cash_items.iter().position(|&p| p == req.product_id) else {
        let ack = BillingUseItemAck {
            result: 51, // INVEN_ITEM_NOT_FOUND
            cash_items: acc.cash_items,
            items: Vec::new(),
        };
        sess.handle
            .send_event(BillingUseItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let Some(prod) = state
        .game_data
        .economy
        .cash_shop
        .get(&(req.product_id as i32))
    else {
        let ack = BillingUseItemAck {
            result: 442,
            cash_items: acc.cash_items,
            items: Vec::new(),
        };
        sess.handle
            .send_event(BillingUseItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    // Collect free (container, slot) cells across all non-equipment bags in UI order.
    let mut inv_bags: Vec<_> = ch.bags.iter().filter(|b| b.bag_id != 1).collect();
    inv_bags.sort_by_key(|b| b.slot);
    let mut free_cells: Vec<(i64, u8)> = Vec::new();
    for bag in &inv_bags {
        let cap = bag.capacity.max(5);
        for s in 0..cap {
            if !ch
                .items
                .iter()
                .any(|i| i.container == bag.bag_id && i.slot == s)
            {
                free_cells.push((bag.bag_id, s));
            }
        }
    }

    let to_grant = vec![(prod.item_code.clone(), prod.quantity.max(1))];
    if free_cells.len() < to_grant.len() {
        let ack = BillingUseItemAck {
            result: 52, // INVEN_FULL
            cash_items: acc.cash_items,
            items: Vec::new(),
        };
        sess.handle
            .send_event(BillingUseItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    let mut granted_wire = Vec::new();
    for ((code, count), (container, slot)) in to_grant.into_iter().zip(free_cells.into_iter()) {
        let uid = ch.alloc_item_uid();
        let rec = ItemRecord {
            uid,
            code: code.clone(),
            container,
            slot,
            count,
            durability: state.game_data.items.max_durability(&code),
            upgrade: 0xffff,
            quality: 0,
            rand_attrs: Vec::new(),
            dyes: Vec::new(),
        };
        granted_wire.push(rec.to_wire(UPDATE_OWNER));
        ch.items.push(rec);
    }

    acc.cash_items.remove(pos);
    let _ = state.db.save_account(&acc);
    let _ = state.db.save_character(&ch);

    let ack = BillingUseItemAck {
        result: 0,
        cash_items: acc.cash_items,
        items: granted_wire,
    };
    sess.handle
        .send_event(BillingUseItemAck::OPCODE, &ack.to_bytes(), corr);
}

/// `SellItemAllReq` -> `SellItemAllAck`.
pub fn handle_sell_item_all(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::commerce::SellItemAllAck;
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let ack = SellItemAllAck {
        result: 0,
        items: Vec::new(),
        cur_ar: ch.gold,
        repurchase: Vec::new(),
        deleted_item_uids: Vec::new(),
    };
    sess.handle
        .send_event(SellItemAllAck::OPCODE, &ack.to_bytes(), corr);
}

/// `BeautyShopCareReq` -> `BeautyShopCareAck`.
pub fn handle_beauty_shop_care(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::commerce::{BeautyShopCareAck, BeautyShopCareReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, BeautyShopCareReq::from_bytes(body)) else {
        return;
    };
    let Some(ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let ack = BeautyShopCareAck {
        result: 0,
        info: req.info,
        cur_ar: ch.gold,
        items: Vec::new(),
    };
    sess.handle
        .send_event(BeautyShopCareAck::OPCODE, &ack.to_bytes(), corr);
}

/// `RouletteRollDiceReq` -> grant AR reward and reply `RouletteRollDiceAck`.
pub fn handle_roulette_roll_dice(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::commerce::{RouletteRollDiceAck, RouletteRollDiceReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, RouletteRollDiceReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let reward_ar = i64::from(req.count.max(1)) * 500;
    ch.gold = ch.gold.saturating_add(reward_ar);
    let _ = state.db.save_character(&ch);
    let ack = RouletteRollDiceAck {
        result: 0,
        reward_id: 1,
        reward_type: 1,
        reward_rate: 1.0,
        jackpot_ar: 100_000,
        reward_count: req.count.max(1),
        reward_ar,
        reward_items: Vec::new(),
        notify: false,
        cur_ar: ch.gold,
    };
    sess.handle
        .send_event(RouletteRollDiceAck::OPCODE, &ack.to_bytes(), corr);
}

/// `PersonalShopBuyReq` -> atomic transfer of item + AR between stall seller and buyer.
pub fn handle_personal_shop_buy(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::stalls::{PersonalShopBuyAck, PersonalShopBuyReq};
    let (Some(buyer_id), Ok(req)) = (sess.char_id, PersonalShopBuyReq::from_bytes(body)) else {
        return;
    };
    let price = state.stalls.lock().get(&req.seller_uid).and_then(|s| {
        s.items
            .iter()
            .find(|(uid, _)| *uid == req.item_uid)
            .map(|(_, p)| *p)
    });
    let Some(price) = price else {
        let ack = PersonalShopBuyAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(PersonalShopBuyAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let (Some(mut buyer), Some(mut seller)) = (
        state.db.get_character(buyer_id).ok().flatten(),
        state.db.get_character(req.seller_uid).ok().flatten(),
    ) else {
        return;
    };
    if buyer.gold < price {
        let ack = PersonalShopBuyAck {
            result: 1,
            gold: buyer.gold,
            ..Default::default()
        };
        sess.handle
            .send_event(PersonalShopBuyAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    let Some(pos) = seller.items.iter().position(|i| i.uid == req.item_uid) else {
        return;
    };
    let mut item = seller.items.remove(pos);
    let slot = (0u8..30)
        .find(|&s| !buyer.items.iter().any(|i| i.container == 3 && i.slot == s))
        .unwrap_or(0);
    item.container = 3;
    item.slot = slot;
    let wire_item = item.to_wire(UPDATE_OWNER);
    buyer.items.push(item);
    buyer.gold -= price;
    seller.gold = seller.gold.saturating_add(price);
    let _ = state.db.save_character(&buyer);
    let _ = state.db.save_character(&seller);
    if let Some(stall) = state.stalls.lock().get_mut(&req.seller_uid) {
        stall.items.retain(|(uid, _)| *uid != req.item_uid);
    }
    let ack = PersonalShopBuyAck {
        result: 0,
        items: vec![wire_item],
        seller_uid: req.seller_uid,
        gold: buyer.gold,
        ..Default::default()
    };
    sess.handle
        .send_event(PersonalShopBuyAck::OPCODE, &ack.to_bytes(), corr);
}
