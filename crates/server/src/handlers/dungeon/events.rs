// SPDX-License-Identifier: AGPL-3.0-only
//! Dungeon events: war flags, telemetry, beginner guides, Cronos, Explore (Forest of Oblivion)
//! and clear rankings. Unimplemented rewards answer `JERI_INVALID_STATE` rather than a success
//! that changes nothing.

use darkblood_protocol::messages::dungeon::{
    ActiveWarFlagReq, ClearRankHistoryInfoAck, ClearRankHistoryInfoReq, ClearRankInfoAck,
    ClearRankInfoReq, CronosDateAck, CronosDateReq, CronosInfoAck, CronosInfoReq, CronosRewardAck,
    CronosRewardReq, CronosStampAck, CronosStampReq, CronosTodayTimeAck, CronosTodayTimeReq,
    ExploreCancelAck, ExploreCancelByUserUidAck, ExploreCancelByUserUidReq, ExploreCancelReq,
    ExploreGetRewardAck, ExploreGetRewardReq, ExploreJoinAck, ExploreJoinReq, ExploreLeaveAck,
    ExploreLeaveReq, ExploreStartAck, ExploreStartReq,
};
use darkblood_protocol::messages::quests::GuideBeginnerUpdateReq;
use darkblood_protocol::results;

use crate::game::progression::now_secs;
use crate::state::ServerState;
use crate::transport::GameSession;

/// `eEGS_FRAME_STAT_NOT`: client frame-rate telemetry after dungeon results (no ACK).
pub const OPCODE_FRAME_STAT_NOT: u32 = 2204;

pub fn route(
    _state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        ActiveWarFlagReq::OPCODE => {
            if let Ok(r) = ActiveWarFlagReq::from_bytes(body) {
                sess.active_war_flag = r.war_flag_id;
            }
        }
        OPCODE_FRAME_STAT_NOT => {}
        GuideBeginnerUpdateReq::OPCODE => {} // recorded only; no ACK
        CronosRewardReq::OPCODE => {
            let r = CronosRewardReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &CronosRewardAck {
                    result: results::INVALID_STATE as _,
                    index: r.index,
                    reward_select: r.reward_select,
                    ..Default::default()
                },
                corr,
            );
        }
        CronosInfoReq::OPCODE => sess.reply(&CronosInfoAck::default(), corr),
        CronosDateReq::OPCODE => sess.reply(&CronosDateAck::default(), corr),
        CronosTodayTimeReq::OPCODE => sess.reply(
            &CronosTodayTimeAck {
                result: 0,
                today_login_second: 60,
            },
            corr,
        ),
        CronosStampReq::OPCODE => sess.reply(&CronosStampAck::default(), corr),
        ExploreStartReq::OPCODE => {
            let r = ExploreStartReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &ExploreStartAck {
                    result: 0,
                    explore_char_uid: r.char_uid,
                    explore_time: r.explore_time,
                    ..Default::default()
                },
                corr,
            );
        }
        ExploreCancelReq::OPCODE => {
            let r = ExploreCancelReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &ExploreCancelAck {
                    result: 0,
                    explore_char_uid: r.explore_char_uid,
                    ..Default::default()
                },
                corr,
            );
        }
        ExploreGetRewardReq::OPCODE => {
            let r = ExploreGetRewardReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &ExploreGetRewardAck {
                    result: results::INVALID_STATE as _,
                    reward_uid: r.reward_uid,
                    items: Vec::new(),
                },
                corr,
            );
        }
        ExploreCancelByUserUidReq::OPCODE => {
            let r = ExploreCancelByUserUidReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &ExploreCancelByUserUidAck {
                    result: 0,
                    explore_char_uid: r.explore_char_uid,
                    ..Default::default()
                },
                corr,
            );
        }
        ExploreJoinReq::OPCODE => sess.reply(&ExploreJoinAck::default(), corr),
        ExploreLeaveReq::OPCODE => sess.reply(&ExploreLeaveAck { result: 0 }, corr),
        ClearRankHistoryInfoReq::OPCODE => {
            let r = ClearRankHistoryInfoReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &ClearRankHistoryInfoAck {
                    result: 0,
                    start_time: now_secs(),
                    cur_page: r.page,
                    map_id: r.map_id,
                    ..Default::default()
                },
                corr,
            );
        }
        ClearRankInfoReq::OPCODE => {
            let r = ClearRankInfoReq::from_bytes(body).unwrap_or_default();
            sess.reply(
                &ClearRankInfoAck {
                    result: 0,
                    cur_page: r.page,
                    map_id: r.map_id,
                    ..Default::default()
                },
                corr,
            );
        }
        _ => return false,
    }
    true
}
