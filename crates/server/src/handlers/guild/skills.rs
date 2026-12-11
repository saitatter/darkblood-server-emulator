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
            let req = GuildLearnSkillReq::from_bytes(body).unwrap_or_default();
            let mut skills = Vec::new();
            with_char(state, sess, |c| {
                c.guild_skills.insert(
                    req.skill_id as u16,
                    GuildSkillRecord {
                        level: req.skill_level,
                        ..Default::default()
                    },
                );
                skills = skill_entries(c, false);
            });
            sess.reply(&GuildLearnSkillAck { result: 0 }, corr);
            sess.send(&GuildSkillNot { flag: true, skills });
        }
        GuildSkillChangeUseStateReq::OPCODE => {
            let id = GuildSkillChangeUseStateReq::from_bytes(body).map_or(0, |r| r.skill_id) as u16;
            let mut active = Vec::new();
            let mut guild_uid = 0;
            with_char(state, sess, |c| {
                guild_uid = c.guild_id.unwrap_or(-1);
                let s = c.guild_skills.entry(id).or_insert(GuildSkillRecord {
                    level: 1,
                    ..Default::default()
                });
                s.is_used = !s.is_used;
                active = skill_entries(c, true);
            });
            sess.reply(&GuildSkillChangeUseStateAck { result: 0 }, corr);
            sess.send(&CurrentGuildSkillNot {
                guild_uid,
                send_char_uid: sess.char_id.unwrap_or(0),
                use_skills: active,
            });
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
