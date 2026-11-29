"""The state one game server owns: world presence, parties, personal shops and the
broker, plus the character store.

A game BootstrapServer installs a fresh GameServices when it is created, and the
managers' get() class methods return the installed instance's members, so every
server (and every headless test server) starts from clean world state without
tests resetting module globals. The character store is shared by the process: it
is bound to the database file, not to one server's state.
"""
from typing import TYPE_CHECKING, Optional

if TYPE_CHECKING:
    from darkblood.games.party import PartyManager
    from darkblood.games.stalls import BrokerManager, PersonalShopManager
    from darkblood.games.world import GameWorldManager
    from darkblood.player_management.store import SqliteCharacterStore


class GameServices:
    def __init__(self, store: Optional['SqliteCharacterStore'] = None) -> None:
        # Imported here: these modules use services.current() themselves.
        from darkblood.games.party import PartyManager
        from darkblood.games.stalls import BrokerManager, PersonalShopManager
        from darkblood.games.world import GameWorldManager

        self.world: 'GameWorldManager' = GameWorldManager()
        self.parties: 'PartyManager' = PartyManager()
        self.shops: 'PersonalShopManager' = PersonalShopManager()
        self.broker: 'BrokerManager' = BrokerManager()
        self._store = store

    @property
    def store(self) -> 'SqliteCharacterStore':
        return self._store if self._store is not None else default_store()


_default_store: Optional['SqliteCharacterStore'] = None
_current: Optional[GameServices] = None


def default_store() -> 'SqliteCharacterStore':
    """The process-wide character store (data/darkblood.db, or DARKBLOOD_DATA)."""
    global _default_store
    if _default_store is None:
        from darkblood.games.progression import refresh_character_timers
        from darkblood.player_management.store import SqliteCharacterStore

        _default_store = SqliteCharacterStore(timer_refresher=refresh_character_timers)
    return _default_store


def install(services: GameServices) -> GameServices:
    """Make `services` the ones get() returns (a game server does this on creation)."""
    global _current
    _current = services
    return services


def current() -> GameServices:
    """The installed services, created on first use outside a server (tools, unit tests)."""
    if _current is None:
        install(GameServices())
    assert _current is not None
    return _current
