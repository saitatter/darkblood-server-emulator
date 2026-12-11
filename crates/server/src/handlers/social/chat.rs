// SPDX-License-Identifier: AGPL-3.0-only
//! Town, party and whisper chat; speaker items and chat notifications.

use darkblood_protocol::messages::social::{
    ChatAck, ChatNotifyAck, ChatNotifyReq, ChatReq, UseSpeakerItemAck, UseSpeakerItemReq,
};
use darkblood_protocol::results;

use crate::state::ServerState;
use crate::transport::GameSession;

/// Whisper channel.
const CHANNEL_WHISPER: u8 = 2;
/// Town (square) channel.
const CHANNEL_TOWN: u8 = 1;

/// Characters other than the sender that see a chat line: the whisper target; the party room
/// (any channel but town, or town while the party plays); else everyone in the channel square.
fn chat_recipients(state: &ServerState, sess: &GameSession, channel: u8, target: &str) -> Vec<i64> {
    let me = sess.char_id;
    if channel == CHANNEL_WHISPER {
        return state
            .find_player_by_name(target)
            .filter(|p| Some(p.char_id) != me)
            .map(|p| vec![p.char_id])
            .unwrap_or_default();
    }
    let party = crate::handlers::dungeon::session_room(state, sess).filter(|r| !r.is_solo());
    if channel != CHANNEL_TOWN || party.as_ref().is_some_and(|r| r.started) {
        return party
            .map(|r| r.members.into_iter().filter(|&m| Some(m) != me).collect())
            .unwrap_or_default();
    }
    let square = sess
        .char_id
        .and_then(|id| state.online_player(id))
        .map_or(sess.square_id, |p| p.square_id);
    state
        .players_in_square(square, None)
        .into_iter()
        .map(|p| p.char_id)
        .filter(|&c| Some(c) != me)
        .collect()
}

/// `5040 ChatReq` -> `5041` to the sender and the recipients.
pub fn handle_chat(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Ok(req) = ChatReq::from_bytes(body) else {
        return;
    };
    let msg = req.message.trim().to_owned();
    let ch = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten());
    let mut ack = ChatAck {
        result: 0,
        channel: req.channel,
        target: req.target.clone(),
        sender: ch
            .as_ref()
            .map_or_else(|| "Player".to_owned(), |c| c.name.clone()),
        message: msg.clone(),
        paint: req.paint.clone(),
        ..Default::default()
    };
    if let Some(c) = &ch
        && req.linked_item_uid != -1
        && c.items.iter().any(|i| i.uid == req.linked_item_uid)
    {
        ack.link_char_uid = c.id;
        ack.linked_item_uid = req.linked_item_uid;
        ack.item_info_id = (req.linked_item_uid & 0x7fff_ffff) as i32;
    }
    sess.reply(&ack, corr);
    if msg.is_empty() {
        return;
    }
    for c in chat_recipients(state, sess, req.channel, &req.target) {
        state.send_msg_to(c, &ack);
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
        ChatReq::OPCODE => handle_chat(state, sess, corr, body),
        // Not implemented: refused rather than a success that changes nothing.
        UseSpeakerItemReq::OPCODE => {
            let speaker_uid = UseSpeakerItemReq::from_bytes(body).map_or(0, |r| r.speaker_uid);
            sess.reply(
                &UseSpeakerItemAck {
                    result: results::INVALID_STATE,
                    speaker_uid,
                    items: Vec::new(),
                },
                corr,
            );
        }
        ChatNotifyReq::OPCODE => sess.reply(&ChatNotifyAck { result: 0 }, corr),
        _ => return false,
    }
    true
}
