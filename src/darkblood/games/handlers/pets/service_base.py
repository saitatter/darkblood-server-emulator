"""Cross-mixin helpers of the pet service, declared for type checking."""
from typing import TYPE_CHECKING, Any, Dict, Optional

from darkblood.games.handlers.base import BaseDomainService

if TYPE_CHECKING:
    from darkblood.player_management.character_record import StoredCharacter


class PetServiceBase(BaseDomainService):
    if TYPE_CHECKING:
        @staticmethod
        def _pet_for_feeding(char: 'StoredCharacter') -> Optional[Dict[str, Any]]: ...
