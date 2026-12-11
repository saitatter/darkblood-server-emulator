// SPDX-License-Identifier: AGPL-3.0-only
//! Mailbox (post): list, send, read, claim items and AR, return, delete, save.

use std::collections::{BTreeMap, HashSet};

use darkblood_database::{CharacterRecord, ItemRecord, Mail, NewMail};
use darkblood_protocol::messages::mail::{
    PostDeleteAck, PostDeleteReq, PostEntry, PostGetAppendArAck, PostGetAppendArReq,
    PostGetAppendItemAck, PostGetAppendItemReq, PostListAck, PostListReq, PostNewArrivalNot,
    PostReadAck, PostReadReq, PostReturnAck, PostReturnReq, PostSaveAck, PostSaveReq, PostSendAck,
    PostSendReq,
};
use darkblood_protocol::results;
use darkblood_protocol::types::{Item, UPDATE_OWNER};

use crate::game::inventory::{add_gold, free_cells};
use crate::state::ServerState;
use crate::transport::GameSession;

/// Mail from the server (dungeon chests that did not fit, rewards).
pub const SYSTEM_SENDER: &str = "System";
const POST_TYPE_SYSTEM: i32 = 1;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

fn entry(state: &ServerState, m: &Mail) -> PostEntry {
    PostEntry {
        uid: m.uid,
        post_type: m.post_type as u8,
        sender_uid: m.sender_char_id,
        is_read: m.is_read,
        has_item: m.has_item,
        can_return: m.can_return,
        remain_days: m.remain_days,
        gold: m.gold,
        send_time: m.send_time,
        sender_name: m.sender_name.clone(),
        title: m.title.clone(),
        content: m.content.clone(),
        items: m
            .items
            .iter()
            .map(|i| i.to_wire(&state.game_data, -1))
            .collect(),
    }
}

/// Mail items to a character from the server (callers announce it with `2227` when needed).
pub fn send_system_mail(state: &ServerState, recipient: i64, title: &str, items: Vec<ItemRecord>) {
    let _ = state.db.send_mail(&NewMail {
        sender_char_id: 0,
        sender_name: SYSTEM_SENDER.to_owned(),
        recipient_char_id: recipient,
        title: title.to_owned(),
        items,
        post_type: POST_TYPE_SYSTEM,
        ..Default::default()
    });
}

/// `2219 PostListReq` -> `2220`: inbox, outbox and the unread count.
pub fn handle_post_list(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let flag = PostListReq::from_bytes(body).is_ok_and(|r| r.flag);
    let char_id = sess.char_id.unwrap_or(0);
    let to_map = |rows: Vec<Mail>| -> BTreeMap<i64, PostEntry> {
        rows.iter().map(|m| (m.uid, entry(state, m))).collect()
    };
    let inbox = to_map(state.db.mail_inbox(char_id).unwrap_or_default());
    let outbox = to_map(state.db.mail_outbox(char_id).unwrap_or_default());
    let unread_count = inbox.values().filter(|m| !m.is_read).count() as u32;
    sess.reply(
        &PostListAck {
            result: 0,
            inbox,
            outbox,
            unread_count,
            notify: flag,
        },
        corr,
    );
}

/// `2221 PostSendReq` -> `2222`: AR and bag items to a character (`2227` to it when online).
pub fn handle_post_send(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &PostSendAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let req = PostSendReq::from_bytes(body).unwrap_or_default();
    if req.recipient.is_empty() {
        sess.reply(
            &PostSendAck {
                result: 0,
                remain_gold: ch.gold,
                ..Default::default()
            },
            corr,
        );
        return;
    }
    let Some(recipient) = state
        .db
        .find_character_by_name(&req.recipient)
        .ok()
        .flatten()
    else {
        sess.reply(
            &PostSendAck {
                result: results::ROUTER_NO_CHAR,
                remain_gold: ch.gold,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    if ch.gold < req.gold {
        sess.reply(
            &PostSendAck {
                result: 1,
                remain_gold: ch.gold,
                ..Default::default()
            },
            corr,
        );
        return;
    }
    let unique: HashSet<i64> = req.items.iter().copied().collect();
    if unique.len() != req.items.len()
        || req
            .items
            .iter()
            .any(|u| !ch.items.iter().any(|i| i.uid == *u))
    {
        sess.reply(
            &PostSendAck {
                result: results::INVEN_ITEM_NOT_FOUND,
                ..Default::default()
            },
            corr,
        );
        return;
    }
    if req.gold > 0 {
        ch.gold -= req.gold;
    }
    let mut attached = Vec::new();
    let mut cleared = Vec::new();
    for uid in &req.items {
        if let Some(pos) = ch.items.iter().position(|i| i.uid == *uid) {
            let item = ch.items.remove(pos);
            cleared.push(Item {
                uid: -1,
                ..Item::vacated_slot(item.container, item.slot, UPDATE_OWNER)
            });
            attached.push(item);
        }
    }
    let _ = state.db.save_character(&ch);
    let _ = state.db.send_mail(&NewMail {
        sender_char_id: ch.id,
        sender_name: ch.name.clone(),
        recipient_char_id: recipient.id,
        title: req.title.clone(),
        content: String::new(),
        gold: req.gold,
        extra: req.extra,
        items: attached,
        post_type: 0,
    });
    state.send_msg_to(recipient.id, &PostNewArrivalNot::default());
    sess.reply(
        &PostSendAck {
            result: 0,
            items: cleared,
            remain_gold: ch.gold,
            ..Default::default()
        },
        corr,
    );
}

/// `2225 PostGetAppendItemReq` -> `2226`: all attachments and AR at once (or `INVEN_FULL`).
pub fn handle_post_get_append_item(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &PostGetAppendItemAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let mail_uid = PostGetAppendItemReq::from_bytes(body).map_or(0, |r| r.mail_uid);
    let cells = free_cells(&ch);
    let Ok(Some((gold, items))) = state.db.claim_mail_append(mail_uid, ch.id, cells.len()) else {
        sess.reply(
            &PostGetAppendItemAck {
                result: results::INVEN_FULL,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    if gold > 0 {
        add_gold(&mut ch, gold);
    }
    let mut new_items = Vec::new();
    for (mut it, (container, slot)) in items.into_iter().zip(cells) {
        it.uid = ch.alloc_item_uid();
        it.container = container;
        it.slot = slot;
        new_items.push(it.to_wire(&state.game_data, ch.id));
        ch.items.push(it);
    }
    let _ = state.db.save_character(&ch);
    sess.reply(
        &PostGetAppendItemAck {
            result: 0,
            mail_uid,
            gold,
            items: new_items,
        },
        corr,
    );
}

/// `2248 PostGetAppendArReq` -> `2249` (mail and balance updated in one transaction).
pub fn handle_post_get_append_ar(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &PostGetAppendArAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let mail_uid = PostGetAppendArReq::from_bytes(body).map_or(0, |r| r.mail_uid);
    match state.db.claim_mail_gold(mail_uid, &mut ch) {
        Ok(Some(_)) => sess.reply(
            &PostGetAppendArAck {
                result: 0,
                mail_uid,
                current_ar: ch.gold,
            },
            corr,
        ),
        _ => sess.reply(
            &PostGetAppendArAck {
                result: results::INVALID_STATE,
                ..Default::default()
            },
            corr,
        ),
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
        PostListReq::OPCODE => handle_post_list(state, sess, corr, body),
        PostSendReq::OPCODE => handle_post_send(state, sess, corr, body),
        PostReadReq::OPCODE => {
            let mail_uid = PostReadReq::from_bytes(body).map_or(0, |r| r.mail_uid);
            let _ = state.db.read_mail(mail_uid);
            sess.reply(
                &PostReadAck {
                    result: 0,
                    mail_uid,
                },
                corr,
            );
        }
        PostGetAppendItemReq::OPCODE => handle_post_get_append_item(state, sess, corr, body),
        PostReturnReq::OPCODE => {
            let mail_id = PostReturnReq::from_bytes(body).map_or(0, |r| r.mail_id);
            let ok = state
                .db
                .return_mail(mail_id, sess.char_id.unwrap_or(0))
                .unwrap_or(false);
            sess.reply(
                &PostReturnAck {
                    result: if ok { 0 } else { results::INVALID_STATE },
                    mail_uids: if ok { vec![mail_id] } else { Vec::new() },
                },
                corr,
            );
        }
        PostDeleteReq::OPCODE => {
            let mail_uids = PostDeleteReq::from_bytes(body)
                .map(|r| r.mail_uids)
                .unwrap_or_default();
            let _ = state.db.delete_mail(&mail_uids);
            sess.reply(
                &PostDeleteAck {
                    result: 0,
                    mail_uids,
                },
                corr,
            );
        }
        PostGetAppendArReq::OPCODE => handle_post_get_append_ar(state, sess, corr, body),
        PostSaveReq::OPCODE => {
            let mail_uid = PostSaveReq::from_bytes(body).map_or(0, |r| r.mail_uid);
            let _ = state.db.save_mail(mail_uid);
            sess.reply(
                &PostSaveAck {
                    result: 0,
                    mail_uid,
                },
                corr,
            );
        }
        _ => return false,
    }
    true
}
