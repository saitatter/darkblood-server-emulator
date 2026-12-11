// SPDX-License-Identifier: AGPL-3.0-only
//! Item movement: drag (bags, equipment, depots of the account), equip, delete, split, alarms.

use darkblood_database::{CharacterRecord, ItemRecord};
use darkblood_protocol::messages::inventory::{
    AssignQuickslotAck, DeleteItemAck, DeleteItemReq, DivideItemAck, DivideItemReq, DragItemAck,
    DragItemReq, EquipItemAck, EquipItemReq,
};
use darkblood_protocol::messages::social::{AlarmUpdateAck, AlarmUpdateReq};
use darkblood_protocol::messages::system::{CharVerifyStatAck, CharVerifyStatReq};
use darkblood_protocol::results;
use darkblood_protocol::types::{DEPOT_CONTAINER, EQUIPPED_CONTAINER, Item, UPDATE_OWNER};

use crate::game::inventory::{
    clear_item_quickslots, fits_equip_slot, free_cells, mark_slot_unlocked,
};
use crate::game::quests;
use crate::state::ServerState;
use crate::transport::GameSession;

/// The account's characters with the session's character first.
fn account_chars(state: &ServerState, sess: &GameSession) -> Option<Vec<CharacterRecord>> {
    let me = sess.char_id?;
    let mut chars = state.db.list_characters(sess.account_name()).ok()?;
    let pos = chars.iter().position(|c| c.id == me)?;
    chars.swap(0, pos);
    Some(chars)
}

/// `(character index, item index)` of a dragged item: the caller's items, else another
/// character's depot.
fn locate(chars: &[CharacterRecord], uid: i64) -> Option<(usize, usize)> {
    if let Some(i) = chars[0].items.iter().position(|i| i.uid == uid) {
        return Some((0, i));
    }
    chars.iter().enumerate().skip(1).find_map(|(ci, c)| {
        c.items
            .iter()
            .position(|i| i.uid == uid && i.container == DEPOT_CONTAINER)
            .map(|ii| (ci, ii))
    })
}

/// Destination `(character index, container)`: the depot of another character of the account
/// is addressed by that character's id; container 2 is the caller's own depot.
fn destination(chars: &[CharacterRecord], to_container: i64) -> (usize, i64) {
    if to_container == DEPOT_CONTAINER {
        return (0, DEPOT_CONTAINER);
    }
    let is_bag = chars[0].bags.iter().any(|b| {
        b.bag_id == to_container && b.bag_id != EQUIPPED_CONTAINER && b.bag_id != DEPOT_CONTAINER
    });
    match chars.iter().position(|c| c.id == to_container) {
        Some(ci) if !is_bag => (ci, DEPOT_CONTAINER),
        _ => (0, to_container),
    }
}

/// Depot records carry their character's id as owner; everything else updates in place.
fn owner(container: i64, ch: &CharacterRecord) -> i64 {
    if container == DEPOT_CONTAINER {
        ch.id
    } else {
        UPDATE_OWNER
    }
}

fn wire(state: &ServerState, rec: &ItemRecord, ch: &CharacterRecord) -> Item {
    rec.to_wire(&state.game_data, owner(rec.container, ch))
}

fn save_pair(state: &ServerState, chars: &[CharacterRecord], a: usize, b: usize) {
    if a == b {
        let _ = state.db.save_character(&chars[a]);
    } else {
        let _ = state.db.save_characters_atomic(&[&chars[a], &chars[b]]);
    }
}

/// `2036 DragItemReq` -> `2037`: move, swap or merge stacks between bags, equipment and depots.
pub fn handle_drag_item(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let refuse = |result| DragItemAck {
        result,
        items: Vec::new(),
    };
    let Some(mut chars) = account_chars(state, sess) else {
        sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
        return;
    };
    let req = DragItemReq::from_bytes(body).unwrap_or_default();
    let Some((sc, si)) = locate(&chars, req.item_uid) else {
        sess.reply(&refuse(results::INVEN_ITEM_NOT_FOUND), corr);
        return;
    };
    let gd = &state.game_data;
    let dragged = chars[sc].items[si].clone();
    let (old_c, old_s) = (dragged.container, dragged.slot);
    let (dc, dest) = destination(&chars, req.to_container);
    let to_slot = req.to_slot.clamp(0, 255) as u8;
    if dest == EQUIPPED_CONTAINER
        && (!fits_equip_slot(gd, &dragged.code, to_slot) || !mark_slot_unlocked(&chars[0], to_slot))
    {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    }
    let target = chars[dc]
        .items
        .iter()
        .position(|i| i.container == dest && i.slot == to_slot);
    if target.is_some_and(|ti| dc == sc && ti == si) {
        sess.reply(
            &DragItemAck {
                result: 0,
                items: vec![wire(state, &dragged, &chars[dc])],
            },
            corr,
        );
        return;
    }
    let limit = gd.items.stack_limit(&dragged.code).unwrap_or(1);
    let mergeable = target.is_some_and(|ti| {
        let t = &chars[dc].items[ti];
        !dragged.code.is_empty()
            && t.code == dragged.code
            && old_c != EQUIPPED_CONTAINER
            && dest != EQUIPPED_CONTAINER
            && limit > 1
            && t.count < limit
    });
    let items = if let (true, Some(ti)) = (mergeable, target) {
        let moved = (limit - chars[dc].items[ti].count).min(dragged.count);
        chars[dc].items[ti].count += moved;
        let left = dragged.count - moved;
        let target_wire = wire(state, &chars[dc].items[ti], &chars[dc]);
        let source_wire = if left > 0 {
            chars[sc].items[si].count = left;
            wire(state, &chars[sc].items[si], &chars[sc])
        } else {
            chars[sc].items.remove(si);
            Item::vacated_slot(old_c, old_s, owner(old_c, &chars[sc]))
        };
        vec![target_wire, source_wire]
    } else {
        if let Some(ti) = target
            && old_c == EQUIPPED_CONTAINER
            && !fits_equip_slot(gd, &chars[dc].items[ti].code, old_s)
        {
            sess.reply(&refuse(results::INVALID_STATE), corr);
            return;
        }
        let mut moved = chars[sc].items.remove(si);
        let mut displaced = target.map(|ti| {
            // Indices shift when the source was removed from the same list before the target.
            let ti = if dc == sc && si < ti { ti - 1 } else { ti };
            chars[dc].items.remove(ti)
        });
        moved.container = dest;
        moved.slot = to_slot;
        let moved_wire = wire(state, &moved, &chars[dc]);
        chars[dc].items.push(moved);
        match displaced.as_mut() {
            None => vec![
                moved_wire,
                Item::vacated_slot(old_c, old_s, owner(old_c, &chars[sc])),
            ],
            Some(t) => {
                t.container = old_c;
                t.slot = old_s;
                let w = wire(state, t, &chars[sc]);
                chars[sc].items.push(t.clone());
                vec![w, moved_wire]
            }
        }
    };
    save_pair(state, &chars, sc, dc);
    sess.reply(&DragItemAck { result: 0, items }, corr);
    if (old_c == DEPOT_CONTAINER) != (dest == DEPOT_CONTAINER) {
        let mut me = chars.swap_remove(0);
        if quests::check_quest_item_objectives(state, &mut me) {
            let _ = state.db.save_character(&me);
        }
    }
}

/// `2042 EquipItemReq` -> `2043`: equip into the requested (or first fitting) slot, or unequip
/// an equipped item into the first free bag cell.
pub fn handle_equip_item(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let refuse = |result| EquipItemAck {
        result,
        items: Vec::new(),
    };
    let Some(mut ch) = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
    else {
        sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
        return;
    };
    let req = EquipItemReq::from_bytes(body).unwrap_or_default();
    let Some(idx) = ch.items.iter().position(|i| i.uid == req.item_uid) else {
        sess.reply(&refuse(results::INVEN_ITEM_NOT_FOUND), corr);
        return;
    };
    let gd = &state.game_data;
    let items = if ch.items[idx].container == EQUIPPED_CONTAINER {
        let Some((c, s)) = free_cells(&ch).into_iter().next() else {
            sess.reply(&refuse(results::INVEN_FULL), corr);
            return;
        };
        let old_slot = ch.items[idx].slot;
        ch.items[idx].container = c;
        ch.items[idx].slot = s;
        vec![
            ch.items[idx].to_wire(gd, UPDATE_OWNER),
            Item::vacated_slot(EQUIPPED_CONTAINER, old_slot, UPDATE_OWNER),
        ]
    } else {
        let code = ch.items[idx].code.clone();
        let slot = if req.equip_slot >= 0 {
            Some(req.equip_slot.min(255) as u8)
        } else {
            let taken: Vec<u8> = ch
                .items
                .iter()
                .filter(|i| i.container == EQUIPPED_CONTAINER)
                .map(|i| i.slot)
                .collect();
            let fitting: Vec<u8> = (0..31)
                .filter(|&s| fits_equip_slot(gd, &code, s) && mark_slot_unlocked(&ch, s))
                .collect();
            fitting
                .iter()
                .copied()
                .find(|s| !taken.contains(s))
                .or_else(|| fitting.first().copied())
        };
        let Some(slot) = slot.filter(|&s| fits_equip_slot(gd, &code, s)) else {
            sess.reply(&refuse(results::INVALID_STATE), corr);
            return;
        };
        if !mark_slot_unlocked(&ch, slot) {
            sess.reply(&refuse(results::INVALID_STATE), corr);
            return;
        }
        let (old_c, old_s) = (ch.items[idx].container, ch.items[idx].slot);
        let previous = ch
            .items
            .iter()
            .position(|i| i.container == EQUIPPED_CONTAINER && i.slot == slot)
            .filter(|&p| p != idx);
        ch.items[idx].container = EQUIPPED_CONTAINER;
        ch.items[idx].slot = slot;
        match previous {
            Some(p) => {
                ch.items[p].container = old_c;
                ch.items[p].slot = old_s;
                vec![
                    ch.items[p].to_wire(gd, UPDATE_OWNER),
                    ch.items[idx].to_wire(gd, UPDATE_OWNER),
                ]
            }
            None => vec![
                ch.items[idx].to_wire(gd, UPDATE_OWNER),
                Item::vacated_slot(old_c, old_s, UPDATE_OWNER),
            ],
        }
    };
    let _ = state.db.save_character(&ch);
    sess.reply(&EquipItemAck { result: 0, items }, corr);
}

/// `2040 DeleteItemReq` -> `2041`: discard an item or part of a stack; bound quickslots are cleared.
pub fn handle_delete_item(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = DeleteItemReq::from_bytes(body).unwrap_or_default();
    let fail = |result| DeleteItemAck {
        result,
        item_uid: req.item_uid,
        del_amount: 0,
    };
    let Some(mut ch) = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
    else {
        sess.reply(&fail(results::NO_EXIST_CHAR), corr);
        return;
    };
    let Some(idx) = ch.items.iter().position(|i| i.uid == req.item_uid) else {
        sess.reply(&fail(1), corr);
        return;
    };
    let current = i32::from(ch.items[idx].count);
    let del = (if req.amount > 0 { req.amount } else { 1 }).min(current);
    let mut cleared = Vec::new();
    if current <= del {
        ch.items.remove(idx);
        cleared = clear_item_quickslots(&mut ch, req.item_uid);
    } else {
        ch.items[idx].count = (current - del) as u16;
    }
    let _ = state.db.save_character(&ch);
    sess.reply(
        &DeleteItemAck {
            result: 0,
            item_uid: req.item_uid,
            del_amount: del,
        },
        corr,
    );
    for slot_num in cleared {
        sess.send(&AssignQuickslotAck {
            result: 0,
            slot_type: 0,
            slot_num,
            ref_id: -1,
            ref_uid: -1,
        });
    }
    sess.send(&DragItemAck::default());
}

/// `2250 DivideItemReq` -> `2251`: split a stack into an empty bag or depot cell.
pub fn handle_divide_item(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let refuse = |result| DivideItemAck {
        result,
        items: Vec::new(),
    };
    let Some(mut chars) = account_chars(state, sess) else {
        sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
        return;
    };
    let req = DivideItemReq::from_bytes(body).unwrap_or_default();
    let Some((sc, si)) = locate(&chars, req.source_item_uid)
        .filter(|&(c, i)| chars[c].items[i].container != EQUIPPED_CONTAINER)
    else {
        sess.reply(&refuse(results::INVEN_ITEM_NOT_FOUND), corr);
        return;
    };
    let (dc, dest) = destination(&chars, req.dest_container);
    let count = i32::from(req.count);
    let bag = chars[dc].bags.iter().find(|b| b.bag_id == dest);
    let occupied = chars[dc]
        .items
        .iter()
        .any(|i| i.container == dest && i64::from(i.slot) == i64::from(req.dest_slot));
    let source_count = i32::from(chars[sc].items[si].count);
    let over_capacity = bag.is_some_and(|b| req.dest_slot >= i32::from(b.capacity));
    if !(0 < count && count < source_count)
        || !(0..=255).contains(&req.dest_slot)
        || occupied
        || dest == EQUIPPED_CONTAINER
        || (bag.is_none() && dest != DEPOT_CONTAINER)
        || over_capacity
    {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    }
    chars[sc].items[si].count = (source_count - count) as u16;
    let mut part = chars[sc].items[si].clone();
    part.uid = chars[dc].alloc_item_uid();
    part.container = dest;
    part.slot = req.dest_slot as u8;
    part.count = count as u16;
    let items = vec![
        wire(state, &chars[sc].items[si], &chars[sc]),
        wire(state, &part, &chars[dc]),
    ];
    chars[dc].items.push(part);
    save_pair(state, &chars, sc, dc);
    sess.reply(&DivideItemAck { result: 0, items }, corr);
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        DragItemReq::OPCODE => handle_drag_item(state, sess, corr, body),
        EquipItemReq::OPCODE => handle_equip_item(state, sess, corr, body),
        DeleteItemReq::OPCODE => handle_delete_item(state, sess, corr, body),
        DivideItemReq::OPCODE => handle_divide_item(state, sess, corr, body),
        AlarmUpdateReq::OPCODE => {
            let ack = AlarmUpdateReq::from_bytes(body)
                .map(|r| AlarmUpdateAck {
                    result: 0,
                    alarm_type: r.alarm_type,
                    values: r.values,
                })
                .unwrap_or_default();
            sess.reply(&ack, corr);
        }
        CharVerifyStatReq::OPCODE => sess.reply(&CharVerifyStatAck { result: 0 }, corr),
        _ => return false,
    }
    true
}
