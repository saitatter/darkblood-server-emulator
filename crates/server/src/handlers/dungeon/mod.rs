// SPDX-License-Identifier: AGPL-3.0-only
//! Dungeons & shared party rooms (`2010`, `5001`, `5003`, `5043`, `5009`, `5013`, `5017`, `5090`, `5093`, `5052`, `2448`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use darkblood_database::{CharacterRecord, ItemRecord};
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::dungeon::{
    AgainSelectDungeonAck, ChangeDungeonLayerNot, ChangeItemObtainAck, ChangeItemObtainReq,
    ChangeMapCodeAck, ChangeRoomHostAck, ChangeRoomHostReq, ChangeRoomInfoAck, ChangeRoomInfoReq,
    ChoiceRewardPartyRankAck, ChoiceRewardPartyRankReq, CreateRoomAck, CreateRoomReq,
    DailyRebirthCoinUseAck, FinishGameAck, FinishGameReq, GameplayDieCharAck, GameplayDieCharReq,
    JoinRoomAck, JoinRoomReq, LeaveRoomAck, MonsterDeadReq, MonsterRegenAck, RequestJoinRoomAck,
    RequestJoinRoomReq, RoomInfo, RoomInfoListAck, RoomMemInfoAck, SelectDungeonAck, SingleReward,
    StartGameAck, StartGameReq, TrainingJoinRoomAck, TrainingLeaveRoomAck, TreasureFindAck,
};
use darkblood_protocol::messages::inventory::{
    DragItemAck, DropItemNot, GetDropArNot, ItemDropEntry, PickUpItemReq, PickUpItemResultAck,
};
use darkblood_protocol::messages::quests::{QuestObjective, QuestUpdateNot};
use darkblood_protocol::messages::system::{ChangeExpNot, LevelUpNot, RebirthCoinChangeNot};
use darkblood_protocol::proudnet::relay_address;
use darkblood_protocol::types::UPDATE_OWNER;
use rand::Rng;

use crate::state::{DungeonRoom, ServerState, SessionHandle};
use crate::transport::GameSession;

pub const OPCODE_SELECT_DUNGEON_REQ: u32 = 5043;
pub const OPCODE_CHANGE_MAP_CODE_REQ: u32 = 5009;

fn build_room_info(r: &DungeonRoom) -> RoomInfo {
    RoomInfo {
        room_id: r.id,
        name: r.name.clone(),
        max_users: i16::from(r.max_users),
        cur_users: r.members.len() as i16,
        state: i32::from(r.state),
        host_uid: r.host_id,
        gate_id: 0,
        map_id: 0,
        diff: i16::from(r.difficulty),
    }
}

/// `2010 RoomInfoListReq` -> `2011 RoomInfoListAck`.
pub fn handle_room_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let rooms: Vec<RoomInfo> = state
        .dungeon_rooms
        .lock()
        .values()
        .map(build_room_info)
        .collect();
    let ack = RoomInfoListAck {
        result: 0,
        rooms,
        ..Default::default()
    };
    sess.handle
        .send_event(RoomInfoListAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5001 CreateRoomReq` -> `5002 CreateRoomAck`.
pub fn handle_create_room(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let req = CreateRoomReq::from_bytes(body).unwrap_or_default();
    let room_id = state.alloc_uid();
    let room = DungeonRoom {
        id: room_id,
        host_id: char_id,
        name: req.name.clone(),
        gate_id: String::new(),
        map_id: String::new(),
        difficulty: req.diff.max(0) as u8,
        max_users: req.max_users.clamp(1, 4) as u8,
        state: 0,
        members: vec![char_id],
        rand_seed: rand::random(),
        claimed_rewards: HashSet::new(),
        extra_box_cost: 0,
        extra_boxes: 0,
        dead_monsters: HashSet::new(),
        kill_count: 0,
        score: 0,
        visited_layers: HashSet::new(),
        next_drop_uid: 1,
        floor_drops: HashMap::new(),
    };
    let info = build_room_info(&room);
    state.dungeon_rooms.lock().insert(room_id, room);
    state.char_room.lock().insert(char_id, room_id);

    let ack = CreateRoomAck {
        result: 0,
        room: info,
        team_id: room_id as u32,
        relay: relay_address(state.relay_port),
    };
    sess.handle
        .send_event(CreateRoomAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5003 JoinRoomReq` -> `5004 JoinRoomAck`.
pub fn handle_join_room(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, JoinRoomReq::from_bytes(body)) else {
        return;
    };
    let mut rooms = state.dungeon_rooms.lock();
    let Some(room) = rooms.get_mut(&req.room_id) else {
        let ack = JoinRoomAck {
            result: 7, // JERI_ROOM_NOT_EXISTS
            ..Default::default()
        };
        sess.handle
            .send_event(JoinRoomAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    if room.members.len() >= room.max_users as usize && !room.members.contains(&char_id) {
        let ack = JoinRoomAck {
            result: 3, // JERI_JOIN_FAIL_ROOM_FULL
            ..Default::default()
        };
        sess.handle
            .send_event(JoinRoomAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    if !room.members.contains(&char_id) {
        room.members.push(char_id);
    }
    state.char_room.lock().insert(char_id, room.id);

    let ack = JoinRoomAck {
        result: 0,
        room: build_room_info(room),
        host_uid: room.host_id,
        relay: relay_address(state.relay_port),
        ..Default::default()
    };
    sess.handle
        .send_event(JoinRoomAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5043` Select dungeon gate -> `5044 SelectDungeonAck`.
pub fn handle_select_dungeon(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let gate_id = parse_first_wstring(body).unwrap_or_default();
    if let Some(&room_id) = state.char_room.lock().get(&char_id)
        && let Some(room) = state.dungeon_rooms.lock().get_mut(&room_id)
    {
        room.gate_id = gate_id.clone();
    }
    let quest_ids: Vec<u32> = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .map(|ch| ch.active_quests.keys().copied().collect())
        .unwrap_or_default();
    let ack = SelectDungeonAck {
        result: 0,
        gate_id,
        quest_ids,
        ..Default::default()
    };
    sess.handle
        .send_event(SelectDungeonAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5009` Change map code -> `5010 ChangeMapCodeAck`.
pub fn handle_change_map_code(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let map_code = parse_first_wstring(body).unwrap_or_default();
    if let Some(&room_id) = state.char_room.lock().get(&char_id)
        && let Some(room) = state.dungeon_rooms.lock().get_mut(&room_id)
    {
        room.map_id = map_code.clone();
    }
    let ack = ChangeMapCodeAck {
        result: 0,
        map_code,
        ..Default::default()
    };
    sess.handle
        .send_event(ChangeMapCodeAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5013 StartGameReq` -> `5014 StartGameAck` (broadcast to all room members).
pub fn handle_start_game(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let req = StartGameReq::from_bytes(body).unwrap_or_default();
    let (map_code, members, rand_seed) = {
        let room_id = state.char_room.lock().get(&char_id).copied();
        if let Some(rid) = room_id
            && let Some(room) = state.dungeon_rooms.lock().get_mut(&rid)
        {
            if !req.map_code.is_empty() {
                room.map_id = req.map_code.clone();
            }
            room.state = 1;
            room.claimed_rewards.clear();
            room.dead_monsters.clear();
            room.kill_count = 0;
            room.score = 0;
            room.visited_layers.clear();
            room.floor_drops.clear();
            room.next_drop_uid = 1;
            (room.map_id.clone(), room.members.clone(), room.rand_seed)
        } else {
            let room_id = state.alloc_uid();
            let seed: u32 = rand::random();
            let room = DungeonRoom {
                id: room_id,
                host_id: char_id,
                name: "_singleplay".to_owned(),
                gate_id: String::new(),
                map_id: req.map_code.clone(),
                difficulty: 0,
                max_users: 1,
                state: 1,
                members: vec![char_id],
                rand_seed: seed,
                claimed_rewards: HashSet::new(),
                extra_box_cost: 0,
                extra_boxes: 0,
                dead_monsters: HashSet::new(),
                kill_count: 0,
                score: 0,
                visited_layers: HashSet::new(),
                next_drop_uid: 1,
                floor_drops: HashMap::new(),
            };
            state.dungeon_rooms.lock().insert(room_id, room);
            state.char_room.lock().insert(char_id, room_id);
            (req.map_code.clone(), vec![char_id], seed)
        }
    };

    if map_code.is_empty() {
        let ack = StartGameAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(StartGameAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    let ack = StartGameAck {
        result: 0,
        map_code,
        rand_seed,
        player_count: members.len() as u16,
        ..Default::default()
    };
    let bytes = ack.to_bytes();
    for m in members {
        if m == char_id {
            sess.handle.send_event(StartGameAck::OPCODE, &bytes, corr);
        } else {
            state.send_to_char(m, StartGameAck::OPCODE, &bytes);
        }
    }
}

fn ratio_to_rank(ratio: f64) -> i32 {
    if ratio >= 0.9 {
        6
    } else if ratio >= 0.75 {
        5
    } else if ratio >= 0.625 {
        4
    } else if ratio >= 0.375 {
        3
    } else if ratio >= 0.225 {
        2
    } else if ratio >= 0.1 {
        1
    } else {
        0
    }
}

fn parse_finish_game_tail(tail: &[u8]) -> (BTreeMap<i64, i32>, i32) {
    if tail.is_empty() {
        return (BTreeMap::new(), 0);
    }
    let mut r = darkblood_protocol::jser::JSerReader::new(tail);
    let Ok(party_scores) = r.read_tagged_map(
        darkblood_protocol::jser::JSerReader::read_i64,
        darkblood_protocol::jser::JSerReader::read_i32,
    ) else {
        return (BTreeMap::new(), 0);
    };
    let _ = r.read_tagged_map(
        darkblood_protocol::jser::JSerReader::read_i64,
        darkblood_protocol::jser::JSerReader::read_i32,
    );
    let total_monster_hp = if r.remaining() >= 4 {
        r.read_i32().unwrap_or(0)
    } else {
        0
    };
    (party_scores, total_monster_hp)
}

/// `5017 FinishGameReq` -> `5018 FinishGameAck`.
pub fn handle_finish_game(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let req = FinishGameReq::from_bytes(body).unwrap_or_default();
    let (room_id, map_code, members, kill_count, score) = {
        let room_id = state.char_room.lock().get(&char_id).copied();
        if let Some(rid) = room_id
            && let Some(room) = state.dungeon_rooms.lock().get_mut(&rid)
        {
            room.state = 2;
            (
                Some(rid),
                room.map_id.clone(),
                room.members.clone(),
                room.kill_count,
                room.score,
            )
        } else {
            (None, String::new(), vec![char_id], 0, 0)
        }
    };

    let (party_scores, total_monster_hp) = parse_finish_game_tail(&req.tail);
    let fallback_rank = fallback_rank_from_stats(score, kill_count);

    let mut rewards = BTreeMap::new();
    let mut member_ranks = Vec::new();
    let mut extra_box_cost = 0i32;
    let mut max_extra_boxes = 0i32;

    for &m in &members {
        if let Ok(Some(mut ch)) = state.db.get_character(m) {
            let member_rank = if total_monster_hp > 0
                && let Some(&mscore) = party_scores.get(&m)
            {
                ratio_to_rank(f64::from(mscore) / f64::from(total_monster_hp))
            } else {
                fallback_rank
            };
            member_ranks.push(member_rank);

            let extra_boxes = if req.is_clear {
                match member_rank {
                    0 => 0,
                    1..=3 => 1,
                    4..=5 => 2,
                    _ => 3,
                }
            } else {
                0
            };
            max_extra_boxes = max_extra_boxes.max(extra_boxes);
            if req.is_clear {
                let member_cost = (i32::from(ch.level) * 200).max(500);
                extra_box_cost = extra_box_cost.max(member_cost);
            }
            let exp_bonus_rate = match member_rank {
                0 => 0.065,
                1 => 0.07,
                2 => 0.075,
                3 => 0.10,
                4 => 0.13,
                5 => 0.17,
                _ => 0.20,
            };

            let clear_exp = if req.is_clear {
                let base = (score as i64).max(200);
                let bonus = (base as f64 * exp_bonus_rate) as i64;
                if !map_code.is_empty()
                    && let Some(d) = state.game_data.world.dungeon_maps.get(&map_code)
                {
                    let key = jhash(&d.dungeon_id);
                    let entry = ch.dungeon_history.entry(key).or_insert(0);
                    if d.difficulty >= *entry {
                        *entry = d.difficulty.saturating_add(1);
                    }
                }
                ch.roulette_points = (ch.roulette_points + 10.0).min(100.0);
                advance_dungeon_clear_quests(state, &mut ch, &map_code, &sess.handle, m);
                let target_handle = state
                    .online
                    .read()
                    .get(&m)
                    .map(|p| p.handle.clone())
                    .unwrap_or_else(|| sess.handle.clone());
                grant_exp_and_level_up(state, &mut ch, base + bonus, &target_handle);
                let _ = state.db.save_character(&ch);
                (base as i32, bonus as i32)
            } else {
                (0, 0)
            };
            rewards.insert(
                m,
                SingleReward {
                    total: clear_exp.0 + clear_exp.1,
                    rate_a: 100,
                    rate_b: 100,
                    exp: clear_exp.0,
                    bonus_exp: clear_exp.1,
                    final_total_exp: clear_exp.0 + clear_exp.1,
                    extra_box_count: extra_boxes,
                    rank: member_rank,
                },
            );
        }
    }

    let party_rank = if total_monster_hp > 0 && !party_scores.is_empty() {
        let sum: i64 = party_scores.values().map(|&v| i64::from(v)).sum();
        ratio_to_rank(sum as f64 / f64::from(total_monster_hp))
    } else if !member_ranks.is_empty() {
        (member_ranks.iter().sum::<i32>() as f64 / member_ranks.len() as f64).round() as i32
    } else {
        fallback_rank
    };
    let box_grade = match party_rank {
        0..=2 => 0,
        3 => 1,
        4 => 2,
        5 => 3,
        _ => 4,
    };

    if let Some(rid) = room_id
        && let Some(room) = state.dungeon_rooms.lock().get_mut(&rid)
    {
        room.extra_box_cost = extra_box_cost;
        room.extra_boxes = max_extra_boxes;
    }

    let ack = FinishGameAck {
        result: 0,
        is_clear: req.is_clear,
        map_code,
        rewards: if req.is_clear {
            rewards
        } else {
            BTreeMap::new()
        },
        rank_first: party_rank,
        rank_final: party_rank,
        box_grade,
        extra_box_cost: if req.is_clear { extra_box_cost } else { 0 },
        ..Default::default()
    };
    let bytes = ack.to_bytes();
    for m in members {
        if m == char_id {
            sess.handle.send_event(FinishGameAck::OPCODE, &bytes, corr);
        } else {
            state.send_to_char(m, FinishGameAck::OPCODE, &bytes);
        }
    }
}

/// `5090 ChoiceRewardPartyRankReq` -> `5091 ChoiceRewardPartyRankAck` (free + paid bonus chests, broadcast to peers).
pub fn handle_choice_reward(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let req = ChoiceRewardPartyRankReq::from_bytes(body).unwrap_or_default();
    let (already_claimed, peers, map_code, extra_box_cost, extra_boxes) = {
        let room_id = state.char_room.lock().get(&char_id).copied();
        if let Some(rid) = room_id
            && let Some(room) = state.dungeon_rooms.lock().get_mut(&rid)
        {
            let inserted = room.claimed_rewards.insert((char_id, req.card_index));
            (
                !inserted,
                room.members.clone(),
                room.map_id.clone(),
                room.extra_box_cost,
                room.extra_boxes,
            )
        } else {
            (false, vec![char_id], String::new(), 500, 2)
        }
    };
    if already_claimed {
        let ack = ChoiceRewardPartyRankAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(ChoiceRewardPartyRankAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let cost = if req.card_index >= 2 {
        i64::from(extra_box_cost.max(0))
    } else {
        0
    };
    let _ = extra_boxes;
    if cost > 0 && ch.gold < cost {
        let ack = ChoiceRewardPartyRankAck {
            result: 102, // NOT_ENOUGH_AR
            ..Default::default()
        };
        sess.handle
            .send_event(ChoiceRewardPartyRankAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    // Roll a non-money item reward from the dungeon's loot rules, falling back to a potion.
    let mut reward_code = "Ihppa0001".to_owned();
    if let Some(rules) = dungeon_loot_rules(state, &map_code) {
        let non_ar: Vec<_> = rules
            .iter()
            .filter(|r| !r.looting_id.ends_with("_Ar"))
            .collect();
        if !non_ar.is_empty() {
            let pick = non_ar[rand::thread_rng().gen_range(0..non_ar.len())];
            if let Some(code) = pick_loot_item(state, &pick.looting_id, ch.char_class)
                && !state.game_data.world.money_drops.contains_key(&code)
            {
                reward_code = code;
            }
        }
    }

    // Find a free cell across all equipped non-equipment bags.
    let mut inv_bags: Vec<_> = ch.bags.iter().filter(|b| b.bag_id != 1).collect();
    inv_bags.sort_by_key(|b| b.slot);
    let mut free_cell = None;
    'outer: for b in &inv_bags {
        let cap = b.capacity.max(5);
        for s in 0..cap {
            if !ch
                .items
                .iter()
                .any(|i| i.container == b.bag_id && i.slot == s)
            {
                free_cell = Some((b.bag_id, s));
                break 'outer;
            }
        }
    }
    let Some((container, slot)) = free_cell else {
        let ack = ChoiceRewardPartyRankAck {
            result: 52, // INVEN_FULL
            ..Default::default()
        };
        sess.handle
            .send_event(ChoiceRewardPartyRankAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    ch.gold -= cost;
    let uid = ch.alloc_item_uid();
    let rec = ItemRecord {
        uid,
        code: reward_code.clone(),
        container,
        slot,
        count: 1,
        durability: state.game_data.items.max_durability(&reward_code),
        upgrade: 0xffff,
        quality: 0,
        rand_attrs: Vec::new(),
        dyes: Vec::new(),
    };
    let wire_item = rec.to_wire(UPDATE_OWNER);
    ch.items.push(rec);
    let _ = state.db.save_character(&ch);

    let ack = ChoiceRewardPartyRankAck {
        result: 0,
        char_uid: char_id,
        item_id: jhash(&reward_code),
        quality: 0,
        count: 1,
        box_type: req.card_index,
        box_cost: cost as i32,
        items: vec![wire_item],
        gold: ch.gold,
    };
    sess.handle
        .send_event(ChoiceRewardPartyRankAck::OPCODE, &ack.to_bytes(), corr);

    let peer_ack = ChoiceRewardPartyRankAck {
        result: 0,
        char_uid: char_id,
        item_id: jhash(&reward_code),
        quality: 0,
        count: 1,
        box_type: req.card_index,
        box_cost: 0,
        items: Vec::new(),
        gold: 0,
    };
    let peer_bytes = peer_ack.to_bytes();
    for m in peers {
        if m != char_id {
            state.send_to_char(m, ChoiceRewardPartyRankAck::OPCODE, &peer_bytes);
        }
    }
}

/// `5093 GameplayDieCharReq` -> `5094 GameplayDieCharAck` (supports teammate revive + party broadcast).
pub fn handle_die_char(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let req = GameplayDieCharReq::from_bytes(body).unwrap_or_default();
    let mut remaining_coins = 3u16;
    if !req.bDie
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        if ch.rebirth_coins > 0 {
            ch.rebirth_coins -= 1;
            let _ = state.db.save_character(&ch);
        }
        remaining_coins = ch.rebirth_coins;
    }

    let ack = GameplayDieCharAck {
        result: 0,
        char_uid: if req.char_uid != 0 {
            req.char_uid
        } else {
            char_id
        },
        other_uid: char_id,
        bDie: req.bDie,
        layer_id: req.layer_id,
        x: req.x,
        y: req.y,
        rebirth_coin: remaining_coins,
        ..Default::default()
    };
    let bytes = ack.to_bytes();
    sess.handle
        .send_event(GameplayDieCharAck::OPCODE, &bytes, corr);

    if let Some(&rid) = state.char_room.lock().get(&char_id)
        && let Some(room) = state.dungeon_rooms.lock().get(&rid)
    {
        for &m in &room.members {
            if m != char_id {
                state.send_to_char(m, GameplayDieCharAck::OPCODE, &bytes);
            }
        }
    }
}

/// `5052 AgainSelectDungeonReq` -> `5053 AgainSelectDungeonAck` (broadcast to party members).
pub fn handle_again_select_dungeon(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let ack = AgainSelectDungeonAck {
        result: 0,
        ..Default::default()
    };
    let bytes = ack.to_bytes();
    sess.handle
        .send_event(AgainSelectDungeonAck::OPCODE, &bytes, corr);
    if let Some(&rid) = state.char_room.lock().get(&char_id)
        && let Some(room) = state.dungeon_rooms.lock().get(&rid)
    {
        for &m in &room.members {
            if m != char_id {
                state.send_to_char(m, AgainSelectDungeonAck::OPCODE, &bytes);
            }
        }
    }
}

/// `2448 DailyRebirthCoinUseReq` -> `2449 DailyRebirthCoinUseAck` + `2286 RebirthCoinChangeNot`.
pub fn handle_daily_rebirth_coins(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    if ch.daily_rebirth_recv < 3 && ch.rebirth_coins < 3 {
        let grant = (3 - ch.rebirth_coins).min(3 - ch.daily_rebirth_recv);
        ch.rebirth_coins += grant;
        ch.daily_rebirth_recv += grant;
        let _ = state.db.save_character(&ch);
    }
    let ack = DailyRebirthCoinUseAck {
        result: 0,
        daily_recv_cnt: ch.daily_rebirth_recv,
        pcbang_coin_remain: 0,
    };
    sess.handle
        .send_event(DailyRebirthCoinUseAck::OPCODE, &ack.to_bytes(), corr);

    let not = RebirthCoinChangeNot {
        result: 0,
        coins: ch.rebirth_coins as i16,
    };
    sess.handle
        .send_event(RebirthCoinChangeNot::OPCODE, &not.to_bytes(), 0);
}

/// `5060 RoomMemInfoReq` -> `5061 RoomMemInfoAck`.
pub fn handle_room_mem_info(sess: &mut GameSession, corr: u64) {
    let ack = RoomMemInfoAck {
        result: 0,
        ..Default::default()
    };
    sess.handle
        .send_event(RoomMemInfoAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5088 ChangeItemObtainReq` -> `5089 ChangeItemObtainAck`.
pub fn handle_change_looting_mode(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let mode = ChangeItemObtainReq::from_bytes(body)
        .map(|r| r.mode)
        .unwrap_or(false);
    if let Some(char_id) = sess.char_id
        && let Some(&pid) = state.char_party.lock().get(&char_id)
        && let Some(party) = state.parties.lock().get_mut(&pid)
    {
        party.looting_mode = u8::from(mode);
    }
    let ack = ChangeItemObtainAck { result: 0, mode };
    sess.handle
        .send_event(ChangeItemObtainAck::OPCODE, &ack.to_bytes(), corr);
}

fn parse_first_wstring(body: &[u8]) -> Option<String> {
    let mut r = darkblood_protocol::jser::JSerReader::new(body);
    if r.peek(4) == darkblood_protocol::jser::REQUEST_HEADER_BYTES {
        let _ = r.read_u32();
    }
    r.read_wstring().ok()
}

fn fallback_rank_from_stats(score: u32, kill_count: u32) -> i32 {
    if score >= 50_000 || kill_count >= 25 {
        6
    } else if score >= 30_000 || kill_count >= 20 {
        5
    } else if score >= 15_000 || kill_count >= 15 {
        4
    } else if score >= 8_000 || kill_count >= 10 {
        3
    } else if score >= 3_000 || kill_count >= 5 {
        2
    } else if score >= 1_000 || kill_count >= 2 {
        1
    } else {
        0
    }
}

/// Grant EXP to `ch`, applying any level-ups and sending `5086 ChangeExpNot` + `5087 LevelUpNot`.
pub fn grant_exp_and_level_up(
    state: &ServerState,
    ch: &mut CharacterRecord,
    gain: i64,
    handle: &SessionHandle,
) {
    if gain <= 0 {
        return;
    }
    ch.exp = ch.exp.saturating_add(gain);
    let base_class = ch.char_class & 0x0f;
    let mut leveled = false;
    loop {
        let needed = state
            .game_data
            .character
            .char_stats
            .get(&(base_class, ch.level))
            .map(|r| r.up_exp)
            .unwrap_or(0);
        if needed <= 0 || ch.exp < needed || ch.level >= 60 {
            break;
        }
        ch.exp -= needed;
        ch.level = ch.level.saturating_add(1);
        leveled = true;
    }

    let exp_not = ChangeExpNot {
        exp_total: ch.exp as i32,
        basic_exp: gain as i32,
        total_gain_exp: gain as i32,
        ..Default::default()
    };
    handle.send_event(ChangeExpNot::OPCODE, &exp_not.to_bytes(), 0);

    if leveled {
        if let Some(p) = state.online.write().get_mut(&ch.id) {
            p.level = ch.level;
        }
        let total_ap = state.game_data.character.total_ap(ch.level);
        let ap = (total_ap - ch.sp_spent).max(0) as u32;
        let lvl_not = LevelUpNot {
            ap_slots: vec![ap, ap],
            char_uid: ch.id,
            new_level: ch.level as u8,
            exp: ch.exp as u32,
            total_ap: ap,
            flag: false,
        };
        handle.send_event(LevelUpNot::OPCODE, &lvl_not.to_bytes(), 0);
    }
}

fn advance_monster_kill_quests(
    state: &ServerState,
    ch: &mut CharacterRecord,
    monster_hash: u32,
    monster_id: Option<&str>,
    handle: &SessionHandle,
) {
    let mut updates = Vec::new();
    for (q_hash, q_rec) in &mut ch.active_quests {
        let Some(chain) = state.game_data.quests.chains.get(q_hash) else {
            continue;
        };
        for (obj_idx, mission_id) in chain.iter().enumerate() {
            let Some(m) = state.game_data.quests.missions.get(mission_id) else {
                continue;
            };
            if m.mission_type != 0 {
                continue;
            }
            let matches = m.target_hash == monster_hash
                || monster_id.is_some_and(|id| m.target_id.eq_ignore_ascii_case(id));
            if !matches {
                continue;
            }
            while q_rec.counters.len() <= obj_idx {
                q_rec.counters.push(0);
            }
            let target = m.target_value as i32;
            if q_rec.counters[obj_idx] < target {
                q_rec.counters[obj_idx] += 1;
                updates.push(QuestObjective {
                    quest_id: *q_hash,
                    objective_index: obj_idx as i32,
                    count: q_rec.counters[obj_idx],
                });
            }
        }
    }
    if !updates.is_empty() {
        let not = QuestUpdateNot { updates };
        handle.send_event(QuestUpdateNot::OPCODE, &not.to_bytes(), 0);
    }
}

fn advance_dungeon_clear_quests(
    state: &ServerState,
    ch: &mut CharacterRecord,
    map_code: &str,
    fallback_handle: &SessionHandle,
    char_id: i64,
) {
    if map_code.is_empty() {
        return;
    }
    let dungeon_id = state
        .game_data
        .world
        .dungeon_maps
        .get(map_code)
        .map(|d| d.dungeon_id.as_str())
        .unwrap_or("");
    let mut updates = Vec::new();
    for (q_hash, q_rec) in &mut ch.active_quests {
        let Some(chain) = state.game_data.quests.chains.get(q_hash) else {
            continue;
        };
        for (obj_idx, mission_id) in chain.iter().enumerate() {
            let Some(m) = state.game_data.quests.missions.get(mission_id) else {
                continue;
            };
            if m.mission_type != 2 && m.mission_type != 3 {
                continue;
            }
            let matches = m.target_id.eq_ignore_ascii_case(map_code)
                || (!dungeon_id.is_empty() && m.target_id.eq_ignore_ascii_case(dungeon_id));
            if !matches {
                continue;
            }
            while q_rec.counters.len() <= obj_idx {
                q_rec.counters.push(0);
            }
            let target = m.target_value as i32;
            if q_rec.counters[obj_idx] < target {
                q_rec.counters[obj_idx] += 1;
                updates.push(QuestObjective {
                    quest_id: *q_hash,
                    objective_index: obj_idx as i32,
                    count: q_rec.counters[obj_idx],
                });
            }
        }
    }
    if !updates.is_empty() {
        let not = QuestUpdateNot { updates };
        let handle = state
            .online
            .read()
            .get(&char_id)
            .map(|p| p.handle.clone())
            .unwrap_or_else(|| fallback_handle.clone());
        handle.send_event(QuestUpdateNot::OPCODE, &not.to_bytes(), 0);
    }
}

/// `5095 ChangeDungeonLayerNot`: track visited layers in the active run.
pub fn handle_change_dungeon_layer(state: &Arc<ServerState>, sess: &mut GameSession, body: &[u8]) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Ok(msg) = ChangeDungeonLayerNot::from_bytes(body) else {
        return;
    };
    let layer_id = (msg.layer_net_id & 0xffff_ffff) as u32;
    if let Some(&rid) = state.char_room.lock().get(&char_id)
        && let Some(room) = state.dungeon_rooms.lock().get_mut(&rid)
    {
        room.visited_layers.insert(layer_id);
    }
}

/// Resolve the `looting_monsters` table for a dungeon `map_code` (matches Python `dungeon_tables`).
fn dungeon_loot_rules<'a>(
    state: &'a ServerState,
    map_code: &str,
) -> Option<&'a [darkblood_assets::world::LootRule]> {
    let mon_tbl = &state.game_data.world.looting_monsters;
    if let Some(rules) = mon_tbl.get(map_code) {
        return Some(rules.as_slice());
    }
    if let Some(dm) = state.game_data.world.dungeon_maps.get(map_code)
        && let Some(rules) = mon_tbl.get(&dm.dungeon_id)
    {
        return Some(rules.as_slice());
    }
    // Strip trailing `_A<digits>` and fall back to `_A1`.
    if let Some(pos) = map_code.rfind("_A")
        && map_code[pos + 2..].bytes().all(|b| b.is_ascii_digit())
    {
        let fallback = format!("{}_A1", &map_code[..pos]);
        if let Some(rules) = mon_tbl.get(&fallback) {
            return Some(rules.as_slice());
        }
    }
    None
}

/// Pick one item code from a `looting_id` (direct item, item group, or `LvGrade_Kind` criteria).
fn pick_loot_item(state: &ServerState, looting_id: &str, char_class: u8) -> Option<String> {
    let mut rng = rand::thread_rng();
    if let Some(def) = state.game_data.world.looting_items.get(looting_id) {
        if !def.one_item.is_empty() {
            return Some(def.one_item.clone());
        }
        let mut pool: Vec<&str> = Vec::new();
        for g in &def.groups {
            if let Some(items) = state.game_data.world.looting_groups.get(g) {
                for it in items {
                    pool.push(it.as_str());
                }
            }
        }
        if !pool.is_empty() {
            return Some(pool[rng.gen_range(0..pool.len())].to_owned());
        }
    }
    // Parse criteria looting_id like `5N_Weapon`, `10R_Armor`, `15S_Accessory`.
    let (prefix, kind) = looting_id.split_once('_')?;
    if !matches!(kind, "Weapon" | "Armor" | "Accessory") || prefix.len() < 2 {
        return None;
    }
    let grade_ch = prefix.chars().last()?;
    let grade = match grade_ch {
        'N' => 0,
        'S' => 1,
        'R' => 2,
        'U' => 3,
        'M' => 4,
        _ => return None,
    };
    let lo: u16 = prefix[..prefix.len() - 1].parse().ok()?;
    let hi = lo.saturating_add(4);
    let base_class = usize::from(char_class & 0x0f);
    let pool: Vec<&str> = state
        .game_data
        .items
        .equip_index
        .values()
        .filter(|row| {
            if row.grade != grade || row.demand_lv < lo || row.demand_lv > hi {
                return false;
            }
            let fits_kind = match kind {
                "Weapon" => row.item_id.starts_with('W'),
                "Armor" => matches!(
                    row.item_id.get(..4),
                    Some("Abod" | "Aglo" | "Asho" | "Abel" | "Ader" | "Ahel")
                ),
                "Accessory" => matches!(
                    row.item_id.get(..4),
                    Some("Aclo" | "Anec" | "Aear" | "Arin")
                ),
                _ => false,
            };
            if !fits_kind {
                return false;
            }
            row.demand_bclass.is_empty()
                || row.demand_bclass.as_bytes().get(base_class) == Some(&b'1')
        })
        .map(|row| row.item_id.as_str())
        .collect();
    if pool.is_empty() {
        None
    } else {
        Some(pool[rng.gen_range(0..pool.len())].to_owned())
    }
}

/// `5063 MonsterDeadReq` -> EXP (`5086`), LevelUp (`5087`), Quest kill progress (`2075`), Loot drops (`5064`).
pub fn handle_monster_dead(state: &Arc<ServerState>, sess: &mut GameSession, body: &[u8]) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Ok(req) = MonsterDeadReq::from_bytes(body) else {
        return;
    };
    let mon = state.game_data.world.monsters.get(&req.monster_id);
    let exp_gain = mon.map(|m| m.exp.round() as i64).unwrap_or(50).max(1);
    let mon_id_str = mon.map(|m| m.monster_id.as_str());
    let mon_hp = mon.map(|m| f64::from(m.hp)).unwrap_or(0.0);

    let (members, room_id, map_code) = {
        let rid = state.char_room.lock().get(&char_id).copied();
        if let Some(rid) = rid {
            let mut rooms = state.dungeon_rooms.lock();
            if let Some(room) = rooms.get_mut(&rid) {
                if !room.dead_monsters.insert((req.monster_id, req.param)) {
                    return;
                }
                room.kill_count = room.kill_count.saturating_add(1);
                room.score = room.score.saturating_add(exp_gain.max(100) as u32);
                (room.members.clone(), Some(rid), room.map_id.clone())
            } else {
                (vec![char_id], None, String::new())
            }
        } else {
            (vec![char_id], None, String::new())
        }
    };

    let mut killer_class = 0u8;
    for &m in &members {
        if let Ok(Some(mut ch)) = state.db.get_character(m) {
            if m == char_id {
                killer_class = ch.char_class;
            }
            let handle = state
                .online
                .read()
                .get(&m)
                .map(|p| p.handle.clone())
                .unwrap_or_else(|| sess.handle.clone());
            ch.roulette_points = (ch.roulette_points + 0.7).min(100.0);
            grant_exp_and_level_up(state, &mut ch, exp_gain, &handle);
            advance_monster_kill_quests(state, &mut ch, req.monster_id, mon_id_str, &handle);
            let _ = state.db.save_character(&ch);
        }
    }

    // Roll floor drops from the dungeon's real looting_monsters.tsv table (matching Python loot.py).
    if let Some(rid) = room_id {
        let mut rng = rand::thread_rng();
        let gold_mult = state.options.read().gold_multiplier.max(0.0);
        let mut dropped_codes: Vec<String> = Vec::new();
        if let Some(rules) = dungeon_loot_rules(state, &map_code) {
            for rule in rules {
                if !rule.mon_id.is_empty() && mon_id_str != Some(rule.mon_id.as_str()) {
                    continue;
                }
                let mut prob = rule.prob;
                if rule.adjust_hp && rule.ave_hp > 0.0 && mon_hp > 0.0 {
                    prob *= mon_hp / rule.ave_hp;
                }
                for _ in 0..rule.rotate.max(1) {
                    if rng.gen_bool(prob.clamp(0.0, 1.0))
                        && let Some(code) = pick_loot_item(state, &rule.looting_id, killer_class)
                    {
                        dropped_codes.push(code);
                    }
                }
            }
        }

        let mut entries = Vec::new();
        if let Some(room) = state.dungeon_rooms.lock().get_mut(&rid) {
            for code in dropped_codes {
                let uid = room.next_drop_uid;
                room.next_drop_uid = room.next_drop_uid.saturating_add(1);
                if let Some(&(lo, hi)) = state.game_data.world.money_drops.get(&code) {
                    let lo_i = (lo.round() as i64).max(1);
                    let hi_i = (hi.round() as i64).max(lo_i);
                    let amount = ((rng.gen_range(lo_i..=hi_i) as f64) * gold_mult).round() as i64;
                    room.floor_drops
                        .insert(uid, (code.clone(), Some(amount.max(1))));
                } else {
                    room.floor_drops.insert(uid, (code.clone(), None));
                }
                entries.push(ItemDropEntry {
                    drop_uid: uid,
                    item_id: jhash(&code),
                    quality: 0,
                    count: 1,
                    owner_uids: members.clone(),
                });
            }
        }
        if !entries.is_empty() {
            let not = DropItemNot {
                source_id: req.param,
                drops: entries,
            };
            let bytes = not.to_bytes();
            for &m in &members {
                state.send_to_char(m, DropItemNot::OPCODE, &bytes);
            }
        }
    }
}

/// `5065 PickUpItemReq` -> `5114 GetDropArNot` (AR) or `5068 PickUpItemResultAck` + `2037 DragItemAck` (item).
pub fn handle_pickup_item(state: &Arc<ServerState>, sess: &mut GameSession, body: &[u8]) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Ok(req) = PickUpItemReq::from_bytes(body) else {
        return;
    };
    let (drop, members) = {
        let Some(&rid) = state.char_room.lock().get(&char_id) else {
            return;
        };
        let mut rooms = state.dungeon_rooms.lock();
        let Some(room) = rooms.get_mut(&rid) else {
            return;
        };
        let Some(drop) = room.floor_drops.remove(&req.drop_uid) else {
            return;
        };
        (drop, room.members.clone())
    };
    let (code, gold_opt) = drop;
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    if let Some(amount) = gold_opt {
        ch.gold = ch.gold.saturating_add(amount);
        let _ = state.db.save_character(&ch);
        let win_not = GetDropArNot {
            result: 0,
            gold: amount as i32,
            drop_id: req.drop_uid as i32,
            picker_uid: char_id,
        };
        sess.handle
            .send_event(GetDropArNot::OPCODE, &win_not.to_bytes(), 0);
        let peer_not = GetDropArNot {
            result: 1,
            gold: amount as i32,
            drop_id: req.drop_uid as i32,
            picker_uid: char_id,
        };
        let peer_bytes = peer_not.to_bytes();
        for m in members {
            if m != char_id {
                state.send_to_char(m, GetDropArNot::OPCODE, &peer_bytes);
            }
        }
    } else {
        let mut inv_bags: Vec<_> = ch.bags.iter().filter(|b| b.bag_id != 1).collect();
        inv_bags.sort_by_key(|b| b.slot);
        let mut free_cell = None;
        'outer: for b in &inv_bags {
            let cap = b.capacity.max(5);
            for s in 0..cap {
                if !ch
                    .items
                    .iter()
                    .any(|i| i.container == b.bag_id && i.slot == s)
                {
                    free_cell = Some((b.bag_id, s));
                    break 'outer;
                }
            }
        }
        let Some((container, next_slot)) = free_cell else {
            return;
        };
        let uid = ch.alloc_item_uid();
        let rec = ItemRecord {
            uid,
            code: code.clone(),
            container,
            slot: next_slot,
            count: 1,
            durability: state.game_data.items.max_durability(&code),
            upgrade: 0xffff,
            quality: 0,
            rand_attrs: Vec::new(),
            dyes: Vec::new(),
        };
        let wire_item = rec.to_wire(UPDATE_OWNER);
        ch.items.push(rec);
        let _ = state.db.save_character(&ch);

        let res = PickUpItemResultAck {
            result: 0,
            picker_uid: char_id,
            drop: ItemDropEntry {
                drop_uid: req.drop_uid,
                item_id: jhash(&code),
                quality: 0,
                count: 1,
                owner_uids: Vec::new(),
            },
        };
        let res_bytes = res.to_bytes();
        for m in members {
            state.send_to_char(m, PickUpItemResultAck::OPCODE, &res_bytes);
        }
        let add = DragItemAck {
            result: 0,
            items: vec![wire_item],
        };
        sess.handle
            .send_event(DragItemAck::OPCODE, &add.to_bytes(), 0);
    }
}

/// `5005 LeaveRoomReq` -> `5006 LeaveRoomAck`.
pub fn handle_leave_room(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    if let Some(char_id) = sess.char_id
        && let Some(rid) = state.char_room.lock().remove(&char_id)
    {
        let mut rooms = state.dungeon_rooms.lock();
        if let Some(room) = rooms.get_mut(&rid) {
            room.members.retain(|&m| m != char_id);
            if room.members.is_empty() {
                rooms.remove(&rid);
            } else if room.host_id == char_id {
                room.host_id = room.members[0];
            }
        }
    }
    let ack = LeaveRoomAck { result: 0 };
    sess.handle
        .send_event(LeaveRoomAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5019 ChangeRoomInfoReq` -> `5020`/`ChangeRoomInfoAck`.
pub fn handle_change_room_info(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = ChangeRoomInfoReq::from_bytes(body).unwrap_or_default();
    let info = if let Some(char_id) = sess.char_id
        && let Some(&rid) = state.char_room.lock().get(&char_id)
        && let Some(room) = state.dungeon_rooms.lock().get_mut(&rid)
    {
        if !req.room.name.is_empty() {
            room.name = req.room.name.clone();
        }
        room.max_users = req.room.max_users.clamp(1, 4) as u8;
        room.difficulty = req.room.diff.max(0) as u8;
        build_room_info(room)
    } else {
        req.room
    };
    let ack = ChangeRoomInfoAck {
        result: 0,
        room: info,
    };
    sess.handle
        .send_event(ChangeRoomInfoAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5021 ChangeRoomHostReq` -> `5022 ChangeRoomHostAck`.
pub fn handle_change_room_host(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = ChangeRoomHostReq::from_bytes(body).unwrap_or_default();
    if let Some(char_id) = sess.char_id
        && let Some(&rid) = state.char_room.lock().get(&char_id)
        && let Some(room) = state.dungeon_rooms.lock().get_mut(&rid)
        && room.members.contains(&req.new_host_uid)
    {
        room.host_id = req.new_host_uid;
    }
    let ack = ChangeRoomHostAck {
        result: 0,
        new_host_uid: req.new_host_uid,
    };
    sess.handle
        .send_event(ChangeRoomHostAck::OPCODE, &ack.to_bytes(), corr);
}

/// `RequestJoinRoomReq` -> `RequestJoinRoomAck`.
pub fn handle_request_join_room(sess: &mut GameSession, corr: u64, body: &[u8]) {
    let req = RequestJoinRoomReq::from_bytes(body).unwrap_or_default();
    let ack = RequestJoinRoomAck {
        result: 0,
        room_uid: req.room_uid,
        ..Default::default()
    };
    sess.handle
        .send_event(RequestJoinRoomAck::OPCODE, &ack.to_bytes(), corr);
}

/// `TrainingJoinRoomReq` -> `TrainingJoinRoomAck`.
pub fn handle_training_join_room(sess: &mut GameSession, corr: u64) {
    let ack = TrainingJoinRoomAck { result: 0 };
    sess.handle
        .send_event(TrainingJoinRoomAck::OPCODE, &ack.to_bytes(), corr);
}

/// `TrainingLeaveRoomReq` -> `TrainingLeaveRoomAck`.
pub fn handle_training_leave_room(sess: &mut GameSession, corr: u64) {
    let ack = TrainingLeaveRoomAck { result: 0 };
    sess.handle
        .send_event(TrainingLeaveRoomAck::OPCODE, &ack.to_bytes(), corr);
}

/// `MonsterRegenReq` -> `MonsterRegenAck`.
pub fn handle_monster_regen(sess: &mut GameSession, corr: u64) {
    let ack = MonsterRegenAck { result: 0 };
    sess.handle
        .send_event(MonsterRegenAck::OPCODE, &ack.to_bytes(), corr);
}

/// `TreasureFindReq` -> `TreasureFindAck`.
pub fn handle_treasure_find(sess: &mut GameSession, corr: u64) {
    let ack = TreasureFindAck {
        result: 0,
        items: Vec::new(),
        success: true,
    };
    sess.handle
        .send_event(TreasureFindAck::OPCODE, &ack.to_bytes(), corr);
}
