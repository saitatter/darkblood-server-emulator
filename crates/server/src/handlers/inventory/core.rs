// SPDX-License-Identifier: AGPL-3.0-only
//! Inventory, equipment, bags, quickslots, consumables, and item deletion.

use std::sync::Arc;

use darkblood_database::{BagRecord, QuickSlotRecord};
use darkblood_protocol::messages::inventory::{
    AssignQuickslotAck, AssignQuickslotReq, ChangeBagNameAck, ChangeBagNameReq, DeleteItemAck,
    DeleteItemReq, DragItemAck, DragItemReq, DurabilityRepairAck, DurabilityRepairReq, DyeBlock,
    EquipItemAck, EquipItemReq, OpenBagAck, OpenBagReq, UseDyeingItemAck, UseDyeingItemReq,
    UseItemAck, UseItemReq,
};
use darkblood_protocol::types::{EQUIPPED_CONTAINER, Item, UPDATE_OWNER};

use crate::state::ServerState;
use crate::transport::GameSession;

/// `2036 DragItemReq` -> `2037 DragItemAck` (move or swap items across containers/slots).
pub fn handle_drag_item(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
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
        let same_code = ch.items[src_idx].code == ch.items[dst_idx].code;
        let stack_limit = state
            .game_data
            .items
            .max_stack(&ch.items[src_idx].code)
            .max(1);
        if same_code && stack_limit > 1 && ch.items[dst_idx].count < stack_limit {
            let room = stack_limit - ch.items[dst_idx].count;
            let transfer = ch.items[src_idx].count.min(room);
            ch.items[dst_idx].count += transfer;
            ch.items[src_idx].count -= transfer;
            updated.push(ch.items[dst_idx].to_wire(UPDATE_OWNER));
            if ch.items[src_idx].count == 0 {
                ch.items.remove(src_idx);
                updated.push(Item::vacated_slot(old_container, old_slot, UPDATE_OWNER));
            } else {
                updated.push(ch.items[src_idx].to_wire(UPDATE_OWNER));
            }
        } else {
            ch.items[dst_idx].container = old_container;
            ch.items[dst_idx].slot = old_slot;
            ch.items[src_idx].container = dst_container;
            ch.items[src_idx].slot = dst_slot;
            updated.push(ch.items[src_idx].to_wire(UPDATE_OWNER));
            updated.push(ch.items[dst_idx].to_wire(UPDATE_OWNER));
        }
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

/// Pick a weighted index from `weights`, defaulting to 0.
fn weighted_index(weights: &[f64]) -> usize {
    use rand::Rng;
    let total: f64 = weights.iter().copied().filter(|w| *w > 0.0).sum();
    if total <= 0.0 || weights.is_empty() {
        return 0;
    }
    let mut r = rand::thread_rng().gen_range(0.0..total);
    for (idx, &w) in weights.iter().enumerate() {
        if w <= 0.0 {
            continue;
        }
        if r < w {
            return idx;
        }
        r -= w;
    }
    weights.len() - 1
}

/// Roll rewards for a cash package or random box item, returning `(rewards, is_random_box)`.
fn roll_box_rewards(
    state: &ServerState,
    item_code: &str,
    char_class: u8,
) -> (Vec<(String, u16)>, bool) {
    use rand::Rng;
    let Some(cash_def) = state.game_data.economy.cash_items.get(item_code) else {
        return (Vec::new(), false);
    };
    let adj = cash_def.adj.as_str();
    if adj.is_empty() {
        return (Vec::new(), false);
    }
    if adj.starts_with("PACKAGE") {
        let items = state
            .game_data
            .economy
            .cash_packages
            .get(adj)
            .map(|list| {
                list.iter()
                    .map(|p| (p.item_code.clone(), p.count.max(1)))
                    .collect()
            })
            .unwrap_or_default();
        return (items, false);
    }
    if let Some(states) = state.game_data.items.random_box_states.get(adj)
        && !states.is_empty()
    {
        let weights: Vec<f64> = states.iter().map(|s| s.prob).collect();
        let chosen = &states[weighted_index(&weights)];
        let mut pool: Vec<(String, u16)> = Vec::new();
        for g in &chosen.groups {
            if let Some(entries) = state.game_data.items.random_box_groups.get(g) {
                for e in entries {
                    pool.push((e.item_code.clone(), e.count.max(1)));
                }
            }
        }
        if !pool.is_empty() {
            let pick = &pool[rand::thread_rng().gen_range(0..pool.len())];
            return (vec![pick.clone()], true);
        }
        return (Vec::new(), true);
    }
    if let Some(crit) = state.game_data.items.random_box_criteria.get(adj)
        && !crit.grades.is_empty()
    {
        let base_class = if crit.base_class >= 0 {
            crit.base_class as usize
        } else {
            usize::from(char_class & 0x0f)
        };
        let mut remaining = crit.grades.clone();
        while !remaining.is_empty() {
            let weights: Vec<f64> = remaining.iter().map(|(p, _)| *p).collect();
            let idx = weighted_index(&weights);
            let (_, grade) = remaining.remove(idx);
            let pool: Vec<&str> = state
                .game_data
                .items
                .equip_index
                .values()
                .filter(|row| {
                    if row.grade != grade
                        || row.demand_lv < crit.lv_min
                        || row.demand_lv > crit.lv_max
                    {
                        return false;
                    }
                    let fits_type = match crit.item_type {
                        0 => row.item_id.starts_with('W'),
                        1 => matches!(
                            row.item_id.get(..4),
                            Some("Abod" | "Aglo" | "Asho" | "Abel" | "Ader" | "Ahel")
                        ),
                        2 => matches!(
                            row.item_id.get(..4),
                            Some("Aclo" | "Anec" | "Aear" | "Arin")
                        ),
                        _ => false,
                    };
                    if !fits_type {
                        return false;
                    }
                    row.demand_bclass.is_empty()
                        || row.demand_bclass.as_bytes().get(base_class) == Some(&b'1')
                })
                .map(|row| row.item_id.as_str())
                .collect();
            if !pool.is_empty() {
                let pick = pool[rand::thread_rng().gen_range(0..pool.len())];
                return (vec![(pick.to_owned(), 1)], true);
            }
        }
        return (Vec::new(), true);
    }
    (Vec::new(), false)
}

/// `2038 UseItemReq` -> `2039 UseItemAck` + `2037 DragItemAck` (+ `RandomboxResultItemNot` for boxes).
pub fn handle_use_item(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_database::ItemRecord;
    use darkblood_protocol::hashing::jhash;
    use darkblood_protocol::messages::inventory::RandomboxResultItemNot;

    let (Some(char_id), Ok(req)) = (sess.char_id, UseItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(idx) = ch.items.iter().position(|i| i.uid == req.item_uid) else {
        let ack = UseItemAck {
            result: 51, // INVEN_ITEM_NOT_FOUND
            ..Default::default()
        };
        sess.handle
            .send_event(UseItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    let code = ch.items[idx].code.clone();
    let (rewards, is_random_box) = roll_box_rewards(state, &code, ch.char_class);
    if is_random_box && rewards.is_empty() {
        let ack = UseItemAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(UseItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    // Consume one unit of the item first (freeing its cell if count == 1).
    let consumed_wire = if ch.items[idx].count <= 1 {
        let removed = ch.items.remove(idx);
        Item::vacated_slot(removed.container, removed.slot, UPDATE_OWNER)
    } else {
        ch.items[idx].count -= 1;
        ch.items[idx].to_wire(UPDATE_OWNER)
    };

    // Place any box/package rewards into free bag cells.
    let mut inv_updates = vec![consumed_wire];
    if !rewards.is_empty() {
        let mut inv_bags: Vec<_> = ch.bags.iter().filter(|b| b.bag_id != 1).collect();
        inv_bags.sort_by_key(|b| b.slot);
        let mut free_cells = Vec::new();
        for b in &inv_bags {
            let cap = b.capacity.max(5);
            for s in 0..cap {
                if !ch
                    .items
                    .iter()
                    .any(|i| i.container == b.bag_id && i.slot == s)
                {
                    free_cells.push((b.bag_id, s));
                }
            }
        }
        if free_cells.len() < rewards.len() {
            let ack = UseItemAck {
                result: 52, // INVEN_FULL
                ..Default::default()
            };
            sess.handle
                .send_event(UseItemAck::OPCODE, &ack.to_bytes(), corr);
            return;
        }
        for ((rc, qty), (container, slot)) in rewards.iter().zip(free_cells) {
            let uid = ch.alloc_item_uid();
            let rec = ItemRecord {
                uid,
                code: rc.clone(),
                container,
                slot,
                count: (*qty).max(1),
                durability: state.game_data.items.max_durability(rc),
                upgrade: 0xffff,
                quality: 0,
                rand_attrs: Vec::new(),
                dyes: Vec::new(),
            };
            inv_updates.push(rec.to_wire(UPDATE_OWNER));
            ch.items.push(rec);
        }
    }
    let _ = state.db.save_character(&ch);

    let ack = UseItemAck {
        result: 0,
        items: inv_updates.clone(),
        ..Default::default()
    };
    sess.handle
        .send_event(UseItemAck::OPCODE, &ack.to_bytes(), corr);

    let sync = DragItemAck {
        result: 0,
        items: inv_updates,
    };
    sess.handle
        .send_event(DragItemAck::OPCODE, &sync.to_bytes(), 0);

    if is_random_box && let Some((reward_code, reward_count)) = rewards.first() {
        let rbox = RandomboxResultItemNot {
            result: 0,
            item_code: jhash(reward_code) as i32,
            count: (*reward_count).min(i16::MAX as u16) as i16,
            is_jackpot: true,
        };
        sess.handle
            .send_event(RandomboxResultItemNot::OPCODE, &rbox.to_bytes(), 0);
    }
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

    let cur_count = ch.items[idx].count;
    let del_amount: u16 = if req.amount <= 0 || req.amount >= i32::from(cur_count) {
        cur_count
    } else {
        req.amount as u16
    };
    let removed_uid = ch.items[idx].uid;
    let mut cleared_slots = Vec::new();
    if del_amount >= cur_count {
        ch.items.remove(idx);
        cleared_slots = ch
            .quickslots
            .iter()
            .filter(|q| q.ref_uid == removed_uid)
            .map(|q| (q.kind, q.slot))
            .collect();
        ch.quickslots.retain(|q| q.ref_uid != removed_uid);
    } else {
        ch.items[idx].count -= del_amount;
    }
    let _ = state.db.save_character(&ch);

    let ack = DeleteItemAck {
        result: 0,
        item_uid: removed_uid,
        del_amount: i32::from(del_amount),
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
pub fn handle_open_bag(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, OpenBagReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(idx) = ch.items.iter().position(|i| i.uid == req.item_uid) else {
        let ack = OpenBagAck {
            result: 51, // INVEN_ITEM_NOT_FOUND
            ..Default::default()
        };
        sess.handle
            .send_event(OpenBagAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let bag_code = ch.items[idx].code.clone();
    let bag_size = state
        .game_data
        .items
        .fields
        .get(&bag_code)
        .map(|f| f.bag_size)
        .unwrap_or(0);
    let free_slot = (0u16..5).find(|s| !ch.bags.iter().any(|b| b.bag_id != 1 && b.slot == *s));
    let (Some(slot), true) = (free_slot, bag_size > 0) else {
        let ack = OpenBagAck {
            result: if bag_size == 0 { 1 } else { 54 },
            ..Default::default()
        };
        sess.handle
            .send_event(OpenBagAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    let remaining_item = if ch.items[idx].count > 1 {
        let new_uid = ch.alloc_item_uid();
        ch.items[idx].uid = new_uid;
        ch.items[idx].count -= 1;
        Some(ch.items[idx].to_wire(UPDATE_OWNER))
    } else {
        ch.items.remove(idx);
        None
    };

    let bag = BagRecord {
        bag_id: req.item_uid,
        code: bag_code,
        slot,
        b28: 0,
        capacity: bag_size.min(255) as u8,
        name: String::new(),
        sell_enabled: true,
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

    if let Some(rem) = remaining_item {
        let refresh = DragItemAck {
            result: 0,
            items: vec![rem],
        };
        sess.handle
            .send_event(DragItemAck::OPCODE, &refresh.to_bytes(), 0);
    }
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

/// `2042 EquipItemReq` -> `2043 EquipItemAck`.
pub fn handle_equip_item(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, EquipItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(src_idx) = ch.items.iter().position(|i| i.uid == req.item_uid) else {
        let ack = EquipItemAck {
            result: 1,
            items: Vec::new(),
        };
        sess.handle
            .send_event(EquipItemAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let old_c = ch.items[src_idx].container;
    let old_s = ch.items[src_idx].slot;
    let dst_s = req.equip_slot.max(0) as u8;
    let mut updates = Vec::new();
    if let Some(prev_idx) = ch
        .items
        .iter()
        .position(|i| i.container == EQUIPPED_CONTAINER && i.slot == dst_s && i.uid != req.item_uid)
    {
        ch.items[prev_idx].container = old_c;
        ch.items[prev_idx].slot = old_s;
        ch.items[src_idx].container = EQUIPPED_CONTAINER;
        ch.items[src_idx].slot = dst_s;
        updates.push(ch.items[src_idx].to_wire(UPDATE_OWNER));
        updates.push(ch.items[prev_idx].to_wire(UPDATE_OWNER));
    } else {
        ch.items[src_idx].container = EQUIPPED_CONTAINER;
        ch.items[src_idx].slot = dst_s;
        updates.push(Item::vacated_slot(old_c, old_s, UPDATE_OWNER));
        updates.push(ch.items[src_idx].to_wire(UPDATE_OWNER));
    }
    let _ = state.db.save_character(&ch);
    let ack = EquipItemAck {
        result: 0,
        items: updates,
    };
    sess.handle
        .send_event(EquipItemAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2032 ChangeBagNameReq` -> `2033 ChangeBagNameAck`.
pub fn handle_change_bag_name(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, ChangeBagNameReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(bag) = ch.bags.iter_mut().find(|b| b.bag_id == req.bag_uid) else {
        let ack = ChangeBagNameAck {
            result: 1,
            bag_uid: req.bag_uid,
            name: String::new(),
        };
        sess.handle
            .send_event(ChangeBagNameAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    bag.name = req.name.clone();
    let _ = state.db.save_character(&ch);
    let ack = ChangeBagNameAck {
        result: 0,
        bag_uid: req.bag_uid,
        name: req.name,
    };
    sess.handle
        .send_event(ChangeBagNameAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2145 DurabilityRepairReq` -> `2146 DurabilityRepairAck`.
pub fn handle_durability_repair(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DurabilityRepairReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut repaired = std::collections::BTreeMap::new();
    for &uid in req.repair_items.keys() {
        if let Some(it) = ch.items.iter_mut().find(|i| i.uid == uid) {
            let max_d = state.game_data.items.max_durability(&it.code);
            it.durability = max_d;
            repaired.insert(uid, max_d);
        }
    }
    let _ = state.db.save_character(&ch);
    let ack = DurabilityRepairAck {
        result: 0,
        repaired_items: repaired,
        remain_gold: ch.gold,
    };
    sess.handle
        .send_event(DurabilityRepairAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2210 UseDyeingItemReq` -> `2211 UseDyeingItemAck`.
pub fn handle_use_dyeing(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, UseDyeingItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let dye_block = DyeBlock {
        part: req.dye.part,
        color: req.dye.color,
        effect: req.dye.effect as u32,
    };
    let mut updated = Vec::new();
    if let Some(it) = ch.items.iter_mut().find(|i| i.uid == req.target_uid) {
        it.dyes = vec![(dye_block.part, dye_block.color, dye_block.effect)];
        updated.push(it.to_wire(UPDATE_OWNER));
    }
    if let Some(dye_idx) = ch.items.iter().position(|i| i.uid == req.dye_uid) {
        if ch.items[dye_idx].count > 1 {
            ch.items[dye_idx].count -= 1;
            updated.push(ch.items[dye_idx].to_wire(UPDATE_OWNER));
        } else {
            let old = ch.items.remove(dye_idx);
            updated.push(Item::vacated_slot(old.container, old.slot, UPDATE_OWNER));
        }
    }
    let _ = state.db.save_character(&ch);
    let ack = UseDyeingItemAck {
        result: 0,
        dye: dye_block,
        items: updated,
    };
    sess.handle
        .send_event(UseDyeingItemAck::OPCODE, &ack.to_bytes(), corr);
}
