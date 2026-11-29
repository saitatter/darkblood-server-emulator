"""GM cheats on guilds, arena, other players, teleports, teaching and billing."""

from typing import Any, Dict, Optional, cast
from darkblood.core.network.proudnet import square_uid
from darkblood.games.world import GameWorldManager, WorldPlayer
from darkblood.games.network import results
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.base import BaseDomainService
from darkblood.games.network import messages as proto
from darkblood.player_management.character_record import StoredCharacter


class GmWorldHandlers(BaseDomainService):
    @packet_handler(proto.CheatGuildFalloutFinishReq)
    async def handle_cheat_guild_fallout_finish(self, correlation: int, req: proto.CheatGuildFalloutFinishReq) -> None:
        await self.reply(proto.CheatGuildFalloutFinishAck(result=0), correlation, note='cheat guild fallout finish ack')

    @packet_handler(proto.CheatGuildDismissalFinishReq)
    async def handle_cheat_guild_dismissal_finish(self, correlation: int, req: proto.CheatGuildDismissalFinishReq) -> None:
        await self.reply(proto.CheatGuildDismissalFinishAck(result=0), correlation, note='cheat guild dismissal finish ack')

    @packet_handler(proto.CheatGuildAddPointReq)
    async def handle_cheat_guild_add_point(self, correlation: int, req: proto.CheatGuildAddPointReq) -> None:
        char = self.current_char()
        if char is not None:
            char['guild_points'] = int(char.get('guild_points', 0)) + req.points
            self.save_char()
        await self.reply(proto.CheatGuildAddPointAck(result=0), correlation,
                         note=f'cheat guild add point ack ({req.points})')

    @packet_handler(proto.CheatGuildLevelReq)
    async def handle_cheat_guild_level(self, correlation: int, req: proto.CheatGuildLevelReq) -> None:
        char = self.current_char()
        if char is not None:
            char['guild_level'] = req.level
            self.save_char()
        await self.reply(proto.CheatGuildLevelAck(result=0, level=req.level), correlation,
                         note=f'cheat guild level ack (lv={req.level})')

    @packet_handler(proto.CheatGuildAllSkillInitReq)
    async def handle_cheat_guild_all_skill_init(self, correlation: int, req: proto.CheatGuildAllSkillInitReq) -> None:
        char = self.current_char()
        if char is not None:
            char['guild_skills'] = {}
            self.save_char()
        await self.reply(proto.CheatGuildAllSkillInitAck(result=0), correlation, note='cheat guild skill init ack')

    @packet_handler(proto.CheatGuildBrokerExitReq)
    async def handle_cheat_guild_broker_exit(self, correlation: int, req: proto.CheatGuildBrokerExitReq) -> None:
        await self.reply(proto.CheatGuildBrokerExitAck(result=0), correlation, note='cheat guild broker exit ack')

    @packet_handler(proto.CheatGuildBrokerRewardReq)
    async def handle_cheat_guild_broker_reward(self, correlation: int, req: proto.CheatGuildBrokerRewardReq) -> None:
        await self.reply(proto.CheatGuildBrokerRewardAck(result=0), correlation, note='cheat guild broker reward ack')

    @packet_handler(proto.CheatChangeValidGuildCountReq, raw=True)
    async def handle_cheat_change_valid_guild_count(self, correlation: int, body: bytes) -> None:
        await self.reply(proto.CheatChangeValidGuildCountAck(result=0), correlation,
                         note='cheat change valid guild count ack')

    @packet_handler(proto.CheatSummonRequestNot)
    async def handle_cheat_summon_request(self, correlation: int, req: proto.CheatSummonRequestNot) -> None:
        self.transport.record('cheat-summon-req', req, target=req.target_nick, x=req.pos_x, y=req.pos_y)

    def _online_player(self, nick: str) -> Optional[WorldPlayer]:
        nick = (nick or '').strip().lower()
        world = GameWorldManager.get()
        return next((p for p in world.players.values()
                     if str((p.char_data or {}).get('name', '')).lower() == nick), None)

    @packet_handler(proto.CheatVisibleChangeReq)
    async def handle_cheat_visible_change(self, correlation: int, req: proto.CheatVisibleChangeReq) -> None:
        # showme / hideme (2260 -> 2261 bIsHide).
        char = self.current_char()
        if char is not None:
            char['gm_hidden'] = not req.visible
            self.save_char()
        await self.reply(proto.CheatVisibleChangeAck(result=0, is_hide=not req.visible), correlation,
                         note=f'cheat visible change ack (visible={req.visible})')

    @packet_handler(proto.CheatRequestTeleportNot)
    async def handle_cheat_request_teleport(self, correlation: int, req: proto.CheatRequestTeleportNot) -> None:
        # movetouser <name> (2274 -> 2275 with the target's position and layer).
        target = self._online_player(req.target_nick)
        if target is None:
            await self.send_msg(proto.AcknowledgeTeleportNot(result=results.NO_EXIST_CHAR),
                                note=f'cheat teleport refused ({req.target_nick} offline)')
            return
        await self.send_msg(proto.AcknowledgeTeleportNot(result=0, char_uid=int(target.char_id), pos_x=target.x,
                                                   pos_y=target.y, layer_net_id=target.layer_id,
                                                   square_uid=square_uid(target.square_id)),
                            note=f'cheat teleport to {req.target_nick}')

    @packet_handler(proto.CheatKickCharReq)
    async def handle_cheat_kick_char(self, correlation: int, req: proto.CheatKickCharReq) -> None:
        # kick <name> (2277): close the target's connection. No ACK in the client.
        target = self._online_player(req.target_nick)
        writer = getattr(getattr(getattr(target, 'session', None), 'transport', None), 'writer', None)
        self.transport.record('cheat-kick', req, target=req.target_nick, found=target is not None)
        if writer is not None:
            writer.close()

    def _arena_info(self, char: StoredCharacter) -> proto.ArenaGradeInfo:
        return proto.ArenaGradeInfo(exp=int(char['arena_exp']), level=int(char['arena_level']),
                              pvp_point_total=int(char['pvp_points']), pvp_point_used=0)

    @packet_handler(proto.CheatArenaLevelUpReq)
    async def handle_cheat_arena_level_up(self, correlation: int, req: proto.CheatArenaLevelUpReq) -> None:
        # arenagrade <level> <exp_percent> (2312 -> 2313 jInfo). EXP is stored as the
        # percentage given (its scale in jInfo +0x04 is not recovered).
        char = await self.require_char(correlation, proto.CheatArenaLevelUpAck)
        if char is None:
            return
        char['arena_level'] = max(0, int(req.level))
        char['arena_exp'] = max(0, int(req.exp_percent))
        self.save_char()
        await self.reply(proto.CheatArenaLevelUpAck(result=0, info=self._arena_info(char)), correlation,
                         note=f'cheat arena grade ack (lv={req.level} exp={req.exp_percent})')

    @packet_handler(proto.CheatInsertPvpPointReq)
    async def handle_cheat_insert_pvp_point(self, correlation: int, req: proto.CheatInsertPvpPointReq) -> None:
        # arenapoint <points> (2316 -> 2317 nCurPVPPoint); the same total 2068 sends.
        char = self.current_char()
        total = 0
        if char is not None:
            total = max(0, int(char['pvp_points']) + int(req.points))
            char['pvp_points'] = total
            self.save_char()
        await self.reply(proto.CheatInsertPvpPointAck(result=0, cur_pvp_point=total), correlation,
                         note=f'cheat pvp point ack (+{req.points} = {total})')

    @packet_handler(proto.CheatBillingCashChangeReq)
    async def handle_cheat_billing_cash_change(self, correlation: int, req: proto.CheatBillingCashChangeReq) -> None:
        # cash <amount> (2396 -> 2397 nCurCash): the account's Cash Shop balance.
        cash = self.store().add_account_cash(self.account, int(req.amount))
        await self.reply(proto.CheatBillingCashChangeAck(result=0, cur_cash=cash), correlation,
                         note=f'cheat cash +{req.amount} = {cash}')

    @packet_handler(proto.CheatTeachingChangeInfoReq)
    async def handle_cheat_teaching_change_info(self, correlation: int, req: proto.CheatTeachingChangeInfoReq) -> None:
        # teachinfo <novice|request>,<on|off> (2670 -> 2671 bNovice >> bRequest).
        # kind 0 = novice, 1 = request (inferred from the argument order).
        char = self.current_char() or {}
        key = 'teach_novice' if int(req.kind) == 0 else 'teach_request'
        if char:
            cast(Dict[str, Any], char)[key] = bool(req.on)
            self.save_char()
        await self.reply(proto.CheatTeachingChangeInfoAck(result=0, novice=bool(char.get('teach_novice')),
                                                    request=bool(char.get('teach_request'))), correlation,
                         note=f'cheat teach info {key}={req.on}')

    @packet_handler(proto.CheatIndulgenceTimeChangeReq)
    async def handle_cheat_indulgence_time_change(self, correlation: int, req: proto.CheatIndulgenceTimeChangeReq) -> None:
        self.transport.record('cheat-indulgence-time', req, time_val=req.time_val)

    @packet_handler(proto.CheatSecondPassDeleteReq)
    async def handle_cheat_second_pass_delete(self, correlation: int, req: proto.CheatSecondPassDeleteReq) -> None:
        await self.reply(proto.CheatSecondPassDeleteAck(result=0), correlation, note='cheat second pass delete ack')
