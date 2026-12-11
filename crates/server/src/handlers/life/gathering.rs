// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// `2177` for a gathering Kairo: the param is read as the node's GTarget uid (assumption).
pub(super) fn handle_gathering(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    req: &ActKairoReq,
) {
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
