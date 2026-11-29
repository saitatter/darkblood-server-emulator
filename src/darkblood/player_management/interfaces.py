"""Abstract storage contracts for player/character persistence."""
from abc import ABC, abstractmethod
from typing import List, Optional, Protocol

from darkblood.player_management.character_record import StoredCharacter


class TimerRefresher(Protocol):
    def __call__(self, char: StoredCharacter, *, now: float) -> bool: ...


class ICharacterStore(ABC):
    """Abstract interface contract for character storage backends."""

    @abstractmethod
    def characters(self, account: str) -> List[StoredCharacter]:
        pass

    @abstractmethod
    def get(self, account: str, char_id: int) -> Optional[StoredCharacter]:
        pass

    @abstractmethod
    def create(self, account: str, request: dict) -> Optional[StoredCharacter]:
        pass

    @abstractmethod
    def delete(self, account: str, char_id: int) -> bool:
        pass

    @abstractmethod
    def save(self) -> None:
        pass
