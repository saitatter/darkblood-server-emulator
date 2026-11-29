"""Guild broker, supply rewards, arena grades, siege and citadel handlers."""
from darkblood.games.dispatcher import packet_handler
from darkblood.games.network import results
from darkblood.games.network.messages import (
    CitadelRoundClearAck,
    CitadelRoundClearReq,
    GuildBrokerBidAck,
    GuildBrokerBidReq,
    GuildBrokerListAck,
    GuildBrokerReturnPointAck,
    GuildBrokerReturnPointReq,
    GuildPersonArenaGradeModifyAck,
    GuildPersonArenaGradeModifyReq,
    GuildPersonSiegeTeamIdxModifyAck,
    GuildPersonSiegeTeamIdxModifyReq,
    GuildSiegeChangeOfficerAck,
    GuildSiegeChangeOfficerReq,
    GuildSupplyGetRewardAck,
    GuildSupplyGetRewardReq,
    SiegeTeamMembers,
)


class GuildSiegeHandlers:
    @packet_handler(2678)
    async def handle_guild_broker_list(self, correlation, body):
        # eEGS_GUILD_BROKER_LIST_REQ (0x007A6880) -> 2679 eEGS_GUILD_BROKER_LIST_ACK (0x00776950).
        await self.reply(GuildBrokerListAck(result=0, brokers={}, remain_second=3600), correlation,
                         note='guild broker list ack')

    @packet_handler(2680)
    async def handle_guild_broker_bid(self, correlation, body):
        # eEGS_GUILD_BROKER_BID_REQ (0x007A6900) -> 2681 eEGS_GUILD_BROKER_BID_ACK (0x0075D040).
        req = GuildBrokerBidReq.decode(body)
        await self.reply(GuildBrokerBidAck(result=0, broker_id=req.broker_id, bid_point=req.bid_point), correlation,
                         note=f'guild broker bid ack (id={req.broker_id} pts={req.bid_point})')

    @packet_handler(2682)
    async def handle_guild_broker_return_point(self, correlation, body):
        # eEGS_GUILD_BROKER_RETURN_POINT_REQ (0x007A6A50) -> 2683 eEGS_GUILD_BROKER_RETURN_POINT_ACK (0x0075D180).
        req = GuildBrokerReturnPointReq.decode(body)
        await self.reply(GuildBrokerReturnPointAck(result=0, broker_id=req.broker_id, return_point=0), correlation,
                         note=f'guild broker return point ack (id={req.broker_id})')

    @packet_handler(2684)
    async def handle_guild_supply_get_reward(self, correlation, body):
        # eEGS_GUILD_SUPPLY_GET_REWARD_REQ (0x007A6AF0) -> 2685 eEGS_GUILD_SUPPLY_GET_REWARD_ACK (0x00783F70).
        req = GuildSupplyGetRewardReq.decode(body)
        await self.reply(GuildSupplyGetRewardAck(result=0, supply_reward_uid=req.supply_reward_uid, items=[]),
                         correlation, note=f'guild supply get reward ack (uid={req.supply_reward_uid})')

    @packet_handler(2426)
    async def handle_guild_person_arena_grade_modify(self, correlation, body):
        # eEGS_GUILD_PERSON_ARENA_GRADE_MODIFY_REQ -> 2427 eEGS_GUILD_PERSON_ARENA_GRADE_MODIFY_ACK (0x00771D70).
        req = GuildPersonArenaGradeModifyReq.decode(body)
        await self.reply(
            GuildPersonArenaGradeModifyAck(result=0, char_uids=req.char_uids, arena_permission=req.arena_permission),
            correlation, note=f'guild arena grade modify ack (count={len(req.char_uids)})',
        )

    @packet_handler(2450)
    async def handle_guild_siege_change_officer(self, correlation, body):
        # eEGS_GUILD_SIEGE_CHANGE_OFFICER_REQ -> 2451 eEGS_GUILD_SIEGE_CHANGE_OFFICER_ACK (0x0076CA40).
        req = GuildSiegeChangeOfficerReq.decode(body)
        await self.reply(
            GuildSiegeChangeOfficerAck(result=0, change_char_uid=req.change_char_uid, changed_chars={}),
            correlation, note=f'guild siege change officer ack (uid={req.change_char_uid})',
        )

    @packet_handler(2453)
    async def handle_guild_person_siege_team_idx_modify(self, correlation, body):
        # eEGS_GUILD_PERSON_SIEGE_TEAMIDX_MODIFY_REQ (0x0079DE80) -> 2454 ACK (0x0077C550).
        req = GuildPersonSiegeTeamIdxModifyReq.decode(body)
        teams = {}
        for char_uid, team_idx in req.team_changes.items():
            teams.setdefault(team_idx, []).append(char_uid)
        team_map = {idx: SiegeTeamMembers(member_uids=uids) for idx, uids in teams.items()}
        await self.reply(
            GuildPersonSiegeTeamIdxModifyAck(result=0, team_char_list=team_map),
            correlation, note=f'guild siege team modify ack ({len(req.team_changes)} changes)',
        )

    @packet_handler(2599)
    async def handle_citadel_round_clear(self, correlation, body):
        # eEGS_CITADEL_ROUND_CLEAR_REQ (0x007A4D80) -> 2600 eEGS_CITADEL_ROUND_CLEAR_ACK (0x0075BF20).
        req = CitadelRoundClearReq.decode(body)
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        await self.reply(
            CitadelRoundClearAck(result=results.INVALID_STATE, next_round=req.cur_round + 1),
            correlation, note=f'citadel round clear ack (next={req.cur_round + 1})',
        )
