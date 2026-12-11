// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

pub(super) fn handle_world(
    state: &ServerState,
    sess: &GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        CheatGuildFalloutFinishReq::OPCODE => {
            sess.reply(&CheatGuildFalloutFinishAck { result: 0 }, corr)
        }
        CheatGuildDismissalFinishReq::OPCODE => {
            sess.reply(&CheatGuildDismissalFinishAck { result: 0 }, corr)
        }
        CheatGuildBrokerExitReq::OPCODE => sess.reply(&CheatGuildBrokerExitAck { result: 0 }, corr),
        CheatGuildBrokerRewardReq::OPCODE => {
            sess.reply(&CheatGuildBrokerRewardAck { result: 0 }, corr)
        }
        CheatChangeValidGuildCountReq::OPCODE => {
            sess.reply(&CheatChangeValidGuildCountAck { result: 0 }, corr)
        }
        CheatSecondPassDeleteReq::OPCODE => {
            sess.reply(&CheatSecondPassDeleteAck { result: 0 }, corr)
        }
        CheatExploreCompleteReq::OPCODE => sess.reply(&CheatExploreCompleteAck { result: 0 }, corr),
        CheatGuildAddPointReq::OPCODE => {
            let points = CheatGuildAddPointReq::from_bytes(body).map_or(0, |r| r.points);
            with_char(state, sess, |ch| ch.guild_points += i64::from(points));
            sess.reply(&CheatGuildAddPointAck { result: 0 }, corr);
        }
        CheatGuildLevelReq::OPCODE => {
            let level = CheatGuildLevelReq::from_bytes(body).map_or(0, |r| r.level);
            if let Some(mut g) = current(state, sess)
                .and_then(|c| c.guild_id)
                .and_then(|id| state.db.get_guild(id).ok().flatten())
            {
                g.level = level.max(0) as _;
                let _ = state.db.save_guild(&g);
            }
            sess.reply(&CheatGuildLevelAck { result: 0, level }, corr);
        }
        CheatGuildAllSkillInitReq::OPCODE => {
            with_char(state, sess, |ch| ch.guild_skills.clear());
            sess.reply(&CheatGuildAllSkillInitAck { result: 0 }, corr);
        }
        CheatVisibleChangeReq::OPCODE => {
            let visible = CheatVisibleChangeReq::from_bytes(body).is_ok_and(|r| r.visible);
            with_char(state, sess, |ch| ch.gm_hidden = !visible);
            sess.reply(
                &CheatVisibleChangeAck {
                    result: 0,
                    is_hide: !visible,
                },
                corr,
            );
        }
        CheatRequestTeleportNot::OPCODE => {
            let nick = CheatRequestTeleportNot::from_bytes(body)
                .map(|r| r.target_nick)
                .unwrap_or_default();
            let not = match online_by_name(state, &nick) {
                None => AcknowledgeTeleportNot {
                    result: results::NO_EXIST_CHAR as _,
                    ..Default::default()
                },
                Some(t) => AcknowledgeTeleportNot {
                    result: 0,
                    char_uid: t.char_id,
                    pos_x: t.x,
                    pos_y: t.y,
                    layer_net_id: t.layer_id as i64,
                    square_uid: square_uid(u64::from(t.square_id)) as i64,
                },
            };
            sess.send(&not);
        }
        CheatKickCharReq::OPCODE => {
            let nick = CheatKickCharReq::from_bytes(body)
                .map(|r| r.target_nick)
                .unwrap_or_default();
            if let Some(t) = online_by_name(state, &nick) {
                t.handle.close();
            }
        }
        CheatArenaLevelUpReq::OPCODE => {
            let r = CheatArenaLevelUpReq::from_bytes(body).unwrap_or_default();
            let Some(info) = with_char(state, sess, |ch| {
                ch.arena_level = i64::from(r.level.max(0));
                ch.arena_exp = r.exp_percent.max(0.0) as i64;
                ArenaGradeInfo {
                    exp: ch.arena_exp as u32,
                    level: ch.arena_level as i16,
                    pvp_point_total: ch.pvp_points,
                    ..Default::default()
                }
            }) else {
                sess.reply(
                    &CheatArenaLevelUpAck {
                        result: results::NO_EXIST_CHAR as _,
                        ..Default::default()
                    },
                    corr,
                );
                return true;
            };
            sess.reply(&CheatArenaLevelUpAck { result: 0, info }, corr);
        }
        CheatInsertPvpPointReq::OPCODE => {
            let points = CheatInsertPvpPointReq::from_bytes(body).map_or(0, |r| r.points);
            let total = with_char(state, sess, |ch| {
                ch.pvp_points = (ch.pvp_points + points).max(0);
                ch.pvp_points
            })
            .unwrap_or(0);
            sess.reply(
                &CheatInsertPvpPointAck {
                    result: 0,
                    cur_pvp_point: total,
                },
                corr,
            );
        }
        CheatBillingCashChangeReq::OPCODE => {
            let amount = CheatBillingCashChangeReq::from_bytes(body).map_or(0, |r| r.amount);
            let account = sess.account.as_deref().unwrap_or("OfflinePlayer");
            let cash = state
                .db
                .ensure_account(account)
                .map(|mut a| {
                    a.cash = (a.cash + i64::from(amount)).max(0);
                    let _ = state.db.save_account(&a);
                    a.cash
                })
                .unwrap_or(0);
            sess.reply(
                &CheatBillingCashChangeAck {
                    result: 0,
                    cur_cash: cash,
                },
                corr,
            );
        }
        CheatTeachingChangeInfoReq::OPCODE => {
            let r = CheatTeachingChangeInfoReq::from_bytes(body).unwrap_or_default();
            let (novice, request) = with_char(state, sess, |ch| {
                if r.kind == 0 {
                    ch.teach_novice = r.on;
                } else {
                    ch.teach_request = r.on;
                }
                (ch.teach_novice, ch.teach_request)
            })
            .unwrap_or_default();
            sess.reply(
                &CheatTeachingChangeInfoAck {
                    result: 0,
                    novice,
                    request,
                },
                corr,
            );
        }
        // Summons and the indulgence timer have no recovered server reply.
        CheatSummonRequestNot::OPCODE | CheatIndulgenceTimeChangeReq::OPCODE => {}
        _ => return false,
    }
    true
}
