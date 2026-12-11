// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// `2164 GuildPersonGradeModifyReq` (master): grade capacity is 1 assistant and
/// `min(7, guild level)` leaders.
pub(super) fn handle_grade_modify(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = GuildPersonGradeModifyReq::from_bytes(body).unwrap_or_default();
    let refuse = |result| GuildPersonGradeModifyAck {
        result,
        ..Default::default()
    };
    let me = sess.char_id.unwrap_or(0);
    let mut ids: Vec<i64> = Vec::new();
    for uid in &req.member_uids {
        let cid = char_id_from_uid(*uid);
        if !ids.contains(&cid) {
            ids.push(cid);
        }
    }
    let grade = req.new_grade as u16;
    let guild = current(state, sess).and_then(|c| guild_of(state, &c));
    let Some(mut guild) = guild.filter(|gd| {
        gd.master_id == me
            && !ids.is_empty()
            && !ids.contains(&me)
            && [GRADE_MEMBER, GRADE_LEADER, GRADE_ASSISTANT].contains(&grade)
    }) else {
        return sess.reply(&refuse(results::INVALID_STATE), corr);
    };
    let members: Vec<CharacterRecord> = ids
        .iter()
        .filter(|c| guild.members.contains_key(c))
        .filter_map(|&c| load(state, c))
        .collect();
    if members.len() != ids.len() {
        return sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
    }
    let limit = if grade == GRADE_ASSISTANT {
        1
    } else {
        usize::from(guild.level.min(7))
    };
    let others = guild
        .members
        .iter()
        .filter(|(c, r)| !ids.contains(c) && r.grade == grade)
        .count();
    if grade != GRADE_MEMBER && ids.len() + others > limit {
        return sess.reply(&refuse(results::INVALID_STATE), corr);
    }
    let mut changed = Vec::new();
    let mut entries = Vec::new();
    for mut m in members {
        let previous = guild.members[&m.id].grade;
        if previous != grade {
            guild.members.get_mut(&m.id).expect("member").grade = grade;
            m.guild_grade = grade;
            entries.push(g::append_history(
                &mut guild,
                g::HISTORY_GRADE,
                &m.name.clone(),
                i64::from(previous),
                i64::from(grade),
                None,
            ));
            changed.push(m);
        }
    }
    let refs: Vec<&CharacterRecord> = changed.iter().collect();
    let _ = state.db.save_characters_with_guild(&refs, &guild);
    sess.reply(
        &GuildPersonGradeModifyAck {
            result: 0,
            member_uid: ids[0],
            new_grade: req.new_grade,
        },
        corr,
    );
    if !changed.is_empty() {
        let list = roster(state, &guild)
            .into_iter()
            .filter(|e| ids.contains(&e.char_uid))
            .collect();
        send_to_members(state, &guild, &GuildPersonListNot { members: list }, None);
        send_history(state, &guild, entries, None);
    }
}

/// `2173 GuildGradeDelegationReq`: the master hands the guild to a member (old master -> member).
pub(super) fn handle_delegation(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let target_id =
        char_id_from_uid(GuildGradeDelegationReq::from_bytes(body).map_or(0, |r| r.target_uid));
    let ch = current(state, sess);
    let guild = ch.as_ref().and_then(|c| guild_of(state, c));
    let (Some(mut ch), Some(mut guild)) = (ch, guild) else {
        return sess.reply(
            &GuildGradeDelegationAck {
                result: results::INVALID_STATE,
            },
            corr,
        );
    };
    if guild.master_id != ch.id || target_id == ch.id || !guild.members.contains_key(&target_id) {
        return sess.reply(
            &GuildGradeDelegationAck {
                result: results::INVALID_STATE,
            },
            corr,
        );
    }
    let Some(mut target) = load(state, target_id) else {
        return sess.reply(
            &GuildGradeDelegationAck {
                result: results::NO_EXIST_CHAR,
            },
            corr,
        );
    };
    let prev = guild.members[&target_id].grade;
    guild.master_id = target_id;
    guild.members.get_mut(&ch.id).expect("master").grade = GRADE_MEMBER;
    ch.guild_grade = GRADE_MEMBER;
    guild.members.get_mut(&target_id).expect("target").grade = GRADE_MASTER;
    target.guild_grade = GRADE_MASTER;
    let entries = vec![
        g::append_history(
            &mut guild,
            g::HISTORY_GRADE,
            &target.name.clone(),
            i64::from(prev),
            i64::from(GRADE_MASTER),
            None,
        ),
        g::append_history(
            &mut guild,
            g::HISTORY_GRADE,
            &ch.name.clone(),
            i64::from(GRADE_MASTER),
            i64::from(GRADE_MEMBER),
            None,
        ),
    ];
    let _ = state.db.save_characters_with_guild(&[&ch, &target], &guild);
    sess.reply(&GuildGradeDelegationAck { result: 0 }, corr);
    send_to_members(
        state,
        &guild,
        &GuildInfoNot {
            guild: g::guild_info(&guild),
        },
        None,
    );
    let list = roster(state, &guild)
        .into_iter()
        .filter(|e| e.char_uid == ch.id || e.char_uid == target_id)
        .collect();
    send_to_members(state, &guild, &GuildPersonListNot { members: list }, None);
    send_history(state, &guild, entries, None);
}
