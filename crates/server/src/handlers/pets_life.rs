// SPDX-License-Identifier: AGPL-3.0-only
//! Pets, mounts, monster cards, and life skills.

use std::sync::Arc;

use darkblood_protocol::messages::pets::PetSummonAck;

use crate::state::ServerState;
use crate::transport::GameSession;

/// `PetSummonReq` -> `PetSummonAck`.
pub fn handle_pet_summon(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let satiety = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .and_then(|c| c.pets.first().map(|p| p.satiety.max(0) as u16))
        .unwrap_or(100);
    let ack = PetSummonAck { result: 0, satiety };
    sess.handle
        .send_event(PetSummonAck::OPCODE, &ack.to_bytes(), corr);
}
