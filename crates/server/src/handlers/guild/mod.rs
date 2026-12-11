// SPDX-License-Identifier: AGPL-3.0-only
//! Guilds: founding, membership, roster and history, funds, notice, grades, skills and siege.

mod skills;
use skills::route_skills;
mod roster;
use roster::{
    handle_expulsion, handle_invite, handle_join, handle_leave, refresh_peer_view, roster,
    send_history, send_to_members,
};
pub use roster::{send_guild_departure, send_guild_state};
mod founding;
use founding::{handle_create, handle_create_proposal};
mod treasury;
use treasury::handle_money;
mod permissions;
use permissions::{handle_delegation, handle_grade_modify};

use std::collections::BTreeMap;

use darkblood_database::{CharacterRecord, GuildRecord, GuildSkillRecord};
use darkblood_protocol::messages::guild::GuildMember;
use darkblood_protocol::messages::guild::{
    CurrentGuildSkillNot, GuildAllSkillInitAck, GuildAllSkillInitReq, GuildBrokerBidAck,
    GuildBrokerBidReq, GuildBrokerListAck, GuildBrokerListReq, GuildBrokerReturnPointAck,
    GuildBrokerReturnPointReq, GuildCreateAck, GuildCreateCompleteNot, GuildCreateProposalAck,
    GuildCreateProposalReq, GuildCreateReq, GuildDismissalStartAck, GuildDismissalStartReq,
    GuildDismissalStopAck, GuildDismissalStopReq, GuildFalloutStartAck, GuildFalloutStartReq,
    GuildFalloutStopAck, GuildFalloutStopReq, GuildGradeDelegationAck, GuildGradeDelegationReq,
    GuildInfoNot, GuildInviteAck, GuildInviteNot, GuildInviteReq, GuildLearnSkillAck,
    GuildLearnSkillReq, GuildLevelUpAck, GuildLevelUpReq, GuildMoneyInAck, GuildMoneyInReq,
    GuildMoneyOutAck, GuildMoneyOutReq, GuildNameChangeAck, GuildNameChangeReq,
    GuildNoticeDeleteAck, GuildNoticeDeleteReq, GuildNoticeModifyAck, GuildNoticeModifyReq,
    GuildPersonArenaGradeModifyAck, GuildPersonArenaGradeModifyReq, GuildPersonExpulsionAck,
    GuildPersonExpulsionCompleteNot, GuildPersonExpulsionReq, GuildPersonGradeModifyAck,
    GuildPersonGradeModifyReq, GuildPersonIntroductionAck, GuildPersonIntroductionReq,
    GuildPersonJoinAck, GuildPersonJoinReq, GuildPersonLeaveAck, GuildPersonLeaveReq,
    GuildPersonListNot, GuildPersonSiegeTeamIdxModifyAck, GuildPersonSiegeTeamIdxModifyReq,
    GuildSiegeChangeOfficerAck, GuildSiegeChangeOfficerReq, GuildSkillChangeUseStateAck,
    GuildSkillChangeUseStateReq, GuildSkillEntry, GuildSkillNot, GuildSupplyGetRewardAck,
    GuildSupplyGetRewardReq, GuildViewedNoticeNot, RefuseGuildInviteForwardNot,
    RefuseGuildInviteNot, SiegeTeamMembers,
};
use darkblood_protocol::results;

use crate::game::character::update_char_info_not;
use crate::game::guilds::{self as g, GRADE_ASSISTANT, GRADE_LEADER, GRADE_MASTER, GRADE_MEMBER};
use crate::game::progression::now_secs;
use crate::handlers::char_id_from_uid;
use crate::state::ServerState;
use crate::transport::GameSession;

fn load(state: &ServerState, id: i64) -> Option<CharacterRecord> {
    state.db.get_character(id).ok().flatten()
}

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    load(state, sess.char_id?)
}

fn guild_of(state: &ServerState, ch: &CharacterRecord) -> Option<GuildRecord> {
    ch.guild_id
        .filter(|&id| id > 0)
        .and_then(|id| state.db.get_guild(id).ok().flatten())
}

fn with_char(state: &ServerState, sess: &GameSession, f: impl FnOnce(&mut CharacterRecord)) {
    if let Some(mut ch) = current(state, sess) {
        f(&mut ch);
        let _ = state.db.save_character(&ch);
    }
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    if route_skills(state, sess, opcode, corr, body) {
        return true;
    }
    match opcode {
        GuildCreateProposalReq::OPCODE => handle_create_proposal(state, sess, corr, body),
        GuildCreateReq::OPCODE => handle_create(state, sess, corr, body),
        GuildPersonJoinReq::OPCODE => handle_join(state, sess, corr, body),
        GuildInviteReq::OPCODE => handle_invite(state, sess, corr, body),
        GuildPersonLeaveReq::OPCODE => handle_leave(state, sess, corr),
        GuildPersonExpulsionReq::OPCODE => handle_expulsion(state, sess, corr, body),
        RefuseGuildInviteNot::OPCODE => {
            let inviter = RefuseGuildInviteNot::from_bytes(body)
                .map(|r| r.inviter_name)
                .unwrap_or_default();
            let me = current(state, sess).map(|c| c.name).unwrap_or_default();
            if let Some(p) = state.find_player_by_name(&inviter) {
                p.handle.send(&RefuseGuildInviteForwardNot {
                    my_nick: inviter,
                    refuser_nick: me,
                });
            }
        }
        GuildMoneyInReq::OPCODE => {
            let amount = GuildMoneyInReq::from_bytes(body).map_or(0, |r| r.amount);
            let (result, remain_gold) = handle_money(state, sess, amount, true);
            sess.reply(
                &GuildMoneyInAck {
                    result,
                    remain_gold,
                },
                corr,
            );
        }
        GuildMoneyOutReq::OPCODE => {
            let amount = GuildMoneyOutReq::from_bytes(body).map_or(0, |r| r.amount);
            let (result, remain_gold) = handle_money(state, sess, amount, false);
            sess.reply(
                &GuildMoneyOutAck {
                    result,
                    remain_gold,
                },
                corr,
            );
        }
        GuildLevelUpReq::OPCODE => {
            let mut level = 1;
            if let Some(mut guild) = current(state, sess).and_then(|c| guild_of(state, &c)) {
                guild.level += 1;
                level = guild.level;
                let _ = state.db.save_guild(&guild);
            }
            sess.reply(
                &GuildLevelUpAck {
                    result: 0,
                    new_level: level as i16,
                },
                corr,
            );
        }
        GuildNoticeModifyReq::OPCODE | GuildNoticeDeleteReq::OPCODE => {
            let notice = (opcode == GuildNoticeModifyReq::OPCODE).then(|| {
                GuildNoticeModifyReq::from_bytes(body)
                    .map(|r| r.notice)
                    .unwrap_or_default()
            });
            let guild = current(state, sess)
                .and_then(|c| guild_of(state, &c))
                .map(|mut gd| {
                    gd.notice_time = if notice.is_some() { now_secs() } else { 0 };
                    gd.notice = notice.clone().unwrap_or_default();
                    let _ = state.db.save_guild(&gd);
                    gd
                });
            if notice.is_some() {
                sess.reply(&GuildNoticeModifyAck { result: 0 }, corr);
            } else {
                sess.reply(&GuildNoticeDeleteAck { result: 0 }, corr);
            }
            if let Some(gd) = guild {
                send_to_members(
                    state,
                    &gd,
                    &GuildInfoNot {
                        guild: g::guild_info(&gd),
                    },
                    None,
                );
            }
        }
        GuildViewedNoticeNot::OPCODE => {}
        GuildNameChangeReq::OPCODE => {
            let new_name = GuildNameChangeReq::from_bytes(body)
                .map(|r| r.new_name.trim().to_owned())
                .unwrap_or_default();
            match current(state, sess) {
                None => sess.reply(
                    &GuildNameChangeAck {
                        result: results::NO_EXIST_CHAR,
                        ..Default::default()
                    },
                    corr,
                ),
                Some(_) if new_name.is_empty() => {
                    sess.reply(
                        &GuildNameChangeAck {
                            result: results::INVALID_STATE,
                            ..Default::default()
                        },
                        corr,
                    );
                }
                Some(mut ch) => {
                    ch.guild_name = new_name.clone();
                    let _ = state.db.save_character(&ch);
                    sess.reply(
                        &GuildNameChangeAck {
                            result: 0,
                            items: Vec::new(),
                            new_name,
                        },
                        corr,
                    );
                }
            }
        }
        GuildPersonGradeModifyReq::OPCODE => handle_grade_modify(state, sess, corr, body),
        GuildGradeDelegationReq::OPCODE => handle_delegation(state, sess, corr, body),
        GuildPersonIntroductionReq::OPCODE => {
            let req = GuildPersonIntroductionReq::from_bytes(body).unwrap_or_default();
            with_char(state, sess, |c| {
                c.guild_greeting = req.greeting.clone();
                c.guild_memo = req.memo.clone();
            });
            sess.reply(
                &GuildPersonIntroductionAck {
                    result: 0,
                    greeting: req.greeting,
                    memo: req.memo,
                },
                corr,
            );
        }
        GuildFalloutStartReq::OPCODE => {
            with_char(state, sess, |c| c.guild_fallout = true);
            sess.reply(&GuildFalloutStartAck { result: 0 }, corr);
        }
        GuildFalloutStopReq::OPCODE => {
            with_char(state, sess, |c| c.guild_fallout = false);
            sess.reply(&GuildFalloutStopAck { result: 0 }, corr);
        }
        GuildDismissalStartReq::OPCODE => {
            with_char(state, sess, |c| c.guild_dismissal = true);
            sess.reply(&GuildDismissalStartAck { result: 0 }, corr);
        }
        GuildDismissalStopReq::OPCODE => {
            with_char(state, sess, |c| c.guild_dismissal = false);
            sess.reply(&GuildDismissalStopAck { result: 0 }, corr);
        }
        GuildPersonSiegeTeamIdxModifyReq::OPCODE => {
            let req = GuildPersonSiegeTeamIdxModifyReq::from_bytes(body).unwrap_or_default();
            let mut teams: BTreeMap<i16, SiegeTeamMembers> = BTreeMap::new();
            for (&uid, &idx) in &req.team_changes {
                teams.entry(idx).or_default().member_uids.push(uid);
            }
            sess.reply(
                &GuildPersonSiegeTeamIdxModifyAck {
                    result: 0,
                    team_char_list: teams,
                },
                corr,
            );
        }
        GuildPersonArenaGradeModifyReq::OPCODE => {
            let req = GuildPersonArenaGradeModifyReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &GuildPersonArenaGradeModifyAck {
                    result: 0,
                    char_uids: req.char_uids,
                    arena_permission: req.arena_permission,
                },
                corr,
            );
        }
        GuildSiegeChangeOfficerReq::OPCODE => {
            let uid = GuildSiegeChangeOfficerReq::from_bytes(body).map_or(0, |r| r.change_char_uid);
            sess.reply(
                &GuildSiegeChangeOfficerAck {
                    result: 0,
                    change_char_uid: uid,
                    changed_chars: BTreeMap::new(),
                },
                corr,
            );
        }
        GuildBrokerListReq::OPCODE => sess.reply(
            &GuildBrokerListAck {
                result: 0,
                brokers: BTreeMap::new(),
                remain_second: 3600,
            },
            corr,
        ),
        GuildBrokerBidReq::OPCODE => {
            let r = GuildBrokerBidReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &GuildBrokerBidAck {
                    result: 0,
                    broker_id: r.broker_id,
                    bid_point: r.bid_point,
                },
                corr,
            );
        }
        GuildBrokerReturnPointReq::OPCODE => {
            let id = GuildBrokerReturnPointReq::from_bytes(body).map_or(0, |r| r.broker_id);
            sess.reply(
                &GuildBrokerReturnPointAck {
                    result: 0,
                    broker_id: id,
                    return_point: 0,
                },
                corr,
            );
        }
        GuildSupplyGetRewardReq::OPCODE => {
            let uid = GuildSupplyGetRewardReq::from_bytes(body).map_or(0, |r| r.supply_reward_uid);
            sess.reply(
                &GuildSupplyGetRewardAck {
                    result: 0,
                    supply_reward_uid: uid,
                    items: Vec::new(),
                },
                corr,
            );
        }
        _ => return false,
    }
    true
}
