"""Arena: 1v1 town duels (5097-5113)."""
from __future__ import annotations

from typing import Callable, Optional

from darkblood.core.serialization.wire import WireMessage
from darkblood.games.network import messages as proto, results
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.arena.service_base import ArenaServiceBase
from darkblood.games.handlers.arena.state import ActiveDuel
from darkblood.core.network.proudnet import relay_address
from darkblood.games.handlers.skills import learned_skill_map, proficiency_values_for_char
from darkblood.games.world import WorldPlayer


class DuelHandlers(ArenaServiceBase):
    # 1v1 Town Duels (Opcodes 5097 - 5113)

    @staticmethod
    def _same_town_duelists(first: Optional[WorldPlayer], second: Optional[WorldPlayer]) -> bool:
        return (first is not None and second is not None and first is not second
                and first.online and second.online
                and (first.square_id, first.layer_id) == (second.square_id, second.layer_id)
                and not first.session.dungeon.in_dungeon and not second.session.dungeon.in_dungeon)

    async def _deliver_duel_dialog(self, ack_type: Callable[..., WireMessage],
                                   target_uid: int, correlation: int, note: str) -> None:
        world = self.transport.server.services.world
        sender = world.get_player(self.char_id)
        target = world.get_player(self.char_id_from_uid(target_uid))
        if sender is None or sender.session is not self.session or not self._same_town_duelists(sender, target):
            await self.reply(ack_type(result=results.NO_EXIST_CHAR, target_uid=target_uid),
                             correlation, note=f'{note} refused (target={target_uid})')
            return
        assert target is not None

        char = sender.char_data
        ack = ack_type(
            # The duel alarm searches the town character table by its raw ID.
            # A keyed relay UID makes the next alarm tick send 5112 immediately.
            target_uid=sender.char_id,
            target_name=char['name'],
            char_class=char['char_class'] & 0xFF,
            level=min(char['level'], 0xFF),
        )
        await self.send_to([target.session], ack, note=f'{note} (target={target_uid})')

    @packet_handler(proto.DuelRequestReq)
    async def handle_duel_request(self, correlation: int, req: proto.DuelRequestReq) -> None:
        """Opcode 5100 (eERC_DUEL_REQUEST_REQ) -> 5101 (eERC_DUEL_REQUEST_ACK).

        Client table case: 0x006D2610 -> 0x006C0A10.
        Opens the challenge dialog in the challenged player's client.
        """
        self.transport.record('duel-request-req', req, target_uid=req.target_uid)
        await self._deliver_duel_dialog(proto.DuelRequestAck, req.target_uid, correlation, 'duel challenge')

    @packet_handler(proto.DuelStartReq)
    async def handle_duel_start(self, correlation: int, req: proto.DuelStartReq) -> None:
        """Opcode 5097 (eERC_DUEL_START_REQ) -> 5098 (eERC_DUEL_START_ACK) & 5099 (DuelStartNot).

        Client table case: 0x006D2610 -> 0x006CBE60 (5098 for participants) and
        0x006CCDF0 (5099 for spectators in the same square/layer).
        """
        self.transport.record('duel-start-req', req, opponent_uid=req.opponent_uid)
        world = self.transport.server.services.world
        champion = world.get_player(self.char_id)
        challenger = world.get_player(self.char_id_from_uid(req.opponent_uid))
        if champion is None or champion.session is not self.session or not self._same_town_duelists(champion, challenger):
            await self.reply(proto.DuelStartAck(result=results.NO_EXIST_CHAR), correlation,
                             note=f'duel start refused (opponent={req.opponent_uid})')
            return
        assert challenger is not None

        arena = self.arena
        duel_uid = next(arena.duel_ids)
        arena.active_duels[duel_uid] = ActiveDuel(
            duel_uid=duel_uid,
            challenger_id=challenger.char_id,
            champion_id=champion.char_id,
            square_id=champion.square_id,
            layer_id=champion.layer_id,
        )
        duel = proto.DuelInfo(
            duel_uid=duel_uid,
            challenger_uid=challenger.char_id,
            champion_uid=champion.char_id,
            center_x=req.center_x,
            center_y=req.center_y,
        )
        ack = proto.DuelStartAck(
            result=0,
            duel=duel,
            challenger_skills=learned_skill_map(challenger.char_data.get('skills', {})),
            champion_skills=learned_skill_map(champion.char_data.get('skills', {})),
            challenger_proficiency=proficiency_values_for_char(challenger.char_data),
            champion_proficiency=proficiency_values_for_char(champion.char_data),
            challenger_level=min(int(challenger.char_data.get('level', 1)), 0xFF),
            champion_level=min(int(champion.char_data.get('level', 1)), 0xFF),
            relay=relay_address(),
        )
        await self.reply(ack, correlation, note=f'duel start ack (duel={duel_uid}, opponent={challenger.char_id})')
        await self.send_to([challenger.session], ack,
                           note=f'duel start ack to challenger (duel={duel_uid}, champion={champion.char_id})')
        spectators = [
            p.session for p in world.get_players_in_square(champion.square_id, layer_id=champion.layer_id)
            if p.online and p.char_id not in (challenger.char_id, champion.char_id)
        ]
        if spectators:
            await self.send_to(spectators, proto.DuelStartNot(duel=duel),
                               note=f'duel start not (duel={duel_uid})')

    @packet_handler(proto.DuelP2pDirectConnectResultNot)
    async def handle_duel_p2p_direct_result(self, correlation: int, req: proto.DuelP2pDirectConnectResultNot) -> None:
        # eERC_DUEL_P2P_DIRECT_CONNECT_RESULT_NOT: client reports relay/P2P connect success.
        self.transport.record('duel-p2p-direct-result', req, success=req.success)

    @packet_handler(proto.DuelResultReq)
    async def handle_duel_result(self, correlation: int, req: proto.DuelResultReq) -> None:
        """Opcode 5105 (eERC_DUEL_RESULT_REQ) -> 5106 (eERC_DUEL_RESULT_ACK).

        Client table case: 0x006D2610 -> 0x006CC6B0.
        Records duel winner/loser and broadcasts the 21-byte result to participants and spectators.
        """
        incoming = req.duel_result
        winner_id = self.char_id_from_uid(incoming.winner_uid) if incoming.winner_uid >= 0 else -1
        loser_id = self.char_id_from_uid(incoming.loser_uid) if incoming.loser_uid >= 0 else -1
        self.transport.record('duel-result-req', req, winner=winner_id, loser=loser_id,
                              end_type=incoming.end_type)
        arena = self.arena
        reported_ids = {uid for uid in (self.char_id, winner_id, loser_id) if uid >= 0}
        if incoming.duel_uid < 0:
            # The native result can omit the duel UID. Only an unambiguous match
            # involving the reporting player and any IDs supplied is eligible.
            candidates = [
                duel for duel in arena.active_duels.values()
                if reported_ids <= {duel.challenger_id, duel.champion_id}
            ]
            active = candidates[0] if len(candidates) == 1 else None
        else:
            active = arena.active_duels.get(incoming.duel_uid)

        if (active is None or not reported_ids <= {active.challenger_id, active.champion_id}
                or (winner_id >= 0 and winner_id == loser_id)):
            await self.reply(proto.DuelResultAck(result=results.INVALID_STATE), correlation,
                             note='duel result refused (invalid match or participants)')
            return

        duel_uid = active.duel_uid
        arena.active_duels.pop(duel_uid)
        if loser_id < 0 and winner_id >= 0:
            loser_id = active.champion_id if winner_id == active.challenger_id else active.challenger_id
        ack = proto.DuelResultAck(
            result=0,
            duel_result=proto.DuelResultInfo(
                winner_uid=winner_id,
                loser_uid=loser_id,
                end_type=incoming.end_type,
                duel_uid=duel_uid,
            ),
        )
        await self.reply(ack, correlation, note=f'duel result ack (duel={duel_uid})')
        world = self.transport.server.services.world
        others = [
            p.session for p in world.get_players_in_square(active.square_id, layer_id=active.layer_id)
            if p.online and p.session is not self.session
        ]
        await self.send_to(others, ack, note=f'duel result broadcast (duel={duel_uid})')

    @packet_handler(proto.DuelRefuseReq)
    async def handle_duel_refuse(self, correlation: int, req: proto.DuelRefuseReq) -> None:
        """Opcode 5112 (eERC_DUEL_REFUSE_REQ) -> 5113 (eERC_DUEL_REFUSE_ACK).

        Client table case: 0x006D2610 -> 0x006B4120.
        Notifies challenger that the challenge was declined.
        """
        self.transport.record('duel-refuse-req', req, challenger_uid=req.challenger_uid)
        await self._deliver_duel_dialog(proto.DuelRefuseAck, req.challenger_uid, correlation, 'duel refusal')
