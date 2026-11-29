"""Shared state and cross-mixin helpers of the dungeon service, declared for type
checking: DungeonHandlers initialises the state and the mixins implement the helpers."""
from typing import Any, Optional, Set, TYPE_CHECKING, Tuple

from darkblood.games.handlers.base import BaseDomainService

if TYPE_CHECKING:
    from darkblood.games.handlers.dungeon.rooms import DungeonRoom


class DungeonServiceBase(BaseDomainService):
    room: Optional['DungeonRoom']
    gate_id: str
    map_code: str
    in_dungeon: bool
    dungeon_cleared: bool
    die_count: int
    dungeon_kill_count: int
    dungeon_score: int
    dungeon_exp: int
    visited_dungeon_layers: Set[Any]
    reward_card: Any
    reward_cards_claimed: Set[Any]
    _finish_game_reply: Optional[Tuple[int, bytes]]

    if TYPE_CHECKING:
        async def _reply_and_sync(self, message: Any, correlation: int, note: str, sync_note: str,
                                  sync: bool = True) -> None: ...
        def _current_char(self) -> Optional[dict]: ...
        def _shared_run(self) -> Any: ...
        def _run_members(self) -> Any: ...
        def _loot_holder(self) -> Any: ...
        def _drop_loot(self, *args: Any, **kwargs: Any) -> Any: ...
        def _consume_session_stress(self, *args: Any, **kwargs: Any) -> Any: ...
        def _reset_dungeon_stats(self) -> None: ...
