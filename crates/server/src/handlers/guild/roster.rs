// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

pub(super) fn roster(state: &ServerState, guild: &GuildRecord) -> Vec<GuildMember> {
    guild
        .members
        .iter()
        .filter_map(|(&cid, rec)| {
            let ch = load(state, cid)?;
            let square = state.online_player(cid).map(|p| p.square_id);
            Some(g::roster_entry(&ch, rec, square))
        })
        .collect()
}

pub(super) fn send_to_members<M: darkblood_protocol::Message>(
    state: &ServerState,
    guild: &GuildRecord,
    msg: &M,
    exclude: Option<i64>,
) {
    for &cid in guild.members.keys() {
        if Some(cid) != exclude {
            state.send_msg_to(cid, msg);
        }
    }
}

pub(super) fn send_history(
    state: &ServerState,
    guild: &GuildRecord,
    entries: Vec<darkblood_protocol::messages::guild::GuildHistoryEntry>,
    exclude: Option<i64>,
) {
    send_to_members(
        state,
        guild,
        &darkblood_protocol::messages::guild::GuildHistoryNot {
            full_history: false,
            entries,
        },
        exclude,
    );
}

/// `5096` with the new guild name to the players on the member's town layer.
pub(super) fn refresh_peer_view(state: &ServerState, char_id: i64) {
    let Some(p) = state.online_player(char_id).filter(|p| !p.loading) else {
        return;
    };
    if let Some(ch) = load(state, char_id) {
        state.broadcast_square_msg(
            p.square_id,
            Some(p.layer_id),
            &update_char_info_not(state, &ch, p.layer_id),
            Some(char_id),
        );
    }
}

fn master_name(state: &ServerState, guild: &GuildRecord) -> String {
    load(state, guild.master_id)
        .map(|c| c.name)
        .unwrap_or_default()
}

/// The departing member's offline roster entry to the other members.
pub fn send_guild_departure(state: &ServerState, char_id: i64) {
    let Some(ch) = load(state, char_id) else {
        return;
    };
    let Some(guild) = guild_of(state, &ch) else {
        return;
    };
    let Some(rec) = guild.members.get(&char_id) else {
        return;
    };
    let entry = g::roster_entry(&ch, rec, None);
    send_to_members(
        state,
        &guild,
        &GuildPersonListNot {
            members: vec![entry],
        },
        Some(char_id),
    );
}

/// Guild information, roster and history after a town load (`5124`), and the online entry to
/// the other members. A guild deleted (or a member removed) while offline is cleared.
pub fn send_guild_state(state: &ServerState, sess: &GameSession) {
    let Some(mut ch) = current(state, sess) else {
        return;
    };
    if !g::in_guild(&ch) {
        return;
    }
    let Some(guild) = guild_of(state, &ch).filter(|gd| gd.members.contains_key(&ch.id)) else {
        g::remove_member(None, &mut ch);
        let _ = state.db.save_character(&ch);
        return;
    };
    sess.send(&GuildInfoNot {
        guild: g::guild_info(&guild),
    });
    sess.send(&siege::info(&guild));
    let list = roster(state, &guild);
    sess.send(&GuildPersonListNot {
        members: list.clone(),
    });
    sess.send(&g::full_history(&guild, &master_name(state, &guild)));
    let mine: Vec<GuildMember> = list.into_iter().filter(|e| e.char_uid == ch.id).collect();
    if !mine.is_empty() {
        send_to_members(
            state,
            &guild,
            &GuildPersonListNot { members: mine },
            Some(ch.id),
        );
    }
}

/// `2155 GuildPersonJoinReq` -> `2156`.
pub(super) fn handle_join(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let gid = GuildPersonJoinReq::from_bytes(body).map_or(0, |r| r.guild_uid);
    let ch = current(state, sess);
    let guild = (gid > 0)
        .then(|| state.db.get_guild(gid).ok().flatten())
        .flatten();
    let (mut ch, mut guild) = match (ch, guild) {
        (None, _) => {
            return sess.reply(
                &GuildPersonJoinAck {
                    result: results::NO_EXIST_CHAR,
                },
                corr,
            );
        }
        (Some(c), _) if g::in_guild(&c) => {
            return sess.reply(
                &GuildPersonJoinAck {
                    result: results::GUILD_MEMBER_IN_GUILD,
                },
                corr,
            );
        }
        (Some(_), None) => {
            return sess.reply(
                &GuildPersonJoinAck {
                    result: results::INVALID_STATE,
                },
                corr,
            );
        }
        (Some(c), Some(gd)) => (c, gd),
    };
    g::add_member(&mut guild, &mut ch, GRADE_MEMBER);
    let entry = g::append_history(&mut guild, g::HISTORY_JOIN, &ch.name.clone(), 0, 0, None);
    let _ = state.db.save_characters_with_guild(&[&ch], &guild);
    sess.reply(&GuildPersonJoinAck { result: 0 }, corr);
    send_guild_state(state, sess);
    send_history(state, &guild, vec![entry], Some(ch.id));
    refresh_peer_view(state, ch.id);
}

/// `2160 GuildInviteReq` -> `2161` + `GuildInviteNot` to the online target.
pub(super) fn handle_invite(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let name = GuildInviteReq::from_bytes(body)
        .map(|r| r.char_name.trim_matches(char::from(0)).trim().to_owned())
        .unwrap_or_default();
    let ch = current(state, sess);
    let guild = ch.as_ref().and_then(|c| guild_of(state, c));
    let target = state.find_player_by_name(&name);
    let target_ch = target.as_ref().and_then(|t| load(state, t.char_id));
    let result = match (&guild, &target_ch) {
        (None, _) => results::INVALID_STATE,
        (_, None) => results::NO_EXIST_CHAR,
        (_, Some(t)) if g::in_guild(t) => results::GUILD_MEMBER_IN_GUILD,
        _ => 0,
    };
    if result != 0 {
        sess.reply(&GuildInviteAck { result }, corr);
        return;
    }
    let (guild, t, ch) = (
        guild.expect("checked"),
        target_ch.expect("checked"),
        ch.expect("has guild"),
    );
    state.send_msg_to(
        t.id,
        &GuildInviteNot {
            recv_char_nick: t.name.clone(),
            guild_uid: guild.id,
            guild_name: guild.name.clone(),
            invite_name: ch.name.clone(),
            master_name: master_name(state, &guild),
            guild_lv: guild.level as i16,
            member_count: guild.members.len() as i16,
        },
    );
    sess.reply(&GuildInviteAck { result: 0 }, corr);
}

/// `2162 GuildPersonLeaveReq` -> `2163` (the master cannot leave).
pub(super) fn handle_leave(state: &ServerState, sess: &GameSession, corr: u64) {
    let Some(mut ch) = current(state, sess) else {
        return sess.reply(
            &GuildPersonLeaveAck {
                result: results::INVALID_STATE,
            },
            corr,
        );
    };
    let Some(mut guild) = guild_of(state, &ch) else {
        return sess.reply(
            &GuildPersonLeaveAck {
                result: results::INVALID_STATE,
            },
            corr,
        );
    };
    if guild.master_id == ch.id {
        return sess.reply(
            &GuildPersonLeaveAck {
                result: results::GUILD_MASTER_LOCKED,
            },
            corr,
        );
    }
    g::remove_member(Some(&mut guild), &mut ch);
    let entry = g::append_history(&mut guild, g::HISTORY_LEAVE, &ch.name.clone(), 0, 0, None);
    let _ = state.db.save_characters_with_guild(&[&ch], &guild);
    sess.reply(&GuildPersonLeaveAck { result: 0 }, corr);
    send_to_members(
        state,
        &guild,
        &GuildPersonListNot {
            members: vec![g::removed_entry(ch.id)],
        },
        None,
    );
    send_history(state, &guild, vec![entry], None);
    refresh_peer_view(state, ch.id);
}

/// `2175 GuildPersonExpulsionReq` (master) -> `2176`; expelled members get `2177`-style notices.
pub(super) fn handle_expulsion(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let uids = GuildPersonExpulsionReq::from_bytes(body)
        .map(|r| r.member_uids)
        .unwrap_or_default();
    let ch = current(state, sess);
    let Some(mut guild) = ch
        .as_ref()
        .and_then(|c| guild_of(state, c))
        .filter(|gd| Some(gd.master_id) == sess.char_id)
    else {
        return sess.reply(
            &GuildPersonExpulsionAck {
                result: results::INVALID_STATE,
            },
            corr,
        );
    };
    let mut removed = Vec::new();
    let mut changed = Vec::new();
    let mut history = Vec::new();
    for uid in &uids {
        let cid = char_id_from_uid(*uid);
        if cid == guild.master_id || !guild.members.contains_key(&cid) {
            continue;
        }
        guild.members.remove(&cid);
        removed.push(g::removed_entry(cid));
        if let Some(mut m) = load(state, cid) {
            g::remove_member(None, &mut m);
            history.push(g::append_history(
                &mut guild,
                g::HISTORY_EXPULSION,
                &m.name.clone(),
                0,
                0,
                None,
            ));
            changed.push(m);
        }
    }
    let refs: Vec<&CharacterRecord> = changed.iter().collect();
    let _ = state.db.save_characters_with_guild(&refs, &guild);
    for m in &changed {
        if state.send_msg_to(m.id, &GuildPersonExpulsionCompleteNot::default()) {
            refresh_peer_view(state, m.id);
        }
    }
    if !removed.is_empty() {
        send_to_members(
            state,
            &guild,
            &GuildPersonListNot { members: removed },
            None,
        );
    }
    if !history.is_empty() {
        send_history(state, &guild, history, None);
    }
    sess.reply(&GuildPersonExpulsionAck { result: 0 }, corr);
}
