// SPDX-License-Identifier: AGPL-3.0-only
//! Inventory, equipment, bags, quickslots, consumables, and item deletion.

use std::sync::Arc;

use darkblood_database::{BagRecord, QuickSlotRecord};
use darkblood_protocol::messages::inventory::{
    AssignQuickslotAck, AssignQuickslotReq, DeleteItemAck, DeleteItemReq, DragItemAck, DragItemReq,
    OpenBagAck, OpenBagReq, UseItemAck, UseItemReq,
};
use darkblood_protocol::types::{Item, UPDATE_OWNER};

use crate::state::ServerState;
use crate::transport::GameSession;

/// `2036 DragItemReq` -> `2037 DragItemAck` (move or swap items across containers/slots).
pub fn handle_drag_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DragItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };

    let src_idx = ch.items.iter().position(|i| i.uid == req.item_uid);
    let Some(src_idx) = src_idx else {
        let ack = DragItemAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(DragItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    let old_container = ch.items[src_idx].container;
    let old_slot = ch.items[src_idx].slot;
    let dst_container = req.to_container;
    let dst_slot = req.to_slot as u8;

    let mut updated = Vec::new();
    if let Some(dst_idx) = ch
        .items
        .iter()
        .position(|i| i.container == dst_container && i.slot == dst_slot && i.uid != req.item_uid)
    {
        ch.items[dst_idx].container = old_container;
        ch.items[dst_idx].slot = old_slot;
        ch.items[src_idx].container = dst_container;
        ch.items[src_idx].slot = dst_slot;
        updated.push(ch.items[src_idx].to_wire(UPDATE_OWNER));
        updated.push(ch.items[dst_idx].to_wire(UPDATE_OWNER));
    } else {
        ch.items[src_idx].container = dst_container;
        ch.items[src_idx].slot = dst_slot;
        updated.push(Item::vacated_slot(old_container, old_slot, UPDATE_OWNER));
        updated.push(ch.items[src_idx].to_wire(UPDATE_OWNER));
    }

    let _ = state.db.save_character(&ch);
    let ack = DragItemAck {
        result: 0,
        items: updated,
    };
    sess.handle
        .send_event(DragItemAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2038 UseItemReq` -> `2039 UseItemAck` + `2037 DragItemAck`.
pub fn handle_use_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, UseItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(idx) = ch.items.iter().position(|i| i.uid == req.item_uid) else {
        let ack = UseItemAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(UseItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    let item_wire = if ch.items[idx].count <= 1 {
        let removed = ch.items.remove(idx);
        Item::vacated_slot(removed.container, removed.slot, UPDATE_OWNER)
    } else {
        ch.items[idx].count -= 1;
        ch.items[idx].to_wire(UPDATE_OWNER)
    };
    let _ = state.db.save_character(&ch);

    let ack = UseItemAck {
        result: 0,
        items: vec![item_wire.clone()],
        ..Default::default()
    };
    sess.handle
        .send_event(UseItemAck::OPCODE, &ack.to_bytes(), corr);

    let sync = DragItemAck {
        result: 0,
        items: vec![item_wire],
    };
    sess.handle
        .send_event(DragItemAck::OPCODE, &sync.to_bytes(), 0);
}

/// `2040 DeleteItemReq` -> `2041 DeleteItemAck` + quickslot clear (`2045`) + empty `2037` UI refresh.
pub fn handle_delete_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DeleteItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(idx) = ch.items.iter().position(|i| i.uid == req.item_uid) else {
        let ack = DeleteItemAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(DeleteItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    let removed = ch.items.remove(idx);
    let cleared_slots: Vec<(u8, u8)> = ch
        .quickslots
        .iter()
        .filter(|q| q.ref_uid == removed.uid)
        .map(|q| (q.kind, q.slot))
        .collect();
    ch.quickslots.retain(|q| q.ref_uid != removed.uid);
    let _ = state.db.save_character(&ch);

    let ack = DeleteItemAck {
        result: 0,
        item_uid: removed.uid,
        del_amount: req.amount.max(1),
    };
    sess.handle
        .send_event(DeleteItemAck::OPCODE, &ack.to_bytes(), corr);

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

/// `2026 OpenBagReq` -> `2027 OpenBagAck`.
pub fn handle_open_bag(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, OpenBagReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(idx) = ch.items.iter().position(|i| i.uid == req.item_uid) else {
        let ack = OpenBagAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(OpenBagAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let item = ch.items.remove(idx);
    let next_slot = ch.bags.len() as u16;
    let bag = BagRecord {
        bag_id: item.uid,
        code: item.code.clone(),
        slot: next_slot,
        name: String::new(),
    };
    let wire_bag = bag.to_wire();
    ch.bags.push(bag);
    let _ = state.db.save_character(&ch);

    let ack = OpenBagAck {
        result: 0,
        bag: wire_bag,
    };
    sess.handle
        .send_event(OpenBagAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2044 AssignQuickslotReq` -> `2045 AssignQuickslotAck`.
pub fn handle_assign_quickslot(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, AssignQuickslotReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    ch.quickslots
        .retain(|q| !(q.kind == req.slot_type && q.slot == req.slot_num));
    if req.ref_id != -1 || req.ref_uid != -1 {
        ch.quickslots.push(QuickSlotRecord {
            kind: req.slot_type,
            slot: req.slot_num,
            ref_id: req.ref_id,
            ref_uid: req.ref_uid,
        });
    }
    let _ = state.db.save_character(&ch);

    let ack = AssignQuickslotAck {
        result: 0,
        slot_type: req.slot_type,
        slot_num: req.slot_num,
        ref_id: req.ref_id,
        ref_uid: req.ref_uid,
    };
    sess.handle
        .send_event(AssignQuickslotAck::OPCODE, &ack.to_bytes(), corr);
}
