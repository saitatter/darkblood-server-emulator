// SPDX-License-Identifier: AGPL-3.0-only
use super::*;
use darkblood_protocol::messages::guild::GuildUpdateSiegeInfoNot;

pub(super) fn info(guild: &GuildRecord) -> GuildUpdateSiegeInfoNot {
    let mut teams: BTreeMap<i16, SiegeTeamMembers> = BTreeMap::new();
    for (&id, &idx) in &guild.siege_teams {
        teams.entry(idx).or_default().member_uids.push(id);
    }
    GuildUpdateSiegeInfoNot {
        guild_uid: guild.id,
        siege_officer_uid: guild.siege_officer.unwrap_or(0),
        team_char_list: teams,
    }
}

fn actor(state: &ServerState, sess: &GameSession) -> Option<(GuildRecord, i64)> {
    let ch = current(state, sess)?;
    let g = guild_of(state, &ch)?;
    g.members.contains_key(&ch.id).then_some((g, ch.id))
}

pub(super) fn officer(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let mut ack = GuildSiegeChangeOfficerAck {
        result: results::INVALID_STATE as _,
        ..Default::default()
    };
    if let (Ok(r), Some((mut g, id))) = (
        GuildSiegeChangeOfficerReq::from_bytes(body),
        actor(state, sess),
    ) && id == g.master_id
        && g.members.contains_key(&r.change_char_uid)
    {
        g.siege_officer = Some(r.change_char_uid);
        if state.db.save_guild(&g).is_ok() {
            ack.result = 0;
            ack.change_char_uid = r.change_char_uid;
            sess.reply(&ack, corr);
            send_to_members(state, &g, &info(&g), None);
            return;
        }
    }
    sess.reply(&ack, corr);
}

pub(super) fn teams(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let mut ack = GuildPersonSiegeTeamIdxModifyAck {
        result: results::INVALID_STATE as _,
        ..Default::default()
    };
    if let (Ok(r), Some((mut g, id))) = (
        GuildPersonSiegeTeamIdxModifyReq::from_bytes(body),
        actor(state, sess),
    ) && (id == g.master_id || g.siege_officer == Some(id))
        && r.team_changes.keys().all(|uid| g.members.contains_key(uid))
    {
        for (uid, idx) in r.team_changes {
            if idx < 0 {
                g.siege_teams.remove(&uid);
            } else {
                g.siege_teams.insert(uid, idx);
            }
        }
        if state.db.save_guild(&g).is_ok() {
            let notice = info(&g);
            ack.result = 0;
            ack.team_char_list = notice.team_char_list.clone();
            sess.reply(&ack, corr);
            send_to_members(state, &g, &notice, None);
            return;
        }
    }
    sess.reply(&ack, corr);
}
