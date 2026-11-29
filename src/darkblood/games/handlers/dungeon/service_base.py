"""Shared state and cross-mixin helpers of the dungeon service, declared for type
checking: DungeonHandlers initialises the state and the mixins implement the helpers."""
from typing import Dict, List, Optional, Set, TYPE_CHECKING, Tuple, Union

from darkblood.games.handlers.base import BaseDomainService

if TYPE_CHECKING:
    from darkblood.core.serialization.wire import WireMessage
    from darkblood.games.game_data.world import Monster
    from darkblood.games.handlers.dungeon.rooms import DungeonRoom
    from darkblood.games.session import GameSession
    from darkblood.player_management.character_record import StoredCharacter


DungeonRunMember = Tuple['GameSession', 'StoredCharacter']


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
    visited_dungeon_layers: Set[int]
    reward_card: Optional[Tuple[int, str, int, int]]
    reward_cards_claimed: Set[int]
    floor_drops: Dict[int, str]
    floor_gold: Dict[int, int]
    next_drop_uid: int
    _finish_game_reply: Optional[Tuple[int, bytes]]

    if TYPE_CHECKING:
        async def _reply_and_sync(self, message: 'WireMessage', correlation: int, note: str, sync_note: str,
                                  sync: bool = True) -> None: ...
        def _current_char(self) -> Optional['StoredCharacter']: ...
        def _shared_run(self) -> Optional['DungeonRoom']: ...
        def _run_members(self) -> List[DungeonRunMember]: ...
        def _loot_holder(self) -> Union['DungeonRoom', 'DungeonServiceBase']: ...
        async def _drop_loot(self, source_id: int, monster: 'Monster', char: 'StoredCharacter') -> None: ...
        async def _consume_session_stress(self, session: 'GameSession', amount: Optional[int] = None) -> None: ...
        def _reset_dungeon_stats(self) -> None: ...
