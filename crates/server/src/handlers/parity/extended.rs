// SPDX-License-Identifier: AGPL-3.0-only
//! Extended stateful handlers: broker CRUD, item upgrade/divide/enchant, mail claim, friend memo/delete,
//! achievements list, waypoints, tutorial quest start, mission update, and native GM cheat opcodes.

use std::collections::BTreeMap;
use std::sync::Arc;

use darkblood_database::{ActiveQuestRecord, BrokerListingRecord, ItemRecord};
use darkblood_protocol::messages::commerce::{BuyLifeWaterAck, BuyLifeWaterReq, RepurchaseItemAck};
use darkblood_protocol::messages::gm::{
    CheatDeleteAllInvenItemAck, CheatInitSkillReq, CheatInsertApAck, CheatInsertArAck,
    CheatInsertArReq, CheatItemCallAck, CheatItemCallReq, CheatLevelUpAck, CheatLevelUpReq,
    CheatPromotionAck, CheatPromotionReq,
};
use darkblood_protocol::messages::inventory::{
    CloseBagAck, CloseBagReq, DivideItemAck, DivideItemReq, ItemUpgradeAck, ItemUpgradeReq,
    MagicEnchantEnchantAck, MagicEnchantEnchantReq, MagicEnchantEraseOptionAck,
    MagicEnchantEraseOptionReq, SwitchQuickslotAck, SwitchQuickslotReq,
};
use darkblood_protocol::messages::mail::{
    PostGetAppendArAck, PostGetAppendArReq, PostGetAppendItemAck, PostGetAppendItemReq,
};
use darkblood_protocol::messages::quests::{
    ActKairoAck, QuestDiscardAck, QuestDiscardReq, QuestFailAck, QuestFailReq, QuestStartAck,
    QuestUpdateMissionAck, QuestUpdateMissionReq, TutorialQuestStartAck, TutorialQuestStartReq,
    WaypointInsertAck, WaypointInsertReq,
};
use darkblood_protocol::messages::skills::InitSkillNot;
use darkblood_protocol::messages::social::{
    FriendListDeleteAck, FriendListDeleteReq, FriendListUpdateAck, FriendListUpdateReq,
};
use darkblood_protocol::messages::stalls::{
    BrokerBuyItemAck, BrokerBuyItemReq, BrokerCancelAck, BrokerCancelReq, BrokerMyListAck,
    BrokerProduct, BrokerRegistItemAck, BrokerRegistItemReq,
};
use darkblood_protocol::messages::system::{
    AchieveCompletion, AchieveEntry, AchieveGetListAck, CharNickChangeAck, CharNickChangeReq,
    KeyboardSetCustomKeyAck, KeyboardSetCustomKeyReq,
};
use darkblood_protocol::types::{Item, UPDATE_OWNER};

use crate::handlers::build_world_details;
use crate::state::ServerState;
use crate::transport::GameSession;

pub fn handle_close_bag(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, CloseBagReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let bag_pos = ch
        .bags
        .iter()
        .position(|b| b.bag_id == req.bag_id && b.bag_id != 1);
    let has_items = ch.items.iter().any(|i| i.container == req.bag_id);
    let Some(bag_pos) = bag_pos else {
        let ack = CloseBagAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(CloseBagAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    if has_items {
        let ack = CloseBagAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(CloseBagAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    // Find a free cell in another equipped non-equipment bag to hold the unequipped bag item.
    let mut other_bags: Vec<_> = ch
        .bags
        .iter()
        .filter(|b| b.bag_id != 1 && b.bag_id != req.bag_id)
        .collect();
    other_bags.sort_by_key(|b| b.slot);
    let mut free_cell = None;
    'outer: for b in &other_bags {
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
    let Some((dst_container, dst_slot)) = free_cell else {
        let ack = CloseBagAck {
            result: 52, // INVEN_FULL
            ..Default::default()
        };
        sess.handle
            .send_event(CloseBagAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    let removed = ch.bags.remove(bag_pos);
    let bag_code = if removed.code.is_empty() {
        "Ibaga0004".to_owned()
    } else {
        removed.code
    };
    let rec = ItemRecord {
        uid: req.bag_id,
        code: bag_code.clone(),
        container: dst_container,
        slot: dst_slot,
        count: 1,
        durability: state.game_data.items.max_durability(&bag_code),
        upgrade: 0xffff,
        quality: 0,
        rand_attrs: Vec::new(),
        dyes: Vec::new(),
    };
    let wire_bag_item = rec.to_wire(UPDATE_OWNER);
    ch.items.push(rec);
    let _ = state.db.save_character(&ch);

    let ack = CloseBagAck {
        result: 0,
        bag_item: wire_bag_item,
        bags: ch.bags.iter().map(|b| b.to_wire()).collect(),
    };
    sess.handle
        .send_event(CloseBagAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_switch_quickslot(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, SwitchQuickslotReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        for q in &mut ch.quickslots {
            if q.kind == req.slot_type {
                if q.slot == req.from_slot {
                    q.slot = req.to_slot;
                } else if q.slot == req.to_slot {
                    q.slot = req.from_slot;
                }
            }
        }
        let _ = state.db.save_character(&ch);
    }
    let ack = SwitchQuickslotAck {
        result: 0,
        slot_type: req.slot_type,
        from_slot: req.from_slot,
        to_slot: req.to_slot,
    };
    sess.handle
        .send_event(SwitchQuickslotAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_item_upgrade(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, ItemUpgradeReq::from_bytes(body)) else {
        return;
    };
    let mut ok = false;
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(it) = ch.items.iter_mut().find(|i| i.uid == req.target_uid)
    {
        it.upgrade = if it.upgrade == 0xffff {
            1
        } else {
            (it.upgrade + 1).min(20)
        };
        ok = true;
        let _ = state.db.save_character(&ch);
    }
    let ack = ItemUpgradeAck {
        result: if ok { 0 } else { 1 },
    };
    sess.handle
        .send_event(ItemUpgradeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_divide_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DivideItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let split = req.count.max(1) as u16;
    let Some(idx) = ch.items.iter().position(|i| i.uid == req.source_item_uid) else {
        let ack = DivideItemAck {
            result: 1,
            items: Vec::new(),
        };
        sess.handle
            .send_event(DivideItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    if ch.items[idx].count <= split {
        let ack = DivideItemAck {
            result: 1,
            items: Vec::new(),
        };
        sess.handle
            .send_event(DivideItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    ch.items[idx].count -= split;
    let src_wire = ch.items[idx].to_wire(UPDATE_OWNER);
    let mut new_rec = ch.items[idx].clone();
    new_rec.uid = ch.alloc_item_uid();
    new_rec.container = req.dest_container;
    new_rec.slot = req.dest_slot.max(0) as u8;
    new_rec.count = split;
    let dst_wire = new_rec.to_wire(UPDATE_OWNER);
    ch.items.push(new_rec);
    let _ = state.db.save_character(&ch);

    let ack = DivideItemAck {
        result: 0,
        items: vec![src_wire, dst_wire],
    };
    sess.handle
        .send_event(DivideItemAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_magic_enchant(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, MagicEnchantEnchantReq::from_bytes(body)) else {
        return;
    };
    let Some(ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let items: Vec<Item> = ch
        .items
        .iter()
        .filter(|i| i.uid == req.item_uid)
        .map(|i| i.to_wire(UPDATE_OWNER))
        .collect();
    let ack = MagicEnchantEnchantAck {
        result: 0,
        items,
        gold: ch.gold,
    };
    sess.handle
        .send_event(MagicEnchantEnchantAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_magic_enchant_erase(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, MagicEnchantEraseOptionReq::from_bytes(body))
    else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let target_hash = req.enchant_id as u32;
    let mut items = Vec::new();
    if let Some(it) = ch.items.iter_mut().find(|i| i.uid == req.item_uid) {
        it.rand_attrs.retain(|&h| h != target_hash);
        items.push(it.to_wire(UPDATE_OWNER));
        let _ = state.db.save_character(&ch);
    }
    let ack = MagicEnchantEraseOptionAck {
        result: 0,
        items,
        gold: ch.gold,
    };
    sess.handle
        .send_event(MagicEnchantEraseOptionAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_broker_my_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let products: Vec<BrokerProduct> = state
        .db
        .list_broker()
        .unwrap_or_default()
        .into_iter()
        .filter(|l| l.seller_id == char_id)
        .map(|l| BrokerProduct {
            item: l.item.to_wire(l.seller_id),
            price: l.price,
            seller_name: l.seller_name,
            ..Default::default()
        })
        .collect();
    let ack = BrokerMyListAck {
        result: 0,
        products,
    };
    sess.handle
        .send_event(BrokerMyListAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_broker_register(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, BrokerRegistItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(idx) = ch.items.iter().position(|i| i.uid == req.item_uid) else {
        let ack = BrokerRegistItemAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(BrokerRegistItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let removed = ch.items.remove(idx);
    let vacated = Item::vacated_slot(removed.container, removed.slot, UPDATE_OWNER);
    let _ = state.db.save_character(&ch);
    let listing = BrokerListingRecord {
        id: 0,
        seller_id: ch.id,
        seller_name: ch.name.clone(),
        price: req.price.max(1),
        item: removed,
        created_at: 0,
    };
    let _ = state.db.add_broker_listing(listing);
    let ack = BrokerRegistItemAck {
        result: 0,
        cur_ar: ch.gold,
        items: vec![vacated],
        my_products: Vec::new(),
    };
    sess.handle
        .send_event(BrokerRegistItemAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_broker_buy(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, BrokerBuyItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut buyer) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let listing = state
        .db
        .list_broker()
        .unwrap_or_default()
        .into_iter()
        .find(|l| l.id == req.listing_id || l.item.uid == req.listing_id);
    let Some(listing) = listing else {
        let ack = BrokerBuyItemAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(BrokerBuyItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    if buyer.gold < listing.price {
        let ack = BrokerBuyItemAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(BrokerBuyItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    let _ = state.db.remove_broker_listing(listing.id);
    buyer.gold -= listing.price;
    let slot = (0u8..24)
        .find(|&s| !buyer.items.iter().any(|i| i.container == 3 && i.slot == s))
        .unwrap_or(0);
    let mut bought = listing.item;
    bought.container = 3;
    bought.slot = slot;
    let item_uid = bought.uid;
    buyer.items.push(bought);
    if let Ok(Some(mut seller)) = state.db.get_character(listing.seller_id) {
        seller.gold += listing.price;
        let _ = state.db.save_characters_atomic(&[&buyer, &seller]);
    } else {
        let _ = state.db.save_character(&buyer);
    }
    let ack = BrokerBuyItemAck {
        result: 0,
        gold: buyer.gold,
        item_uid,
    };
    sess.handle
        .send_event(BrokerBuyItemAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_broker_cancel(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, BrokerCancelReq::from_bytes(body)) else {
        return;
    };
    let listing = state
        .db
        .list_broker()
        .unwrap_or_default()
        .into_iter()
        .find(|l| {
            l.seller_id == char_id && (l.id == req.listing_id || l.item.uid == req.listing_id)
        });
    let Some(listing) = listing else {
        let ack = BrokerCancelAck {
            result: 1,
            item_uid: 0,
        };
        sess.handle
            .send_event(BrokerCancelAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let _ = state.db.remove_broker_listing(listing.id);
    let item_uid = listing.item.uid;
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        let mut it = listing.item;
        it.container = 3;
        it.slot = (0u8..24)
            .find(|&s| !ch.items.iter().any(|i| i.container == 3 && i.slot == s))
            .unwrap_or(0);
        ch.items.push(it);
        let _ = state.db.save_character(&ch);
    }
    let ack = BrokerCancelAck {
        result: 0,
        item_uid,
    };
    sess.handle
        .send_event(BrokerCancelAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_buy_life_water(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let flag = BuyLifeWaterReq::from_bytes(body)
        .map(|r| r.flag)
        .unwrap_or(false);
    let gold = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
        .map(|c| c.gold)
        .unwrap_or(0);
    let ack = BuyLifeWaterAck {
        result: 0,
        flag,
        remain_currency: gold,
    };
    sess.handle
        .send_event(BuyLifeWaterAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_repurchase_item(sess: &mut GameSession, corr: u64) {
    let ack = RepurchaseItemAck::default();
    sess.handle
        .send_event(RepurchaseItemAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_friend_delete(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, FriendListDeleteReq::from_bytes(body)) else {
        return;
    };
    let target_uid = req.char_uid & 0x003f_ffff_ffff_ffff;
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        ch.friends
            .retain(|f| f.uid != req.char_uid && f.uid != target_uid);
        let _ = state.db.save_character(&ch);
    }
    let ack = FriendListDeleteAck {
        result: 0,
        char_uid: req.char_uid,
    };
    sess.handle
        .send_event(FriendListDeleteAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_friend_memo(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, FriendListUpdateReq::from_bytes(body)) else {
        return;
    };
    let mut found = false;
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(f) = ch.friends.iter_mut().find(|f| f.uid == req.char_uid)
    {
        f.memo = req.comment.clone();
        found = true;
        let _ = state.db.save_character(&ch);
    }
    let ack = FriendListUpdateAck {
        result: if found { 0 } else { 1 },
        char_uid: req.char_uid,
        comment: req.comment,
    };
    sess.handle
        .send_event(FriendListUpdateAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_post_claim_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, PostGetAppendItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(idx) = ch.inbox.iter().position(|m| m.uid == req.mail_uid) else {
        let ack = PostGetAppendItemAck {
            result: 1,
            mail_uid: req.mail_uid,
            ..Default::default()
        };
        sess.handle
            .send_event(PostGetAppendItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let mail_gold = ch.inbox[idx].gold;
    let mail_items = std::mem::take(&mut ch.inbox[idx].items);
    ch.inbox[idx].gold = 0;
    ch.gold += mail_gold;
    let mut claimed = Vec::new();
    for mut it in mail_items {
        it.container = 3;
        it.slot = (0u8..24)
            .find(|&s| !ch.items.iter().any(|x| x.container == 3 && x.slot == s))
            .unwrap_or(0);
        claimed.push(it.to_wire(UPDATE_OWNER));
        ch.items.push(it);
    }
    let _ = state.db.save_character(&ch);
    let ack = PostGetAppendItemAck {
        result: 0,
        mail_uid: req.mail_uid,
        gold: ch.gold,
        items: claimed,
    };
    sess.handle
        .send_event(PostGetAppendItemAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_post_claim_ar(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, PostGetAppendArReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(idx) = ch.inbox.iter().position(|m| m.uid == req.mail_uid) else {
        let ack = PostGetAppendArAck {
            result: 1,
            mail_uid: req.mail_uid,
            current_ar: ch.gold,
        };
        sess.handle
            .send_event(PostGetAppendArAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let amount = ch.inbox[idx].gold;
    ch.inbox[idx].gold = 0;
    ch.gold += amount;
    let _ = state.db.save_character(&ch);
    let ack = PostGetAppendArAck {
        result: 0,
        mail_uid: req.mail_uid,
        current_ar: ch.gold,
    };
    sess.handle
        .send_event(PostGetAppendArAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_char_nick_change(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, CharNickChangeReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    if req.new_name.trim().is_empty()
        || state
            .db
            .find_character_by_name(req.new_name.trim())
            .ok()
            .flatten()
            .is_some()
    {
        let ack = CharNickChangeAck {
            result: 16,
            ..Default::default()
        };
        sess.handle
            .send_event(CharNickChangeAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    ch.name = req.new_name.trim().to_owned();
    let _ = state.db.save_character(&ch);
    let ack = CharNickChangeAck {
        result: 0,
        items: Vec::new(),
        new_name: ch.name,
    };
    sess.handle
        .send_event(CharNickChangeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_keyboard_custom_key(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let keys = KeyboardSetCustomKeyReq::from_bytes(body)
        .map(|r| r.keys)
        .unwrap_or_default();
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.custom_keys = keys.clone();
        let _ = state.db.save_character(&ch);
    }
    let ack = KeyboardSetCustomKeyAck { result: 0, keys };
    sess.handle
        .send_event(KeyboardSetCustomKeyAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_achieve_get_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let mut divisions = BTreeMap::new();
    let mut completed = BTreeMap::new();
    let mut completions = Vec::new();
    if let Ok(Some(ch)) = state.db.get_character(char_id) {
        for (&div, &val) in &ch.achievements {
            divisions.insert(div as u32, val);
        }
        for &hash in &ch.completed_achievements {
            completed.insert(
                hash,
                AchieveEntry {
                    achieve_hash: hash,
                    ..Default::default()
                },
            );
            completions.push(AchieveCompletion { achieve_hash: hash });
        }
    }
    let ack = AchieveGetListAck {
        result: 0,
        divisions,
        completed,
        completions,
    };
    sess.handle
        .send_event(AchieveGetListAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_waypoint_insert(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let layer_net_id = WaypointInsertReq::from_bytes(body)
        .map(|r| r.layer_net_id)
        .unwrap_or(0);
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && !ch.waypoints.contains(&layer_net_id)
    {
        ch.waypoints.push(layer_net_id);
        let _ = state.db.save_character(&ch);
    }
    let wp = state
        .game_data
        .world
        .waypoints
        .iter()
        .find(|w| darkblood_protocol::types::layer_net_id(&w.square, w.layer) == layer_net_id)
        .map(|w| darkblood_protocol::messages::quests::WaypointData {
            layer_net_id,
            name: w.name.clone(),
            waypoint_id: w.id_hash,
            x: w.x as i32,
            y: w.y as i32,
        })
        .unwrap_or_else(|| darkblood_protocol::messages::quests::WaypointData {
            layer_net_id,
            ..Default::default()
        });
    let ack = WaypointInsertAck {
        result: 0,
        layer_net_id,
        waypoint: wp,
    };
    sess.handle
        .send_event(WaypointInsertAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_tutorial_quest_start(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, TutorialQuestStartReq::from_bytes(body)) else {
        return;
    };
    let uid = state.alloc_uid();
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        ch.active_quests.insert(
            req.quest_id,
            ActiveQuestRecord {
                quest_id: req.quest_id,
                uid,
                tracked: true,
                counters: vec![0, 0],
                start_time: 0,
            },
        );
        let _ = state.db.save_character(&ch);
    }
    let ack = TutorialQuestStartAck { result: 0 };
    sess.handle
        .send_event(TutorialQuestStartAck::OPCODE, &ack.to_bytes(), corr);
    let q_ack = QuestStartAck {
        result: 0,
        quest_id: req.quest_id,
        quest_uid: uid,
        ..Default::default()
    };
    sess.handle
        .send_event(QuestStartAck::OPCODE, &q_ack.to_bytes(), 0);
}

pub fn handle_quest_update_mission(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let mission_id = QuestUpdateMissionReq::from_bytes(body)
        .map(|r| r.mission_id)
        .unwrap_or_default();
    if let Some(char_id) = sess.char_id
        && !mission_id.is_empty()
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        let mut updates = Vec::new();
        let active_ids: Vec<u32> = ch.active_quests.keys().copied().collect();
        for qid in active_ids {
            let Some(chain) = state.game_data.quests.chains.get(&qid) else {
                continue;
            };
            for (idx, mid) in chain.iter().enumerate() {
                if mid != &mission_id {
                    continue;
                }
                let target = state
                    .game_data
                    .quests
                    .missions
                    .get(mid)
                    .map(|m| m.target_value.max(1) as i32)
                    .unwrap_or(1);
                if let Some(rec) = ch.active_quests.get_mut(&qid) {
                    if rec.counters.len() <= idx {
                        rec.counters.resize(idx + 1, 0);
                    }
                    rec.counters[idx] = target;
                    updates.push(darkblood_protocol::messages::quests::QuestObjective {
                        quest_id: qid,
                        objective_index: idx as i32,
                        count: target,
                    });
                }
            }
        }
        if !updates.is_empty() {
            let _ = state.db.save_character(&ch);
            let up = darkblood_protocol::messages::quests::QuestUpdateNot { updates };
            sess.handle.send_event(
                darkblood_protocol::messages::quests::QuestUpdateNot::OPCODE,
                &up.to_bytes(),
                0,
            );
        }
    }
    let ack = QuestUpdateMissionAck { result: 0 };
    sess.handle
        .send_event(QuestUpdateMissionAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_quest_fail_or_discard(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) {
    let quest_id = if opcode == QuestFailReq::OPCODE {
        QuestFailReq::from_bytes(body).map(|r| r.quest_id).ok()
    } else {
        QuestDiscardReq::from_bytes(body).map(|r| r.quest_id).ok()
    };
    let mut special_info = darkblood_protocol::messages::quests::QuestSpecialInfo::default();
    let mut cleared = Vec::new();
    if let (Some(char_id), Some(qid)) = (sess.char_id, quest_id)
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && ch.active_quests.remove(&qid).is_some()
    {
        let (info, q_cleared) =
            crate::handlers::quests::core::clear_temp_skills_for_quest(&mut ch, qid);
        special_info = info;
        cleared = q_cleared;
        let _ = state.db.save_character(&ch);
    }
    let quest_ids = quest_id.filter(|&q| q != 0).into_iter().collect();
    if opcode == QuestFailReq::OPCODE {
        let ack = QuestFailAck {
            result: 0,
            quest_ids,
            info: special_info,
            ..Default::default()
        };
        sess.handle
            .send_event(QuestFailAck::OPCODE, &ack.to_bytes(), corr);
    } else {
        let ack = QuestDiscardAck {
            result: 0,
            quest_ids,
            info: special_info,
            ..Default::default()
        };
        sess.handle
            .send_event(QuestDiscardAck::OPCODE, &ack.to_bytes(), corr);
    }
    crate::handlers::quests::core::send_cleared_skill_quickslots(sess, &cleared);
}

pub fn handle_act_kairo(sess: &mut GameSession, corr: u64) {
    sess.handle.send_event(
        ActKairoAck::OPCODE,
        &ActKairoAck::default().to_bytes(),
        corr,
    );
}

// -------------------------------------------------- Native GM Cheat Opcodes

pub fn handle_cheat_level_up(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::system::LevelUpNot;

    let (Some(char_id), Ok(req)) = (sess.char_id, CheatLevelUpReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    ch.level = u16::from(req.target_level).clamp(1, 60);
    ch.exp = 0;
    let _ = state.db.save_character(&ch);
    if let Some(p) = state.online.write().get_mut(&ch.id) {
        p.level = ch.level;
    }

    let ack = CheatLevelUpAck {
        result: 0,
        character: build_world_details(state, &ch),
    };
    sess.handle
        .send_event(CheatLevelUpAck::OPCODE, &ack.to_bytes(), corr);

    // Send 5096 LevelUpNot so the client recalculates level stats, HP/MP, and AP.
    let total_ap = state.game_data.character.total_ap(ch.level).max(0) as u32;
    let remaining_ap = total_ap.saturating_sub(ch.sp_spent.max(0) as u32);
    let lvl_not = LevelUpNot {
        ap_slots: vec![remaining_ap, remaining_ap],
        char_uid: ch.id,
        new_level: ch.level as u8,
        exp: ch.exp as u32,
        total_ap,
        flag: false,
    };
    sess.handle
        .send_event(LevelUpNot::OPCODE, &lvl_not.to_bytes(), 0);
}

pub fn handle_cheat_insert_ar(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, CheatInsertArReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    ch.gold = (ch.gold + req.amount).max(0);
    let _ = state.db.save_character(&ch);
    let ack = CheatInsertArAck {
        result: 0,
        cur_ar: ch.gold,
    };
    sess.handle
        .send_event(CheatInsertArAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_insert_ap(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::gm::CheatInsertApReq;
    if let (Some(char_id), Ok(req)) = (sess.char_id, CheatInsertApReq::from_bytes(body))
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.sp_spent = ch.sp_spent.saturating_sub(req.amount);
        let _ = state.db.save_character(&ch);
    }
    sess.handle.send_event(
        CheatInsertApAck::OPCODE,
        &CheatInsertApAck::default().to_bytes(),
        corr,
    );
}

pub fn handle_cheat_clear_inven(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.items.retain(|i| i.container == 1);
        let _ = state.db.save_character(&ch);
    }
    sess.handle.send_event(
        CheatDeleteAllInvenItemAck::OPCODE,
        &CheatDeleteAllInvenItemAck::default().to_bytes(),
        corr,
    );
}

pub fn handle_cheat_promotion(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, CheatPromotionReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        ch.char_class = req.target_job;
        let _ = state.db.save_character(&ch);
    }
    sess.handle.send_event(
        CheatPromotionAck::OPCODE,
        &CheatPromotionAck::default().to_bytes(),
        corr,
    );
}

pub fn handle_cheat_item_call(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, CheatItemCallReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let code = state
        .game_data
        .items
        .resolve_hash(req.item_id)
        .unwrap_or("")
        .to_owned();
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
        let ack = CheatItemCallAck {
            result: 52, // INVEN_FULL
            char_uid: char_id,
            items: Vec::new(),
        };
        sess.handle
            .send_event(CheatItemCallAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let uid = ch.alloc_item_uid();
    let rec = ItemRecord {
        uid,
        code: code.clone(),
        container,
        slot,
        count: req.count.max(1) as u16,
        durability: state.game_data.items.max_durability(&code),
        upgrade: 0xffff,
        quality: 0,
        rand_attrs: Vec::new(),
        dyes: Vec::new(),
    };
    let mut wire = rec.to_wire(UPDATE_OWNER);
    if wire.code.is_empty() {
        wire.code_hash = Some(req.item_id);
    }
    ch.items.push(rec);
    let _ = state.db.save_character(&ch);
    let ack = CheatItemCallAck {
        result: 0,
        char_uid: char_id,
        items: vec![wire],
    };
    sess.handle
        .send_event(CheatItemCallAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cheat_init_skill(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let _ = CheatInitSkillReq::from_bytes(body);
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        ch.skills.clear();
        ch.sp_spent = 0;
        let _ = state.db.save_character(&ch);
    }
    sess.handle.send_event(
        InitSkillNot::OPCODE,
        &InitSkillNot::default().to_bytes(),
        corr,
    );
}
