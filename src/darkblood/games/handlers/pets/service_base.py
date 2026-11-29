"""Cross-mixin helpers of the pet service, declared for type checking."""
from typing import TYPE_CHECKING, Any, Optional

from darkblood.games.handlers.base import BaseDomainService


class PetServiceBase(BaseDomainService):
    if TYPE_CHECKING:
        @staticmethod
        def _pet_for_feeding(char: Any) -> Optional[dict]: ...
