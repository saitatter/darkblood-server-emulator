"""Cross-mixin helpers of the quest service, declared for type checking (the
promotion and objectives mixins implement them)."""
from typing import TYPE_CHECKING, Iterable, List, Optional, Tuple

from darkblood.games.handlers.base import BaseDomainService

if TYPE_CHECKING:
    from darkblood.games.network import messages as proto
    from darkblood.player_management.character_record import StoredCharacter


class QuestServiceBase(BaseDomainService):
    if TYPE_CHECKING:
        async def _grant_temp_skills(self, char: Optional['StoredCharacter'], quest_id: int, target_class: int,
                                     skill_hashes: Iterable[int]) -> 'proto.QuestSpecialInfo': ...
        def _clear_temp_skills_for_quest(
            self, char: Optional['StoredCharacter'], quest_id: int
        ) -> Tuple['proto.QuestSpecialInfo', List[Tuple[int, int]]]: ...
        async def _promote_after_quest(self, char: 'StoredCharacter', quest_id: int) -> None: ...
        async def _send_cleared_skill_quickslots(self, cleared: List[Tuple[int, int]]) -> None: ...
        async def check_quest_item_objectives(self, char: Optional['StoredCharacter'] = None) -> None: ...
