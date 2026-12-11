// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// `(ride code, valid hours)` of a mount item.
pub fn mount_item_info(state: &ServerState, code: &str) -> Option<(String, i32)> {
    state
        .game_data
        .items
        .mount_items
        .get(code)
        .map(|m| (m.ride_code.clone(), m.valid_hours))
}

/// Extend a mount by `hours` from now or its current expiry.
fn extend_riding(ch: &mut CharacterRecord, ride_code: &str, hours: i32) {
    let now = now_secs();
    let entry = ch.ridings.entry(ride_code.to_owned()).or_default();
    let base = now.max(entry.expire_ts);
    *entry = RidingRecord {
        expire_ts: base + i64::from(hours.max(1)) * 3600,
        dye_colors: entry.dye_colors.clone(),
    };
}

/// A consumed pet (`PetCall*`) or mount (`ridecall*`) item: add the pet or extend the mount.
pub fn apply_pet_or_mount_item(state: &ServerState, ch: &mut CharacterRecord, code: &str) {
    if code.is_empty() {
        return;
    }
    if code.starts_with("PetCall") {
        let uid = ch.pets.iter().map(|p| p.uid).max().unwrap_or(0) + 1;
        let used: std::collections::HashSet<i16> = ch.pets.iter().map(|p| p.slot).collect();
        let slot = (0..).find(|s| !used.contains(s)).unwrap_or(0);
        ch.pets.push(new_pet(uid, code, slot));
        return;
    }
    if let Some((ride, hours)) = mount_item_info(state, code) {
        extend_riding(ch, &ride, hours);
        state.send_msg_to(
            ch.id,
            &RidingChangeListNot {
                ridings: ridings_map(ch),
            },
        );
    }
}

/// `2437 RidingRideObjectReq` -> `2438`: mount, or dismount when riding the same object.
pub(super) fn handle_ride_object(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &RidingRideObjectAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let id = RidingRideObjectReq::from_bytes(body).map_or(0, |r| r.ride_object_id);
    let new_state = if ch.mounted_ride_id == id { 0 } else { id };
    ch.mounted_ride_id = new_state;
    save(state, &ch);
    sess.reply(
        &RidingRideObjectAck {
            result: 0,
            ride_object_id: new_state,
        },
        corr,
    );
}

/// `2646 RidingExpireUpdateReq` -> `2647`: a mount item extends its mount.
pub(super) fn handle_riding_expire_update(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = RidingExpireUpdateReq::from_bytes(body).unwrap_or_default();
    let mut ch = current(state, sess);
    let mut items = Vec::new();
    if let Some(c) = ch.as_mut()
        && req.item_uid != 0
        && let Some(code) = c
            .items
            .iter()
            .find(|i| i.uid == req.item_uid)
            .map(|i| i.code.clone())
        && let Some((ride, hours)) = mount_item_info(state, &code)
    {
        extend_riding(c, &ride, hours);
        items.extend(take_one(state, c, req.item_uid));
        save(state, c);
    }
    sess.reply(
        &RidingExpireUpdateAck {
            result: 0,
            ridings: ch.as_ref().map(ridings_map).unwrap_or_default(),
            items,
        },
        corr,
    );
}

pub(super) fn set_summoned(state: &ServerState, sess: &GameSession, uid: i64) {
    if uid != 0
        && let Some(mut ch) = current(state, sess)
    {
        ch.summoned_pet = Some(uid);
        save(state, &ch);
    }
}
