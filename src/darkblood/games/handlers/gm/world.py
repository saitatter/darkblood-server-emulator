"""GM cheats on guilds, arena, other players, teleports, teaching and billing."""
import time

from darkblood.core.network.proudnet import square_uid
from darkblood.games.world import GameWorldManager
from darkblood.games.network import results
from darkblood.games.dispatcher import packet_handler
from darkblood.games.network.messages.gm import (
    AcknowledgeTeleportNot,
    ArenaGradeInfo,
    CheatArenaLevelUpAck,
    CheatArenaLevelUpReq,
    CheatBillingCashChangeAck,
    CheatBillingCashChangeReq,
    CheatInsertPvpPointAck,
    CheatInsertPvpPointReq,
    CheatKickCharReq,
    CheatRequestTeleportNot,
    CheatTeachingChangeInfoAck,
    CheatTeachingChangeInfoReq,
    CheatVisibleChangeAck,
    CheatVisibleChangeReq,
    CheatChangeValidGuildCountAck,
    CheatChangeValidGuildCountReq,
    CheatGuildAddPointAck,
    CheatGuildAddPointReq,
    CheatGuildAllSkillInitAck,
    CheatGuildAllSkillInitReq,
    CheatGuildBrokerExitAck,
    CheatGuildBrokerExitReq,
    CheatGuildBrokerRewardAck,
    CheatGuildBrokerRewardReq,
    CheatGuildDismissalFinishAck,
    CheatGuildDismissalFinishReq,
    CheatGuildFalloutFinishAck,
    CheatGuildFalloutFinishReq,
    CheatGuildLevelAck,
    CheatGuildLevelReq,
    CheatIndulgenceTimeChangeReq,
    CheatSecondPassDeleteAck,
    CheatSecondPassDeleteReq,
    CheatSummonRequestNot,
)


class GmWorldHandlers:
    @packet_handler(CheatGuildFalloutFinishReq)
    async def handle_cheat_guild_fallout_finish(self, correlation: int, body: bytes):
        await self.reply(CheatGuildFalloutFinishAck(result=0), correlation, note='cheat guild fallout finish ack')

    @packet_handler(CheatGuildDismissalFinishReq)
    async def handle_cheat_guild_dismissal_finish(self, correlation: int, body: bytes):
        await self.reply(CheatGuildDismissalFinishAck(result=0), correlation, note='cheat guild dismissal finish ack')

    @packet_handler(CheatGuildAddPointReq)
    async def handle_cheat_guild_add_point(self, correlation: int, body: bytes):
        req = CheatGuildAddPointReq.decode(body)
        char = self.current_char()
        if char is not None:
            char['guild_points'] = int(char.get('guild_points', 0)) + req.points
            self.save_char()
        await self.reply(CheatGuildAddPointAck(result=0), correlation,
                         note=f'cheat guild add point ack ({req.points})')

    @packet_handler(CheatGuildLevelReq)
    async def handle_cheat_guild_level(self, correlation: int, body: bytes):
        req = CheatGuildLevelReq.decode(body)
        char = self.current_char()
        if char is not None:
            char['guild_level'] = req.level
            self.save_char()
        await self.reply(CheatGuildLevelAck(result=0, level=req.level), correlation,
                         note=f'cheat guild level ack (lv={req.level})')

    @packet_handler(CheatGuildAllSkillInitReq)
    async def handle_cheat_guild_all_skill_init(self, correlation: int, body: bytes):
        char = self.current_char()
        if char is not None:
            char['guild_skills'] = {}
            self.save_char()
        await self.reply(CheatGuildAllSkillInitAck(result=0), correlation, note='cheat guild skill init ack')

    @packet_handler(CheatGuildBrokerExitReq)
    async def handle_cheat_guild_broker_exit(self, correlation: int, body: bytes):
        await self.reply(CheatGuildBrokerExitAck(result=0), correlation, note='cheat guild broker exit ack')

    @packet_handler(CheatGuildBrokerRewardReq)
    async def handle_cheat_guild_broker_reward(self, correlation: int, body: bytes):
        await self.reply(CheatGuildBrokerRewardAck(result=0), correlation, note='cheat guild broker reward ack')

    @packet_handler(CheatChangeValidGuildCountReq)
    async def handle_cheat_change_valid_guild_count(self, correlation: int, body: bytes):
        await self.reply(CheatChangeValidGuildCountAck(result=0), correlation,
                         note='cheat change valid guild count ack')

    @packet_handler(CheatSummonRequestNot)
    async def handle_cheat_summon_request(self, correlation: int, body: bytes):
        req = CheatSummonRequestNot.decode(body)
        self.transport.record('cheat-summon-req', body, target=req.target_nick, x=req.pos_x, y=req.pos_y)

    def _online_player(self, nick: str):
        nick = (nick or '').strip().lower()
        world = GameWorldManager.get()
        return next((p for p in world.players.values()
                     if str((p.char_data or {}).get('name', '')).lower() == nick), None)

    @packet_handler(CheatVisibleChangeReq)
    async def handle_cheat_visible_change(self, correlation: int, body: bytes):
        # showme / hideme (2260 -> 2261 bIsHide).
        req = CheatVisibleChangeReq.decode(body)
        char = self.current_char()
        if char is not None:
            char['gm_hidden'] = not req.visible
            self.save_char()
        await self.reply(CheatVisibleChangeAck(result=0, is_hide=not req.visible), correlation,
                         note=f'cheat visible change ack (visible={req.visible})')

    @packet_handler(CheatRequestTeleportNot)
    async def handle_cheat_request_teleport(self, correlation: int, body: bytes):
        # movetouser <name> (2274 -> 2275 with the target's position and layer).
        req = CheatRequestTeleportNot.decode(body)
        target = self._online_player(req.target_nick)
        if target is None:
            await self.send_msg(AcknowledgeTeleportNot(result=results.NO_EXIST_CHAR),
                                note=f'cheat teleport refused ({req.target_nick} offline)')
            return
        await self.send_msg(AcknowledgeTeleportNot(result=0, char_id=int(target.char_id), pos_x=target.x,
                                                   pos_y=target.y, layer_net_id=target.layer_id,
                                                   square_uid=square_uid(target.square_id)),
                            note=f'cheat teleport to {req.target_nick}')

    @packet_handler(CheatKickCharReq)
    async def handle_cheat_kick_char(self, correlation: int, body: bytes):
        # kick <name> (2277): close the target's connection. No ACK in the client.
        req = CheatKickCharReq.decode(body)
        target = self._online_player(req.target_nick)
        writer = getattr(getattr(getattr(target, 'session', None), 'transport', None), 'writer', None)
        self.transport.record('cheat-kick', body, target=req.target_nick, found=target is not None)
        if writer is not None:
            writer.close()

    def _arena_info(self, char):
        return ArenaGradeInfo(exp=int(char.get('arena_exp', 0)), level=int(char.get('arena_level', 0)),
                              pvp_point_total=int(char.get('pvp_points', 0)), pvp_point_used=0)

    @packet_handler(CheatArenaLevelUpReq)
    async def handle_cheat_arena_level_up(self, correlation: int, body: bytes):
        # arenagrade <level> <exp_percent> (2312 -> 2313 jInfo). EXP is stored as the
        # percentage given (its scale in jInfo +0x04 is not recovered).
        req = CheatArenaLevelUpReq.decode(body)
        char = self.current_char()
        if char is None:
            await self.reply(CheatArenaLevelUpAck(result=results.NO_EXIST_CHAR), correlation)
            return
        char['arena_level'] = max(0, int(req.level))
        char['arena_exp'] = max(0, int(req.exp_percent))
        self.save_char()
        await self.reply(CheatArenaLevelUpAck(result=0, info=self._arena_info(char)), correlation,
                         note=f'cheat arena grade ack (lv={req.level} exp={req.exp_percent})')

    @packet_handler(CheatInsertPvpPointReq)
    async def handle_cheat_insert_pvp_point(self, correlation: int, body: bytes):
        # arenapoint <points> (2316 -> 2317 nCurPVPPoint); the same total 2068 sends.
        req = CheatInsertPvpPointReq.decode(body)
        char = self.current_char()
        total = 0
        if char is not None:
            total = max(0, int(char.get('pvp_points', 0)) + int(req.points))
            char['pvp_points'] = total
            self.save_char()
        await self.reply(CheatInsertPvpPointAck(result=0, cur_pvp_point=total), correlation,
                         note=f'cheat pvp point ack (+{req.points} = {total})')

    @packet_handler(CheatBillingCashChangeReq)
    async def handle_cheat_billing_cash_change(self, correlation: int, body: bytes):
        # cash <amount> (2396 -> 2397 nCurCash): the account's Cash Shop balance.
        req = CheatBillingCashChangeReq.decode(body)
        cash = self.store().add_account_cash(self.account, int(req.amount))
        await self.reply(CheatBillingCashChangeAck(result=0, cur_cash=cash), correlation,
                         note=f'cheat cash +{req.amount} = {cash}')

    @packet_handler(CheatTeachingChangeInfoReq)
    async def handle_cheat_teaching_change_info(self, correlation: int, body: bytes):
        # teachinfo <novice|request>,<on|off> (2670 -> 2671 bNovice >> bRequest).
        # kind 0 = novice, 1 = request (inferred from the argument order).
        req = CheatTeachingChangeInfoReq.decode(body)
        char = self.current_char() or {}
        key = 'teach_novice' if int(req.kind) == 0 else 'teach_request'
        if char:
            char[key] = bool(req.on)
            self.save_char()
        await self.reply(CheatTeachingChangeInfoAck(result=0, novice=bool(char.get('teach_novice')),
                                                    request=bool(char.get('teach_request'))), correlation,
                         note=f'cheat teach info {key}={req.on}')

    @packet_handler(CheatIndulgenceTimeChangeReq)
    async def handle_cheat_indulgence_time_change(self, correlation: int, body: bytes):
        req = CheatIndulgenceTimeChangeReq.decode(body)
        self.transport.record('cheat-indulgence-time', body, time_val=req.time_val)

    @packet_handler(CheatSecondPassDeleteReq)
    async def handle_cheat_second_pass_delete(self, correlation: int, body: bytes):
        await self.reply(CheatSecondPassDeleteAck(result=0), correlation, note='cheat second pass delete ack')
