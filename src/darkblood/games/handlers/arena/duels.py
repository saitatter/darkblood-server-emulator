"""Arena: 1v1 town duels (5097-5113)."""
from __future__ import annotations

from typing import Callable

from darkblood.core.serialization.wire import WireMessage
from darkblood.games.network import messages as proto, results
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.arena.service_base import ArenaServiceBase
from darkblood.core.network.proudnet import relay_address
from darkblood.games.handlers.skills import learned_skill_map, proficiency_values_for_char


class DuelHandlers(ArenaServiceBase):
    # 1v1 Town Duels (Opcodes 5097 - 5113)

    async def _deliver_duel_dialog(self, ack_type: Callable[..., WireMessage],
                                   target_uid: int, correlation: int, note: str) -> None:
        world = self.transport.server.services.world
        sender = world.get_player(self.char_id)
        target = world.get_player(self.char_id_from_uid(target_uid))
        if (sender is None or sender.session is not self.session or target is None
                or target is sender or not target.online
                or (sender.square_id, sender.layer_id) != (target.square_id, target.layer_id)
                or sender.session.dungeon.in_dungeon or target.session.dungeon.in_dungeon):
            await self.reply(ack_type(result=results.NO_EXIST_CHAR, target_uid=target_uid),
                             correlation, note=f'{note} refused (target={target_uid})')
            return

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

        Client table case: 0x006D2610 -> 0x006CBE60.
        Initializes duel combat session between two players and starts countdown.
        """
        self.transport.record('duel-start-req', req, opponent_uid=req.opponent_uid)
        me = self.current_char() or {}
        opponent = self.find_char(req.opponent_uid) or {}
        ack = proto.DuelStartAck(
            result=0,
            challenger_skills=learned_skill_map(me.get('skills', {})),
            champion_skills=learned_skill_map(opponent.get('skills', {})),
            challenger_proficiency=proficiency_values_for_char(me),
            champion_proficiency=proficiency_values_for_char(opponent),
            challenger_level=min(int(me.get('level', 1)), 0xFF),
            champion_level=min(int(opponent.get('level', 1)), 0xFF),
            relay=relay_address(),
        )
        await self.reply(ack, correlation, note=f'duel start ack (opponent={req.opponent_uid})')
        not_start = proto.DuelStartNot()
        await self.send_msg(not_start, note=f'duel start not (opponent={req.opponent_uid})')

    @packet_handler(proto.DuelResultReq)
    async def handle_duel_result(self, correlation: int, req: proto.DuelResultReq) -> None:
        """Opcode 5105 (eERC_DUEL_RESULT_REQ) -> 5106 (eERC_DUEL_RESULT_ACK).

        Client table case: 0x006D2610 -> 0x006CC6B0.
        Records duel winner/loser and displays victory/defeat banner.
        """
        self.transport.record('duel-result-req', req, winner=req.winner_uid, loser=req.loser_uid)
        ack = proto.DuelResultAck(result=0)
        await self.reply(ack, correlation, note='duel result ack')

    @packet_handler(proto.DuelRefuseReq)
    async def handle_duel_refuse(self, correlation: int, req: proto.DuelRefuseReq) -> None:
        """Opcode 5112 (eERC_DUEL_REFUSE_REQ) -> 5113 (eERC_DUEL_REFUSE_ACK).

        Client table case: 0x006D2610 -> 0x006B4120.
        Notifies challenger that the challenge was declined.
        """
        self.transport.record('duel-refuse-req', req, challenger_uid=req.challenger_uid)
        await self._deliver_duel_dialog(proto.DuelRefuseAck, req.challenger_uid, correlation, 'duel refusal')
