// SPDX-License-Identifier: AGPL-3.0-only
//! Town square & layer presence (`5030`, `5031`, `5027`, `5039`, `5045`/`5046`, `5124`/`5125`).

use std::sync::Arc;

use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::lobby::{
    BackToSquareAck, JoinLayerNot, JoinLayerReq, LeaveLayerAck, LeaveLayerNot, LeaveSquareAck,
};
use darkblood_protocol::messages::system::{GTargetListAck, TargetState};
use darkblood_protocol::proudnet::square_uid;
use darkblood_protocol::types::{DEFAULT_SQUARE, layer_net_id};

use crate::handlers::build_page_char_temp;
use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_JOIN_LAYER_ACK: u32 = 5031;
pub const OPCODE_LEAVE_SQUARE_REQ: u32 = 5032;
pub const OPCODE_LEAVE_LAYER_REQ: u32 = 5037;
pub const OPCODE_BACK_TO_SQUARE_REQ: u32 = 5045;
pub const OPCODE_GTARGET_LIST_REQ: u32 = 5124;

/// Resolve a square name from the high dword of `layer_net_id`.
fn square_from_net_id(net_id: u64) -> &'static str {
    let hi = (net_id >> 32) as u32;
    for sq in ["Act1", "Act2", "ArenaLobby", "Act4"] {
        if jhash(sq) == hi {
            return sq;
        }
    }
    DEFAULT_SQUARE
}

/// `5030 JoinLayerReq` -> `5031` + `5027 JoinLayerNot` (both ways) + `5039 LeaveLayerNot` to old layer.
pub fn handle_join_layer(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let req = JoinLayerReq::from_bytes(body).unwrap_or_default();
    let new_square = square_from_net_id(req.layer_net_id).to_owned();
    let new_layer = (req.layer_net_id & 0xffff_ffff) as u32;

    let old_loc = {
        let mut online = state.online.write();
        if let Some(p) = online.get_mut(&char_id) {
            let old = (p.square.clone(), p.layer);
            p.square = new_square.clone();
            p.layer = new_layer;
            Some(old)
        } else {
            None
        }
    };

    if let Some((old_sq, old_ly)) = old_loc
        && (old_sq != new_square || old_ly != new_layer)
    {
        let leave = LeaveLayerNot {
            result: 0,
            char_uid: char_id,
        };
        state.broadcast_layer(
            &old_sq,
            old_ly,
            LeaveLayerNot::OPCODE,
            &leave.to_bytes(),
            Some(char_id),
        );
    }

    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    ch.square = new_square.clone();
    ch.layer = new_layer;
    let _ = state.db.save_character(&ch);

    // Send 5031 (same layout as BackToSquareAck: result, square_uid, layer_net_id, targets, use_waypoint, cur_ar)
    let ack = BackToSquareAck {
        result: 0,
        square_uid: square_uid(1),
        layer_net_id: layer_net_id(&new_square, new_layer),
        target_states: gtarget_states(state, &new_square),
        use_waypoint: !req.waypoint.is_empty(),
        cur_ar: ch.gold,
    };
    sess.handle
        .send_event(OPCODE_JOIN_LAYER_ACK, &ack.to_bytes(), corr);

    // Announce peers in the destination layer both ways (5027 JoinLayerNot).
    let peers = state.players_in_layer(&new_square, new_layer);
    let mut existing_peers = Vec::new();
    let my_temp = build_page_char_temp(state, &ch);
    let my_not = JoinLayerNot {
        players: vec![my_temp],
        duels: Vec::new(),
    };
    let my_not_bytes = my_not.to_bytes();

    for peer in peers {
        if peer.char_id == char_id {
            continue;
        }
        peer.handle
            .send_event(JoinLayerNot::OPCODE, &my_not_bytes, 0);
        if let Ok(Some(peer_ch)) = state.db.get_character(peer.char_id) {
            existing_peers.push(build_page_char_temp(state, &peer_ch));
        }
    }
    if !existing_peers.is_empty() {
        let peer_not = JoinLayerNot {
            players: existing_peers,
            duels: Vec::new(),
        };
        sess.handle
            .send_event(JoinLayerNot::OPCODE, &peer_not.to_bytes(), 0);
    }
}

/// `5032` Leave square / `5037` Leave layer.
pub fn handle_leave_square(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
) {
    if let Some(char_id) = sess.char_id.take() {
        crate::handlers::on_disconnect(state, char_id, sess.handle.host_id);
    }
    if opcode == OPCODE_LEAVE_SQUARE_REQ {
        let ack = LeaveSquareAck { result: 0 };
        sess.handle
            .send_event(LeaveSquareAck::OPCODE, &ack.to_bytes(), corr);
    } else {
        let ack = LeaveLayerAck { result: 0 };
        sess.handle
            .send_event(LeaveLayerAck::OPCODE, &ack.to_bytes(), corr);
    }
}

/// `5045` Back to square -> `5046 BackToSquareAck`.
pub fn handle_back_to_square(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    // Remove guest from active dungeon room without tearing down host's run.
    if let Some(room_id) = state.char_room.lock().remove(&char_id) {
        let mut rooms = state.dungeon_rooms.lock();
        if let Some(room) = rooms.get_mut(&room_id) {
            room.members.retain(|&m| m != char_id);
            if room.members.is_empty() {
                rooms.remove(&room_id);
            }
        }
    }

    let ack = BackToSquareAck {
        result: 0,
        square_uid: square_uid(1),
        layer_net_id: layer_net_id(&ch.square, ch.layer),
        target_states: gtarget_states(state, &ch.square),
        use_waypoint: false,
        cur_ar: ch.gold,
    };
    sess.handle
        .send_event(BackToSquareAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5124` GTarget list -> `5125 GTargetListAck`.
pub fn handle_gtarget_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let square = sess
        .char_id
        .and_then(|id| state.online.read().get(&id).map(|p| p.square.clone()))
        .unwrap_or_else(|| DEFAULT_SQUARE.to_owned());
    let ack = GTargetListAck {
        result: 0,
        targets: gtarget_states(state, &square),
    };
    sess.handle
        .send_event(GTargetListAck::OPCODE, &ack.to_bytes(), corr);
}

fn gtarget_states(state: &ServerState, square: &str) -> Vec<TargetState> {
    state
        .game_data
        .life_skills
        .gtargets_by_square
        .get(square)
        .map(|list| {
            list.iter()
                .map(|g| TargetState {
                    target_uid: g.uid,
                    is_active: true,
                    is_jackpot: false,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `2353 TutorialMonsterDeadNot`: advance tutorial quest `Q0882S01` (`0x34c58e7c`) hog kill counters.
pub fn handle_tutorial_monster_dead(state: &Arc<ServerState>, sess: &mut GameSession, body: &[u8]) {
    use darkblood_protocol::messages::quests::{
        QuestObjective, QuestUpdateNot, TutorialMonsterDeadNot,
    };
    const TUTORIAL_QUEST_ID: u32 = 0x34c5_8e7c;
    const WILD_HOGS: [u32; 6] = [
        0x5b3f_ec1c,
        0x5b3f_ec3d,
        0x5b42_aa43,
        0x172c_8965,
        0x1b37_1aa7,
        0x1f41_abe9,
    ];
    const BLACK_HOGS: [u32; 12] = [
        0x9692_6131,
        0x2f15_f1e8,
        0x98e7_8a14,
        0x5b3f_ec7f,
        0x9695_1f9a,
        0x2f18_b051,
        0x98ea_487d,
        0x0416_8f5d,
        0x0821_209f,
        0x0c2b_b1e1,
        0xf6ce_aeaa,
        0x27c2_0c2c,
    ];
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Ok(req) = TutorialMonsterDeadNot::from_bytes(body) else {
        return;
    };
    let obj_idx = if WILD_HOGS.contains(&req.monster_hash) {
        0usize
    } else if BLACK_HOGS.contains(&req.monster_hash) {
        1usize
    } else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    if let Some(q) = ch.active_quests.get_mut(&TUTORIAL_QUEST_ID) {
        while q.counters.len() <= obj_idx {
            q.counters.push(0);
        }
        if q.counters[obj_idx] < 2 {
            q.counters[obj_idx] += 1;
            let count = q.counters[obj_idx];
            let _ = state.db.save_character(&ch);
            let not = QuestUpdateNot {
                updates: vec![QuestObjective {
                    quest_id: TUTORIAL_QUEST_ID,
                    objective_index: obj_idx as i32,
                    count,
                }],
            };
            sess.handle
                .send_event(QuestUpdateNot::OPCODE, &not.to_bytes(), 0);
        }
    }
}
