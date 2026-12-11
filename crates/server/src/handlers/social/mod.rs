// SPDX-License-Identifier: AGPL-3.0-only
//! Social: friends and block list, chat, profile and inspection, achievements, party and teaching.

pub mod chat;
pub mod friends;
pub mod party;
pub mod profile;

use crate::state::ServerState;
use crate::transport::GameSession;

/// Route social opcodes; returns `false` for other domains.
pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    friends::route(state, sess, opcode, corr, body)
        || chat::route(state, sess, opcode, corr, body)
        || profile::route(state, sess, opcode, corr, body)
        || party::route(state, sess, opcode, corr, body)
}
