// SPDX-License-Identifier: AGPL-3.0-only
//! Friends list, block list and online player search.

use std::collections::BTreeMap;

use darkblood_database::{CharacterRecord, FriendRecord};
use darkblood_protocol::messages::dungeon::RoomMemberInfo;
use darkblood_protocol::messages::social::{
    FriendBlockEntry, FriendBlockListAddAck, FriendBlockListAddReq, FriendBlockListDeleteAck,
    FriendBlockListDeleteReq, FriendBlockListRequestAck, FriendBlockListUpdateAck,
    FriendBlockListUpdateReq, FriendEntry, FriendListAck, FriendListAddAck, FriendListAddReq,
    FriendListDeleteAck, FriendListDeleteReq, FriendListUpdateAck, FriendListUpdateReq,
    GetInviteListAck, GetInviteListReq,
};
use darkblood_protocol::proudnet::{SQUARE_UID_MASK, square_uid};
use darkblood_protocol::results;

use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_FRIEND_LIST_REQ: u32 = 2131;
pub const OPCODE_FRIEND_BLOCK_LIST_REQ: u32 = 2569;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

/// Friend row with the friend's live name, level, class and channel.
fn friend_entry(
    state: &ServerState,
    owner: Option<&CharacterRecord>,
    uid: i64,
) -> Option<FriendEntry> {
    let ch = state.db.get_character(uid).ok().flatten()?;
    let memo = owner
        .and_then(|o| o.friends.iter().find(|f| f.uid == uid))
        .map(|f| f.memo.clone())
        .unwrap_or_default();
    let player = state.online_player(uid);
    Some(FriendEntry {
        uid,
        name: ch.name,
        level: ch.level.min(255) as u8,
        char_class: ch.char_class,
        location: player.as_ref().map_or(-1, |p| i64::from(p.square_id)),
        memo,
        is_online: player.is_some(),
    })
}

/// `2131` -> `2132 FriendListAck`; the town has loaded, so peers are shown now.
pub fn handle_friend_list(state: &ServerState, sess: &GameSession, corr: u64) {
    let ch = current(state, sess);
    let friends: BTreeMap<i64, FriendEntry> = ch
        .as_ref()
        .map(|c| {
            c.friends
                .iter()
                .filter_map(|f| friend_entry(state, Some(c), f.uid))
                .map(|e| (e.uid, e))
                .collect()
        })
        .unwrap_or_default();
    sess.reply(&FriendListAck { result: 0, friends }, corr);
    crate::game::world::player_ready(state, sess);
}

/// `2569` -> `2570`: blocked characters with their live class and level.
pub fn handle_friend_block_list(state: &ServerState, sess: &GameSession, corr: u64) {
    let block_list = current(state, sess)
        .map(|c| {
            c.blocked
                .iter()
                .map(|b| {
                    let other = state.db.get_character(b.uid).ok().flatten();
                    (
                        b.uid,
                        FriendEntry {
                            uid: b.uid,
                            name: other.as_ref().map(|o| o.name.clone()).unwrap_or_default(),
                            char_class: other.as_ref().map_or(0, |o| o.char_class),
                            level: other.as_ref().map_or(1, |o| o.level.min(255) as u8),
                            memo: b.memo.clone(),
                            is_online: false,
                            ..Default::default()
                        },
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    sess.reply(
        &FriendBlockListRequestAck {
            result: 0,
            block_list,
        },
        corr,
    );
}

/// `2024 GetInviteListReq` (find user) -> `2025`: other online players matching the search.
/// The page size is not recovered: everything is sent as page 0.
pub fn handle_get_invite_list(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Ok(req) = GetInviteListReq::from_bytes(body) else {
        sess.reply(&GetInviteListAck::default(), corr);
        return;
    };
    let square = (req.square_uid >= 0).then_some((req.square_uid as u64 & SQUARE_UID_MASK) as u32);
    let players: Vec<_> = state.online.read().values().cloned().collect();
    let users = players
        .iter()
        .filter(|p| Some(p.char_id) != sess.char_id)
        .filter_map(|p| {
            state
                .db
                .get_character(p.char_id)
                .ok()
                .flatten()
                .map(|c| (p, c))
        })
        .filter(|(p, c)| {
            let level = i32::from(c.level);
            // job 7 (eCK_Max) = any class
            (req.low_level..=req.high_level).contains(&level)
                && (req.job >= 7 || c.char_class & 0x0f == req.job)
                && square.is_none_or(|s| p.square_id == s)
                && (req.layer_net_id == -1 || p.layer_id == req.layer_net_id as u64)
        })
        .map(|(p, c)| RoomMemberInfo {
            square_uid: square_uid(u64::from(p.square_id)) as i64,
            char_uid: p.char_id,
            name: c.name.clone(),
            char_class: c.char_class,
            stress: c.stress,
            level: c.level.min(255) as u8,
            ..Default::default()
        })
        .collect();
    sess.reply(&GetInviteListAck { result: 0, users }, corr);
}

/// `2139 FriendListAddReq` -> `2140`.
pub fn handle_friend_list_add(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = FriendListAddReq::from_bytes(body).unwrap_or_default();
    let ch = current(state, sess);
    let target = state
        .db
        .find_character_by_name(&req.char_name)
        .ok()
        .flatten();
    let (Some(mut ch), Some(target)) = (ch, target) else {
        sess.reply(
            &FriendListAddAck {
                result: results::ROUTER_NO_CHAR,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    if target.id == ch.id {
        sess.reply(
            &FriendListAddAck {
                result: results::ROUTER_NO_CHAR,
                ..Default::default()
            },
            corr,
        );
        return;
    }
    if !ch.friends.iter().any(|f| f.uid == target.id) {
        ch.friends.push(FriendRecord {
            uid: target.id,
            name: target.name.clone(),
            memo: String::new(),
        });
        let _ = state.db.save_character(&ch);
    }
    let friend = friend_entry(state, Some(&ch), target.id).unwrap_or_default();
    sess.reply(&FriendListAddAck { result: 0, friend }, corr);
}

/// `2135 FriendListDeleteReq` -> `2136`.
pub fn handle_friend_list_delete(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = FriendListDeleteReq::from_bytes(body).unwrap_or_default();
    if let Some(mut ch) = current(state, sess)
        && ch.friends.iter().any(|f| f.uid == req.char_uid)
    {
        ch.friends.retain(|f| f.uid != req.char_uid);
        let _ = state.db.save_character(&ch);
    }
    sess.reply(
        &FriendListDeleteAck {
            result: 0,
            char_uid: req.char_uid,
        },
        corr,
    );
}

/// `2133 FriendListUpdateReq` (memo) -> `2134`.
pub fn handle_friend_list_update(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = FriendListUpdateReq::from_bytes(body).unwrap_or_default();
    if let Some(mut ch) = current(state, sess)
        && let Some(f) = ch.friends.iter_mut().find(|f| f.uid == req.char_uid)
    {
        f.memo = req.comment.clone();
        let _ = state.db.save_character(&ch);
    }
    sess.reply(
        &FriendListUpdateAck {
            result: 0,
            char_uid: req.char_uid,
            comment: req.comment,
        },
        corr,
    );
}

/// `2565 FriendBlockListAddReq` -> `2566`.
pub fn handle_friend_block_list_add(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = FriendBlockListAddReq::from_bytes(body).unwrap_or_default();
    let ch = current(state, sess);
    let target = state
        .db
        .find_character_by_name(&req.char_name)
        .ok()
        .flatten();
    let (Some(mut ch), Some(target)) = (ch, target) else {
        sess.reply(
            &FriendBlockListAddAck {
                result: results::FRIEND_00,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    if target.id == ch.id {
        sess.reply(
            &FriendBlockListAddAck {
                result: results::FRIEND_00,
                ..Default::default()
            },
            corr,
        );
        return;
    }
    if !ch.blocked.iter().any(|b| b.uid == target.id) {
        ch.blocked.push(FriendRecord {
            uid: target.id,
            name: target.name.clone(),
            memo: String::new(),
        });
        let _ = state.db.save_character(&ch);
    }
    let memo = ch
        .blocked
        .iter()
        .find(|b| b.uid == target.id)
        .map(|b| b.memo.clone())
        .unwrap_or_default();
    sess.reply(
        &FriendBlockListAddAck {
            result: 0,
            block: FriendBlockEntry {
                uid: target.id,
                name: target.name,
                char_class: target.char_class,
                level: target.level.min(255) as u8,
                memo,
            },
        },
        corr,
    );
}

/// `2567 FriendBlockListDeleteReq` -> `2568`.
pub fn handle_friend_block_list_delete(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = FriendBlockListDeleteReq::from_bytes(body).unwrap_or_default();
    if let Some(mut ch) = current(state, sess)
        && ch.blocked.iter().any(|b| b.uid == req.char_uid)
    {
        ch.blocked.retain(|b| b.uid != req.char_uid);
        let _ = state.db.save_character(&ch);
    }
    sess.reply(
        &FriendBlockListDeleteAck {
            result: 0,
            char_uid: req.char_uid,
        },
        corr,
    );
}

/// `2571 FriendBlockListUpdateReq` (memo; adds the entry when missing) -> `2572`.
pub fn handle_friend_block_list_update(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = FriendBlockListUpdateReq::from_bytes(body).unwrap_or_default();
    if let Some(mut ch) = current(state, sess) {
        match ch.blocked.iter_mut().find(|b| b.uid == req.char_uid) {
            Some(b) => b.memo = req.memo.clone(),
            None => ch.blocked.push(FriendRecord {
                uid: req.char_uid,
                name: String::new(),
                memo: req.memo.clone(),
            }),
        }
        let _ = state.db.save_character(&ch);
    }
    sess.reply(
        &FriendBlockListUpdateAck {
            result: 0,
            char_uid: req.char_uid,
            memo: req.memo,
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
        OPCODE_FRIEND_LIST_REQ => handle_friend_list(state, sess, corr),
        OPCODE_FRIEND_BLOCK_LIST_REQ => handle_friend_block_list(state, sess, corr),
        GetInviteListReq::OPCODE => handle_get_invite_list(state, sess, corr, body),
        FriendListAddReq::OPCODE => handle_friend_list_add(state, sess, corr, body),
        FriendListDeleteReq::OPCODE => handle_friend_list_delete(state, sess, corr, body),
        FriendListUpdateReq::OPCODE => handle_friend_list_update(state, sess, corr, body),
        FriendBlockListAddReq::OPCODE => handle_friend_block_list_add(state, sess, corr, body),
        FriendBlockListDeleteReq::OPCODE => {
            handle_friend_block_list_delete(state, sess, corr, body)
        }
        FriendBlockListUpdateReq::OPCODE => {
            handle_friend_block_list_update(state, sess, corr, body)
        }
        _ => return false,
    }
    true
}
