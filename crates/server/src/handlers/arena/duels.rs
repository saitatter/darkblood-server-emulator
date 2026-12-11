// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// Both players online in the same town layer, outside dungeons.
fn same_town_duelists(
    state: &ServerState,
    a: Option<&OnlinePlayer>,
    b: Option<&OnlinePlayer>,
) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => {
            a.char_id != b.char_id
                && (a.square_id, a.layer_id) == (b.square_id, b.layer_id)
                && !state.in_dungeon(a.char_id)
                && !state.in_dungeon(b.char_id)
        }
        _ => false,
    }
}

/// `5097`/`5111`: open the challenge (or refusal) dialog in the other player's client.
pub(super) fn deliver_duel_dialog(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    target_uid: i64,
    refusal: bool,
) {
    let me = sess.char_id.and_then(|c| state.online_player(c));
    let target = state.online_player(char_id_from_uid(target_uid));
    if !same_town_duelists(state, me.as_ref(), target.as_ref()) {
        if refusal {
            sess.reply(
                &DuelRefuseAck {
                    result: results::NO_EXIST_CHAR as _,
                    target_uid,
                    ..Default::default()
                },
                corr,
            );
        } else {
            sess.reply(
                &DuelRequestAck {
                    result: results::NO_EXIST_CHAR as _,
                    target_uid,
                    ..Default::default()
                },
                corr,
            );
        }
        return;
    }
    let (Some(me), Some(target)) = (me, target) else {
        return;
    };
    let ch = state.db.get_character(me.char_id).ok().flatten();
    let name = ch.as_ref().map_or(me.name.clone(), |c| c.name.clone());
    let class = ch.as_ref().map_or(me.char_class, |c| c.char_class);
    let level = ch.as_ref().map_or(me.level, |c| c.level).min(255) as u8;
    if refusal {
        state.send_msg_to(
            target.char_id,
            &DuelRefuseAck {
                result: 0,
                target_uid: me.char_id,
                target_name: name,
                level,
                char_class: class,
            },
        );
    } else {
        state.send_msg_to(
            target.char_id,
            &DuelRequestAck {
                result: 0,
                target_uid: me.char_id,
                target_name: name,
                level,
                char_class: class,
            },
        );
    }
}

/// `5099 DuelStartReq` (sent by the champion who accepted) -> `5098` to both, `5100` to spectators.
pub(super) fn handle_duel_start(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = DuelStartReq::from_bytes(body).unwrap_or_default();
    let champion = sess.char_id.and_then(|c| state.online_player(c));
    let challenger = state.online_player(char_id_from_uid(req.opponent_uid));
    if !same_town_duelists(state, champion.as_ref(), challenger.as_ref()) {
        return sess.reply(
            &DuelStartAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
    }
    let (Some(champion), Some(challenger)) = (champion, challenger) else {
        return;
    };
    let (Ok(Some(cha)), Ok(Some(chp))) = (
        state.db.get_character(challenger.char_id),
        state.db.get_character(champion.char_id),
    ) else {
        return sess.reply(
            &DuelStartAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
    };
    let duel_uid = next_id(state);
    state.duels.lock().insert(
        duel_uid,
        ActiveDuel {
            duel_uid,
            challenger_id: challenger.char_id,
            champion_id: champion.char_id,
            square_id: champion.square_id,
            layer_id: champion.layer_id,
        },
    );
    let duel = DuelInfo {
        duel_uid: duel_uid as i32,
        challenger_uid: challenger.char_id,
        champion_uid: champion.char_id,
        center_x: req.center_x,
        center_y: req.center_y,
        ..Default::default()
    };
    let ack = DuelStartAck {
        result: 0,
        duel: duel.clone(),
        challenger_skills: learned_skill_map(&cha),
        champion_skills: learned_skill_map(&chp),
        challenger_proficiency: proficiency_values_for_char(&cha),
        champion_proficiency: proficiency_values_for_char(&chp),
        challenger_level: cha.level.min(255) as u8,
        champion_level: chp.level.min(255) as u8,
        relay: relay_address(state.relay_port),
    };
    sess.reply(&ack, corr);
    state.send_msg_to(challenger.char_id, &ack);
    let not = DuelStartNot { duel };
    for p in state.players_in_square(champion.square_id, Some(champion.layer_id)) {
        if p.char_id != challenger.char_id && p.char_id != champion.char_id && !p.loading {
            p.handle
                .send_event(DuelStartNot::OPCODE, &not.to_bytes(), 0);
        }
    }
}
