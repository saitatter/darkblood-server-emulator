// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

pub(super) fn route_skills(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        GuildAllSkillInitReq::OPCODE => {
            with_char(state, sess, |c| c.guild_skills.clear());
            sess.reply(
                &GuildAllSkillInitAck {
                    result: 0,
                    param: 0,
                },
                corr,
            );
        }
        GuildLearnSkillReq::OPCODE => {
            let skills = GuildLearnSkillReq::from_bytes(body)
                .ok()
                .and_then(|r| learn(state, sess, r));
            sess.reply(
                &GuildLearnSkillAck {
                    result: if skills.is_some() {
                        0
                    } else {
                        results::INVALID_STATE as _
                    },
                },
                corr,
            );
            if let Some(skills) = skills {
                sess.send(&GuildSkillNot { flag: true, skills });
            }
        }
        GuildSkillChangeUseStateReq::OPCODE => {
            if let (Ok(r), Some(mut ch)) = (
                GuildSkillChangeUseStateReq::from_bytes(body),
                current(state, sess),
            ) && let Some(guild) = guild_of(state, &ch)
                && guild.members.contains_key(&ch.id)
                && let Some(skill) = ch.guild_skills.get_mut(&(r.skill_id as u16))
            {
                skill.is_used = !skill.is_used;
                if state.db.save_character(&ch).is_ok() {
                    sess.reply(&GuildSkillChangeUseStateAck { result: 0 }, corr);
                    send_to_members(
                        state,
                        &guild,
                        &CurrentGuildSkillNot {
                            guild_uid: guild.id,
                            send_char_uid: ch.id,
                            use_skills: skill_entries(&ch, true),
                        },
                        None,
                    );
                    return true;
                }
            }
            sess.reply(
                &GuildSkillChangeUseStateAck {
                    result: results::INVALID_STATE as _,
                },
                corr,
            );
        }
        _ => return false,
    }
    true
}

fn skill_entries(ch: &CharacterRecord, used_only: bool) -> Vec<GuildSkillEntry> {
    ch.guild_skills
        .iter()
        .filter(|(_, s)| !used_only || s.is_used)
        .map(|(&id, s)| GuildSkillEntry {
            skill_id: id,
            skill_level: s.level,
            is_used: used_only || s.is_used,
            ..Default::default()
        })
        .collect()
}

fn learn(
    state: &ServerState,
    sess: &GameSession,
    req: GuildLearnSkillReq,
) -> Option<Vec<GuildSkillEntry>> {
    let id = u16::try_from(req.skill_id).ok()?;
    let rule = state
        .game_data
        .character
        .guild_skills
        .get(&(id, req.skill_level))?;
    let mut ch = current(state, sess)?;
    let mut guild = guild_of(state, &ch)?;
    let next = ch
        .guild_skills
        .get(&id)
        .map_or(0, |s| s.level)
        .checked_add(1)?;
    if guild.master_id != ch.id
        || next != req.skill_level
        || guild.level < rule.guild_level
        || guild.money < rule.ar
        || ch.guild_points < rule.points
        || !rule
            .requires
            .iter()
            .all(|(key, lv)| ch.guild_skills.get(key).is_some_and(|s| s.level >= *lv))
    {
        return None;
    }
    guild.money -= rule.ar;
    ch.guild_points -= rule.points;
    ch.guild_skills
        .entry(id)
        .or_insert_with(|| GuildSkillRecord {
            level: 0,
            ..Default::default()
        })
        .level = next;
    state.db.save_characters_with_guild(&[&ch], &guild).ok()?;
    Some(skill_entries(&ch, false))
}
