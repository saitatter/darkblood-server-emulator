// SPDX-License-Identifier: AGPL-3.0-only
//! Personal stalls (`2340`/`2342`/`5242`/`6021`), the broker (`2262`..`2272`) and sell-all
//! options (`2586`/`2588`).
//!
//! Stall items stay in the seller's bags until bought. Broker listings leave the seller's bags
//! and persist in the database (the Python server kept them in memory).

use darkblood_database::{BrokerListingRecord, CharacterRecord, ItemRecord};
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::inventory::DragItemAck;
use darkblood_protocol::messages::stalls::{
    BrokerBuyItemAck, BrokerBuyItemReq, BrokerCancelAck, BrokerCancelReq, BrokerListAck,
    BrokerListReq, BrokerMyListAck, BrokerMyListReq, BrokerPriceAck, BrokerPriceReq, BrokerProduct,
    BrokerRegistItemAck, BrokerRegistItemReq, PersonalShopBuyAck, PersonalShopBuyReq,
    PersonalShopChangeNot, PersonalShopCloseAck, PersonalShopCloseNot, PersonalShopCloseReq,
    PersonalShopGetProductsAck, PersonalShopGetProductsReq, PersonalShopOpenAck,
    PersonalShopOpenReq, PersonalShopStartNot, SaleByBulkOptionAck, SaleByBulkOptionReq,
    SaleByBulkRegistAck, SaleByBulkRegistReq, StallItem as WireStallItem,
};
use darkblood_protocol::results;
use darkblood_protocol::types::{Item, UPDATE_OWNER};

use crate::game::inventory::{add_reward_items, free_cells, slots_needed};
use crate::game::progression::now_secs;
use crate::state::{PersonalStall, ServerState, StallItem};
use crate::transport::GameSession;

const STALL_EXPIRE_SECONDS: i32 = 86_400;
const BROKER_PAGE_SIZE: usize = 20;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

/// Notify the seller's channel (same layer), excluding the seller.
fn broadcast_square<M: darkblood_protocol::Message>(state: &ServerState, char_id: i64, msg: &M) {
    if let Some(p) = state.online_player(char_id) {
        state.broadcast_square_msg(p.square_id, Some(p.layer_id), msg, Some(char_id));
    }
}

/// Copy equipment attributes of a moved item (durability, enhancement, quality).
fn copy_equipment_fields(to: &mut ItemRecord, from: &ItemRecord) {
    to.durability = from.durability;
    to.upgrade = from.upgrade;
    to.quality = from.quality;
}

fn stall_wire(state: &ServerState, stall: &PersonalStall) -> Vec<WireStallItem> {
    stall
        .items
        .iter()
        .map(|s| {
            let mut rec = s.record.clone();
            rec.count = s.count;
            WireStallItem {
                item: rec.to_wire(&state.game_data, UPDATE_OWNER),
                price: s.price,
            }
        })
        .collect()
}

/// `2340 PersonalShopOpenReq` -> `2341`, `5254 PersonalShopStartNot` to the channel.
fn handle_open(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(ch) = current(state, sess) else {
        return sess.reply(
            &PersonalShopOpenAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
    };
    let req = PersonalShopOpenReq::from_bytes(body).unwrap_or_default();
    let mut items = Vec::new();
    let mut valid = true;
    for o in &req.items {
        let count = o.count.max(1);
        match ch.items.iter().find(|i| i.uid == o.item_uid) {
            Some(inv) if i32::from(inv.count) >= count => items.push(StallItem {
                item_uid: o.item_uid,
                count: count as u16,
                price: o.price.max(0),
                record: inv.clone(),
            }),
            _ => valid = false,
        }
    }
    let square_id = state.online_player(ch.id).map_or(1, |p| p.square_id);
    let mut stalls = state.stalls.lock();
    if !valid || stalls.contains_key(&ch.id) {
        drop(stalls);
        return sess.reply(
            &PersonalShopOpenAck {
                result: results::INVALID_STATE,
                ..Default::default()
            },
            corr,
        );
    }
    let title = if req.title.is_empty() {
        format!("{}'s Stall", ch.name)
    } else {
        req.title
    };
    let stall = PersonalStall {
        owner_uid: ch.id,
        owner_name: ch.name.clone(),
        title: title.clone(),
        items,
        square_id,
        opened_at: now_secs(),
        expire_seconds: STALL_EXPIRE_SECONDS,
    };
    let wire = stall_wire(state, &stall);
    stalls.insert(ch.id, stall);
    drop(stalls);
    sess.reply(
        &PersonalShopOpenAck {
            result: 0,
            owner_uid: ch.id,
            items: wire,
            expire_time: STALL_EXPIRE_SECONDS,
            title: title.clone(),
            ..Default::default()
        },
        corr,
    );
    broadcast_square(
        state,
        ch.id,
        &PersonalShopStartNot {
            seller_uid: ch.id,
            title,
        },
    );
}

/// Why a stall purchase is refused, if it is.
fn stall_refusal(
    state: &ServerState,
    item: &StallItem,
    count: u16,
    buyer: &CharacterRecord,
    seller: Option<&CharacterRecord>,
) -> Option<&'static str> {
    if count == 0 {
        return Some("invalid count");
    }
    if buyer.gold < item.price * i64::from(count) {
        return Some("insufficient gold");
    }
    if free_cells(buyer).len()
        < slots_needed(
            &state.game_data,
            Some(buyer),
            &[(item.record.code.clone(), u32::from(count))],
        )
    {
        return Some("inventory full");
    }
    let seller_item = seller?.items.iter().find(|i| i.uid == item.item_uid);
    match seller_item {
        Some(s) if s.code == item.record.code && s.count >= count => None,
        _ => Some("insufficient seller stock"),
    }
}

/// `5242 PersonalShopBuyReq` -> `5243`: the seller is credited and the item moves.
fn handle_buy(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let refuse = |result| PersonalShopBuyAck {
        result,
        ..Default::default()
    };
    let Some(mut buyer) = current(state, sess) else {
        return sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
    };
    let req = PersonalShopBuyReq::from_bytes(body).unwrap_or_default();
    let mut stalls = state.stalls.lock();
    let Some(stall) = stalls.get_mut(&req.seller_uid) else {
        drop(stalls);
        return sess.reply(&refuse(results::INVALID_STATE), corr);
    };
    let Some(pos) = stall.items.iter().position(|i| i.item_uid == req.item_uid) else {
        drop(stalls);
        return sess.reply(&refuse(results::INVALID_STATE), corr);
    };
    let count = (req.count.max(0) as u16).min(stall.items[pos].count);
    let mut seller = state.db.get_character(req.seller_uid).ok().flatten();
    if seller.as_ref().is_some_and(|s| s.id == buyer.id)
        || stall_refusal(state, &stall.items[pos], count, &buyer, seller.as_ref()).is_some()
    {
        drop(stalls);
        return sess.reply(&refuse(results::INVALID_STATE), corr);
    }
    let Some(seller) = seller.as_mut() else {
        return;
    };
    let item = stall.items[pos].clone();
    let cost = item.price * i64::from(count);
    buyer.gold -= cost;
    seller.gold += cost;
    let stored = add_reward_items(
        &state.game_data,
        &mut buyer,
        &[(item.record.code.clone(), u32::from(count))],
    );
    if state
        .game_data
        .items
        .stack_limit(&item.record.code)
        .unwrap_or(1)
        <= 1
    {
        for &i in &stored {
            copy_equipment_fields(&mut buyer.items[i], &item.record);
        }
    }
    if let Some(sp) = seller.items.iter().position(|i| i.uid == item.item_uid) {
        if seller.items[sp].count <= count {
            seller.items.remove(sp);
        } else {
            seller.items[sp].count -= count;
        }
    }
    if item.count <= count {
        stall.items.remove(pos);
    } else {
        stall.items[pos].count -= count;
    }
    let remaining = stall_wire(state, stall);
    let change = PersonalShopChangeNot {
        seller_uid: req.seller_uid,
        title: stall.title.clone(),
        item_count: stall.items.len() as i32,
    };
    drop(stalls);
    let _ = state.db.save_characters_atomic(&[&buyer, seller]);
    sess.reply(
        &PersonalShopBuyAck {
            result: 0,
            items: stored
                .iter()
                .map(|&i| buyer.items[i].to_wire(&state.game_data, UPDATE_OWNER))
                .collect(),
            seller_uid: req.seller_uid,
            stall_items: remaining,
            gold: buyer.gold,
            ..Default::default()
        },
        corr,
    );
    broadcast_square(state, buyer.id, &change);
}

/// Close a character's stall (also on logout); returns whether one was open.
pub fn close_stall(state: &ServerState, char_id: i64) -> bool {
    let closed = state.stalls.lock().remove(&char_id).is_some();
    if closed {
        broadcast_square(
            state,
            char_id,
            &PersonalShopCloseNot {
                seller_uid: char_id,
            },
        );
    }
    closed
}

fn broker_product(state: &ServerState, l: &BrokerListingRecord, now: i64) -> BrokerProduct {
    BrokerProduct {
        item: l.item.to_wire(&state.game_data, UPDATE_OWNER),
        price: l.price,
        seller_name: l.seller_name.clone(),
        expire_time: (l.expires_at() - now).max(0) as i32,
        unit_price: l.price / i64::from(l.item.count.max(1)),
        listing_id: l.id,
    }
}

fn my_listings(state: &ServerState, char_id: i64) -> Vec<BrokerProduct> {
    let now = now_secs();
    state
        .db
        .list_broker()
        .unwrap_or_default()
        .iter()
        .filter(|l| l.seller_id == char_id)
        .map(|l| broker_product(state, l, now))
        .collect()
}

/// A listing by id, or by the listed item's uid.
fn find_listing(state: &ServerState, key: i64) -> Option<BrokerListingRecord> {
    let all = state.db.list_broker().unwrap_or_default();
    let by_id = all.iter().find(|l| l.id == key).cloned();
    by_id.or_else(|| all.into_iter().find(|l| l.item.uid == key))
}

/// `2266 BrokerRegistItemReq` -> `2267`: the whole stack leaves the bags.
fn handle_broker_register(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(mut ch) = current(state, sess) else {
        return sess.reply(
            &BrokerRegistItemAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
    };
    let req = BrokerRegistItemReq::from_bytes(body).unwrap_or_default();
    let _guard = state.broker_prices.lock();
    let Some(pos) = ch
        .items
        .iter()
        .position(|i| i.uid == req.item_uid && i.count > 0)
    else {
        return sess.reply(
            &BrokerRegistItemAck {
                result: results::INVALID_STATE,
                cur_ar: ch.gold,
                ..Default::default()
            },
            corr,
        );
    };
    let item = ch.items.remove(pos);
    let listing = BrokerListingRecord {
        id: 0,
        seller_id: ch.id,
        seller_name: ch.name.clone(),
        price: req.price,
        item: item.clone(),
        created_at: now_secs(),
        period_hours: 24,
    };
    let ok = state.db.add_broker_listing(listing).is_ok();
    drop(_guard);
    if ok {
        let _ = state.db.save_character(&ch);
        state
            .broker_prices
            .lock()
            .entry(jhash(&item.code))
            .or_default()
            .push(req.price);
    }
    sess.reply(
        &BrokerRegistItemAck {
            result: if ok {
                results::OK
            } else {
                results::INVALID_STATE
            },
            cur_ar: ch.gold,
            items: if ok {
                vec![Item::vacated_slot(item.container, item.slot, UPDATE_OWNER)]
            } else {
                Vec::new()
            },
            my_products: if ok {
                my_listings(state, ch.id)
            } else {
                Vec::new()
            },
        },
        corr,
    );
}

/// `2268 BrokerBuyItemReq` -> `2269`, items by `2037`.
fn handle_broker_buy(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(mut buyer) = current(state, sess) else {
        return sess.reply(
            &BrokerBuyItemAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
    };
    let key = BrokerBuyItemReq::from_bytes(body).map_or(0, |r| r.listing_id);
    let guard = state.broker_prices.lock();
    let listing = find_listing(state, key).filter(|l| {
        l.expires_at() > now_secs()
            && l.seller_id != buyer.id
            && buyer.gold >= l.price
            && free_cells(&buyer).len()
                >= slots_needed(
                    &state.game_data,
                    Some(&buyer),
                    &[(l.item.code.clone(), u32::from(l.item.count))],
                )
    });
    let Some(l) = listing else {
        drop(guard);
        return sess.reply(
            &BrokerBuyItemAck {
                result: results::INVALID_STATE,
                gold: buyer.gold,
                item_uid: 0,
            },
            corr,
        );
    };
    buyer.gold -= l.price;
    let stored = add_reward_items(
        &state.game_data,
        &mut buyer,
        &[(l.item.code.clone(), u32::from(l.item.count))],
    );
    for &i in &stored {
        copy_equipment_fields(&mut buyer.items[i], &l.item);
    }
    let mut seller = state.db.get_character(l.seller_id).ok().flatten();
    if let Some(s) = seller.as_mut() {
        s.gold += l.price;
    }
    let _ = state.db.remove_broker_listing(l.id);
    let mut chars: Vec<&CharacterRecord> = vec![&buyer];
    chars.extend(seller.as_ref());
    let _ = state.db.save_characters_atomic(&chars);
    drop(guard);
    sess.reply(
        &BrokerBuyItemAck {
            result: results::OK,
            gold: buyer.gold,
            item_uid: l.item.uid,
        },
        corr,
    );
    if !stored.is_empty() {
        sess.send(&DragItemAck {
            result: 0,
            items: stored
                .iter()
                .map(|&i| buyer.items[i].to_wire(&state.game_data, UPDATE_OWNER))
                .collect(),
        });
    }
}

/// `2270 BrokerCancelReq` -> `2271`: the seller gets the item back (`2037`).
fn handle_broker_cancel(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let key = BrokerCancelReq::from_bytes(body).map_or(0, |r| r.listing_id);
    let Some(mut ch) = current(state, sess) else {
        return sess.reply(
            &BrokerCancelAck {
                result: results::NO_EXIST_CHAR,
                item_uid: key,
            },
            corr,
        );
    };
    let guard = state.broker_prices.lock();
    let listing = find_listing(state, key).filter(|l| {
        l.seller_id == ch.id
            && free_cells(&ch).len()
                >= slots_needed(
                    &state.game_data,
                    Some(&ch),
                    &[(l.item.code.clone(), u32::from(l.item.count))],
                )
    });
    let mut stored = Vec::new();
    if let Some(l) = &listing {
        stored = add_reward_items(
            &state.game_data,
            &mut ch,
            &[(l.item.code.clone(), u32::from(l.item.count))],
        );
        for &i in &stored {
            copy_equipment_fields(&mut ch.items[i], &l.item);
        }
        let _ = state.db.remove_broker_listing(l.id);
        let _ = state.db.save_character(&ch);
    }
    drop(guard);
    sess.reply(
        &BrokerCancelAck {
            result: if listing.is_some() {
                results::OK
            } else {
                results::INVALID_STATE
            },
            item_uid: key,
        },
        corr,
    );
    if !stored.is_empty() {
        sess.send(&DragItemAck {
            result: 0,
            items: stored
                .iter()
                .map(|&i| ch.items[i].to_wire(&state.game_data, UPDATE_OWNER))
                .collect(),
        });
    }
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        PersonalShopOpenReq::OPCODE => handle_open(state, sess, corr, body),
        PersonalShopBuyReq::OPCODE => handle_buy(state, sess, corr, body),
        PersonalShopCloseReq::OPCODE => {
            let char_id = sess.char_id.unwrap_or(0);
            let ok = close_stall(state, char_id);
            sess.reply(
                &PersonalShopCloseAck {
                    result: if ok {
                        results::OK
                    } else {
                        results::INVALID_STATE
                    },
                    owner_uid: char_id,
                },
                corr,
            );
        }
        PersonalShopGetProductsReq::OPCODE => {
            let seller_uid =
                PersonalShopGetProductsReq::from_bytes(body).map_or(0, |r| r.seller_uid);
            let stall = state.stalls.lock().get(&seller_uid).cloned();
            let ack = match stall {
                Some(s) => PersonalShopGetProductsAck {
                    result: 0,
                    seller_uid,
                    title: s.title.clone(),
                    items: stall_wire(state, &s),
                    expire_time: s.expire_seconds,
                },
                None => PersonalShopGetProductsAck {
                    result: 1,
                    seller_uid,
                    ..Default::default()
                },
            };
            sess.reply(&ack, corr);
        }
        BrokerListReq::OPCODE => {
            let req = BrokerListReq::from_bytes(body).unwrap_or_default();
            let now = now_secs();
            let needle = req.filter_name.to_lowercase();
            let all: Vec<BrokerListingRecord> = state
                .db
                .list_broker()
                .unwrap_or_default()
                .into_iter()
                .filter(|l| l.expires_at() > now)
                .filter(|l| {
                    needle.is_empty()
                        || l.item.code.to_lowercase().contains(&needle)
                        || l.seller_name.to_lowercase().contains(&needle)
                })
                .collect();
            let start = usize::try_from(req.page).unwrap_or(0) * BROKER_PAGE_SIZE;
            sess.reply(
                &BrokerListAck {
                    result: 0,
                    products: all
                        .iter()
                        .skip(start)
                        .take(BROKER_PAGE_SIZE)
                        .map(|l| broker_product(state, l, now))
                        .collect(),
                    page: req.page,
                    total_count: all.len() as i32,
                },
                corr,
            );
        }
        BrokerMyListReq::OPCODE => sess.reply(
            &BrokerMyListAck {
                result: 0,
                products: my_listings(state, sess.char_id.unwrap_or(0)),
            },
            corr,
        ),
        BrokerRegistItemReq::OPCODE => handle_broker_register(state, sess, corr, body),
        BrokerBuyItemReq::OPCODE => handle_broker_buy(state, sess, corr, body),
        BrokerCancelReq::OPCODE => handle_broker_cancel(state, sess, corr, body),
        BrokerPriceReq::OPCODE => {
            let item = BrokerPriceReq::from_bytes(body).map_or(0, |r| r.item_id as u32);
            let (avg, min) = state
                .broker_prices
                .lock()
                .get(&item)
                .filter(|p| !p.is_empty())
                .map_or((0, 0), |p| {
                    (
                        p.iter().sum::<i64>() / p.len() as i64,
                        *p.iter().min().unwrap_or(&0),
                    )
                });
            sess.reply(
                &BrokerPriceAck {
                    result: 0,
                    avg_price: avg,
                    min_price: min,
                },
                corr,
            );
        }
        SaleByBulkOptionReq::OPCODE => {
            let req = SaleByBulkOptionReq::from_bytes(body).unwrap_or_default();
            let mut opts = Default::default();
            if let Some(mut ch) = current(state, sess) {
                ch.sale_by_bulk_options.insert(req.equip_idx, req.enable);
                let _ = state.db.save_character(&ch);
                opts = ch.sale_by_bulk_options.clone().into_iter().collect();
            }
            sess.reply(
                &SaleByBulkOptionAck {
                    result: 0,
                    sell_equip_info: opts,
                },
                corr,
            );
        }
        SaleByBulkRegistReq::OPCODE => {
            let req = SaleByBulkRegistReq::from_bytes(body).unwrap_or_default();
            let mut custom = Vec::new();
            if let Some(mut ch) = current(state, sess) {
                let list = &mut ch.sale_by_bulk_custom;
                if req.is_add && !list.contains(&req.reg_item_id) {
                    list.push(req.reg_item_id);
                } else if !req.is_add {
                    list.retain(|&v| v != req.reg_item_id);
                }
                custom = list.clone();
                let _ = state.db.save_character(&ch);
            }
            sess.reply(
                &SaleByBulkRegistAck {
                    result: 0,
                    custom_item_list: custom,
                },
                corr,
            );
        }
        _ => return false,
    }
    true
}
