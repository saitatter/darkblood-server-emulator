"""Arena: 1v1 town duels (5097-5113)."""
from __future__ import annotations

from darkblood.games.network import messages as proto
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.arena.service_base import ArenaServiceBase
from darkblood.core.network.proudnet import relay_address
from darkblood.games.handlers.skills import learned_skill_map, proficiency_values_for_char


class DuelHandlers(ArenaServiceBase):
    # 1v1 Town Duels (Opcodes 5097 - 5113)

    def _duel_peer_ack(self, ack_type, uid):
        peer = self.find_char(uid) or {}
        return ack_type(
            result=0,
            target_uid=uid,
            target_name=peer.get('name', ''),
            char_class=int(peer.get('char_class', 0)) & 0xFF,
            level=min(int(peer.get('level', 0)), 0xFF),
        )

    @packet_handler(proto.DuelRequestReq)
    async def handle_duel_request(self, correlation: int, req: proto.DuelRequestReq) -> None:
        """Opcode 5100 (eERC_DUEL_REQUEST_REQ) -> 5101 (eERC_DUEL_REQUEST_ACK).

        Client table case: 0x006D2610 -> 0x006C0A10.
        Decodes challenged target UID and delivers duel challenge confirmation.
        """
        self.transport.record('duel-request-req', req, target_uid=req.target_uid)
        ack = self._duel_peer_ack(proto.DuelRequestAck, req.target_uid)
        await self.reply(ack, correlation, note=f'duel request ack (target={req.target_uid})')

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
        ack = self._duel_peer_ack(proto.DuelRefuseAck, req.challenger_uid)
        await self.reply(ack, correlation, note=f'duel refuse ack (challenger={req.challenger_uid})')
