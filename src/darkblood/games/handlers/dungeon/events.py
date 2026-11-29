"""Cronos attendance, Explore, Clear Rank, war flags and dungeon telemetry."""
import struct
import time

from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.dungeon.service_base import DungeonServiceBase
from darkblood.games.network import results
from darkblood.games.network import messages as proto


class DungeonEventsHandlers(DungeonServiceBase):
    @packet_handler(proto.ActiveWarFlagReq, raw=True)
    async def handle_active_war_flag(self, correlation: int, body: bytes) -> None:
        # eEGS_ACTIVE_WARFLAG_REQ (sender 0x79C300): ffffff7f + u32 war_flag_id.
        try:
            msg = proto.ActiveWarFlagReq.decode(body)
            self.active_war_flag = msg.war_flag_id
            self.transport.record('active-warflag', body, war_flag_id=msg.war_flag_id)
        except (struct.error, ValueError):
            pass


    @packet_handler(2204)
    async def handle_frame_stat(self, correlation: int, body: bytes) -> None:
        # eEGS_FRAME_STAT_NOT: client frame-rate telemetry sent after dungeon
        # results (live: ffffff7f 3a f9010000, the u32 varies per run). The
        # opcode has no ACK; recorded only so it no longer shows as unhandled.
        self.transport.record('frame-stat', body)


    @packet_handler(proto.GuideBeginnerUpdateReq, raw=True)
    async def handle_guide_beginner_update(self, correlation: int, body: bytes) -> None:
        # eEGS_GUIDE_BEGINNER_UPDATE_REQ (sender 0x79A3B0): ffffff7f + vector<u32> guide_ids.
        try:
            msg = proto.GuideBeginnerUpdateReq.decode(body)
            self.transport.record('guide-beginner-update', body, guide_ids=msg.guide_ids)
        except (struct.error, ValueError):
            pass


    @packet_handler(proto.CronosRewardReq)
    async def handle_cronos_reward(self, correlation: int, req: proto.CronosRewardReq) -> None:
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        await self.reply(proto.CronosRewardAck(result=results.INVALID_STATE, items=[], index=req.index, reward_select=req.reward_select),
                         correlation, note=f'cronos reward ack (idx={req.index})')


    @packet_handler(proto.CronosInfoReq)
    async def handle_cronos_info(self, correlation: int, req: proto.CronosInfoReq) -> None:
        await self.reply(proto.CronosInfoAck(result=0), correlation, note='cronos info ack')


    @packet_handler(proto.CronosDateReq)
    async def handle_cronos_date(self, correlation: int, req: proto.CronosDateReq) -> None:
        await self.reply(proto.CronosDateAck(result=0), correlation, note='cronos date ack')


    @packet_handler(proto.CronosTodayTimeReq)
    async def handle_cronos_today_time(self, correlation: int, req: proto.CronosTodayTimeReq) -> None:
        await self.reply(proto.CronosTodayTimeAck(result=0, today_login_second=60), correlation,
                         note='cronos today time ack')


    @packet_handler(proto.CronosStampReq)
    async def handle_cronos_stamp(self, correlation: int, req: proto.CronosStampReq) -> None:
        await self.reply(proto.CronosStampAck(result=0, items=[], item_id=0), correlation, note='cronos stamp ack')


    @packet_handler(proto.ExploreStartReq)
    async def handle_explore_start(self, correlation: int, req: proto.ExploreStartReq) -> None:
        await self.reply(
            proto.ExploreStartAck(result=0, explore_char_uid=req.char_uid, explore_time=req.explore_time, items=[], stress=0),
            correlation, note=f'explore start ack (char={req.char_uid})',
        )


    @packet_handler(proto.ExploreCancelReq)
    async def handle_explore_cancel(self, correlation: int, req: proto.ExploreCancelReq) -> None:
        await self.reply(proto.ExploreCancelAck(result=0, explore_char_uid=req.explore_char_uid), correlation,
                         note=f'explore cancel ack (char={req.explore_char_uid})')


    @packet_handler(proto.ExploreGetRewardReq)
    async def handle_explore_get_reward(self, correlation: int, req: proto.ExploreGetRewardReq) -> None:
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        await self.reply(proto.ExploreGetRewardAck(result=results.INVALID_STATE, reward_uid=req.reward_uid, items=[]), correlation,
                         note=f'explore get reward ack (uid={req.reward_uid})')


    @packet_handler(proto.ExploreCancelByUserUidReq)
    async def handle_explore_cancel_by_user_uid(self, correlation: int, req: proto.ExploreCancelByUserUidReq) -> None:
        await self.reply(proto.ExploreCancelByUserUidAck(result=0, explore_char_uid=req.explore_char_uid), correlation,
                         note=f'explore cancel by uid ack (char={req.explore_char_uid})')

    @packet_handler(proto.ExploreJoinReq)
    async def handle_explore_join(self, correlation: int, req: proto.ExploreJoinReq) -> None:
        """Opcode 5358 (eERC_EXPLORE_JOIN_REQ) -> 5359 (0x006C35B0, Forest of Oblivion)."""
        await self.reply(proto.ExploreJoinAck(result=0), correlation, note='explore join ack (Forest of Oblivion)')

    @packet_handler(proto.ExploreLeaveReq)
    async def handle_explore_leave(self, correlation: int, req: proto.ExploreLeaveReq) -> None:
        """Opcode 5360 (eERC_EXPLORE_LEAVE_REQ) -> 5361 (0x006B5F00, return to town)."""
        await self.reply(proto.ExploreLeaveAck(result=0), correlation, note='explore leave ack')


    @packet_handler(proto.ClearRankHistoryInfoReq)
    async def handle_clear_rank_history_info(self, correlation: int, req: proto.ClearRankHistoryInfoReq) -> None:
        await self.reply(
            proto.ClearRankHistoryInfoAck(result=0, start_time=int(time.time()), cur_page=req.page,
                                    map_id=req.map_id, rank_infos=[], my_rank_info=proto.DungeonClearRankInfo()),
            correlation, note=f'clear rank history ack (map={req.map_id} page={req.page})',
        )


    @packet_handler(proto.ClearRankInfoReq)
    async def handle_clear_rank_info(self, correlation: int, req: proto.ClearRankInfoReq) -> None:
        await self.reply(
            proto.ClearRankInfoAck(result=0, cur_page=req.page, map_id=req.map_id,
                             rank_infos=[], my_rank_info=proto.DungeonClearRankInfo()),
            correlation, note=f'clear rank info ack (map={req.map_id} page={req.page})',
        )

