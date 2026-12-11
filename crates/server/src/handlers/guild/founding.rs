// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// The client's party (the room, merged with the party manager's party): `(leader, members)`.
fn town_party(state: &ServerState, sess: &GameSession) -> Option<(i64, Vec<i64>)> {
    let char_id = sess.char_id?;
    let mut leader = 0;
    let mut ids = std::collections::BTreeSet::new();
    if let Some(room) = crate::handlers::dungeon::session_room(state, sess).filter(|r| !r.is_solo())
    {
        leader = room.host;
        ids.extend(room.members.iter().copied());
    }
    let pm = state.parties.lock();
    if let Some(p) = pm.get_player_party(if leader != 0 { leader } else { char_id })
        && (leader == 0 || p.leader_id == leader)
    {
        leader = p.leader_id;
        ids.extend(p.member_ids());
    }
    if leader == 0 {
        return None;
    }
    ids.insert(leader);
    Some((leader, ids.into_iter().collect()))
}

/// Found a guild: the master pays `cost`, every founder joins, everyone gets the state.
fn found_guild(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    name: &str,
    mut master: CharacterRecord,
    mut others: Vec<CharacterRecord>,
    cost: i64,
) -> i32 {
    let Ok(Some(mut guild)) = state.db.create_guild(g::new_guild_record(name, &master)) else {
        return results::GUILD_NAME_IN_USE;
    };
    if cost > 0 {
        crate::game::inventory::spend_gold(&mut master, cost);
    }
    g::add_member(&mut guild, &mut master, GRADE_MASTER);
    let created = guild.created;
    g::append_history(
        &mut guild,
        g::HISTORY_FOUND,
        &master.name,
        0,
        0,
        Some(created),
    );
    for o in &mut others {
        g::add_member(&mut guild, o, GRADE_MEMBER);
        g::append_history(&mut guild, g::HISTORY_JOIN, &o.name.clone(), 0, 0, None);
    }
    let mut all: Vec<&CharacterRecord> = vec![&master];
    all.extend(others.iter());
    let _ = state.db.save_characters_with_guild(&all, &guild);
    sess.reply(
        &GuildCreateAck {
            result: 0,
            guild_uid: guild.id,
            guild_name: name.to_owned(),
            remain_gold: master.gold,
        },
        corr,
    );
    let done = GuildCreateCompleteNot {
        new_guild_uid: guild.id,
        guild_name: name.to_owned(),
    };
    for o in &others {
        state.send_msg_to(o.id, &done);
    }
    send_to_members(
        state,
        &guild,
        &GuildInfoNot {
            guild: g::guild_info(&guild),
        },
        None,
    );
    send_to_members(
        state,
        &guild,
        &GuildPersonListNot {
            members: roster(state, &guild),
        },
        None,
    );
    send_to_members(state, &guild, &g::full_history(&guild, &master.name), None);
    for &cid in guild.members.keys() {
        refresh_peer_view(state, cid);
    }
    0
}

/// `5121 GuildCreateProposalReq` (founding window): refusals answer `5122`, success `2151`/`5123`.
pub(super) fn handle_create_proposal(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
    let name = GuildCreateProposalReq::from_bytes(body)
        .map(|r| r.guild_name.trim().to_owned())
        .unwrap_or_default();
    let result = (|| {
        let ch = current(state, sess).ok_or(results::NO_EXIST_CHAR)?;
        let (leader, ids) = town_party(state, sess).ok_or(results::INVALID_STATE)?;
        if leader != ch.id || ids.len() < g::FOUND_PARTY_SIZE {
            return Err(results::INVALID_STATE);
        }
        let mut others = Vec::new();
        for cid in ids.into_iter().filter(|&c| c != ch.id) {
            if state.online_player(cid).is_none() {
                return Err(results::NO_EXIST_CHAR);
            }
            others.push(load(state, cid).ok_or(results::NO_EXIST_CHAR)?);
        }
        let taken = state.db.guild_name_taken(&name).unwrap_or(false);
        match g::found_refusal(&ch, &others, &name, taken) {
            0 => Ok((ch, others)),
            code => Err(code),
        }
    })();
    let code = match result {
        Ok((ch, others)) => found_guild(state, sess, corr, &name, ch, others, g::FOUND_COST),
        Err(code) => code,
    };
    if code != 0 {
        sess.reply(&GuildCreateProposalAck { result: code }, corr);
    }
}

/// `2150 GuildCreateReq` (not used by the founding window): a solo, free founding.
pub(super) fn handle_create(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let name = GuildCreateReq::from_bytes(body)
        .map(|r| r.guild_name.trim_matches(char::from(0)).trim().to_owned())
        .unwrap_or_default();
    let code = match current(state, sess) {
        None => results::NO_EXIST_CHAR,
        Some(_) if name.is_empty() || name.chars().count() > g::NAME_MAX_LEN => {
            results::NICK_INVALID
        }
        Some(ch) if g::in_guild(&ch) => results::GUILD_ALREADY_IN_GUILD,
        Some(ch) => found_guild(state, sess, corr, &name, ch, Vec::new(), 0),
    };
    if code != 0 {
        sess.reply(
            &GuildCreateAck {
                result: code,
                ..Default::default()
            },
            corr,
        );
    }
}
