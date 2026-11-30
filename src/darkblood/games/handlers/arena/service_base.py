"""Shared state and cross-mixin helpers of the arena service, declared for type
checking: ArenaHandlers initialises the state and implements the helpers."""
from typing import TYPE_CHECKING, Optional, Tuple

from darkblood.games.handlers.base import BaseDomainService
from darkblood.games.network import messages as proto

if TYPE_CHECKING:
    from darkblood.games.handlers.arena.state import ArenaState


class ArenaServiceBase(BaseDomainService):
    _current_arena_room_id: Optional[int]
    _current_arena_team_id: Optional[int]
    _current_arena_square_id: Optional[int]

    async def _send_arena_layer(self, square_id: int, layer_net_id: int, correlation: int = 0) -> None:
        await self.reply(
            proto.ArenaJoinLayerAck(
                result=0,
                arena_square_uid=square_id,
                join_layer_net_id=layer_net_id,
                join_square_uid=square_id,
            ),
            correlation, note=f'arena join layer ack (square={square_id} layer={layer_net_id})',
        )
        await self.send_msg(proto.ArenaJoinLayerNot(players=[]), note='arena join layer roster')

    if TYPE_CHECKING:
        @property
        def arena(self) -> 'ArenaState': ...
        def _get_active_char_info(self) -> Tuple[int, str, int, int]: ...
