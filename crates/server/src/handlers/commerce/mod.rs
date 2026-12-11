// SPDX-License-Identifier: AGPL-3.0-only
//! Commerce: NPC stores and the roulette, the cash shop, personal stalls and the broker, and
//! player trade.

pub mod cash_shop;
pub mod stalls;
pub mod stores;
pub mod trade;

pub use stalls::close_stall;
pub use trade::cancel_world_trade;

use crate::state::ServerState;
use crate::transport::GameSession;

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    stores::route(state, sess, opcode, corr, body)
        || cash_shop::route(state, sess, opcode, corr, body)
        || stalls::route(state, sess, opcode, corr, body)
}
