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

/// `2586 SaleByBulkOptionReq` -> `2587 SaleByBulkOptionAck`.
pub fn handle_sale_by_bulk_option(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::stalls::{SaleByBulkOptionAck, SaleByBulkOptionReq};
    use std::collections::BTreeMap;
    let req = SaleByBulkOptionReq::from_bytes(body).unwrap_or_default();
    let mut opts: BTreeMap<i16, bool> = BTreeMap::new();
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.bulk_sell_options
            .insert(req.equip_idx as u32, req.enable);
        let _ = state.db.save_character(&ch);
        for (&k, &v) in &ch.bulk_sell_options {
            opts.insert(k as i16, v);
        }
    }
    let ack = SaleByBulkOptionAck {
        result: 0,
        sell_equip_info: opts,
    };
    sess.handle
        .send_event(SaleByBulkOptionAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2588 SaleByBulkRegistReq` -> `2589 SaleByBulkRegistAck`.
pub fn handle_sale_by_bulk_regist(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::stalls::{SaleByBulkRegistAck, SaleByBulkRegistReq};
    let req = SaleByBulkRegistReq::from_bytes(body).unwrap_or_default();
    let mut custom = Vec::new();
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        let item_id = req.reg_item_id as u32;
        if req.is_add {
            if !ch.bulk_sell_custom.contains(&item_id) {
                ch.bulk_sell_custom.push(item_id);
            }
        } else {
            ch.bulk_sell_custom.retain(|&id| id != item_id);
        }
        let _ = state.db.save_character(&ch);
        custom = ch.bulk_sell_custom.iter().map(|&id| id as i32).collect();
    }
    let ack = SaleByBulkRegistAck {
        result: 0,
        custom_item_list: custom,
    };
    sess.handle
        .send_event(SaleByBulkRegistAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2444 AchieveUpdateReq` -> `2445 AchieveUpdateAck` + `2330 AchieveCompleteNot`.
pub fn handle_achieve_update(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::quests::AchieveUpdateAck;
    use darkblood_protocol::messages::system::{
        AchieveCompleteNot, AchieveCompletion, AchieveEntry, AchieveUpdateReq,
    };
    let req = AchieveUpdateReq::from_bytes(body).unwrap_or_default();
    let mut newly_completed: Vec<u32> = Vec::new();
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        for &h in &req.hashes {
            if h != 0 && !ch.completed_achievements.contains(&h) {
                ch.completed_achievements.push(h);
                newly_completed.push(h);
            }
        }
        if !newly_completed.is_empty() {
            let _ = state.db.save_character(&ch);
        }
    }
    let ack = AchieveUpdateAck { result: 0 };
    sess.handle
        .send_event(AchieveUpdateAck::OPCODE, &ack.to_bytes(), corr);
    if !newly_completed.is_empty() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let entries: Vec<AchieveEntry> = newly_completed
            .iter()
            .map(|&h| AchieveEntry {
                achieve_hash: h,
                completed_at: now,
            })
            .collect();
        let completions: Vec<AchieveCompletion> = newly_completed
            .iter()
            .map(|&h| AchieveCompletion { achieve_hash: h })
            .collect();
        let not = AchieveCompleteNot {
            entries,
            completions,
        };
        sess.handle
            .send_event(AchieveCompleteNot::OPCODE, &not.to_bytes(), 0);
    }
}

/// `5007 BanishUserReq` -> `5008 BanishUserAck` (kick a party/dungeon room member as host).
pub fn handle_banish_user(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::social::{BanishUserAck, BanishUserReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, BanishUserReq::from_bytes(body)) else {
        return;
    };
    let target_id = req.target_uid;
    let room_id = state.char_room.lock().get(&char_id).copied();
    let Some(room_id) = room_id else {
        let ack = BanishUserAck {
            result: 12, // INVALID_STATE
            leave_user_uid: 0,
        };
        sess.handle
            .send_event(BanishUserAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let recipients: Option<Vec<i64>> = {
        let mut rooms = state.dungeon_rooms.lock();
        if let Some(room) = rooms.get_mut(&room_id)
            && room.host_id == char_id
            && target_id != char_id
            && room.members.contains(&target_id)
        {
            let all = room.members.clone();
            room.members.retain(|&m| m != target_id);
            Some(all)
        } else {
            None
        }
    };
    let Some(recipients) = recipients else {
        let ack = BanishUserAck {
            result: 12, // INVALID_STATE
            leave_user_uid: 0,
        };
        sess.handle
            .send_event(BanishUserAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    state.char_room.lock().remove(&target_id);
    let ack = BanishUserAck {
        result: 0,
        leave_user_uid: target_id,
    };
    let bytes = ack.to_bytes();
    sess.handle.send_event(BanishUserAck::OPCODE, &bytes, corr);
    for m in recipients {
        if m != char_id {
            state.send_to_char(m, BanishUserAck::OPCODE, &bytes);
        }
    }
}
