// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// `2498 PetExtendDepotReq` -> `2499`: 30 more days for a pet depot slot.
pub(super) fn handle_extend_depot(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = PetExtendDepotReq::from_bytes(body).unwrap_or_default();
    let mut items = Vec::new();
    if let Some(mut ch) = current(state, sess) {
        let slot = req.depot_slot_index.max(0) as usize;
        if ch.pet_depot_extend.len() <= slot {
            ch.pet_depot_extend.resize(slot + 1, 0);
        }
        let now = now_secs();
        let previous = ch
            .pet_depot_extend_expires
            .get(&(slot as u8))
            .copied()
            .unwrap_or(now + ch.pet_depot_extend[slot]);
        let deadline = now.max(previous) + PET_DEPOT_EXTEND_SECS;
        ch.pet_depot_extend_expires.insert(slot as u8, deadline);
        ch.pet_depot_extend[slot] = deadline - now;
        items.extend(take_one(state, &mut ch, req.item_uid));
        save(state, &ch);
    }
    sess.reply(
        &PetExtendDepotAck {
            result: 0,
            depot_slot_index: req.depot_slot_index,
            extend_time: PET_DEPOT_EXTEND_SECS,
            items,
        },
        corr,
    );
}

/// `2500 PetSwitchStorageReq` -> `2501`: swap the pets in two storage slots.
pub(super) fn handle_switch_storage(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = PetSwitchStorageReq::from_bytes(body).unwrap_or_default();
    let (src, dst) = (req.move_slot_index, req.target_slot_index);
    if let Some(mut ch) = current(state, sess)
        && src.min(dst) >= 0
        && src != dst
    {
        let mut changed = false;
        for pet in &mut ch.pets {
            if pet.slot == src {
                pet.slot = dst;
                changed = true;
            } else if pet.slot == dst {
                pet.slot = src;
                changed = true;
            }
        }
        if changed {
            save(state, &ch);
        }
    }
    sess.reply(
        &PetSwitchStorageAck {
            result: 0,
            move_slot_index: src,
            target_slot_index: dst,
        },
        corr,
    );
}
