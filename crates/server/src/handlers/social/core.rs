// SPDX-License-Identifier: AGPL-3.0-only
//! Social: friends (`2132`, `2139`/`2140`), mail (`2219`/`2220`, `2221`/`2222`), inspect (`6011`/`6012`), party (`5050`..`5055`), and chat (`5025`).

use std::collections::BTreeMap;
use std::sync::Arc;

use darkblood_database::{FriendRecord, MailRecord};
use darkblood_protocol::messages::mail::{
    PostDeleteAck, PostDeleteReq, PostEntry, PostListAck, PostReadAck, PostReadReq, PostReturnAck,
    PostReturnReq, PostSendAck, PostSendReq,
};
use darkblood_protocol::messages::party::{PartyAcceptInviteAck, PartyAcceptInviteReq};
use darkblood_protocol::messages::social::{
    FriendEntry, FriendListAck, FriendListAddAck, FriendListAddReq, RequestCharInfoAck,
    RequestCharInfoReq,
};
use darkblood_protocol::messages::system::{
    AchieveCompleteNot, AchieveCompletion, AchieveDivUpdateReq, AchieveEntry, PlayOptionUpdateReq,
};

use crate::handlers::build_world_details;
use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_FRIEND_LIST_REQ: u32 = 2131;

/// `2131` Friend list -> `2132 FriendListAck`.
pub fn handle_friend_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let mut friends = BTreeMap::new();
    if let Ok(Some(ch)) = state.db.get_character(char_id) {
        let online = state.online.read();
        for f in &ch.friends {
            let loc = if online.contains_key(&f.uid) { 1 } else { -1 };
            friends.insert(
                f.uid,
                FriendEntry {
                    uid: f.uid,
                    name: f.name.clone(),
                    location: loc,
                    memo: f.memo.clone(),
                    ..Default::default()
                },
            );
        }
    }
    let ack = FriendListAck { result: 0, friends };
    sess.handle
        .send_event(FriendListAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2139 FriendListAddReq` -> `2140 FriendListAddAck`.
pub fn handle_friend_add(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, FriendListAddReq::from_bytes(body)) else {
        return;
    };
    let Some(target) = state
        .db
        .find_character_by_name(&req.char_name)
        .ok()
        .flatten()
    else {
        let ack = FriendListAddAck {
            result: 0xce, // not found
            ..Default::default()
        };
        sess.handle
            .send_event(FriendListAddAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && !ch.friends.iter().any(|f| f.uid == target.id)
    {
        ch.friends.push(FriendRecord {
            uid: target.id,
            name: target.name.clone(),
            memo: String::new(),
        });
        let _ = state.db.save_character(&ch);
    }

    let loc = if state.online.read().contains_key(&target.id) {
        1
    } else {
        -1
    };
    let ack = FriendListAddAck {
        result: 0,
        friend: FriendEntry {
            uid: target.id,
            name: target.name,
            char_class: target.char_class,
            level: target.level as u8,
            location: loc,
            ..Default::default()
        },
    };
    sess.handle
        .send_event(FriendListAddAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2219 PostListReq` -> `2220 PostListAck`.
pub fn handle_post_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let mut inbox = BTreeMap::new();
    let mut unread = 0u32;
    if let Ok(Some(ch)) = state.db.get_character(char_id) {
        for m in &ch.inbox {
            if !m.read {
                unread += 1;
            }
            inbox.insert(
                m.uid,
                PostEntry {
                    uid: m.uid,
                    is_read: m.read,
                    has_item: !m.items.is_empty() || m.gold > 0,
                    can_return: m.can_return,
                    ..Default::default()
                },
            );
        }
    }
    let ack = PostListAck {
        result: 0,
        inbox,
        unread_count: unread,
        ..Default::default()
    };
    sess.handle
        .send_event(PostListAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2221 PostSendReq` -> `2222 PostSendAck` (atomic sender/recipient update).
pub fn handle_post_send(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, PostSendReq::from_bytes(body)) else {
        return;
    };
    let Some(mut sender) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(mut recipient) = state
        .db
        .find_character_by_name(&req.recipient)
        .ok()
        .flatten()
    else {
        let ack = PostSendAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(PostSendAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    if req.gold < 0 || sender.gold < req.gold {
        let ack = PostSendAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(PostSendAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }

    sender.gold -= req.gold;
    let mail_uid = state.alloc_uid();
    recipient.inbox.push(MailRecord {
        uid: mail_uid,
        sender: sender.name.clone(),
        title: req.title.clone(),
        body: String::new(),
        gold: req.gold,
        items: Vec::new(),
        read: false,
        can_return: true,
        sent_at: 0,
    });
    let _ = state.db.save_characters_atomic(&[&sender, &recipient]);

    let ack = PostSendAck {
        result: 0,
        remain_gold: sender.gold,
        ..Default::default()
    };
    sess.handle
        .send_event(PostSendAck::OPCODE, &ack.to_bytes(), corr);
}

/// `6011 RequestCharInfoReq` -> `6012 RequestCharInfoAck`.
pub fn handle_char_info(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let Ok(req) = RequestCharInfoReq::from_bytes(body) else {
        return;
    };
    let Some(target) = state.db.get_character(req.char_uid).ok().flatten() else {
        let ack = RequestCharInfoAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(RequestCharInfoAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let ack = RequestCharInfoAck {
        result: 0,
        is_other: req.is_other,
        character: build_world_details(state, &target),
        items: target.items.iter().map(|i| i.to_wire(target.id)).collect(),
        ..Default::default()
    };
    sess.handle
        .send_event(RequestCharInfoAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5054 PartyAcceptInviteReq` -> `5055 PartyAcceptInviteAck`.
pub fn handle_party_accept(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, PartyAcceptInviteReq::from_bytes(body)) else {
        return;
    };
    let mut parties = state.parties.lock();
    let mut joined = false;
    if let Some(party) = parties.values_mut().find(|p| p.host_id == req.host_uid)
        && party.pending_invites.remove(&char_id)
    {
        if !party.members.contains(&char_id) {
            party.members.push(char_id);
        }
        state.char_party.lock().insert(char_id, party.id);
        joined = true;
    }
    let ack = PartyAcceptInviteAck {
        result: if joined { 0 } else { 7 },
    };
    sess.handle
        .send_event(PartyAcceptInviteAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5040 ChatReq` -> `5041 ChatAck` (also supports `/gm <cmd>` when `gm_mode` is enabled).
pub fn handle_chat(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::social::{ChatAck, ChatReq};

    let Ok(req) = ChatReq::from_bytes(body) else {
        return;
    };
    let msg = req.message.trim().to_owned();
    let ch = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten());
    let char_name = ch
        .as_ref()
        .map(|c| c.name.clone())
        .unwrap_or_else(|| "Player".to_owned());

    if let Some(cmd) = msg.strip_prefix("/gm ")
        && state.options.read().gm_mode
    {
        let _ = crate::handlers::gm::execute_gm_command(state, &char_name, cmd);
        return;
    }

    let (link_char_uid, linked_item_uid, item_info_id) = if let Some(ref c) = ch
        && req.linked_item_uid != -1
        && c.items.iter().any(|i| i.uid == req.linked_item_uid)
    {
        (
            c.id,
            req.linked_item_uid,
            (req.linked_item_uid & 0x7fff_ffff) as i32,
        )
    } else {
        (-1, -1, -1)
    };

    let ack = ChatAck {
        result: 0,
        channel: req.channel,
        target: req.target.clone(),
        sender: char_name,
        message: msg.clone(),
        paint: req.paint,
        link_char_uid,
        linked_item_uid,
        item_info_id,
        ..Default::default()
    };
    let ack_bytes = ack.to_bytes();
    sess.handle.send_event(ChatAck::OPCODE, &ack_bytes, corr);
    if msg.is_empty() {
        return;
    }

    let Some(my_id) = sess.char_id else {
        return;
    };
    if req.channel == 2 {
        // Whisper to named online player
        let target_id = state
            .online
            .read()
            .values()
            .find(|p| p.name.eq_ignore_ascii_case(&req.target) && p.char_id != my_id)
            .map(|p| p.char_id);
        if let Some(tid) = target_id {
            state.send_to_char(tid, ChatAck::OPCODE, &ack_bytes);
        }
        return;
    }

    let room_members = state
        .char_room
        .lock()
        .get(&my_id)
        .copied()
        .and_then(|rid| state.dungeon_rooms.lock().get(&rid).cloned())
        .filter(|r| r.name != "_singleplay");

    if req.channel != 1 || room_members.as_ref().is_some_and(|r| r.state != 0) {
        if let Some(room) = room_members {
            for member_id in room.members {
                if member_id != my_id {
                    state.send_to_char(member_id, ChatAck::OPCODE, &ack_bytes);
                }
            }
        } else if let Some(pid) = state.char_party.lock().get(&my_id).copied()
            && let Some(party) = state.parties.lock().get(&pid)
        {
            for &member_id in &party.members {
                if member_id != my_id {
                    state.send_to_char(member_id, ChatAck::OPCODE, &ack_bytes);
                }
            }
        }
        return;
    }

    // Channel 1: normal town/square chat
    let recipients: Vec<i64> = {
        let online = state.online.read();
        let my_sq = online
            .get(&my_id)
            .map(|p| p.channel_id)
            .unwrap_or(sess.channel_id);
        online
            .values()
            .filter(|p| p.char_id != my_id && p.channel_id == my_sq)
            .map(|p| p.char_id)
            .collect()
    };
    for rid in recipients {
        state.send_to_char(rid, ChatAck::OPCODE, &ack_bytes);
    }
}

/// `2223 PostReadReq` -> `2224 PostReadAck`.
pub fn handle_post_read(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, PostReadReq::from_bytes(body)) else {
        return;
    };
    let mut found = false;
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(m) = ch.inbox.iter_mut().find(|m| m.uid == req.mail_uid)
    {
        m.read = true;
        found = true;
        let _ = state.db.save_character(&ch);
    }
    let ack = PostReadAck {
        result: if found { 0 } else { 1 },
        mail_uid: req.mail_uid,
    };
    sess.handle
        .send_event(PostReadAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2234 PostReturnReq` -> `2235 PostReturnAck` (honors `can_return`, atomic).
pub fn handle_post_return(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, PostReturnReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let Some(idx) = ch.inbox.iter().position(|m| m.uid == req.mail_id) else {
        let ack = PostReturnAck {
            result: 1,
            mail_uids: Vec::new(),
        };
        sess.handle
            .send_event(PostReturnAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    if !ch.inbox[idx].can_return {
        let ack = PostReturnAck {
            result: 1,
            mail_uids: Vec::new(),
        };
        sess.handle
            .send_event(PostReturnAck::OPCODE, &ack.to_bytes(), corr);
        return;
    }
    let mut mail = ch.inbox.remove(idx);
    mail.can_return = false;
    mail.read = false;
    if let Ok(Some(mut orig_sender)) = state.db.find_character_by_name(&mail.sender) {
        mail.sender = ch.name.clone();
        orig_sender.inbox.push(mail);
        let _ = state.db.save_characters_atomic(&[&ch, &orig_sender]);
    } else {
        let _ = state.db.save_character(&ch);
    }
    let ack = PostReturnAck {
        result: 0,
        mail_uids: vec![req.mail_id],
    };
    sess.handle
        .send_event(PostReturnAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2236 PostDeleteReq` -> `2237 PostDeleteAck`.
pub fn handle_post_delete(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, PostDeleteReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        ch.inbox.retain(|m| !req.mail_uids.contains(&m.uid));
        let _ = state.db.save_character(&ch);
    }
    let ack = PostDeleteAck {
        result: 0,
        mail_uids: req.mail_uids,
    };
    sess.handle
        .send_event(PostDeleteAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2446 AchieveDivUpdateReq` -> `2330 AchieveCompleteNot`.
pub fn handle_achieve_div_update(state: &Arc<ServerState>, sess: &mut GameSession, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, AchieveDivUpdateReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    for (&div, &delta) in &req.amounts {
        *ch.achievements.entry(div as i32).or_insert(0) += delta;
    }
    let mut newly_completed = Vec::new();
    for def in &state.game_data.character.achievements {
        if ch.completed_achievements.contains(&def.achieve_hash) {
            continue;
        }
        let val = ch.achievements.get(&def.division).copied().unwrap_or(0);
        if val >= def.goal && def.goal > 0 {
            ch.completed_achievements.push(def.achieve_hash);
            newly_completed.push(def.achieve_hash);
        }
    }
    let _ = state.db.save_character(&ch);
    if !newly_completed.is_empty() {
        let not = AchieveCompleteNot {
            entries: newly_completed
                .iter()
                .map(|&id| AchieveEntry {
                    achieve_hash: id,
                    ..Default::default()
                })
                .collect(),
            completions: newly_completed
                .iter()
                .map(|&id| AchieveCompletion { achieve_hash: id })
                .collect(),
        };
        sess.handle
            .send_event(AchieveCompleteNot::OPCODE, &not.to_bytes(), 0);
    }
}

/// `2216 PlayOptionUpdateReq` — persist client play options.
pub fn handle_play_option_update(state: &Arc<ServerState>, sess: &mut GameSession, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, PlayOptionUpdateReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        ch.play_options = req.raw;
        let _ = state.db.save_character(&ch);
    }
}

/// `5049 PartyInviteReq` -> `5050 PartyInviteAck` + `5051 PartyInviteNot` to target.
pub fn handle_party_invite(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::party::{PartyInviteAck, PartyInviteNot, PartyInviteReq};
    use darkblood_protocol::proudnet::square_uid;
    use std::collections::HashSet;

    let (Some(char_id), Ok(req)) = (sess.char_id, PartyInviteReq::from_bytes(body)) else {
        return;
    };
    let Some(inviter) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let pid = {
        let mut cp = state.char_party.lock();
        if let Some(&existing) = cp.get(&char_id) {
            if let Some(p) = state.parties.lock().get_mut(&existing) {
                p.pending_invites.insert(req.target_uid);
            }
            existing
        } else {
            let pid = state.alloc_uid();
            let mut pending = HashSet::new();
            pending.insert(req.target_uid);
            state.parties.lock().insert(
                pid,
                crate::state::Party {
                    id: pid,
                    host_id: char_id,
                    members: vec![char_id],
                    looting_mode: 0,
                    pending_invites: pending,
                },
            );
            cp.insert(char_id, pid);
            pid
        }
    };
    let _ = pid;
    let ack = PartyInviteAck { result: 0 };
    sess.handle
        .send_event(PartyInviteAck::OPCODE, &ack.to_bytes(), corr);
    let not = PartyInviteNot {
        inviter_square_uid: square_uid(1) as i64,
        inviter_uid: char_id,
        inviter_name: inviter.name,
        inviter_class: inviter.char_class,
        ..Default::default()
    };
    state.send_to_char(req.target_uid, PartyInviteNot::OPCODE, &not.to_bytes());
}

/// `InviteUseNickReq` -> look up target by nick, send `PartyInviteAck` + `PartyInviteNot`.
pub fn handle_invite_use_nick(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::party::{InviteUseNickReq, PartyInviteAck, PartyInviteReq};
    let Ok(req) = InviteUseNickReq::from_bytes(body) else {
        return;
    };
    let target_uid = state
        .db
        .find_character_by_name(&req.name)
        .ok()
        .flatten()
        .map(|c| c.id);
    let Some(target_uid) = target_uid else {
        let ack = PartyInviteAck { result: 1 };
        sess.handle
            .send_event(PartyInviteAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let forward = PartyInviteReq {
        target_uid,
        is_invite: true,
        ..Default::default()
    };
    handle_party_invite(state, sess, corr, &forward.to_bytes());
}

/// `FriendBlockListAddReq` -> persist blocked player, reply `FriendBlockListAddAck`.
pub fn handle_friend_block_add(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_database::FriendRecord;
    use darkblood_protocol::messages::social::{
        FriendBlockEntry, FriendBlockListAddAck, FriendBlockListAddReq,
    };
    let (Some(char_id), Ok(req)) = (sess.char_id, FriendBlockListAddReq::from_bytes(body)) else {
        return;
    };
    let Some(target) = state
        .db
        .find_character_by_name(&req.char_name)
        .ok()
        .flatten()
    else {
        let ack = FriendBlockListAddAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(FriendBlockListAddAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && !ch.blocked.iter().any(|b| b.uid == target.id)
    {
        ch.blocked.push(FriendRecord {
            uid: target.id,
            name: target.name.clone(),
            memo: String::new(),
        });
        let _ = state.db.save_character(&ch);
    }
    let ack = FriendBlockListAddAck {
        result: 0,
        block: FriendBlockEntry {
            uid: target.id,
            name: target.name,
            ..Default::default()
        },
    };
    sess.handle
        .send_event(FriendBlockListAddAck::OPCODE, &ack.to_bytes(), corr);
}

/// `FriendBlockListDeleteReq` -> remove blocked player, reply `FriendBlockListDeleteAck`.
pub fn handle_friend_block_delete(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::social::{
        FriendBlockListDeleteAck, FriendBlockListDeleteReq,
    };
    let (Some(char_id), Ok(req)) = (sess.char_id, FriendBlockListDeleteReq::from_bytes(body))
    else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        ch.blocked.retain(|b| b.uid != req.char_uid);
        let _ = state.db.save_character(&ch);
    }
    let ack = FriendBlockListDeleteAck {
        result: 0,
        char_uid: req.char_uid,
    };
    sess.handle
        .send_event(FriendBlockListDeleteAck::OPCODE, &ack.to_bytes(), corr);
}

/// `RequestCharInfoByNickReq` -> look up by nick and reply `RequestCharInfoAck`.
pub fn handle_char_info_by_nick(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::social::{RequestCharInfoByNickReq, RequestCharInfoReq};
    let Ok(req) = RequestCharInfoByNickReq::from_bytes(body) else {
        return;
    };
    if let Ok(Some(target)) = state.db.find_character_by_name(&req.target_nick) {
        let forward = RequestCharInfoReq {
            char_uid: target.id,
            ..Default::default()
        };
        handle_char_info(state, sess, corr, &forward.to_bytes());
    }
}
