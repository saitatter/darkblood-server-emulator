// SPDX-License-Identifier: AGPL-3.0-only
//! Frontend flow: authentication, server/channel lists, character list, creation and selection.

use std::collections::BTreeMap;
use std::net::Ipv4Addr;

use chrono::{Datelike, Local, Timelike};
use darkblood_database::{CharacterAppearance, DbError};
use darkblood_protocol::messages::lobby::{
    AuthenticateGameUserAck, ChannelSquare, CharListAck, CharNickChangeByIntegrateAck,
    CharNickChangeByIntegrateReq, CharSlotExtendAck, CheatSystemDeleteCharacterAck,
    CheatSystemDeleteCharacterReq, CreateCharacterAck, CreateCharacterReq, DbListAck,
    DeleteCharacterAck, DeleteCharacterReq, EventDeleteCharacterAck, EventDeleteCharacterReq,
    GameServer, ImpliedJoinLayerReq, JoinLayerReq, JoinSquareAck, JoinSquareReq,
    KnockSquareListAck, RelayAddressNot, SelectCharacterAck, SelectCharacterReq, SquareListAck,
    UndeleteCharacterAck,
};
use darkblood_protocol::messages::quests::QuestHistoryNot;
use darkblood_protocol::results;
use darkblood_protocol::types::EQUIPPED_CONTAINER;

use crate::game::character::{
    CHAR_DELETE_DELAY_SECS, CHAR_SLOTS, delete_seconds_left, lobby_entry, new_character,
};
use crate::game::progression::{active_penalty_notice, now, now_secs, refresh_character_timers};
use crate::game::{inventory, world};
use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_AUTH_REQ: u32 = 5386;
pub const OPCODE_KNOCK_SQUARE_LIST_REQ: u32 = 2001;
pub const OPCODE_CHAR_LIST_REQ: u32 = 2008;
pub const OPCODE_SQUARE_LIST_REQ: u32 = 2021;
pub const OPCODE_UNDELETE_CHAR_REQ: u32 = 2246;
pub const OPCODE_DB_LIST_REQ: u32 = 2402;

/// Account name from a `5386` body: the hook's ticket is `DBACC:` + name, ended by `;`.
pub fn account_from_auth(body: &[u8]) -> Option<String> {
    const TICKET: &[u8] = b"DBACC:";
    let pos = body.windows(TICKET.len()).position(|w| w == TICKET)?;
    let name: Vec<u8> = body[pos + TICKET.len()..]
        .iter()
        .copied()
        .take_while(|&b| b != b';' && b > 0x20 && b < 0x7f)
        .take(32)
        .collect();
    (!name.is_empty()).then(|| String::from_utf8_lossy(&name).into_owned())
}

/// `5386` -> `5020 AuthenticateGameUserAck`; a body without an account ticket is ignored.
pub fn handle_auth(state: &ServerState, sess: &mut GameSession, body: &[u8]) {
    if sess.authenticated {
        return;
    }
    let Some(account) = account_from_auth(body) else {
        tracing::warn!("invalid login ticket");
        return;
    };
    let Ok(acc) = state.db.ensure_account(&account) else {
        return;
    };
    sess.account = Some(acc.name.clone());
    sess.account_uid = acc.uid;
    sess.authenticated = true;
    let opts = state.options.read();
    let t = Local::now();
    sess.send(&AuthenticateGameUserAck {
        result: 0,
        account_uid: acc.uid as u64,
        account: acc.name,
        account_id: 0,
        // nAuthLevel 1 unlocks the native GM console; m_bAdultUser the blood effect option.
        auth_level: u8::from(opts.gm_mode).into(),
        adult_user: opts.adult_content,
        year: t.year() as _,
        month: t.month() as _,
        day: t.day() as _,
        hour: t.hour() as _,
        minute: t.minute() as _,
        second: t.second() as _,
    });
}

/// `2402` -> `2403 DbListAck`: one offline server; the u16 is the account's character count.
pub fn handle_db_list(state: &ServerState, sess: &GameSession, corr: u64) {
    let count = state
        .db
        .list_characters(sess.account_name())
        .map_or(0, |c| c.len()) as u16;
    let servers = BTreeMap::from([(
        1,
        GameServer {
            name: "Offline".to_owned(),
            u16: count,
            u64: 0,
            flag_a: false,
            flag_b: false,
            // Without this flag the client opens the "Capture Character Name" event popup.
            flag_c: true,
        },
    )]);
    sess.reply(&DbListAck { result: 0, servers }, corr);
}

/// `2001` -> `2002 KnockSquareListAck`.
pub fn handle_knock_square_list(sess: &GameSession, corr: u64) {
    sess.reply(&KnockSquareListAck { result: 0 }, corr);
}

/// `2021` -> `2022 SquareListAck`: one channel.
pub fn handle_square_list(sess: &GameSession, corr: u64) {
    sess.reply(
        &SquareListAck {
            result: 0,
            squares: vec![ChannelSquare {
                square_id: 1,
                name: "Channel 1".to_owned(),
                ..Default::default()
            }],
        },
        corr,
    );
}

/// `5028 JoinSquareReq` -> `5029` + `5134 RelayAddressNot`; a channel change respawns the player.
pub fn handle_join_square(state: &ServerState, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let square_id = JoinSquareReq::from_bytes(body).map_or(1, |r| r.square_id);
    let channel = (square_id & darkblood_protocol::proudnet::SQUARE_UID_MASK) as u32;
    sess.square_id = channel;
    sess.reply(
        &JoinSquareAck {
            result: 0,
            square_id,
        },
        corr,
    );
    sess.send(&RelayAddressNot {
        ip: Ipv4Addr::LOCALHOST,
        port: state.relay_port,
    });
    let Some(previous) = world::session_player(state, sess) else {
        return;
    };
    if previous.square_id == channel {
        return;
    }
    let Some(ch) = state.db.get_character(previous.char_id).ok().flatten() else {
        return;
    };
    let mut ch_on_layer = ch;
    ch_on_layer.join_layer_net_id = previous.layer_id;
    let player = world::register_player(state, sess, &ch_on_layer, previous.loading);
    crate::handlers::commerce::cancel_world_trade(state, previous.char_id, false);
    world::broadcast_layer_leave(state, &previous, previous.layer_id);
    world::broadcast_player_spawn(state, &player);
}

/// `2008` -> `2009 CharListAck` (pending deletions whose delay ended are purged first).
pub fn handle_char_list(state: &ServerState, sess: &GameSession, corr: u64) {
    let now = now_secs();
    for ch in state
        .db
        .list_characters(sess.account_name())
        .unwrap_or_default()
    {
        if ch.delete_time.is_some_and(|t| t <= now) {
            let _ = state.db.delete_character(ch.id);
        }
    }
    send_char_list(state, sess, corr);
}

/// `2009`: the account's characters and every worn item (owner = character id) for the models.
pub fn send_char_list(state: &ServerState, sess: &GameSession, corr: u64) {
    let chars = state
        .db
        .list_characters(sess.account_name())
        .unwrap_or_default();
    let worn = chars
        .iter()
        .flat_map(|c| {
            c.items
                .iter()
                .filter(|i| i.container == EQUIPPED_CONTAINER)
                .map(|i| i.to_wire(&state.game_data, c.id))
        })
        .collect();
    sess.reply(
        &CharListAck {
            result: 0,
            characters: chars.iter().map(lobby_entry).collect(),
            worn_items: worn,
            slots: CHAR_SLOTS,
        },
        corr,
    );
}

/// The account's character `char_id`, or `None` when it belongs to another account.
fn own_character(
    state: &ServerState,
    sess: &GameSession,
    char_id: i64,
) -> Option<darkblood_database::CharacterRecord> {
    state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .filter(|c| c.account == sess.account_name())
}

/// `2006 SelectCharacterReq` -> `2007` + `2410 QuestHistoryNot` + restored `2085` penalties.
pub fn handle_select_character(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let char_id = SelectCharacterReq::from_bytes(body).map_or(0, |r| r.char_id as i64);
    let Some(mut ch) = own_character(state, sess, char_id) else {
        sess.reply(
            &SelectCharacterAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    if let Some(prev) = sess.char_id {
        crate::handlers::commerce::cancel_world_trade(state, prev, true);
        if prev != char_id {
            crate::handlers::arena::leave_room(state, sess);
            crate::handlers::dungeon::leave_room(state, sess);
            world::remove_session_player(state, sess);
        }
    }
    sess.char_id = Some(char_id);
    let at = now();
    let mut dirty = refresh_character_timers(&mut ch, at);
    dirty |= crate::handlers::skills::ensure_base_life_skills(&mut ch);
    dirty |= crate::handlers::pets::normalize_pet_slots(state, &mut ch);
    for item in &mut ch.items {
        dirty |= inventory::roll_random_attributes(&state.game_data, item);
    }
    let mut notices = Vec::new();
    for kind in 0..2 {
        if let Some(n) = active_penalty_notice(&mut ch, kind, at) {
            notices.push(n);
        }
    }
    if dirty || !notices.is_empty() {
        let _ = state.db.save_character(&ch);
    }
    let ack = super::select::build_select_char_ack(state, sess, &ch);
    sess.reply(&ack, corr);
    sess.send(&QuestHistoryNot {
        quest_ids: ch.completed_quests.clone(),
        weekly: false,
    });
    for n in &notices {
        sess.send(n);
    }
    // Town load starts now: peers are announced after the client's 2131 (or 5124).
    let player = world::register_player(state, sess, &ch, true);
    world::broadcast_player_spawn(state, &player);
}

/// `2012 CreateCharacterReq` -> `2013` + `2009` (only the list applies the worn-item previews).
pub fn handle_create_character(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Ok(req) = CreateCharacterReq::from_bytes(body) else {
        return;
    };
    let appearance = CharacterAppearance {
        body_sliders: req.body_sliders,
        face: req.face,
        hair: req.hair,
        extra: req.extra,
    };
    let ch = new_character(
        &state.game_data,
        sess.account_name(),
        &req.name,
        req.char_class,
        appearance,
    );
    let result = if ch.name.is_empty() {
        Err(results::NICK_INVALID)
    } else {
        state.db.create_character(ch).map_err(|e| match e {
            DbError::DuplicateName(_) => results::NICK_ALREADY_EXISTS,
            other => {
                tracing::warn!(%other, "create character failed");
                results::NO_EXIST_CHAR
            }
        })
    };
    match result {
        Ok(ch) => {
            sess.reply(
                &CreateCharacterAck {
                    result: 0,
                    character: lobby_entry(&ch),
                },
                corr,
            );
            send_char_list(state, sess, corr);
        }
        Err(code) => sess.reply(
            &CreateCharacterAck {
                result: code as _,
                ..Default::default()
            },
            corr,
        ),
    }
}

/// `2014 DeleteCharacterReq` -> `2015`: deletion completes after the delay (purged by `2008`).
pub fn handle_delete_character(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = DeleteCharacterReq::from_bytes(body).unwrap_or_default();
    let mut complete_time = 0;
    let found = own_character(state, sess, req.char_uid).map(|mut ch| {
        if ch.delete_time.is_none() {
            ch.delete_time = Some(now_secs() + CHAR_DELETE_DELAY_SECS);
            let _ = state.db.save_character(&ch);
        }
        complete_time = ch.delete_time.map_or(0, delete_seconds_left);
    });
    sess.reply(
        &DeleteCharacterAck {
            result: if found.is_some() {
                results::OK
            } else {
                results::NO_EXIST_CHAR
            } as _,
            char_uid: req.char_uid,
            complete_time: complete_time as _,
        },
        corr,
    );
}

/// `2244` "Instant Delete": delete at once; the selected character leaves the world first.
pub fn handle_cheat_system_delete_character(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = CheatSystemDeleteCharacterReq::from_bytes(body).unwrap_or_default();
    let deleted = own_character(state, sess, req.char_uid).is_some()
        && state.db.delete_character(req.char_uid).unwrap_or(false);
    if deleted && sess.char_id == Some(req.char_uid) {
        world::remove_session_player(state, sess);
        sess.char_id = None;
    }
    sess.reply(
        &CheatSystemDeleteCharacterAck {
            result: if deleted {
                results::OK
            } else {
                results::NO_EXIST_CHAR
            } as _,
            char_uid: req.char_uid,
        },
        corr,
    );
}

/// `2246` "Cancel Delete" (body like `2014`) -> `2247`.
pub fn handle_undelete_character(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = DeleteCharacterReq::from_bytes(body).unwrap_or_default();
    let found = own_character(state, sess, req.char_uid).map(|mut ch| {
        ch.delete_time = None;
        let _ = state.db.save_character(&ch);
    });
    sess.reply(
        &UndeleteCharacterAck {
            result: if found.is_some() {
                results::OK
            } else {
                results::NO_EXIST_CHAR
            } as _,
            char_uid: req.char_uid,
        },
        corr,
    );
}

/// `2323 CharNickChangeByIntegrateReq` -> `2324`.
pub fn handle_char_nick_change_by_integrate(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = CharNickChangeByIntegrateReq::from_bytes(body).unwrap_or_default();
    let new_nick = req.new_nick.trim().to_owned();
    let refuse = |result: i32| CharNickChangeByIntegrateAck {
        result: result as _,
        ..Default::default()
    };
    let Some(mut ch) = own_character(state, sess, req.char_uid) else {
        sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
        return;
    };
    if new_nick.is_empty() {
        sess.reply(&refuse(results::NICK_INVALID), corr);
        return;
    }
    if state
        .db
        .find_character_by_name(&new_nick)
        .ok()
        .flatten()
        .is_some_and(|other| other.id != ch.id)
    {
        sess.reply(&refuse(results::NICK_ALREADY_EXISTS), corr);
        return;
    }
    ch.name = new_nick.clone();
    let _ = state.db.save_character(&ch);
    sess.reply(
        &CharNickChangeByIntegrateAck {
            result: 0,
            char_uid: req.char_uid,
            new_nick,
        },
        corr,
    );
}

/// `2404 EventDeleteCharacterReq` -> `2405`.
pub fn handle_event_delete_character(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = EventDeleteCharacterReq::from_bytes(body).unwrap_or_default();
    let deleted = own_character(state, sess, req.char_uid).is_some()
        && state.db.delete_character(req.char_uid).unwrap_or(false);
    sess.reply(
        &EventDeleteCharacterAck {
            result: if deleted {
                results::OK
            } else {
                results::NO_EXIST_CHAR
            } as _,
            delete_char_uid: req.char_uid,
        },
        corr,
    );
}

/// `2441 CharSlotExtendReq` -> `2442`: every slot page is already open.
pub fn handle_char_slot_extend(sess: &GameSession, corr: u64) {
    sess.reply(
        &CharSlotExtendAck {
            result: 0,
            limit_create_char: CHAR_SLOTS,
            items: Vec::new(),
        },
        corr,
    );
}

/// `5128 ImpliedJoinLayerReq` -> handled as `5030` on that layer.
pub fn handle_implied_join_layer(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = ImpliedJoinLayerReq::from_bytes(body).unwrap_or_default();
    let join = JoinLayerReq {
        layer_net_id: req.layer_net_id as u64,
        ..Default::default()
    };
    super::square::handle_join_layer(state, sess, corr, &join.to_bytes());
}

/// Route frontend opcodes; returns `false` for other domains.
pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        OPCODE_AUTH_REQ => handle_auth(state, sess, body),
        OPCODE_DB_LIST_REQ => handle_db_list(state, sess, corr),
        OPCODE_KNOCK_SQUARE_LIST_REQ => handle_knock_square_list(sess, corr),
        OPCODE_SQUARE_LIST_REQ => handle_square_list(sess, corr),
        JoinSquareReq::OPCODE => handle_join_square(state, sess, corr, body),
        OPCODE_CHAR_LIST_REQ => handle_char_list(state, sess, corr),
        SelectCharacterReq::OPCODE => handle_select_character(state, sess, corr, body),
        CreateCharacterReq::OPCODE => handle_create_character(state, sess, corr, body),
        DeleteCharacterReq::OPCODE => handle_delete_character(state, sess, corr, body),
        CheatSystemDeleteCharacterReq::OPCODE => {
            handle_cheat_system_delete_character(state, sess, corr, body)
        }
        OPCODE_UNDELETE_CHAR_REQ => handle_undelete_character(state, sess, corr, body),
        CharNickChangeByIntegrateReq::OPCODE => {
            handle_char_nick_change_by_integrate(state, sess, corr, body)
        }
        EventDeleteCharacterReq::OPCODE => handle_event_delete_character(state, sess, corr, body),
        darkblood_protocol::messages::lobby::CharSlotExtendReq::OPCODE => {
            handle_char_slot_extend(sess, corr)
        }
        ImpliedJoinLayerReq::OPCODE => handle_implied_join_layer(state, sess, corr, body),
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_ticket_parsing() {
        assert_eq!(
            account_from_auth(b"\x00\x88DBACC:Player2;rest").as_deref(),
            Some("Player2")
        );
        assert_eq!(
            account_from_auth(b"DBACC:Name bytes=13").as_deref(),
            Some("Name")
        );
        assert_eq!(account_from_auth(b"no ticket"), None);
        assert_eq!(account_from_auth(b"DBACC:;"), None);
    }
}
