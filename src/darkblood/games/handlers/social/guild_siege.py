"""Guild broker, supply rewards, arena grades, siege and citadel handlers."""
from typing import Dict, List
from darkblood.games.dispatcher import packet_handler
from darkblood.games.network import results
from darkblood.games.network import messages as proto
from darkblood.games.handlers.social.service_base import SocialServiceBase


class GuildSiegeHandlers(SocialServiceBase):
    @packet_handler(proto.GuildBrokerListReq)
    async def handle_guild_broker_list(self, correlation: int, req: proto.GuildBrokerListReq) -> None:
        # eEGS_GUILD_BROKER_LIST_REQ (0x007A6880) -> 2679 eEGS_GUILD_BROKER_LIST_ACK (0x00776950).
        await self.reply(proto.GuildBrokerListAck(result=0, brokers={}, remain_second=3600), correlation,
                         note='guild broker list ack')

    @packet_handler(proto.GuildBrokerBidReq)
    async def handle_guild_broker_bid(self, correlation: int, req: proto.GuildBrokerBidReq) -> None:
        # eEGS_GUILD_BROKER_BID_REQ (0x007A6900) -> 2681 eEGS_GUILD_BROKER_BID_ACK (0x0075D040).
        await self.reply(proto.GuildBrokerBidAck(result=0, broker_id=req.broker_id, bid_point=req.bid_point), correlation,
                         note=f'guild broker bid ack (id={req.broker_id} pts={req.bid_point})')

    @packet_handler(proto.GuildBrokerReturnPointReq)
    async def handle_guild_broker_return_point(self, correlation: int, req: proto.GuildBrokerReturnPointReq) -> None:
        # eEGS_GUILD_BROKER_RETURN_POINT_REQ (0x007A6A50) -> 2683 eEGS_GUILD_BROKER_RETURN_POINT_ACK (0x0075D180).
        await self.reply(proto.GuildBrokerReturnPointAck(result=0, broker_id=req.broker_id, return_point=0), correlation,
                         note=f'guild broker return point ack (id={req.broker_id})')

    @packet_handler(proto.GuildSupplyGetRewardReq)
    async def handle_guild_supply_get_reward(self, correlation: int, req: proto.GuildSupplyGetRewardReq) -> None:
        # eEGS_GUILD_SUPPLY_GET_REWARD_REQ (0x007A6AF0) -> 2685 eEGS_GUILD_SUPPLY_GET_REWARD_ACK (0x00783F70).
        await self.reply(proto.GuildSupplyGetRewardAck(result=0, supply_reward_uid=req.supply_reward_uid, items=[]),
                         correlation, note=f'guild supply get reward ack (uid={req.supply_reward_uid})')

    @packet_handler(proto.GuildPersonArenaGradeModifyReq)
    async def handle_guild_person_arena_grade_modify(self, correlation: int, req: proto.GuildPersonArenaGradeModifyReq) -> None:
        # eEGS_GUILD_PERSON_ARENA_GRADE_MODIFY_REQ -> 2427 eEGS_GUILD_PERSON_ARENA_GRADE_MODIFY_ACK (0x00771D70).
        await self.reply(
            proto.GuildPersonArenaGradeModifyAck(result=0, char_uids=req.char_uids, arena_permission=req.arena_permission),
            correlation, note=f'guild arena grade modify ack (count={len(req.char_uids)})',
        )

    @packet_handler(proto.GuildSiegeChangeOfficerReq)
    async def handle_guild_siege_change_officer(self, correlation: int, req: proto.GuildSiegeChangeOfficerReq) -> None:
        # eEGS_GUILD_SIEGE_CHANGE_OFFICER_REQ -> 2451 eEGS_GUILD_SIEGE_CHANGE_OFFICER_ACK (0x0076CA40).
        await self.reply(
            proto.GuildSiegeChangeOfficerAck(result=0, change_char_uid=req.change_char_uid, changed_chars={}),
            correlation, note=f'guild siege change officer ack (uid={req.change_char_uid})',
        )

    @packet_handler(proto.GuildPersonSiegeTeamIdxModifyReq)
    async def handle_guild_person_siege_team_idx_modify(self, correlation: int, req: proto.GuildPersonSiegeTeamIdxModifyReq) -> None:
        # eEGS_GUILD_PERSON_SIEGE_TEAMIDX_MODIFY_REQ (0x0079DE80) -> 2454 ACK (0x0077C550).
        teams: Dict[int, List[int]] = {}
        for char_uid, team_idx in req.team_changes.items():
            teams.setdefault(team_idx, []).append(char_uid)
        team_map = {idx: proto.SiegeTeamMembers(member_uids=uids) for idx, uids in teams.items()}
        await self.reply(
            proto.GuildPersonSiegeTeamIdxModifyAck(result=0, team_char_list=team_map),
            correlation, note=f'guild siege team modify ack ({len(req.team_changes)} changes)',
        )

    @packet_handler(proto.CitadelRoundClearReq)
    async def handle_citadel_round_clear(self, correlation: int, req: proto.CitadelRoundClearReq) -> None:
        # eEGS_CITADEL_ROUND_CLEAR_REQ (0x007A4D80) -> 2600 eEGS_CITADEL_ROUND_CLEAR_ACK (0x0075BF20).
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        await self.reply(
            proto.CitadelRoundClearAck(result=results.INVALID_STATE, next_round=req.cur_round + 1),
            correlation, note=f'citadel round clear ack (next={req.cur_round + 1})',
        )
