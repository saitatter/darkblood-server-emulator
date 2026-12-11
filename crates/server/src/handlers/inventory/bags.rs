// SPDX-License-Identifier: AGPL-3.0-only
//! Bags, hotbar quickslots and depot AR/slots.

use std::collections::BTreeMap;

use darkblood_database::{BagRecord, CharacterRecord, QuickSlotRecord};
use darkblood_protocol::messages::commerce::{
    DepotLoadArAck, DepotLoadArReq, DepotSaveArAck, DepotSaveArReq, DepotShareExpireTimeGetAck,
};
use darkblood_protocol::messages::inventory::{
    AssignQuickslotAck, AssignQuickslotReq, ChangeBagNameAck, ChangeBagNameReq,
    ChangeBagPropertyAck, ChangeBagPropertyReq, CloseBagAck, CloseBagReq, DepotSlotExtendAck,
    DepotSlotExtendReq, DragItemAck, OpenBagAck, OpenBagReq, SwitchBagAck, SwitchBagReq,
    SwitchQuickslotAck, SwitchQuickslotReq,
};
use darkblood_protocol::results;
use darkblood_protocol::types::UPDATE_OWNER;

use crate::game::inventory::{DEFAULT_BAG_CODE, UI_BAG_SLOTS, add_reward_items, free_cells};
use crate::game::progression::extend_depot_rental;
use crate::state::ServerState;
use crate::transport::GameSession;

/// `eEGS_DEPOT_SHARE_EXPIRE_TIME_GET_REQ`.
pub const OPCODE_DEPOT_SHARE_EXPIRE_TIME_REQ: u32 = 2242;
const DEPOT_RENTAL_SECS: i64 = 30 * 86_400;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

fn save(state: &ServerState, ch: &CharacterRecord) {
    let _ = state.db.save_character(ch);
}

/// `2026 OpenBagReq` -> `2027`: equip a bag item into the first free UI bag slot.
fn handle_open_bag(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let uid = OpenBagReq::from_bytes(body).map_or(0, |r| r.item_uid);
    let mut ch = current(state, sess);
    let idx = ch
        .as_ref()
        .and_then(|c| c.items.iter().position(|i| i.uid == uid));
    let size = idx
        .zip(ch.as_ref())
        .map(|(i, c)| {
            state
                .game_data
                .items
                .fields
                .get(&c.items[i].code)
                .map_or(0, |f| f.bag_size)
        })
        .unwrap_or(0);
    let free = ch.as_ref().and_then(|c| {
        let used: Vec<u16> = c.bags.iter().map(|b| b.slot).collect();
        (0..UI_BAG_SLOTS).find(|s| !used.contains(s))
    });
    let (Some(c), Some(i), true, Some(slot)) = (ch.as_mut(), idx, size > 0, free) else {
        let result = if idx.is_none() {
            results::INVEN_ITEM_NOT_FOUND
        } else if size == 0 {
            results::INVALID_STATE
        } else {
            results::INVEN_NO_BAG_SPACE
        };
        sess.reply(
            &OpenBagAck {
                result: result as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let code = c.items[i].code.clone();
    let record = BagRecord {
        bag_id: uid,
        code: code.clone(),
        slot,
        b28: 0,
        capacity: size.min(255) as u8,
        name: String::new(),
        sell_enabled: false,
    };
    let stacked = c.items[i].count > 1;
    if stacked {
        let new_uid = c.alloc_item_uid();
        c.items[i].uid = new_uid;
        c.items[i].count -= 1;
    } else {
        c.items.remove(i);
    }
    c.bags.push(record.clone());
    save(state, c);
    sess.reply(
        &OpenBagAck {
            result: 0,
            bag: record.to_wire(),
        },
        corr,
    );
    if stacked {
        sess.send(&DragItemAck {
            result: 0,
            items: vec![c.items[i].to_wire(&state.game_data, UPDATE_OWNER)],
        });
    }
}

/// `2028 CloseBagReq` -> `2029`: an empty bag goes back to the inventory as an item.
fn handle_close_bag(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let bag_id = CloseBagReq::from_bytes(body).map_or(0, |r| r.bag_id);
    let refuse = |result| CloseBagAck {
        result,
        ..Default::default()
    };
    let Some(mut ch) = current(state, sess) else {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    };
    let Some(pos) = ch.bags.iter().position(|b| b.bag_id == bag_id) else {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    };
    if ch.items.iter().any(|i| i.container == bag_id) {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    }
    if !free_cells(&ch).iter().any(|&(c, _)| c != bag_id) {
        sess.reply(&refuse(results::INVEN_FULL), corr);
        return;
    }
    let bag = ch.bags.remove(pos);
    let code = if bag.code.is_empty() {
        DEFAULT_BAG_CODE.to_owned()
    } else {
        bag.code
    };
    let stored = add_reward_items(&state.game_data, &mut ch, &[(code, 1)]);
    let idx = stored[0];
    ch.items[idx].uid = bag_id;
    let bag_item = ch.items[idx].to_wire(&state.game_data, UPDATE_OWNER);
    save(state, &ch);
    sess.reply(
        &CloseBagAck {
            result: 0,
            bag_item,
            bags: ch.bags.iter().map(BagRecord::to_wire).collect(),
        },
        corr,
    );
}

fn quickslot_pos(ch: &CharacterRecord, kind: u8, slot: u8) -> Option<usize> {
    ch.quickslots
        .iter()
        .position(|q| q.kind == kind && q.slot == slot)
}

/// `2044 AssignQuickslotReq` -> `2045`: bind (or with `-1/-1` clear) a hotbar slot.
fn handle_assign_quickslot(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = AssignQuickslotReq::from_bytes(body).unwrap_or_default();
    if let Some(mut ch) = current(state, sess) {
        if let Some(p) = quickslot_pos(&ch, req.slot_type, req.slot_num) {
            ch.quickslots.remove(p);
        }
        if !(req.ref_id == -1 && req.ref_uid == -1) {
            ch.quickslots.push(QuickSlotRecord {
                kind: req.slot_type,
                slot: req.slot_num,
                ref_id: req.ref_id,
                ref_uid: req.ref_uid,
            });
        }
        save(state, &ch);
    }
    sess.reply(
        &AssignQuickslotAck {
            result: 0,
            slot_type: req.slot_type,
            slot_num: req.slot_num,
            ref_id: req.ref_id,
            ref_uid: req.ref_uid,
        },
        corr,
    );
}

/// `2046 SwitchQuickslotReq` -> `2047`: swap two hotbar slots.
fn handle_switch_quickslot(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = SwitchQuickslotReq::from_bytes(body).unwrap_or_default();
    if let Some(mut ch) = current(state, sess) {
        let a = quickslot_pos(&ch, req.slot_type, req.from_slot);
        let b = quickslot_pos(&ch, req.slot_type, req.to_slot);
        if let Some(a) = a {
            ch.quickslots[a].slot = req.to_slot;
        }
        if let Some(b) = b {
            ch.quickslots[b].slot = req.from_slot;
        }
        save(state, &ch);
    }
    sess.reply(
        &SwitchQuickslotAck {
            result: 0,
            slot_type: req.slot_type,
            from_slot: req.from_slot,
            to_slot: req.to_slot,
        },
        corr,
    );
}

/// The depot target: the caller, or another character of the account by uid.
fn depot_target(
    state: &ServerState,
    sess: &GameSession,
    ch: &CharacterRecord,
    uid: i64,
) -> Option<CharacterRecord> {
    if uid == 0 || uid == ch.id {
        return None;
    }
    state
        .db
        .get_character(uid)
        .ok()
        .flatten()
        .filter(|c| c.account == sess.account_name())
}

/// `2228` deposit / `2230` withdraw depot AR.
fn depot_ar(
    state: &ServerState,
    sess: &GameSession,
    uid: i64,
    amount: i64,
    deposit: bool,
) -> (BTreeMap<i64, i64>, i64) {
    let Some(mut ch) = current(state, sess) else {
        return (BTreeMap::new(), 0);
    };
    let mut other = depot_target(state, sess, &ch, uid);
    let target_gold = other.as_ref().map_or(ch.depot_gold, |o| o.depot_gold);
    let (new_gold, new_depot) = if deposit {
        let put = if ch.gold > 0 {
            amount.max(0).min(ch.gold)
        } else {
            0
        };
        (ch.gold - put, target_gold + put)
    } else {
        let take = amount.max(0).min(target_gold);
        ((ch.gold + take).max(0), target_gold - take)
    };
    ch.gold = new_gold;
    let target_id = match other.as_mut() {
        Some(o) => {
            o.depot_gold = new_depot;
            let _ = state.db.save_characters_atomic(&[&ch, o]);
            o.id
        }
        None => {
            ch.depot_gold = new_depot;
            save(state, &ch);
            ch.id
        }
    };
    (BTreeMap::from([(target_id, new_depot)]), new_gold)
}

/// `2461 DepotSlotExtendReq` -> `2462`: 30 more days of a depot rental slot.
fn handle_depot_slot_extend(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = DepotSlotExtendReq::from_bytes(body).unwrap_or_default();
    let mut remain = DEPOT_RENTAL_SECS;
    if let Some(mut ch) = current(state, sess) {
        if (0..2).contains(&req.slot_index) {
            remain =
                extend_depot_rental(&mut ch, req.slot_index as usize, DEPOT_RENTAL_SECS, false);
        }
        save(state, &ch);
    }
    sess.reply(
        &DepotSlotExtendAck {
            result: 0,
            slot_index: req.slot_index,
            expire_time: remain,
            items: Vec::new(),
        },
        corr,
    );
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        OpenBagReq::OPCODE => handle_open_bag(state, sess, corr, body),
        CloseBagReq::OPCODE => handle_close_bag(state, sess, corr, body),
        SwitchBagReq::OPCODE => {
            let req = SwitchBagReq::from_bytes(body).unwrap_or_default();
            let (a, b) = (req.from_index, req.to_index);
            if a != b
                && a.max(b) < UI_BAG_SLOTS
                && let Some(mut ch) = current(state, sess)
            {
                let mut changed = false;
                for bag in &mut ch.bags {
                    if bag.slot == a {
                        bag.slot = b;
                        changed = true;
                    } else if bag.slot == b {
                        bag.slot = a;
                        changed = true;
                    }
                }
                if changed {
                    save(state, &ch);
                }
            }
            sess.reply(
                &SwitchBagAck {
                    result: 0,
                    from_index: a,
                    to_index: b,
                },
                corr,
            );
        }
        ChangeBagNameReq::OPCODE => {
            let req = ChangeBagNameReq::from_bytes(body).unwrap_or_default();
            if let Some(mut ch) = current(state, sess) {
                if let Some(b) = ch.bags.iter_mut().find(|b| b.bag_id == req.bag_uid) {
                    b.name = req.name.clone();
                }
                save(state, &ch);
            }
            sess.reply(
                &ChangeBagNameAck {
                    result: 0,
                    bag_uid: req.bag_uid,
                    name: req.name,
                },
                corr,
            );
        }
        ChangeBagPropertyReq::OPCODE => {
            let req = ChangeBagPropertyReq::from_bytes(body).unwrap_or_default();
            if let Some(mut ch) = current(state, sess) {
                if let Some(b) = ch.bags.iter_mut().find(|b| b.bag_id == req.bag_uid) {
                    b.b28 = req.property;
                }
                save(state, &ch);
            }
            sess.reply(
                &ChangeBagPropertyAck {
                    result: 0,
                    bag_uid: req.bag_uid,
                    property: req.property,
                },
                corr,
            );
        }
        AssignQuickslotReq::OPCODE => handle_assign_quickslot(state, sess, corr, body),
        SwitchQuickslotReq::OPCODE => handle_switch_quickslot(state, sess, corr, body),
        DepotSaveArReq::OPCODE => {
            let r = DepotSaveArReq::from_bytes(body).unwrap_or_default();
            let (depot_ar, new_gold) = depot_ar(state, sess, r.depot_uid, r.gold, true);
            sess.reply(
                &DepotSaveArAck {
                    result: 0,
                    depot_ar,
                    new_gold,
                },
                corr,
            );
        }
        DepotLoadArReq::OPCODE => {
            let r = DepotLoadArReq::from_bytes(body).unwrap_or_default();
            let (depot_ar, new_gold) = depot_ar(state, sess, r.depot_uid, r.gold, false);
            sess.reply(
                &DepotLoadArAck {
                    result: 0,
                    depot_ar,
                    new_gold,
                },
                corr,
            );
        }
        OPCODE_DEPOT_SHARE_EXPIRE_TIME_REQ => {
            sess.reply(&DepotShareExpireTimeGetAck::default(), corr)
        }
        DepotSlotExtendReq::OPCODE => handle_depot_slot_extend(state, sess, corr, body),
        _ => return false,
    }
    true
}
