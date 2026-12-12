// SPDX-License-Identifier: AGPL-3.0-only
//! Domain packet handlers for `darkblood-server`.

pub mod arena;
pub mod commerce;
pub mod dungeon;
pub mod gm;
pub mod guild;
pub mod inventory;
pub mod life;
pub mod lobby;
pub mod mail;
pub mod pets;
pub mod quests;
pub mod skills;
pub mod social;

pub use lobby::square;

use crate::state::ServerState;
use crate::transport::GameSession;

pub use crate::game::character::CHAR_SLOTS;

/// Character id inside a client UID: peers are announced with the server key in bits 54-58.
pub fn char_id_from_uid(uid: i64) -> i64 {
    if uid > 0 {
        (uid as u64 & darkblood_protocol::proudnet::SQUARE_UID_MASK) as i64
    } else {
        uid
    }
}

/// Release everything a closing game connection holds (`GameSession.on_disconnect`).
pub fn on_disconnect(state: &ServerState, sess: &mut GameSession) {
    if let Some(id) = sess.char_id {
        if state
            .online_player(id)
            .is_some_and(|p| p.handle.host_id != sess.handle.host_id)
        {
            return;
        }
        state.runs.lock().remove(&id);
    }
    life::stop_fishing(state, sess);
    arena::leave_room(state, sess);
    if let Some(char_id) = sess.char_id {
        commerce::cancel_world_trade(state, char_id, true);
        crate::handlers::commerce::close_stall(state, char_id);
    }
    dungeon::leave_room(state, sess);
    crate::game::world::remove_session_player(state, sess);
}

/// One session timer tick (every 5 s): town stress recovery (`2023`) or dungeon pet energy,
/// dungeon penalty steps and expiry (`2085`), and depot rental timers.
pub fn tick_timers(state: &ServerState, sess: &mut GameSession) {
    use crate::game::progression::{
        now, refresh_depot_timers, refresh_dungeon_penalty, refresh_stress, stress_changed_not,
    };
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let at = now();
    let mut dirty = false;
    if !state.in_dungeon(char_id) {
        state.with_run(char_id, |r| r.pet_energy_last_tick = None);
        if refresh_stress(&mut ch, at) {
            dirty = true;
            sess.send(&stress_changed_not(&ch));
        }
    } else if pets::tick_dungeon_energy(state, &mut ch, at) {
        dirty = true;
    }
    for kind in 0..2 {
        let (changed, notice) = refresh_dungeon_penalty(&mut ch, kind, at);
        dirty |= changed;
        if let Some(n) = notice {
            sess.send(&n);
        }
    }
    dirty |= dungeon::events::complete(sess, &mut ch, at as i64);
    dirty |= refresh_depot_timers(&mut ch, at);
    if dirty {
        let _ = state.db.save_character(&ch);
    }
    // Server-wide gathering node regeneration; any ticking session advances it.
    life::tick_regeneration(state);
}
