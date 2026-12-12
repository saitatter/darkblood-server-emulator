// SPDX-License-Identifier: AGPL-3.0-only
//! Character and item inspection, profile settings, achievements, second password, banish.

use darkblood_database::CharacterRecord;
use darkblood_protocol::messages::guild::GuildSkillEntry;
use darkblood_protocol::messages::lobby::{ArenaBackToSquareAck, ArenaBackToSquareReq};
use darkblood_protocol::messages::quests::{AchieveDivUpdateAck, AchieveUpdateAck};
use darkblood_protocol::messages::social::{
    BanishUserAck, BanishUserReq, RequestCharInfoAck, RequestCharInfoByNickReq, RequestCharInfoReq,
    RequestItemInfoAck, RequestItemInfoReq, WatchEventSeenAck, WatchEventSeenReq,
};
use darkblood_protocol::messages::system::{
    AchieveDivUpdateReq, AchieveGetListAck, AchieveGetListReq, AchieveUpdateReq, CharNickChangeAck,
    CharNickChangeReq, KeyboardSetCustomKeyAck, KeyboardSetCustomKeyReq, SecondPassAuthAck,
    SecondPassAuthReq, SecondPassCreateAck, SecondPassCreateReq, SecondPassModifyAck,
    SecondPassModifyReq, TitleChangeAck, TitleChangeReq,
};
use darkblood_protocol::results;
use darkblood_protocol::types::EQUIPPED_CONTAINER;

use crate::game::{achievements, character::world_details, league, progression::now_secs};
use crate::handlers::char_id_from_uid;
use crate::handlers::lobby::select::{achieve_total_info, learned_skill_map};
use crate::state::ServerState;
use crate::transport::GameSession;

/// `eEGS_IP_ADDRESS_NOT`, `eEGS_COMPUTER_STAT_NOT` and keepalive: notifications only.
pub const OPCODE_IP_ADDRESS_NOT: u32 = 2352;
pub const OPCODE_COMPUTER_STAT_NOT: u32 = 2203;
pub const OPCODE_KEEPALIVE: u32 = 0;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

/// `2310 CharNickChangeReq` -> `2311` (unique names).
pub fn handle_char_nick_change(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = CharNickChangeReq::from_bytes(body).unwrap_or_default();
    let new_name = req.new_name.trim().to_owned();
    let refuse = |result| CharNickChangeAck {
        result,
        ..Default::default()
    };
    let Some(mut ch) = current(state, sess) else {
        sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
        return;
    };
    if new_name.is_empty() {
        sess.reply(&refuse(results::NICK_INVALID), corr);
        return;
    }
    let taken = state
        .db
        .find_character_by_name(&new_name)
        .ok()
        .flatten()
        .is_some_and(|o| o.id != ch.id);
    if taken {
        sess.reply(&refuse(results::NICK_ALREADY_EXISTS), corr);
        return;
    }
    ch.name = new_name.clone();
    if state.db.save_character(&ch).is_err() {
        sess.reply(&refuse(results::NICK_ALREADY_EXISTS), corr);
        return;
    }
    if let Some(p) = state.online.write().get_mut(&ch.id) {
        p.name = new_name.clone();
    }
    sess.reply(
        &CharNickChangeAck {
            result: 0,
            items: Vec::new(),
            new_name,
        },
        corr,
    );
}

/// `2319 KeyboardSetCustomKeyReq` -> `2320`.
pub fn handle_keyboard_set_custom_key(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = KeyboardSetCustomKeyReq::from_bytes(body).unwrap_or_default();
    if let Some(mut ch) = current(state, sess) {
        ch.custom_keys = req.keys.clone();
        let _ = state.db.save_character(&ch);
    }
    sess.reply(
        &KeyboardSetCustomKeyAck {
            result: 0,
            keys: req.keys,
        },
        corr,
    );
}

/// `2327 AchieveGetListReq` -> `2328`.
pub fn handle_achieve_get_list(state: &ServerState, sess: &GameSession, corr: u64) {
    let ch = current(state, sess);
    let (divisions, completed) = ch.as_ref().map(achieve_total_info).unwrap_or_default();
    let completions = ch
        .as_ref()
        .map(|ch| achievements::titles(&state.game_data, ch.achievements.keys()))
        .unwrap_or_default();
    sess.reply(
        &AchieveGetListAck {
            result: 0,
            divisions,
            completed,
            completions,
        },
        corr,
    );
}

/// `2444 AchieveUpdateReq` (client completions) -> `2445` ack + `AchieveCompleteNot`.
pub fn handle_achieve_update(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let mut ch = current(state, sess);
    let mut completed = Vec::new();
    if let (Some(c), Ok(report)) = (ch.as_mut(), AchieveUpdateReq::from_bytes(body)) {
        completed =
            achievements::apply_client_completions(&state.game_data, c, &report.hashes, now_secs());
        let _ = state.db.save_character(c);
    }
    sess.reply(&AchieveUpdateAck::default(), corr);
    if let (Some(c), false) = (ch, completed.is_empty()) {
        sess.send(&achievements::complete_not(
            &state.game_data,
            &c,
            &completed,
        ));
    }
}

/// `2446 AchieveDivUpdateReq` (per-run division amounts) -> `2447` + `AchieveCompleteNot`.
pub fn handle_achieve_div_update(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let mut ch = current(state, sess);
    let mut completed = Vec::new();
    if let (Some(c), Ok(report)) = (ch.as_mut(), AchieveDivUpdateReq::from_bytes(body)) {
        let amounts: Vec<(i32, i64)> = report
            .amounts
            .iter()
            .map(|(&d, &v)| (d as i32, v))
            .collect();
        completed = achievements::apply_division_report(&state.game_data, c, &amounts, now_secs());
        let _ = state.db.save_character(c);
    }
    sess.reply(&AchieveDivUpdateAck::default(), corr);
    if let (Some(c), false) = (ch, completed.is_empty()) {
        sess.send(&achievements::complete_not(
            &state.game_data,
            &c,
            &completed,
        ));
    }
}

/// `6012` character inspection: worn items, skills, guild skills, league record, proficiencies.
fn char_info_ack(
    state: &ServerState,
    target: Option<CharacterRecord>,
    is_other: bool,
) -> RequestCharInfoAck {
    let Some(t) = target else {
        return RequestCharInfoAck {
            result: results::ROUTER_NO_CHAR,
            ..Default::default()
        };
    };
    let mut league_arena = league::league_arena_info(&t);
    let all = state.db.all_characters().unwrap_or_default();
    league_arena.rank = league::league_rank(&league::league_ladder(&all), t.id);
    RequestCharInfoAck {
        result: 0,
        is_other,
        character: world_details(state, &t, t.join_layer_net_id),
        items: t
            .items
            .iter()
            .filter(|i| i.container == EQUIPPED_CONTAINER)
            .map(|i| i.to_wire(&state.game_data, t.id))
            .collect(),
        passive_skills: learned_skill_map(&t).into_values().collect(),
        guild_skills: t
            .guild_skills
            .iter()
            .map(|(&id, g)| GuildSkillEntry {
                skill_id: id,
                skill_level: g.level,
                is_used: g.is_used,
                remain_time: g.remain_time,
                cool_time: g.cool_time,
                param: g.param,
            })
            .collect(),
        league_arena,
        proficiencies: crate::handlers::skills::proficiency_values_for_char(&t),
    }
}

/// `6011 RequestCharInfoReq` -> `6012`.
pub fn handle_request_char_info(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = RequestCharInfoReq::from_bytes(body).unwrap_or_default();
    let target = state
        .db
        .get_character(char_id_from_uid(req.char_uid))
        .ok()
        .flatten();
    sess.reply(&char_info_ack(state, target, req.is_other), corr);
}

/// `6018 RequestCharInfoByNickReq` -> `6012`.
pub fn handle_request_char_info_by_nick(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = RequestCharInfoByNickReq::from_bytes(body).unwrap_or_default();
    let target = state
        .db
        .find_character_by_name(&req.target_nick)
        .ok()
        .flatten();
    sess.reply(&char_info_ack(state, target, true), corr);
}

/// `6028 RequestItemInfoReq` (chat item link) -> `6029`.
pub fn handle_request_item_info(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = RequestItemInfoReq::from_bytes(body).unwrap_or_default();
    let target = state
        .db
        .get_character(char_id_from_uid(req.target_char_uid))
        .ok()
        .flatten();
    let found = target.as_ref().and_then(|t| {
        t.items
            .iter()
            .find(|i| (i.uid as u64 & 0xffff_ffff) as u32 == req.item_info_id)
            .map(|i| i.to_wire(&state.game_data, t.id))
    });
    let ack = match found {
        Some(item) => RequestItemInfoAck {
            result: 0,
            char_uid: req.target_char_uid,
            item,
        },
        None => RequestItemInfoAck {
            result: results::INVEN_ITEM_NOT_FOUND,
            ..Default::default()
        },
    };
    sess.reply(&ack, corr);
}

/// `5007 BanishUserReq` (party host kicks a member) -> `5008` to the room.
pub fn handle_banish_user(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let target = char_id_from_uid(BanishUserReq::from_bytes(body).map_or(0, |r| r.target_uid));
    let refuse = || BanishUserAck {
        result: results::INVALID_STATE,
        ..Default::default()
    };
    let Some(room) = crate::handlers::dungeon::session_room(state, sess) else {
        sess.reply(&refuse(), corr);
        return;
    };
    if Some(room.host) != sess.char_id
        || Some(target) == sess.char_id
        || !room.members.contains(&target)
    {
        sess.reply(&refuse(), corr);
        return;
    }
    let recipients = room.members.clone();
    crate::handlers::dungeon::with_room(state, room.info.room_id, |r| {
        r.members.retain(|&m| m != target)
    });
    state.char_room.lock().remove(&target);
    let ack = BanishUserAck {
        result: 0,
        leave_user_uid: target,
    };
    sess.reply(&ack, corr);
    for m in recipients.into_iter().filter(|&m| Some(m) != sess.char_id) {
        state.send_msg_to(m, &ack);
    }
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        OPCODE_IP_ADDRESS_NOT | OPCODE_COMPUTER_STAT_NOT | OPCODE_KEEPALIVE => {}
        CharNickChangeReq::OPCODE => handle_char_nick_change(state, sess, corr, body),
        KeyboardSetCustomKeyReq::OPCODE => handle_keyboard_set_custom_key(state, sess, corr, body),
        TitleChangeReq::OPCODE => {
            let mut ack = TitleChangeAck {
                result: results::INVALID_STATE as _,
                ..Default::default()
            };
            if let (Ok(req), Some(mut ch)) =
                (TitleChangeReq::from_bytes(body), current(state, sess))
                && (req.title_id == 0
                    || achievements::titles(&state.game_data, ch.achievements.keys())
                        .iter()
                        .any(|t| t.achieve_hash == req.title_id as u32))
            {
                ch.selected_title = req.title_id;
                if state.db.save_character(&ch).is_ok() {
                    ack.result = 0;
                    ack.title_id = req.title_id;
                }
            }
            sess.reply(&ack, corr);
        }
        AchieveGetListReq::OPCODE => handle_achieve_get_list(state, sess, corr),
        AchieveUpdateReq::OPCODE => handle_achieve_update(state, sess, corr, body),
        AchieveDivUpdateReq::OPCODE => handle_achieve_div_update(state, sess, corr, body),
        ArenaBackToSquareReq::OPCODE => sess.reply(&ArenaBackToSquareAck { result: 0 }, corr),
        SecondPassCreateReq::OPCODE => sess.reply(&SecondPassCreateAck { result: 0 }, corr),
        SecondPassModifyReq::OPCODE => sess.reply(&SecondPassModifyAck { result: 0 }, corr),
        SecondPassAuthReq::OPCODE => sess.reply(&SecondPassAuthAck { result: 0 }, corr),
        RequestCharInfoReq::OPCODE => handle_request_char_info(state, sess, corr, body),
        RequestCharInfoByNickReq::OPCODE => {
            handle_request_char_info_by_nick(state, sess, corr, body)
        }
        RequestItemInfoReq::OPCODE => handle_request_item_info(state, sess, corr, body),
        WatchEventSeenReq::OPCODE => sess.reply(&WatchEventSeenAck { result: 0 }, corr),
        BanishUserReq::OPCODE => handle_banish_user(state, sess, corr, body),
        _ => return false,
    }
    true
}
