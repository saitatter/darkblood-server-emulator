// SPDX-License-Identifier: AGPL-3.0-only
//! Extended social, block-memo, item-inspect, second-password, party teaching, and trade/stall handlers.

use std::sync::Arc;

use darkblood_protocol::messages::commerce::{
    DeleteTradeItemAck, DeleteTradeItemReq, InsertTradeItemAck, InsertTradeItemReq,
};
use darkblood_protocol::messages::social::{
    FriendBlockListUpdateAck, FriendBlockListUpdateReq, RequestItemInfoAck, RequestItemInfoReq,
};
use darkblood_protocol::messages::stalls::{
    PersonalShopGetProductsAck, PersonalShopGetProductsReq, StallItem,
};
use darkblood_protocol::types::UPDATE_OWNER;

use crate::state::ServerState;
use crate::transport::GameSession;

pub fn handle_friend_block_update(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, FriendBlockListUpdateReq::from_bytes(body))
    else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(b) = ch.blocked.iter_mut().find(|b| b.uid == req.char_uid)
    {
        b.memo = req.memo.clone();
        let _ = state.db.save_character(&ch);
    }
    let ack = FriendBlockListUpdateAck {
        result: 0,
        char_uid: req.char_uid,
        memo: req.memo,
    };
    sess.handle
        .send_event(FriendBlockListUpdateAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_request_item_info(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = RequestItemInfoReq::from_bytes(body).unwrap_or_default();
    let item = state
        .db
        .get_character(req.target_char_uid)
        .ok()
        .flatten()
        .and_then(|ch| {
            ch.items
                .iter()
                .find(|i| darkblood_protocol::hashing::jhash(&i.code) == req.item_info_id)
                .map(|i| i.to_wire(ch.id))
        })
        .unwrap_or_default();
    let ack = RequestItemInfoAck {
        result: 0,
        char_uid: req.target_char_uid,
        item,
    };
    sess.handle
        .send_event(RequestItemInfoAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_insert_trade_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, InsertTradeItemReq::from_bytes(body)) else {
        return;
    };
    let mut trades = state.trades.lock();
    for t in trades.values_mut() {
        if t.initiator_id == char_id {
            if !t.initiator_items.contains(&req.item_uid) {
                t.initiator_items.push(req.item_uid);
            }
        } else if t.target_id == char_id && !t.target_items.contains(&req.item_uid) {
            t.target_items.push(req.item_uid);
        }
    }
    drop(trades);
    let items = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .and_then(|ch| {
            ch.items
                .iter()
                .find(|i| i.uid == req.item_uid)
                .map(|i| vec![i.to_wire(UPDATE_OWNER)])
        })
        .unwrap_or_default();
    let ack = InsertTradeItemAck { result: 0, items };
    sess.handle
        .send_event(InsertTradeItemAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_delete_trade_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DeleteTradeItemReq::from_bytes(body)) else {
        return;
    };
    let mut trades = state.trades.lock();
    for t in trades.values_mut() {
        if t.initiator_id == char_id {
            t.initiator_items.retain(|&u| u != req.item_uid);
        } else if t.target_id == char_id {
            t.target_items.retain(|&u| u != req.item_uid);
        }
    }
    drop(trades);
    let items = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .and_then(|ch| {
            ch.items
                .iter()
                .find(|i| i.uid == req.item_uid)
                .map(|i| vec![i.to_wire(UPDATE_OWNER)])
        })
        .unwrap_or_default();
    let ack = DeleteTradeItemAck { result: 0, items };
    sess.handle
        .send_event(DeleteTradeItemAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_personal_shop_get_products(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = PersonalShopGetProductsReq::from_bytes(body).unwrap_or_default();
    let stall = state.stalls.lock().get(&req.seller_uid).cloned();
    let (title, items) = if let Some(s) = stall {
        let seller = state.db.get_character(req.seller_uid).ok().flatten();
        let list: Vec<StallItem> = s
            .items
            .iter()
            .filter_map(|&(uid, price)| {
                let it = seller
                    .as_ref()?
                    .items
                    .iter()
                    .find(|i| i.uid == uid)?
                    .to_wire(req.seller_uid);
                Some(StallItem { item: it, price })
            })
            .collect();
        (s.title, list)
    } else {
        (String::new(), Vec::new())
    };
    let ack = PersonalShopGetProductsAck {
        result: 0,
        seller_uid: req.seller_uid,
        title,
        items,
        expire_time: 3600,
    };
    sess.handle
        .send_event(PersonalShopGetProductsAck::OPCODE, &ack.to_bytes(), corr);
}
