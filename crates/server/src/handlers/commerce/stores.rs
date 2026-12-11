// SPDX-License-Identifier: AGPL-3.0-only
//! NPC stores (buy, sell, repurchase, sell all), bag sell flags, durability reports, the beauty
//! shop and the roulette.

use std::sync::atomic::Ordering;

use darkblood_database::{CharacterRecord, ItemRecord};
use darkblood_protocol::REQUEST_HEADER_BYTES;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::commerce::{
    BeautyShopCareAck, BeautyShopCareReq, BuyItemAck, BuyItemReq, GetStoreInfoReq, RepurchaseItem,
    RepurchaseItemAck, RepurchaseItemReq, RouletteNoticeReq, RoulettePointInsertNot,
    RouletteRollDiceAck, RouletteRollDiceReq, SellItemAck, SellItemAllAck, SellItemAllReq,
    SellItemReq, StorageShareAck, StorageShareReq, StoreInfoAck, StoreRecord,
};
use darkblood_protocol::messages::events::RouletteManagerInfoAck;
use darkblood_protocol::messages::inventory::{
    AssignQuickslotAck, BagChangeSellEnableAck, BagChangeSellEnableReq, DragItemAck,
    DurabilityChangeAck, DurabilityChangeReq,
};
use darkblood_protocol::results;
use darkblood_protocol::types::{DEPOT_CONTAINER, EQUIPPED_CONTAINER, Item, UPDATE_OWNER};
use rand::Rng;

use crate::game::inventory::{
    add_gold, add_reward_items, clear_item_quickslots, has_room, spend_gold,
};
use crate::game::progression::now_secs;
use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_ROULETTE_MANAGER_INFO_REQ: u32 = 2390;
const ROULETTE_SPIN_COST: f32 = 100.0;
const ROULETTE_JACKPOT_FLOOR: i64 = 100_000;
const ROULETTE_SAVING_AR_RATE: f64 = 0.2;

/// `(id, type 0 money / 1 item, jackpot share or item, weight, notify)` (`roulette.lua`).
enum Reward {
    Money(f64),
    Item(&'static str),
}

const ROULETTE_REWARDS: [(&str, Reward, f64, bool); 12] = [
    ("moneyreward1", Reward::Money(0.99), 2.564102564e-8, true),
    ("moneyreward2", Reward::Money(0.50), 1.282051282e-6, true),
    ("moneyreward3", Reward::Money(0.25), 6.41025641e-6, true),
    ("moneyreward4", Reward::Money(0.10), 1.282051282e-5, true),
    ("moneyreward5", Reward::Money(0.05), 3.205128205e-4, true),
    ("moneyreward6", Reward::Money(0.01), 0.005128205128, false),
    ("itemreward7", Reward::Item("IRanAEtc150R435"), 0.12, false),
    ("itemreward8", Reward::Item("Igal1Cash6"), 0.18, false),
    ("itemreward9", Reward::Item("Isal1Cash1"), 0.21, false),
    ("itemreward10", Reward::Item("IRanAEtc150R436"), 0.15, false),
    ("itemreward11", Reward::Item("IhppmppFS173"), 0.153, false),
    (
        "itemreward12",
        Reward::Item("IhppmppFS172"),
        0.23153074,
        false,
    ),
];

/// Add 20% of spent AR (`DictRoulette:LoadSavingAr`) to the jackpot; returns the new pool.
pub fn contribute_roulette_jackpot(state: &ServerState, ar: i64) -> i64 {
    if ar > 0 {
        let add = ((ar as f64 * ROULETTE_SAVING_AR_RATE) as i64).max(1);
        return state.roulette_jackpot.fetch_add(add, Ordering::Relaxed) + add;
    }
    state.roulette_jackpot.load(Ordering::Relaxed)
}

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

fn buy_price(state: &ServerState, code: &str) -> i64 {
    state
        .game_data
        .items
        .fields
        .get(code)
        .map_or(0, |f| f.buy_price)
}

fn sell_price(state: &ServerState, code: &str) -> i64 {
    state
        .game_data
        .items
        .fields
        .get(code)
        .map_or(0, |f| f.sell_price)
}

/// Store record; the stock is clamped to `i16` (`-1` = unlimited).
pub fn store_record(
    state: &ServerState,
    item: &str,
    stock: i16,
    price: Option<i64>,
) -> StoreRecord {
    StoreRecord {
        item_hash: jhash(item),
        price: price.unwrap_or_else(|| buy_price(state, item)) as u32,
        stock,
        ..Default::default()
    }
}

fn repurchase_list(state: &ServerState, char_id: i64) -> Vec<RepurchaseItem> {
    state
        .repurchase
        .lock()
        .get(&char_id)
        .map(|v| {
            v.iter()
                .map(|(_, (rec, price, at))| RepurchaseItem {
                    item: rec.to_wire(&state.game_data, 0),
                    price: *price as i32,
                    sell_time: *at,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `2065 GetStoreInfoReq` -> `2066`.
fn handle_store_info(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let npc_id = GetStoreInfoReq::from_bytes(body).map_or(0, |r| r.npc_id);
    let items = state
        .game_data
        .economy
        .items_for_npc(npc_id)
        .map(|(_, i)| i)
        .unwrap_or_default();
    sess.reply(
        &StoreInfoAck {
            result: 0,
            npc_id,
            records: items
                .iter()
                .map(|(c, n)| store_record(state, c, *n, None))
                .collect(),
            repurchase: sess
                .char_id
                .map(|c| repurchase_list(state, c))
                .unwrap_or_default(),
        },
        corr,
    );
}

/// A store item by hash: the NPC's stores first, then every store.
fn store_item(state: &ServerState, store_id: u32, hash: u32) -> Option<(String, i16)> {
    let eco = &state.game_data.economy;
    let npc = eco
        .items_for_npc(store_id)
        .map(|(_, i)| i)
        .unwrap_or_default();
    npc.into_iter().find(|(c, _)| jhash(c) == hash).or_else(|| {
        eco.stores
            .values()
            .flatten()
            .find(|e| jhash(&e.item_code) == hash)
            .map(|e| (e.item_code.clone(), e.count))
    })
}

/// `2067 BuyItemReq` -> `2068`.
fn handle_buy(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let refuse = |result| BuyItemAck {
        result,
        ..Default::default()
    };
    let Some(mut ch) = current(state, sess) else {
        return sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
    };
    let req = BuyItemReq::from_bytes(body).unwrap_or_default();
    let Some((code, stock)) = store_item(state, req.store_id as u32, req.item_id as u32) else {
        return sess.reply(&refuse(results::INVEN_ITEM_NOT_FOUND), corr);
    };
    let count = req.count.max(1);
    let grant = vec![(code.clone(), u32::from(count))];
    if crate::game::inventory::free_bag_slots(&ch).is_some()
        && !has_room(&state.game_data, &ch, &grant)
    {
        return sess.reply(&refuse(results::INVEN_FULL), corr);
    }
    let unit = buy_price(state, &code);
    let cost = unit * i64::from(count);
    if !spend_gold(&mut ch, cost) {
        return sess.reply(&refuse(results::NOT_ENOUGH_AR), corr);
    }
    if cost > 0 {
        contribute_roulette_jackpot(state, cost);
    }
    let stored = add_reward_items(&state.game_data, &mut ch, &grant);
    let _ = state.db.save_character(&ch);
    let mut raw = [0u8; 32];
    let rec = store_record(state, &code, stock, Some(unit)).to_bytes();
    raw[..rec.len().min(32)].copy_from_slice(&rec[..rec.len().min(32)]);
    sess.reply(
        &BuyItemAck {
            result: 0,
            store_record: raw,
            npc_id: req.store_id as u32,
            gold: ch.gold,
            items: stored
                .iter()
                .map(|&i| ch.items[i].to_wire(&state.game_data, UPDATE_OWNER))
                .collect(),
            item_id: jhash(&code),
            item_num: count,
            pvp_point: ch.pvp_points,
            league_point: ch.league_points as i32,
        },
        corr,
    );
}

fn clear_sold_quickslots(sess: &GameSession, slots: &[u8]) {
    for &slot_num in slots {
        sess.send(&AssignQuickslotAck {
            result: 0,
            slot_type: 0,
            slot_num,
            ref_id: -1,
            ref_uid: -1,
        });
    }
    if !slots.is_empty() {
        sess.send(&DragItemAck::default());
    }
}

/// `2069 SellItemReq` -> `2070`: the sold stack can be bought back (`2071`).
fn handle_sell(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let refuse = |result| SellItemAck {
        result,
        ..Default::default()
    };
    let Some(mut ch) = current(state, sess) else {
        return sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
    };
    let req = SellItemReq::from_bytes(body).unwrap_or_default();
    let Some(pos) = ch.items.iter().position(|i| i.uid == req.item_uid) else {
        return sess.reply(&refuse(results::INVEN_ITEM_NOT_FOUND), corr);
    };
    let target = ch.items[pos].clone();
    let del = req.count.max(1).min(target.count);
    let whole = target.count <= del;
    let mut sold = target.clone();
    sold.count = del;
    let (update, cleared) = if whole {
        ch.items.remove(pos);
        let empty = Item {
            uid: -1,
            ..Item::vacated_slot(target.container, target.slot, UPDATE_OWNER)
        };
        (empty, clear_item_quickslots(&mut ch, target.uid))
    } else {
        ch.items[pos].count -= del;
        (
            ch.items[pos].to_wire(&state.game_data, UPDATE_OWNER),
            Vec::new(),
        )
    };
    let earned = sell_price(state, &target.code) * i64::from(del);
    ch.gold += earned;
    if !whole {
        sold.uid = ch.alloc_item_uid();
    }
    let _ = state.db.save_character(&ch);
    let at = now_secs();
    state
        .repurchase
        .lock()
        .entry(ch.id)
        .or_default()
        .push((sold.uid, (sold.clone(), earned, at)));
    sess.reply(
        &SellItemAck {
            result: 0,
            items: vec![update],
            gold: ch.gold,
            repurchase_item: sold.to_wire(&state.game_data, 0),
            repurchase_price: earned as i32,
            sell_time: at,
            expired_uids: Vec::new(),
        },
        corr,
    );
    clear_sold_quickslots(sess, &cleared);
}

/// `2071 RepurchaseItemReq` -> `2072`: buy a sold item back at its sale price.
fn handle_repurchase(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let refuse = |result| RepurchaseItemAck {
        result,
        ..Default::default()
    };
    let Some(mut ch) = current(state, sess) else {
        return sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
    };
    let uid = RepurchaseItemReq::from_bytes(body).map_or(0, |r| r.item_uid);
    let entry = state
        .repurchase
        .lock()
        .get(&ch.id)
        .and_then(|v| v.iter().find(|(u, _)| *u == uid).map(|(_, e)| e.clone()));
    let Some((sold, price, _)) = entry else {
        return sess.reply(&refuse(results::INVEN_ITEM_NOT_FOUND), corr);
    };
    if ch.gold < price {
        return sess.reply(&refuse(results::NOT_ENOUGH_AR), corr);
    }
    let rewards = vec![(sold.code.clone(), u32::from(sold.count))];
    if crate::game::inventory::free_bag_slots(&ch) == Some(0)
        && crate::game::inventory::slots_needed(&state.game_data, Some(&ch), &rewards) > 0
    {
        return sess.reply(&refuse(results::INVEN_FULL), corr);
    }
    let added = add_reward_items(&state.game_data, &mut ch, &rewards);
    if added.is_empty() {
        return sess.reply(&refuse(results::INVEN_FULL), corr);
    }
    for &i in &added {
        ch.items[i].durability = sold.durability;
        ch.items[i].upgrade = sold.upgrade;
        ch.items[i].quality = sold.quality;
    }
    if let Some(v) = state.repurchase.lock().get_mut(&ch.id) {
        v.retain(|(u, _)| *u != uid);
    }
    ch.gold -= price;
    let _ = state.db.save_character(&ch);
    sess.reply(
        &RepurchaseItemAck {
            result: 0,
            item_uid: uid,
            items: added
                .iter()
                .map(|&i| ch.items[i].to_wire(&state.game_data, UPDATE_OWNER))
                .collect(),
            gold: ch.gold,
        },
        corr,
    );
}

/// `2592 BagChangeSellEnableReq` (optional request prefix) -> `2593`.
fn handle_bag_sell_enable(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let stripped = if body.len() >= 4 && body[..4] == REQUEST_HEADER_BYTES {
        &body[4..]
    } else {
        body
    };
    let Ok(req) = BagChangeSellEnableReq::from_bytes(stripped) else {
        return sess.reply(
            &BagChangeSellEnableAck {
                result: results::INVALID_STATE,
                ..Default::default()
            },
            corr,
        );
    };
    let result = match current(state, sess) {
        None => results::NO_EXIST_CHAR,
        Some(mut ch) => match ch.bags.iter_mut().find(|b| b.bag_id == req.bag_id) {
            None => results::INVEN_ITEM_NOT_FOUND,
            Some(b) => {
                b.sell_enabled = req.enabled;
                let _ = state.db.save_character(&ch);
                results::OK
            }
        },
    };
    sess.reply(
        &BagChangeSellEnableAck {
            result,
            bag_uid: req.bag_id,
            enabled: req.enabled,
        },
        corr,
    );
}

/// `2590 SellItemAllReq` -> `2591`: sell everything with a price in the bags marked for selling.
fn handle_sell_all(state: &ServerState, sess: &GameSession, corr: u64) {
    let Some(mut ch) = current(state, sess) else {
        return sess.reply(
            &SellItemAllAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
    };
    let bags: Vec<i64> = ch
        .bags
        .iter()
        .filter(|b| b.bag_id != EQUIPPED_CONTAINER && b.bag_id != DEPOT_CONTAINER && b.sell_enabled)
        .map(|b| b.bag_id)
        .collect();
    let at = now_secs();
    let (mut updates, mut repurchase, mut deleted) = (Vec::new(), Vec::new(), Vec::new());
    let mut earned = 0;
    let mut kept: Vec<ItemRecord> = Vec::new();
    let mut sold_entries = Vec::new();
    for item in std::mem::take(&mut ch.items) {
        let price = sell_price(state, &item.code) * i64::from(item.count);
        if !bags.contains(&item.container) || price <= 0 {
            kept.push(item);
            continue;
        }
        repurchase.push(RepurchaseItem {
            item: item.to_wire(&state.game_data, 0),
            price: price as i32,
            sell_time: at,
        });
        updates.push(Item {
            uid: -1,
            ..Item::vacated_slot(item.container, item.slot, UPDATE_OWNER)
        });
        deleted.push(item.uid);
        earned += price;
        sold_entries.push((item.uid, (item, price, at)));
    }
    ch.items = kept;
    if !deleted.is_empty() {
        add_gold(&mut ch, earned);
        ch.quickslots
            .retain(|q| !(q.kind == 0 && deleted.contains(&q.ref_uid)));
        let _ = state.db.save_character(&ch);
        state
            .repurchase
            .lock()
            .entry(ch.id)
            .or_default()
            .extend(sold_entries);
    }
    sess.reply(
        &SellItemAllAck {
            result: 0,
            items: updates,
            cur_ar: ch.gold,
            repurchase,
            deleted_item_uids: deleted,
        },
        corr,
    );
}

/// `2143 DurabilityChangeReq` -> `2144`: durability reports (clamped to the table maximum).
fn handle_durability_change(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = DurabilityChangeReq::from_bytes(body).unwrap_or_default();
    let mut broken = Vec::new();
    if let Some(mut ch) = current(state, sess)
        && !req.durabilities.is_empty()
    {
        let mut changed = false;
        for (&uid, &d) in &req.durabilities {
            if let Some(item) = ch.items.iter_mut().find(|i| i.uid == uid) {
                let mut v = d.max(0.0);
                if let Some(max) = state.game_data.items.durability(&item.code) {
                    v = v.min(max);
                }
                item.durability = Some(v);
                changed = true;
                if v <= 0.0 {
                    broken.push(uid);
                }
            }
        }
        if changed {
            let _ = state.db.save_character(&ch);
        }
    }
    sess.reply(
        &DurabilityChangeAck {
            result: 0,
            changed_item_uids: broken,
        },
        corr,
    );
}

/// `2386 RouletteRollDiceReq` -> `2387`: one spin (money from the jackpot or an item).
fn handle_roulette_roll(state: &ServerState, sess: &GameSession, corr: u64) {
    let mut ch = current(state, sess);
    let total: f64 = ROULETTE_REWARDS.iter().map(|r| r.2).sum();
    let mut pick = rand::thread_rng().r#gen::<f64>() * total;
    let entry = ROULETTE_REWARDS
        .iter()
        .find(|r| {
            pick -= r.2;
            pick < 0.0
        })
        .unwrap_or(&ROULETTE_REWARDS[ROULETTE_REWARDS.len() - 1]);
    let (id, reward, _, notify) = entry;
    let (mut reward_type, mut rate, mut reward_ar, mut reward_items, mut count) =
        (0, 0.0f32, 0i64, Vec::new(), 0);
    let mut wire = Vec::new();
    match reward {
        Reward::Money(share) => {
            rate = *share as f32;
            let pool = state.roulette_jackpot.load(Ordering::Relaxed);
            reward_ar = ((pool as f64 * share) as i64).max(1);
            state.roulette_jackpot.store(
                (pool - reward_ar).max(ROULETTE_JACKPOT_FLOOR),
                Ordering::Relaxed,
            );
            if let Some(c) = ch.as_mut() {
                add_gold(c, reward_ar);
            }
        }
        Reward::Item(code) => {
            reward_type = 1;
            reward_items.push((*code).to_owned());
            count = 1;
            if let Some(c) = ch.as_mut() {
                let stored = add_reward_items(&state.game_data, c, &[((*code).to_owned(), 1)]);
                wire = stored
                    .iter()
                    .map(|&i| c.items[i].to_wire(&state.game_data, UPDATE_OWNER))
                    .collect();
            }
        }
    }
    let mut pts = ch
        .as_ref()
        .map_or(ROULETTE_SPIN_COST, |c| c.roulette_points);
    if pts >= ROULETTE_SPIN_COST {
        pts = (pts - ROULETTE_SPIN_COST).max(0.0);
    }
    if let Some(c) = ch.as_mut() {
        c.roulette_points = pts;
        let _ = state.db.save_character(c);
    }
    sess.reply(
        &RouletteRollDiceAck {
            result: 0,
            reward_id: jhash(id),
            reward_type,
            reward_rate: rate,
            jackpot_ar: state.roulette_jackpot.load(Ordering::Relaxed),
            reward_count: count,
            reward_ar,
            reward_items,
            notify: *notify,
            cur_ar: ch.as_ref().map_or(0, |c| c.gold),
        },
        corr,
    );
    if !wire.is_empty() {
        sess.send(&DragItemAck {
            result: 0,
            items: wire,
        });
    }
    sess.send(&RoulettePointInsertNot {
        roulette_points: pts,
    });
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        GetStoreInfoReq::OPCODE => handle_store_info(state, sess, corr, body),
        BuyItemReq::OPCODE => handle_buy(state, sess, corr, body),
        SellItemReq::OPCODE => handle_sell(state, sess, corr, body),
        RepurchaseItemReq::OPCODE => handle_repurchase(state, sess, corr, body),
        BagChangeSellEnableReq::OPCODE => handle_bag_sell_enable(state, sess, corr, body),
        SellItemAllReq::OPCODE => handle_sell_all(state, sess, corr),
        DurabilityChangeReq::OPCODE => handle_durability_change(state, sess, corr, body),
        OPCODE_ROULETTE_MANAGER_INFO_REQ => {
            sess.reply(
                &RouletteManagerInfoAck {
                    manager_id: 1,
                    active: true,
                    jackpot_ar: state.roulette_jackpot.load(Ordering::Relaxed),
                },
                corr,
            );
            if let Some(ch) = current(state, sess) {
                sess.send(&RoulettePointInsertNot {
                    roulette_points: ch.roulette_points,
                });
            }
        }
        RouletteRollDiceReq::OPCODE => handle_roulette_roll(state, sess, corr),
        RouletteNoticeReq::OPCODE => {
            let pts = current(state, sess).map_or(ROULETTE_SPIN_COST, |c| c.roulette_points);
            sess.send(&RoulettePointInsertNot {
                roulette_points: pts,
            });
        }
        BeautyShopCareReq::OPCODE => {
            let req = BeautyShopCareReq::from_bytes(body).unwrap_or_default();
            let mut cur_ar = 0;
            if let Some(mut ch) = current(state, sess) {
                cur_ar = ch.gold;
                ch.beauty_style_slots = req.info.style_slots.clone();
                let _ = state.db.save_character(&ch);
            }
            sess.reply(
                &BeautyShopCareAck {
                    result: 0,
                    info: req.info,
                    cur_ar,
                    items: Vec::new(),
                },
                corr,
            );
        }
        // Not implemented: refused rather than a success that changes nothing.
        StorageShareReq::OPCODE => sess.reply(
            &StorageShareAck {
                result: results::INVALID_STATE as _,
                items: Vec::new(),
            },
            corr,
        ),
        _ => return false,
    }
    true
}
