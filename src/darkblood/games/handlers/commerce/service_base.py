"""Shared state and cross-mixin helpers of the commerce service, declared for type
checking: CommerceHandlers initialises the state and the mixins implement the helpers."""
from typing import TYPE_CHECKING, Any, Dict, Optional, Tuple

from darkblood.games.handlers.base import BaseDomainService
from darkblood.player_management.character_record import StoredCharacter


class CommerceServiceBase(BaseDomainService):
    _repurchase_items_by_character: Dict[int, Dict[int, Tuple[Dict[str, Any], int, int]]]

    if TYPE_CHECKING:
        def _shop_char(self) -> Optional[StoredCharacter]: ...
