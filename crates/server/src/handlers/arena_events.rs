// SPDX-License-Identifier: AGPL-3.0-only
//! Arena extended/minigame/teams and Dungeon events (Cronos, Explore, ClearRank, Gold Goblin).

use std::sync::Arc;

use darkblood_protocol::messages::arena::{
    ArenaBanishUserAck, ArenaBanishUserReq, ArenaReadyGameAck, ArenaReadyGameReq,
    ArenaStartGameAck, GbbChallengeAck, GbbChallengeReq, GbbGiveupAck,
};
use darkblood_protocol::messages::dungeon::CronosDateAck;
use darkblood_protocol::messages::lobby::ArenaBackToSquareAck;
use rand::Rng;

use crate::state::ServerState;
use crate::transport::GameSession;

pub fn handle_arena_ready_game(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, ArenaReadyGameReq::from_bytes(body)) else {
        return;
    };
    if let Some(&rid) = state.char_arena_room.lock().get(&char_id)
        && let Some(room) = state.arena_rooms.lock().get_mut(&rid)
    {
        if req.is_ready {
            room.ready.insert(char_id);
        } else {
            room.ready.remove(&char_id);
        }
    }
    let ack = ArenaReadyGameAck {
        result: 0,
        char_uid: char_id,
        is_ready: req.is_ready,
    };
    sess.handle
        .send_event(ArenaReadyGameAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_arena_start_game(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    if let Some(&rid) = state.char_arena_room.lock().get(&char_id)
        && let Some(room) = state.arena_rooms.lock().get_mut(&rid)
    {
        room.playing = true;
    }
    let ack = ArenaStartGameAck {
        result: 0,
        rand_sync: rand::random(),
        ..Default::default()
    };
    sess.handle
        .send_event(ArenaStartGameAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_arena_banish_user(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = ArenaBanishUserReq::from_bytes(body).unwrap_or_default();
    if let Some(rid) = state.char_arena_room.lock().remove(&req.target_uid)
        && let Some(room) = state.arena_rooms.lock().get_mut(&rid)
    {
        room.members.retain(|&m| m != req.target_uid);
        room.ready.remove(&req.target_uid);
    }
    let ack = ArenaBanishUserAck::default();
    sess.handle
        .send_event(ArenaBanishUserAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_arena_back_to_square(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    if let Some(char_id) = sess.char_id
        && let Some(rid) = state.char_arena_room.lock().remove(&char_id)
        && let Some(room) = state.arena_rooms.lock().get_mut(&rid)
    {
        room.members.retain(|&m| m != char_id);
        room.ready.remove(&char_id);
    }
    let ack = ArenaBackToSquareAck { result: 0 };
    sess.handle
        .send_event(ArenaBackToSquareAck::OPCODE, &ack.to_bytes(), corr);
}

/// Rock-Paper-Scissors (`GbbChallengeReq` -> `GbbChallengeAck`): 0=rock, 1=scissors, 2=paper.
pub fn handle_gbb_challenge(sess: &mut GameSession, corr: u64, body: &[u8]) {
    let req = GbbChallengeReq::from_bytes(body).unwrap_or_default();
    let server_choice: i16 = rand::thread_rng().gen_range(0..=2);
    let outcome = if req.choice == server_choice {
        0 // draw
    } else if (req.choice + 1) % 3 == server_choice {
        1 // player wins
    } else {
        2 // server wins
    };
    let ack = GbbChallengeAck {
        result: 0,
        server_choice,
        outcome,
    };
    sess.handle
        .send_event(GbbChallengeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_gbb_giveup(sess: &mut GameSession, corr: u64) {
    let ack = GbbGiveupAck::default();
    sess.handle
        .send_event(GbbGiveupAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_cronos_date(sess: &mut GameSession, corr: u64) {
    let ack = CronosDateAck {
        result: 0,
        date: [
            2026u16.to_le_bytes()[0],
            2026u16.to_le_bytes()[1],
            12,
            0,
            6,
            0,
            12,
            0,
            0,
            0,
            0,
            0,
        ],
    };
    sess.handle
        .send_event(CronosDateAck::OPCODE, &ack.to_bytes(), corr);
}
