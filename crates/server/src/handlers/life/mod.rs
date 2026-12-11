// SPDX-License-Identifier: AGPL-3.0-only
//! Town GTargets and life skills: target list (`5124`/`5125`/`5126`), gathering and crafting
//! (`2177`/`2496`) and fishing (`2523`-`2529`, permits `2541`/`2542`).

use darkblood_assets::life_skills::{
    FISHING_PERMIT_DURATION_SEC, FISHING_PROFICIENCY, FishingKairo, MakingRecipe, TargetKind,
};
use darkblood_database::{CharacterRecord, FishingLicense};
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::fishing::{
    FishingFailedNot, FishingLicenseChangeNot, FishingLicenseExpireNot, FishingProficiencyNot,
    FishingResultNot, FishingStartAck, FishingStartReq, FishingStopAck, FishingStopReq,
};
use darkblood_protocol::messages::inventory::AddedItemNotice;
use darkblood_protocol::messages::quests::{
    ActKairoAck, ActKairoReq, KairoResult, NpcMakingKairoAck, NpcMakingKairoReq,
};
use darkblood_protocol::messages::system::{ChangeGTargetNot, GTargetListAck, TargetState};
use darkblood_protocol::results;
use darkblood_protocol::types::{DEPOT_CONTAINER, EQUIPPED_CONTAINER, Item, UPDATE_OWNER};
use rand::Rng;

use crate::game::inventory::{
    add_gold, add_reward_items, bag_item_count, free_cells, slots_needed, take_bag_items,
};
use crate::game::life_targets::square_of_layer;
use crate::game::progression::now;
use crate::handlers::skills::proficiency_values_for_char;
use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_GTARGET_LIST_REQ: u32 = 5124;
/// `JERI_GATHERING_00` "This item has been collected by another player."
const GATHERING_COLLECTED: i32 = 5;
mod fishing;
pub use fishing::*;

/// Life skill index of a proficiency type (`0..=9`).
pub fn proficiency_to_life_skill(pf: i32) -> Option<u16> {
    const MAP: [u16; 10] = [9007, 9008, 9000, 9001, 9002, 9003, 9004, 9005, 9006, 9009];
    MAP.get(usize::try_from(pf).ok()?).copied()
}

fn skill_level(ch: &CharacterRecord, skill: u16) -> u16 {
    ch.skills.get(&skill).copied().unwrap_or(0)
}

fn proficiency(ch: &CharacterRecord, pf: i32) -> f32 {
    proficiency_values_for_char(ch)
        .get(pf as usize)
        .copied()
        .unwrap_or(0.0)
}

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

fn hash_i32(text: &str) -> i32 {
    jhash(text) as i32
}

/// Add proficiency (scaled by `life_proficiency_rate`), capped by the skill's `MaxProficiency`.
fn raise_proficiency(
    state: &ServerState,
    ch: &mut CharacterRecord,
    pf: i32,
    amount: f32,
) -> (bool, f32) {
    let rate = state.options.read().number("life_proficiency_rate", 1.0) as f32;
    let mut values = proficiency_values_for_char(ch);
    let Some(cur) = values.get(pf as usize).copied() else {
        return (false, 0.0);
    };
    let cap = proficiency_to_life_skill(pf).map_or(0.0, |s| {
        state
            .game_data
            .life_skills
            .max_proficiency(s, skill_level(ch, s))
    });
    let new = cap.min(cur + amount * rate);
    if new <= cur {
        return (false, cur);
    }
    values[pf as usize] = new;
    ch.proficiencies = values;
    (true, new)
}

/// The town square of the session's character.
fn session_square(state: &ServerState, sess: &GameSession) -> Option<String> {
    let layer =
        current(state, sess).map(|c| crate::handlers::lobby::square::town_layer(Some(&c)))?;
    square_of_layer(&state.game_data, layer)
}

/// `5126 ChangeGTargetNot` to every player standing in the town `square`.
pub fn broadcast_targets(state: &ServerState, square: &str, targets: Vec<TargetState>) {
    if targets.is_empty() {
        return;
    }
    let not = ChangeGTargetNot { result: 0, targets };
    let players: Vec<_> = state.online.read().values().cloned().collect();
    for p in players {
        if square_of_layer(&state.game_data, p.layer_id).as_deref() == Some(square) {
            p.handle.send(&not);
        }
    }
}

/// Bring back depleted gathering nodes and announce them (any session timer advances it).
pub fn tick_regeneration(state: &ServerState) {
    let scale = state.options.read().number("gather_respawn_time", 1.0);
    let changes = state.life_targets.lock().regenerate(scale, now());
    for (square, states) in changes {
        broadcast_targets(state, &square, states);
    }
}

/// `5124` (town loaded) -> `5125`; then the players already there, the auto-feed selection,
/// the guild state and the fishing permits.
pub fn handle_get_gtarget_list(state: &ServerState, sess: &mut GameSession, corr: u64) {
    let targets = session_square(state, sess)
        .map(|sq| {
            state
                .life_targets
                .lock()
                .states(&state.game_data, &sq, now())
        })
        .unwrap_or_default();
    sess.reply(&GTargetListAck { result: 0, targets }, corr);
    crate::game::world::player_ready(state, sess);
    crate::handlers::pets::restore_cash_food(state, sess);
    crate::handlers::guild::send_guild_state(state, sess);
    send_fishing_licenses(state, sess);
    if !sess.greeted {
        sess.greeted = true;
        sess.send(&server_banner());
    }
}

/// Server banner shown once per connection in the system chat. It is the author attribution
/// that NOTICE.md (AGPL-3.0 section 7(b)) requires every version to keep displaying.
fn server_banner() -> darkblood_protocol::messages::social::ChatAck {
    darkblood_protocol::messages::social::ChatAck {
        result: 0,
        channel: 1,
        sender: "[Server]".to_owned(),
        message: "Dark Blood Server Emulator by saitatter - github.com/saitatter/darkblood-server-emulator".to_owned(),
        ..Default::default()
    }
}

/// Weighted pick from `(code, count, weight)` entries.
fn pick(entries: &[(String, u32, f64)]) -> Option<(String, u32)> {
    let live: Vec<_> = entries.iter().filter(|e| e.2 > 0.0).collect();
    let total: f64 = live.iter().map(|e| e.2).sum();
    if live.is_empty() || total <= 0.0 {
        return None;
    }
    let mut roll = rand::thread_rng().r#gen::<f64>() * total;
    for e in &live {
        roll -= e.2;
        if roll < 0.0 {
            return Some((e.0.clone(), e.1));
        }
    }
    live.last().map(|e| (e.0.clone(), e.1))
}

fn kairo_result(
    state: &ServerState,
    id: &str,
    changed: bool,
    jackpot: bool,
    prof: f32,
    rolled: &[(String, u32)],
    items: Vec<Item>,
) -> KairoResult {
    let _ = state;
    KairoResult {
        kairo_id: id.to_owned(),
        proficiency_changed: changed,
        jackpot,
        proficiency: prof,
        notices: rolled
            .iter()
            .map(|(c, n)| AddedItemNotice {
                item_id: jhash(c),
                count: *n as u16,
                ..Default::default()
            })
            .collect(),
        items,
    }
}

/// `2177` for a gathering Kairo: the param is read as the node's GTarget uid (assumption).
fn handle_gathering(state: &ServerState, sess: &GameSession, corr: u64, req: &ActKairoReq) {
    let gd = &state.game_data;
    let kairo = gd.life_skills.gathering[&req.kairo_id].clone();
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &ActKairoAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let refuse = |result, gold| ActKairoAck {
        result,
        kairo: KairoResult::default(),
        remain_gold: gold,
    };
    let at = now();
    let square = session_square(state, sess);
    let node = square.as_ref().filter(|_| req.param != -1).and_then(|sq| {
        state
            .life_targets
            .lock()
            .target(gd, sq, req.param, at)
            .filter(|t| t.id == kairo.target)
    });
    if let (Some(sq), Some(_)) = (&square, &node)
        && !state.life_targets.lock().is_active(gd, sq, req.param, at)
    {
        sess.reply(&refuse(GATHERING_COLLECTED, ch.gold), corr);
        return;
    }
    let kind: Option<TargetKind> = node.clone().or_else(|| {
        gd.life_skills
            .targets
            .values()
            .find(|t| t.id == kairo.target)
            .cloned()
    });
    if let Some(k) = &kind
        && (skill_level(&ch, k.req_skill) < k.req_skill_lv
            || proficiency(&ch, kairo.proficiency_type) < k.req_proficiency)
    {
        sess.reply(&refuse(results::INVALID_STATE, ch.gold), corr);
        return;
    }
    let mut rng = rand::thread_rng();
    let jackpot = rng.r#gen::<f64>() < kairo.jackpot_prob;
    let pool = if jackpot {
        &kairo.jackpot_items
    } else {
        &kairo.items
    };
    let rolled: Vec<(String, u32)> = pool
        .iter()
        .filter(|e| rng.r#gen::<f64>() < e.2)
        .map(|e| (e.0.clone(), e.1))
        .collect();
    if free_cells(&ch).len() < slots_needed(gd, Some(&ch), &rolled) {
        sess.reply(&refuse(results::INVEN_FULL, ch.gold), corr);
        return;
    }
    let stored = add_reward_items(gd, &mut ch, &rolled);
    let (changed, prof) =
        raise_proficiency(state, &mut ch, kairo.proficiency_type, kairo.proficiency_up);
    let depleted = match (&square, &node) {
        (Some(sq), Some(_)) => state.life_targets.lock().deplete(gd, sq, req.param, at),
        _ => None,
    };
    let _ = state.db.save_character(&ch);
    let items = stored
        .iter()
        .map(|&i| ch.items[i].to_wire(gd, UPDATE_OWNER))
        .collect();
    sess.reply(
        &ActKairoAck {
            result: 0,
            kairo: kairo_result(state, &req.kairo_id, changed, jackpot, prof, &rolled, items),
            remain_gold: ch.gold,
        },
        corr,
    );
    if let (Some(sq), Some(d)) = (square, depleted) {
        broadcast_targets(state, &sq, vec![d]);
    }
}

fn making_refusal(state: &ServerState, ch: &CharacterRecord, r: &MakingRecipe) -> Option<i32> {
    if skill_level(ch, r.req_skill) < r.req_skill_lv
        || proficiency(ch, r.proficiency_type) < r.req_proficiency
    {
        return Some(results::INVALID_STATE);
    }
    if ch.gold < r.buy_price {
        return Some(results::NOT_ENOUGH_AR);
    }
    if r.req_items.iter().any(|(c, n)| bag_item_count(ch, c) < *n) {
        return Some(results::INVALID_STATE);
    }
    let _ = state;
    None
}

/// Craft one recipe: `2177` -> `2178` (station) or `2496` -> `2497` (NPC). Materials and price
/// are consumed either way; one of `ItemIN` (success) or `FailIN` is rolled; a failure's
/// proficiency goes out with `2529`. Returns `(result, kairo, gold)`.
fn craft(state: &ServerState, sess: &GameSession, kairo_id: &str) -> (i32, KairoResult, i64) {
    let gd = &state.game_data;
    let recipe = gd.life_skills.making[kairo_id].clone();
    let Some(mut ch) = current(state, sess) else {
        return (results::NO_EXIST_CHAR, KairoResult::default(), 0);
    };
    if let Some(code) = making_refusal(state, &ch, &recipe) {
        return (code, KairoResult::default(), ch.gold);
    }
    let success = rand::thread_rng().r#gen::<f64>() < recipe.success_rate;
    let produced: Vec<(String, u32)> = pick(if success {
        &recipe.items
    } else {
        &recipe.fail_items
    })
    .into_iter()
    .collect();
    let mut probe = ch.clone();
    let mut updates = Vec::new();
    for (code, n) in &recipe.req_items {
        updates.extend(take_bag_items(&mut probe, code, *n));
    }
    if free_cells(&probe).len() < slots_needed(gd, Some(&probe), &produced) {
        return (results::INVEN_FULL, KairoResult::default(), ch.gold);
    }
    ch = probe;
    add_gold(&mut ch, -recipe.buy_price);
    let stored = add_reward_items(gd, &mut ch, &produced);
    let amount = if success {
        recipe.success_up
    } else {
        recipe.fail_up
    };
    let (changed, prof) = raise_proficiency(state, &mut ch, recipe.proficiency_type, amount);
    let _ = state.db.save_character(&ch);
    // A product may land in a just-emptied cell: the stored record wins.
    let mut by_uid: Vec<Item> = Vec::new();
    for u in &updates {
        if !stored.iter().any(|&i| ch.items[i].uid == u.uid) {
            by_uid.push(u.to_wire(gd, UPDATE_OWNER));
        }
    }
    by_uid.extend(
        stored
            .iter()
            .map(|&i| ch.items[i].to_wire(gd, UPDATE_OWNER)),
    );
    if changed && !success {
        sess.send(&FishingProficiencyNot {
            result: 0,
            proficiency: prof,
            proficiency_type: recipe.proficiency_type,
        });
    }
    let kairo = kairo_result(state, kairo_id, success, false, prof, &produced, by_uid);
    (0, kairo, ch.gold)
}

/// `2177 ActKairoReq`: gathering, crafting at a station, or a plain Kairo action.
pub fn handle_act_kairo(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = ActKairoReq::from_bytes(body).unwrap_or_default();
    let gd = &state.game_data;
    if gd.life_skills.gathering.contains_key(&req.kairo_id) {
        return handle_gathering(state, sess, corr, &req);
    }
    if gd.life_skills.making.contains_key(&req.kairo_id) {
        let (result, kairo, remain_gold) = craft(state, sess, &req.kairo_id);
        sess.reply(
            &ActKairoAck {
                result,
                kairo,
                remain_gold,
            },
            corr,
        );
        return;
    }
    sess.reply(
        &ActKairoAck {
            result: 0,
            kairo: KairoResult {
                kairo_id: req.kairo_id,
                ..Default::default()
            },
            remain_gold: current(state, sess).map_or(0, |c| c.gold),
        },
        corr,
    );
}

/// `2496 NpcMakingKairoReq` -> `2497`.
pub fn handle_npc_making_kairo(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let id = NpcMakingKairoReq::from_bytes(body)
        .map(|r| r.kairo_id)
        .unwrap_or_default();
    if state.game_data.life_skills.making.contains_key(&id) {
        let (result, kairo, remain_gold) = craft(state, sess, &id);
        sess.reply(
            &NpcMakingKairoAck {
                result,
                kairo,
                remain_gold,
            },
            corr,
        );
        return;
    }
    sess.reply(
        &NpcMakingKairoAck {
            result: 0,
            kairo: KairoResult {
                kairo_id: id,
                ..Default::default()
            },
            remain_gold: current(state, sess).map_or(0, |c| c.gold),
        },
        corr,
    );
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        OPCODE_GTARGET_LIST_REQ => handle_get_gtarget_list(state, sess, corr),
        ActKairoReq::OPCODE => handle_act_kairo(state, sess, corr, body),
        NpcMakingKairoReq::OPCODE => handle_npc_making_kairo(state, sess, corr, body),
        FishingStartReq::OPCODE => handle_fishing_start(state, sess, corr, body),
        FishingStopReq::OPCODE => {
            stop_fishing(state, sess);
            sess.reply(&FishingStopAck { result: 0 }, corr);
        }
        _ => return false,
    }
    true
}
