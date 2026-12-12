// SPDX-License-Identifier: AGPL-3.0-only
//! Dungeon completion (`5017` -> `5018`), ranks, chest cards (`5090` -> `5091`) and floor pickups.

use std::collections::{BTreeMap, HashMap, HashSet};

use darkblood_database::CharacterRecord;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::jser::JSerReader;
use darkblood_protocol::messages::commerce::RoulettePointInsertNot;
use darkblood_protocol::messages::dungeon::{
    ChoiceRewardPartyRankAck, ChoiceRewardPartyRankReq, DailyDunClearCountUpdateNot, FinishGameAck,
    FinishGameReq, SingleReward,
};
use darkblood_protocol::messages::inventory::{
    DragItemAck, GetDropArNot, ItemDropEntry, PickUpItemReq, PickUpItemResultAck,
};
use darkblood_protocol::messages::mail::PostNewArrivalNot;
use darkblood_protocol::messages::quests::{QuestObjective, QuestUpdateNot};
use darkblood_protocol::results;
use darkblood_protocol::types::UPDATE_OWNER;
use rand::Rng;
use rand::seq::SliceRandom;

use super::gate::record_dungeon_clear;
use super::{load, loot_holder, run_members, shared_run};
use crate::game::inventory::{add_gold, add_reward_items, has_room, spend_gold};
use crate::game::progression::{add_roulette_points, now, refresh_dungeon_entry_limits};
use crate::game::{loot, quests};
use crate::state::ServerState;
use crate::transport::GameSession;

/// EXP bonus by rank (D..SSS).
fn rank_exp_bonus(rank: i32) -> f64 {
    [0.065, 0.07, 0.075, 0.10, 0.13, 0.17, 0.20]
        .get(rank as usize)
        .copied()
        .unwrap_or(0.0)
}

fn rank_box_grade(rank: i32) -> i32 {
    [0, 0, 0, 1, 2, 3, 4]
        .get(rank as usize)
        .copied()
        .unwrap_or(0)
}

fn rank_extra_boxes(rank: i32) -> i32 {
    [0, 1, 1, 1, 2, 2, 3]
        .get(rank as usize)
        .copied()
        .unwrap_or(0)
}

/// Rank 0..6 from a share of the total monster HP.
pub fn ratio_to_rank(ratio: f64) -> i32 {
    match ratio {
        r if r >= 0.9 => 6,
        r if r >= 0.75 => 5,
        r if r >= 0.625 => 4,
        r if r >= 0.375 => 3,
        r if r >= 0.225 => 2,
        r if r >= 0.1 => 1,
        _ => 0,
    }
}

/// Rank from the run's score and kills when the client sends no score tail.
pub fn fallback_rank(score: u32, kills: u32) -> i32 {
    match (score, kills) {
        (s, k) if s >= 50_000 || k >= 25 => 6,
        (s, k) if s >= 30_000 || k >= 20 => 5,
        (s, k) if s >= 15_000 || k >= 15 => 4,
        (s, k) if s >= 8_000 || k >= 10 => 3,
        (s, k) if s >= 3_000 || k >= 5 => 2,
        (s, k) if s >= 1_000 || k >= 2 => 1,
        _ => 0,
    }
}

/// Optional `mapPartyScoreList`, `mapPartyDPS`, `nTotalMosterHP` after the `5017` flag.
pub fn parse_finish_tail(tail: &[u8]) -> (HashMap<i64, i32>, i32) {
    if tail.is_empty() {
        return (HashMap::new(), 0);
    }
    let mut r = JSerReader::new(tail);
    let parsed = (|| {
        let scores = r.read_tagged_map(JSerReader::read_i64, JSerReader::read_i32)?;
        r.read_tagged_map(JSerReader::read_i64, JSerReader::read_i32)?;
        let total = if r.remaining() >= 4 { r.read_i32()? } else { 0 };
        Ok::<_, darkblood_protocol::WireError>((scores.into_iter().collect(), total))
    })();
    parsed.unwrap_or_default()
}

fn member_rank(uid: i64, scores: &HashMap<i64, i32>, total_hp: i32, fallback: i32) -> i32 {
    match scores.get(&uid) {
        Some(&s) if total_hp > 0 => ratio_to_rank(f64::from(s) / f64::from(total_hp)),
        _ => fallback,
    }
}

fn party_rank(scores: &HashMap<i64, i32>, total_hp: i32, ranks: &[i32], fallback: i32) -> i32 {
    if total_hp > 0 && !scores.is_empty() {
        let sum: f64 = scores.values().map(|&v| f64::from(v)).sum();
        return ratio_to_rank(sum / f64::from(total_hp));
    }
    if ranks.is_empty() {
        return fallback;
    }
    (f64::from(ranks.iter().sum::<i32>()) / ranks.len() as f64).round_ties_even() as i32
}

/// Dungeon-clear objectives (mission types 2 by dungeon id and 3 by map id).
fn update_quest_dungeon_clear(state: &ServerState, ch: &mut CharacterRecord, map_code: &str) {
    if map_code.is_empty() {
        return;
    }
    let (by_dungeon, by_map) = state.game_data.quests.dungeon_objectives();
    let dungeon_id = state
        .game_data
        .world
        .dungeon_maps
        .get(map_code)
        .map(|m| m.dungeon_id.clone())
        .unwrap_or_default();
    let mut candidates: Vec<_> = by_map.get(map_code).cloned().unwrap_or_default();
    if !dungeon_id.is_empty() {
        candidates.extend(by_dungeon.get(&dungeon_id).cloned().unwrap_or_default());
    }
    let mut seen = HashSet::new();
    for (qid, idx, target) in candidates {
        if !seen.insert((qid, idx)) {
            continue;
        }
        let Some(rec) = ch.active_quests.get_mut(&qid) else {
            continue;
        };
        if rec.counters.len() <= idx {
            rec.counters.resize(idx + 1, 0);
        }
        if rec.counters[idx] < target as i32 {
            rec.counters[idx] += 1;
            state.send_msg_to(
                ch.id,
                &QuestUpdateNot {
                    updates: vec![QuestObjective {
                        quest_id: qid,
                        objective_index: idx as i32,
                        count: rec.counters[idx],
                    }],
                },
            );
        }
    }
}

/// Clear-limited dungeons count today's clears and push the whole map (`2443`).
fn count_daily_clear(state: &ServerState, ch: &mut CharacterRecord, map_code: &str) {
    let Some(rule) = state.game_data.world.dungeon_entry_rules.get(map_code) else {
        return;
    };
    if rule.clear_limit <= 0 {
        return;
    }
    refresh_dungeon_entry_limits(ch, now());
    *ch.daily_dun_clear_counts
        .entry(map_code.to_owned())
        .or_default() += 1;
    state.send_msg_to(
        ch.id,
        &DailyDunClearCountUpdateNot {
            clear_counts: ch
                .daily_dun_clear_counts
                .iter()
                .map(|(k, &v)| (jhash(k), v as _))
                .collect(),
        },
    );
}

/// One member's clear and rewards: `(SingleReward, extra box cost)`.
fn settle_member(
    state: &ServerState,
    ch: &mut CharacterRecord,
    map_code: &str,
    rank: i32,
    is_clear: bool,
) -> (SingleReward, i32) {
    let uid = ch.id;
    let (gained, in_dungeon) = state.with_run(uid, |r| {
        r.dungeon_cleared = is_clear;
        (r.exp, r.in_dungeon)
    });
    let extra_boxes = if is_clear { rank_extra_boxes(rank) } else { 0 };
    let extra_cost = if is_clear {
        (i32::from(ch.level) * 200).max(500)
    } else {
        0
    };
    let bonus = if is_clear && gained > 0 {
        (gained as f64 * rank_exp_bonus(rank)).round_ties_even() as i64
    } else {
        0
    };
    if is_clear {
        record_dungeon_clear(state, ch, map_code);
        update_quest_dungeon_clear(state, ch, map_code);
        count_daily_clear(state, ch, map_code);
        state.with_run(uid, |r| {
            if in_dungeon && r.reward_card.is_none() {
                r.reward_card = Some((uid, map_code.to_owned(), extra_boxes, extra_cost));
                r.reward_cards_claimed.clear();
            }
        });
    }
    if bonus > 0 {
        quests::grant_exp(state, ch, bonus);
    }
    if is_clear {
        let pts = add_roulette_points(ch, 1);
        state.send_msg_to(
            uid,
            &RoulettePointInsertNot {
                roulette_points: pts,
            },
        );
    }
    (
        SingleReward {
            total: gained as i32,
            exp: gained as i32,
            bonus_exp: bonus as i32,
            final_total_exp: (gained + bonus) as i32,
            extra_box_count: extra_boxes,
            rank,
            ..Default::default()
        },
        extra_cost,
    )
}

/// `5017 FinishGameReq` -> `5018`. In a party run only the host's client sends it; its result
/// goes to every member. A repeated `5017` gets the same answer.
pub fn handle_finish_game(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Ok(req) = FinishGameReq::from_bytes(body) else {
        return;
    };
    let Some(char_id) = sess.char_id else {
        return;
    };
    let in_dungeon = state.in_dungeon(char_id);
    if in_dungeon
        && let Some((cid, bytes)) = state.with_run(char_id, |r| r.finish_game_reply.clone())
        && cid == char_id
    {
        sess.handle.send_event(FinishGameAck::OPCODE, &bytes, corr);
        return;
    }
    let (map_code, score, kills) =
        state.with_run(char_id, |r| (r.map_code.clone(), r.score, r.kill_count));
    let members = match shared_run(state, char_id) {
        Some(room) if room.host == char_id => run_members(state, char_id),
        _ => vec![char_id],
    };
    let (scores, total_hp) = parse_finish_tail(&req.tail);
    let fallback = fallback_rank(score, kills);
    let mut rewards = BTreeMap::new();
    let mut ranks = Vec::new();
    let mut extra_cost = 0;
    let mut chars = Vec::new();
    for &m in &members {
        let Some(mut ch) = load(state, m) else {
            continue;
        };
        let rank = member_rank(m, &scores, total_hp, fallback);
        ranks.push(rank);
        let (reward, cost) = settle_member(state, &mut ch, &map_code, rank, req.is_clear);
        rewards.insert(m, reward);
        extra_cost = extra_cost.max(cost);
        chars.push(ch);
    }
    if !chars.is_empty() {
        let refs: Vec<_> = chars.iter().collect();
        let _ = state.db.save_characters_atomic(&refs);
    }
    if req.is_clear {
        for &m in &members {
            super::citadel::record_citadel_clear(state, m);
        }
    }
    let rank = party_rank(&scores, total_hp, &ranks, fallback);
    let citadel = state
        .game_data
        .world
        .dungeon_entry_rules
        .get(&map_code)
        .is_some_and(|r| r.is_citadel);
    let include = req.is_clear || citadel;
    let ack = FinishGameAck {
        result: 0,
        is_clear: req.is_clear,
        map_code: map_code.clone(),
        rewards: if include {
            rewards.into_iter().filter(|(uid, _)| *uid != 0).collect()
        } else {
            BTreeMap::new()
        },
        rank_first: rank,
        rank_final: rank,
        box_grade: rank_box_grade(rank),
        extra_box_cost: if include { extra_cost } else { 0 },
        ..Default::default()
    };
    let bytes = ack.to_bytes();
    if in_dungeon {
        state.with_run(char_id, |r| {
            r.finish_game_reply = Some((char_id, bytes.clone()))
        });
    }
    sess.handle.send_event(FinishGameAck::OPCODE, &bytes, corr);
    for &m in members.iter().filter(|&&m| m != char_id) {
        state.send_to_char(m, FinishGameAck::OPCODE, &bytes);
    }
}

/// Why card `idx` cannot be claimed now: 0 basic chest, 1 VIP chest, 2.. paid extra chests.
fn reward_card_refusal(state: &ServerState, ch: &CharacterRecord, idx: i32) -> Option<i32> {
    let (card, claimed, in_dungeon, cleared) = state.with_run(ch.id, |r| {
        (
            r.reward_card.clone(),
            r.reward_cards_claimed.clone(),
            r.in_dungeon,
            r.dungeon_cleared,
        )
    });
    let Some((owner, _, extra_boxes, extra_cost)) = card else {
        return Some(results::INVALID_STATE);
    };
    if owner != ch.id || !in_dungeon || !cleared {
        return Some(results::INVALID_STATE);
    }
    let paid = (2..2 + extra_boxes).contains(&idx);
    if claimed.contains(&idx) || (!matches!(idx, 0 | 1) && !paid) {
        return Some(results::INVALID_STATE);
    }
    let cost = if paid { i64::from(extra_cost) } else { 0 };
    (cost > ch.gold).then_some(results::NOT_ENOUGH_AR)
}

/// `5090 ChoiceRewardPartyRankReq` -> `5091`; full bags send the chest by mail (`294`).
pub fn handle_choice_reward_party_rank(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
    let idx = ChoiceRewardPartyRankReq::from_bytes(body).map_or(-1, |r| r.card_index);
    let ch = sess.char_id.and_then(|id| load(state, id));
    let refusal = match &ch {
        None => Some(results::INVALID_STATE),
        Some(c) => reward_card_refusal(state, c, idx),
    };
    let (Some(mut ch), None) = (ch, refusal) else {
        sess.reply(
            &ChoiceRewardPartyRankAck {
                result: refusal.unwrap_or(results::INVALID_STATE),
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let (owner, map_code, extra_boxes, extra_cost) = state
        .with_run(ch.id, |r| r.reward_card.clone())
        .expect("checked by reward_card_refusal");
    let cost = if (2..2 + extra_boxes).contains(&idx) {
        extra_cost
    } else {
        0
    };
    let (code, count) = loot::roll_dungeon_reward(&state.game_data, &map_code, ch.char_class);
    let grant = vec![(code.clone(), count)];
    let bag_full = crate::game::inventory::free_bag_slots(&ch).is_some()
        && !has_room(&state.game_data, &ch, &grant);
    spend_gold(&mut ch, i64::from(cost));
    let stored = if bag_full {
        let uid = ch.alloc_item_uid();
        crate::handlers::mail::send_system_mail(
            state,
            owner,
            "Dungeon Reward",
            vec![darkblood_database::ItemRecord::new(
                uid,
                &code,
                -1,
                0,
                count as u16,
            )],
        );
        Vec::new()
    } else {
        add_reward_items(&state.game_data, &mut ch, &grant)
    };
    let _ = state.db.save_character(&ch);
    state.with_run(ch.id, |r| r.reward_cards_claimed.insert(idx));
    let item_id = jhash(&code);
    let mut ack = ChoiceRewardPartyRankAck {
        result: 0,
        char_uid: owner,
        item_id,
        count: count as u16,
        box_type: idx,
        box_cost: cost,
        items: stored
            .iter()
            .map(|&i| ch.items[i].to_wire(&state.game_data, UPDATE_OWNER))
            .collect(),
        gold: ch.gold,
        ..Default::default()
    };
    if bag_full {
        ack.result = results::DUN_REWARD_SENT_MAIL;
        sess.reply(&ack, corr);
        sess.send(&PostNewArrivalNot::default());
    } else {
        sess.reply(&ack, corr);
    }
    let peer = ChoiceRewardPartyRankAck {
        result: 0,
        char_uid: owner,
        item_id,
        count: count as u16,
        box_type: idx,
        box_cost: cost,
        items: Vec::new(),
        gold: 0,
        ..Default::default()
    };
    for m in run_members(state, ch.id)
        .into_iter()
        .filter(|&m| m != ch.id)
    {
        state.send_msg_to(m, &peer);
    }
}

/// `5065 PickUpItemReq`: gold (`5114`) or an item (`5068` + `2037`); random looting picks the
/// receiver among the run (only members with room for an item).
pub fn handle_pick_up_item(state: &ServerState, sess: &GameSession, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, PickUpItemReq::from_bytes(body)) else {
        return;
    };
    let gate = shared_run(state, char_id).map(|room| room.pickup);
    let _guard = gate.as_ref().map(|gate| gate.lock());
    let holder = loot_holder(state, char_id);
    let Some(code) = holder
        .with(state, |d, _, _| d.get(&req.drop_uid).cloned())
        .flatten()
    else {
        return;
    };
    let Some(ch) = load(state, char_id) else {
        return;
    };
    let run = run_members(state, char_id);
    let random = shared_run(state, char_id).is_some_and(|r| r.loot_mode == 0) && !run.is_empty();
    let mut rng = rand::thread_rng();
    if let Some(&(lo, hi)) = state.game_data.world.money_drops.get(&code) {
        let winner = if random {
            *run.choose(&mut rng).unwrap_or(&char_id)
        } else {
            char_id
        };
        let amount = holder
            .with(state, |_, g, _| g.get(&req.drop_uid).copied())
            .flatten()
            .unwrap_or_else(|| rng.gen_range(lo as i64..=(lo as i64).max(hi as i64)));
        let Some(mut wch) = load(state, winner) else {
            return;
        };
        add_gold(&mut wch, amount);
        if state.db.save_character(&wch).is_err() {
            return;
        }
        holder.with(state, |d, g, _| {
            d.remove(&req.drop_uid);
            g.remove(&req.drop_uid);
        });
        let mk = |result| GetDropArNot {
            result,
            gold: amount as i32,
            drop_id: req.drop_uid as i32,
            picker_uid: winner,
        };
        state.send_msg_to(winner, &mk(0));
        for m in run.iter().copied().filter(|&m| m != winner) {
            state.send_msg_to(m, &mk(1));
        }
        return;
    }
    let reward = vec![(code.clone(), 1u32)];
    let fits = |c: &CharacterRecord| {
        crate::game::inventory::free_bag_slots(c).is_none()
            || has_room(&state.game_data, c, &reward)
    };
    let winner = if random {
        let eligible: Vec<CharacterRecord> = run
            .iter()
            .filter_map(|&m| load(state, m))
            .filter(|c| fits(c))
            .collect();
        match eligible.choose(&mut rng) {
            Some(c) => c.clone(),
            None => {
                sess.send(&PickUpItemResultAck {
                    result: results::INVEN_FULL,
                    picker_uid: char_id,
                    ..Default::default()
                });
                return;
            }
        }
    } else {
        if !fits(&ch) {
            sess.send(&PickUpItemResultAck {
                result: results::INVEN_FULL,
                picker_uid: char_id,
                ..Default::default()
            });
            return;
        }
        ch
    };
    let mut wch = winner;
    let stored = add_reward_items(&state.game_data, &mut wch, &reward);
    if stored.is_empty() {
        return;
    }
    quests::check_quest_item_objectives(state, &mut wch);
    if state.db.save_character(&wch).is_err() {
        return;
    }
    holder.with(state, |d, _, _| d.remove(&req.drop_uid));
    let items = stored
        .iter()
        .map(|&i| wch.items[i].to_wire(&state.game_data, UPDATE_OWNER))
        .collect();
    let result = PickUpItemResultAck {
        result: 0,
        picker_uid: wch.id,
        drop: ItemDropEntry {
            drop_uid: req.drop_uid,
            item_id: jhash(&code),
            ..Default::default()
        },
    };
    state.send_msg_to(wch.id, &result);
    for m in run.iter().copied().filter(|&m| m != wch.id) {
        state.send_msg_to(m, &result);
    }
    state.send_msg_to(wch.id, &DragItemAck { result: 0, items });
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        FinishGameReq::OPCODE => handle_finish_game(state, sess, corr, body),
        ChoiceRewardPartyRankReq::OPCODE => {
            handle_choice_reward_party_rank(state, sess, corr, body)
        }
        PickUpItemReq::OPCODE => handle_pick_up_item(state, sess, body),
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_follow_hp_share_and_fallback() {
        assert_eq!(ratio_to_rank(0.95), 6);
        assert_eq!(ratio_to_rank(0.4), 3);
        assert_eq!(ratio_to_rank(0.05), 0);
        assert_eq!(fallback_rank(0, 25), 6);
        assert_eq!(fallback_rank(3_000, 0), 2);
        assert_eq!(
            party_rank(&HashMap::new(), 0, &[2, 3], 0),
            2,
            "2.5 rounds half to even"
        );
        assert_eq!(parse_finish_tail(&[]), (HashMap::new(), 0));
    }
}
