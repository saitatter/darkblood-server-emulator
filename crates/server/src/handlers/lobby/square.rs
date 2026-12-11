// SPDX-License-Identifier: AGPL-3.0-only
//! Town (square) play: tutorial, layers, waypoints, returning from dungeons.

use darkblood_database::{ActiveQuestRecord, CharacterRecord};
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::events::NpcFirstMeetAck;
use darkblood_protocol::messages::lobby::EnterMaptoolAck;
use darkblood_protocol::messages::lobby::{
    BackToSquareAck, JoinLayerReq, LeaveLayerAck, LeaveSquareAck,
};
use darkblood_protocol::messages::quests::{
    ClearTutorialAck, NpcFirstMeetReq, QuestObjective, QuestUpdateNot, TutorialMonsterDeadNot,
    WaypointData, WaypointInsertAck, WaypointInsertReq,
};
use darkblood_protocol::proudnet::square_uid;
use darkblood_protocol::results;
use darkblood_protocol::types::{SQUARE_IDS, UPDATE_OWNER, default_layer_net_id};

use crate::game::inventory::{add_reward_items, spend_gold};
use crate::game::progression::{now, refresh_stress, stress_changed_not};
use crate::game::world;
use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_ENTER_MAPTOOL_REQ: u32 = 2016;
pub const OPCODE_CLEAR_OPENING_NOT: u32 = 2084;
pub const OPCODE_JOIN_LAYER_ACK: u32 = 5031;
pub const OPCODE_LEAVE_SQUARE_REQ: u32 = 5032;
pub const OPCODE_LEAVE_LAYER_REQ: u32 = 5037;
pub const OPCODE_BACK_TO_SQUARE_REQ: u32 = 5045;

/// Tutorial quest `Q0882S01`: objective 0 Wild Hogs (ResourceNum 71), 1 Black Hogs (72), 2 each.
const TUTORIAL_QUEST_ID: u32 = 0x34c5_8e7c;
const TUTORIAL_TARGET: i32 = 2;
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

/// High dword must be a loaded `SquareID` hash (`CanEnter`).
pub fn is_town_layer(layer_id: u64) -> bool {
    let hi = (layer_id >> 32) as u32;
    SQUARE_IDS.iter().any(|sq| jhash(sq) == hi)
}

fn load(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

/// The stored town layer when valid, else the default (`Act1` layer 0).
pub fn town_layer(ch: Option<&CharacterRecord>) -> u64 {
    ch.map(|c| c.join_layer_net_id)
        .filter(|&l| is_town_layer(l))
        .unwrap_or_else(default_layer_net_id)
}

/// Waypoint record of a town layer (name, id hash and destination point from the town map).
pub fn waypoint_data(state: &ServerState, layer_id: u64) -> WaypointData {
    match state.game_data.world.waypoint_info(layer_id) {
        Some(w) => WaypointData {
            layer_net_id: layer_id,
            name: w.name.clone(),
            waypoint_id: w.id_hash,
            x: w.x as i32,
            y: w.y as i32,
        },
        None => WaypointData {
            layer_net_id: layer_id,
            name: waypoint_label(layer_id),
            waypoint_id: 0,
            x: 0,
            y: 0,
        },
    }
}

fn waypoint_label(layer_id: u64) -> String {
    let hi = (layer_id >> 32) as u32;
    let idx = layer_id & 0xffff_ffff;
    let base = [
        ("Act1", "Elwood Village"),
        ("Act2", "Watervale Village"),
        ("Act4", "Durion Castle"),
        ("ArenaLobby", "Arena"),
    ]
    .iter()
    .find(|(sq, _)| jhash(sq) == hi)
    .map(|(_, n)| (*n).to_owned())
    .or_else(|| {
        SQUARE_IDS
            .iter()
            .find(|sq| jhash(sq) == hi)
            .map(|s| (*s).to_owned())
    })
    .unwrap_or_else(|| "Town".to_owned());
    if idx != 0 {
        format!("{base} #{idx}")
    } else {
        base
    }
}

/// Passive town stress recovery and the daily reset, with `2023` on change.
pub fn sync_passive_stress(state: &ServerState, char_id: i64) {
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    if refresh_stress(&mut ch, now()) {
        let _ = state.db.save_character(&ch);
        state.send_msg_to(char_id, &stress_changed_not(&ch));
    }
}

/// `2082 ClearTutorialReq` (`i32` prefix + bool completed) -> `2083`.
///
/// Rewards come from `tutorialreward.lua` (complete or skip) and are granted once. The client
/// switches to town without a new `2007`, so the whole inventory (worn gear included) is resent.
pub fn handle_clear_tutorial(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let completed = body.len() > 4 && body[4] != 0;
    let mut elements = Vec::new();
    if let Some(mut ch) = load(state, sess) {
        if !ch.tutorial_cleared {
            let mode = if completed { "complete" } else { "skip" };
            let rewards: Vec<(String, u32)> = state
                .game_data
                .character
                .tutorial_rewards
                .get(mode)
                .map(|r| {
                    r.iter()
                        .map(|r| (r.item_code.clone(), u32::from(r.count)))
                        .collect()
                })
                .unwrap_or_default();
            add_reward_items(&state.game_data, &mut ch, &rewards);
        }
        ch.tutorial_cleared = true;
        let _ = state.db.save_character(&ch);
        elements = ch
            .items
            .iter()
            .map(|i| i.to_wire(&state.game_data, UPDATE_OWNER))
            .collect();
    }
    sess.reply(
        &ClearTutorialAck {
            result: 0,
            elements,
        },
        corr,
    );
}

/// `2353 TutorialMonsterDeadNot`: count tutorial hog kills (`2075` on progress).
pub fn handle_tutorial_monster_dead(state: &ServerState, sess: &GameSession, body: &[u8]) {
    let Ok(req) = TutorialMonsterDeadNot::from_bytes(body) else {
        return;
    };
    let obj = if WILD_HOGS.contains(&req.monster_hash) {
        0usize
    } else if BLACK_HOGS.contains(&req.monster_hash) {
        1
    } else {
        return;
    };
    let Some(mut ch) = load(state, sess) else {
        return;
    };
    let next_uid = ch.active_quests.values().map(|q| q.uid).max().unwrap_or(0) + 1;
    let quest = ch
        .active_quests
        .entry(TUTORIAL_QUEST_ID)
        .or_insert_with(|| ActiveQuestRecord {
            quest_id: TUTORIAL_QUEST_ID,
            uid: next_uid,
            tracked: true,
            counters: vec![0, 0],
            start_time: 0,
        });
    if quest.counters.len() < 2 {
        quest.counters.resize(2, 0);
    }
    if quest.counters[obj] >= TUTORIAL_TARGET {
        return;
    }
    quest.counters[obj] += 1;
    let count = quest.counters[obj];
    let _ = state.db.save_character(&ch);
    sess.send(&QuestUpdateNot {
        updates: vec![QuestObjective {
            quest_id: TUTORIAL_QUEST_ID,
            objective_index: obj as i32,
            count,
        }],
    });
}

/// `2094 NpcFirstMeetReq` -> `2095`.
pub fn handle_npc_first_meet(sess: &GameSession, corr: u64, body: &[u8]) {
    let npc_id = NpcFirstMeetReq::from_bytes(body).map_or(0, |r| r.npc_id);
    sess.reply(&NpcFirstMeetAck { result: 0, npc_id }, corr);
}

/// `5045 BackToSquareReq` -> `5046`: return from a dungeon to the town layer left from.
///
/// A solo room ends; the host of a party room brings back the members still in the run (or
/// at the gate). A party survives the gate or a run; leaving it has its own request (`5005`).
pub fn handle_back_to_square(state: &ServerState, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    state.with_run(char_id, |r| {
        r.in_dungeon = false;
        r.dungeon_cleared = false;
    });
    let members = crate::handlers::dungeon::back_to_square_members(state, sess);
    let ch = load(state, sess);
    sess.reply(
        &BackToSquareAck {
            result: 0,
            square_uid: square_uid(u64::from(sess.square_id)),
            layer_net_id: town_layer(ch.as_ref()),
            cur_ar: ch.as_ref().map_or(0, |c| c.gold),
            ..Default::default()
        },
        corr,
    );
    sync_passive_stress(state, char_id);
    for member in members {
        let mch = state.db.get_character(member).ok().flatten();
        let square = state.online_player(member).map_or(1, |p| p.square_id);
        state.send_msg_to(
            member,
            &BackToSquareAck {
                result: 0,
                square_uid: square_uid(u64::from(square)),
                layer_net_id: town_layer(mch.as_ref()),
                cur_ar: mch.as_ref().map_or(0, |c| c.gold),
                ..Default::default()
            },
        );
        sync_passive_stress(state, member);
    }
}

/// `5030 JoinLayerReq` -> `5031` (`BackToSquareAck` layout): change town layer, paying waypoint
/// travel; peers see `5039` on the old layer and the spawn on the new one.
pub fn handle_join_layer(state: &ServerState, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let req = JoinLayerReq::from_bytes(body).ok();
    let layer_id = req
        .as_ref()
        .map_or_else(default_layer_net_id, |r| r.layer_net_id);
    let use_waypoint = req
        .as_ref()
        .is_some_and(|r| r.waypoint.first().is_some_and(|&b| b != 0));
    let mut ch = load(state, sess);
    let prev_layer = town_layer(ch.as_ref());
    if use_waypoint && let Some(c) = ch.as_mut() {
        let wd = &state.game_data.world;
        if let (Some(src), Some(dst)) = (wd.waypoint_info(prev_layer), wd.waypoint_info(layer_id))
            && src.id != dst.id
        {
            let cost = wd.portal_cost(&src.id, &dst.id, c.level);
            if cost > 0 {
                if !spend_gold(c, cost) {
                    sess.handle.reply_as(
                        OPCODE_JOIN_LAYER_ACK,
                        &BackToSquareAck {
                            result: results::NOT_ENOUGH_AR as _,
                            square_uid: square_uid(u64::from(sess.square_id)),
                            layer_net_id: prev_layer,
                            cur_ar: c.gold,
                            ..Default::default()
                        },
                        corr,
                    );
                    return;
                }
                let _ = state.db.save_character(c);
            }
        }
    }
    if layer_id != prev_layer {
        crate::handlers::life::stop_fishing(state, sess);
    }
    // Keep the last town layer so 2007 and 5046 spawn the player there.
    if let Some(c) = ch.as_mut()
        && is_town_layer(layer_id)
        && c.join_layer_net_id != layer_id
    {
        c.join_layer_net_id = layer_id;
        let _ = state.db.save_character(c);
    }
    let moved = world::change_layer(state, sess, layer_id);
    if let (Some((_, previous)), Some(char_id)) = (&moved, sess.char_id)
        && *previous != layer_id
    {
        crate::handlers::commerce::cancel_world_trade(state, char_id, false);
    }
    sess.handle.reply_as(
        OPCODE_JOIN_LAYER_ACK,
        &BackToSquareAck {
            result: 0,
            square_uid: square_uid(u64::from(sess.square_id)),
            layer_net_id: layer_id,
            use_waypoint,
            cur_ar: ch.as_ref().map_or(0, |c| c.gold),
            ..Default::default()
        },
        corr,
    );
    if let Some(char_id) = sess.char_id {
        sync_passive_stress(state, char_id);
    }
    if let Some((player, previous)) = moved {
        if previous != layer_id {
            world::broadcast_layer_leave(state, &player, previous);
        }
        world::broadcast_player_spawn(state, &player);
    }
}

/// `2016` -> `2017 EnterMaptoolAck`.
pub fn handle_enter_maptool(sess: &GameSession, corr: u64) {
    sess.reply(&EnterMaptoolAck::default(), corr);
}

/// `2344 WaypointInsertReq` -> `2345`: register a visited portal waypoint.
pub fn handle_waypoint_insert(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let layer = WaypointInsertReq::from_bytes(body)
        .map_or_else(|_| default_layer_net_id(), |r| r.layer_net_id);
    if let Some(mut ch) = load(state, sess)
        && !ch.waypoints.contains(&layer)
    {
        ch.waypoints.push(layer);
        let _ = state.db.save_character(&ch);
    }
    sess.reply(
        &WaypointInsertAck {
            result: 0,
            layer_net_id: layer,
            waypoint: waypoint_data(state, layer),
        },
        corr,
    );
}

/// Leave the town: fishing stops, the dungeon room is left and the world presence removed.
fn leave_town(state: &ServerState, sess: &mut GameSession) {
    crate::handlers::life::stop_fishing(state, sess);
    crate::handlers::dungeon::leave_room(state, sess);
    if sess.char_id.is_some() {
        world::remove_session_player(state, sess);
    }
}

/// `5037` (in-game "Select Character") -> `5038`; the client then sends `2008`.
pub fn handle_leave_layer(state: &ServerState, sess: &mut GameSession, corr: u64) {
    leave_town(state, sess);
    sess.reply(&LeaveLayerAck { result: 0 }, corr);
}

/// `5032` (character select back to the server list) -> `5033`.
pub fn handle_leave_square(state: &ServerState, sess: &mut GameSession, corr: u64) {
    leave_town(state, sess);
    sess.reply(&LeaveSquareAck { result: 0 }, corr);
}

/// Route square opcodes; returns `false` for other domains.
pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    use darkblood_protocol::messages::quests::ClearTutorialReq;
    match opcode {
        ClearTutorialReq::OPCODE => handle_clear_tutorial(state, sess, corr, body),
        OPCODE_CLEAR_OPENING_NOT => {} // cinematic intro complete; notification only
        TutorialMonsterDeadNot::OPCODE => handle_tutorial_monster_dead(state, sess, body),
        NpcFirstMeetReq::OPCODE => handle_npc_first_meet(sess, corr, body),
        OPCODE_BACK_TO_SQUARE_REQ => handle_back_to_square(state, sess, corr),
        JoinLayerReq::OPCODE => handle_join_layer(state, sess, corr, body),
        OPCODE_ENTER_MAPTOOL_REQ => handle_enter_maptool(sess, corr),
        WaypointInsertReq::OPCODE => handle_waypoint_insert(state, sess, corr, body),
        OPCODE_LEAVE_LAYER_REQ => handle_leave_layer(state, sess, corr),
        OPCODE_LEAVE_SQUARE_REQ => handle_leave_square(state, sess, corr),
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use darkblood_protocol::types::layer_net_id;

    #[test]
    fn town_layers_and_labels() {
        assert!(is_town_layer(layer_net_id("Act2", 3)));
        assert!(!is_town_layer(0x1234_5678_0000_0001));
        assert_eq!(waypoint_label(layer_net_id("Act1", 0)), "Elwood Village");
        assert_eq!(waypoint_label(layer_net_id("Act4", 2)), "Durion Castle #2");
    }
}
