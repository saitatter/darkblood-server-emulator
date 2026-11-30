"""Arena: Rock-paper-scissors minigame (GBB, 2715-2720)."""
from __future__ import annotations

import random
from darkblood.games.network import messages as proto, results
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.arena.service_base import ArenaServiceBase


class GbbHandlers(ArenaServiceBase):
    # Rock-Paper-Scissors Minigame (GBB: Opcodes 2715 - 2720)

    @packet_handler(proto.MinigameGbbStartReq)
    async def handle_minigame_gbb_start(self, correlation: int, req: proto.MinigameGbbStartReq) -> None:
        """Opcode 2715 (eEGS_MINIGAME_GBB_START_REQ, 0x007A8280) -> 2716."""
        await self.reply(proto.MinigameGbbStartAck(result=0), correlation, note='minigame gbb start ack')

    @packet_handler(proto.GbbChallengeReq)
    async def handle_gbb_challenge(self, correlation: int, req: proto.GbbChallengeReq) -> None:
        """Opcode 2717 (eEGS_GBB_CHALLENGE_REQ, 0x007A8300) -> 2718."""
        if not 0 <= req.choice <= 2:
            await self.reply(proto.GbbChallengeAck(result=results.INVALID_STATE), correlation,
                             note='gbb challenge refused (invalid choice)')
            return
        server_choice = random.randint(0, 2)
        if req.choice == server_choice:
            outcome = 0  # draw
        elif (req.choice - server_choice) % 3 == 1:
            outcome = 1  # win
        else:
            outcome = 2  # lose
        await self.reply(proto.GbbChallengeAck(result=0, server_choice=server_choice, outcome=outcome),
                         correlation, note=f'gbb challenge ack (user={req.choice} srv={server_choice} out={outcome})')

    @packet_handler(proto.GbbGiveupReq)
    async def handle_gbb_giveup(self, correlation: int, req: proto.GbbGiveupReq) -> None:
        """Opcode 2719 (eEGS_GBB_GIVEUP_REQ, 0x007A83A0) -> 2720."""
        await self.reply(proto.GbbGiveupAck(result=0), correlation, note='gbb giveup ack')
