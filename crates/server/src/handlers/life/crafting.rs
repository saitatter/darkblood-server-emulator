// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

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
pub(super) fn craft(
    state: &ServerState,
    sess: &GameSession,
    kairo_id: &str,
) -> (i32, KairoResult, i64) {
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
