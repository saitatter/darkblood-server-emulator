"""Shared state and cross-mixin helpers of the arena service, declared for type
checking: ArenaHandlers initialises the state and implements the helpers."""
from typing import TYPE_CHECKING, Optional, Tuple

from darkblood.games.handlers.base import BaseDomainService

if TYPE_CHECKING:
    from darkblood.games.handlers.arena.state import ArenaState


class ArenaServiceBase(BaseDomainService):
    _current_arena_room_id: Optional[int]
    _current_arena_team_id: Optional[int]
    _current_arena_square_id: Optional[int]

    if TYPE_CHECKING:
        @property
        def arena(self) -> 'ArenaState': ...
        def _get_active_char_info(self) -> Tuple[int, str, int, int]: ...
