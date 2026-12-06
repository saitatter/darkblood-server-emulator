// SPDX-License-Identifier: AGPL-3.0-only
//! Cash shop balance (`2369` -> `2370`), fishing (`2523` -> `2524`), and crafting (`2177` / `2496`).

use std::sync::Arc;

use darkblood_protocol::messages::commerce::CurrentCashAck;
use darkblood_protocol::messages::fishing::FishingStartAck;

use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_CURRENT_CASH_REQ: u32 = 2369;

/// `2369` Billing get current cash -> `2370 CurrentCashAck`.
pub fn handle_current_cash(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let account = sess.account.as_deref().unwrap_or("OfflinePlayer");
    let cash = state
        .db
        .ensure_account(account)
        .map(|a| a.cash)
        .unwrap_or(0);
    let ack = CurrentCashAck {
        result: 0,
        cash,
        ..Default::default()
    };
    sess.handle
        .send_event(CurrentCashAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2523 FishingStartReq` -> `2524 FishingStartAck`.
pub fn handle_fishing_start(sess: &mut GameSession, corr: u64) {
    let ack = FishingStartAck { result: 0 };
    sess.handle
        .send_event(FishingStartAck::OPCODE, &ack.to_bytes(), corr);
}
