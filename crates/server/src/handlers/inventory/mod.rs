// SPDX-License-Identifier: AGPL-3.0-only
//! Inventory: item movement, bags and quickslots, depot, item use, crafting.

pub mod bags;
pub mod consumables;
pub mod crafting;
pub mod items;
pub mod sockets;

use crate::state::ServerState;
use crate::transport::GameSession;

/// Route inventory opcodes; returns `false` for other domains.
pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    items::route(state, sess, opcode, corr, body)
        || bags::route(state, sess, opcode, corr, body)
        || consumables::route(state, sess, opcode, corr, body)
        || sockets::route(state, sess, opcode, corr, body)
        || crafting::route(state, sess, opcode, corr, body)
}
