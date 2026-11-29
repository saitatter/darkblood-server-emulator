"""Sending events to other connected sessions."""
import logging
from typing import TYPE_CHECKING, Any, Dict, Iterable, Iterator, Optional, Protocol, Union

from darkblood.core.serialization.jser import event

if TYPE_CHECKING:
    from darkblood.core.serialization.wire import WireMessage
    from darkblood.games.handlers.arena.state import ArenaState
    from darkblood.games.handlers.dungeon.rooms import DungeonRoom
    from darkblood.games.life_targets import LifeTargetState
    from darkblood.games.services import GameServices

logger = logging.getLogger(__name__)


class GameHost(Protocol):
    @property
    def arena(self) -> 'ArenaState': ...

    @property
    def dungeon_rooms(self) -> Dict[int, 'DungeonRoom']: ...

    @property
    def room_ids(self) -> Iterator[int]: ...

    @property
    def life_targets(self) -> 'LifeTargetState': ...

    @property
    def services(self) -> 'GameServices': ...


class GameTransport(Protocol):
    @property
    def server(self) -> GameHost: ...

    def record(self, event: str, data: Union[bytes, bytearray, 'WireMessage'] = b'', **extra: object) -> None: ...

    async def send_event(self, event_bytes: bytes, note: Optional[str] = None) -> None: ...


def has_connection(session: Any) -> bool:
    return session is not None and getattr(session, 'transport', None) is not None


async def send_to(sessions: Iterable[Any], packet: Union[bytes, 'WireMessage'], note: Optional[str] = None) -> None:
    """Send one event to each session, skipping sessions without a transport or
    whose connection dropped. `packet` is event bytes or a WireMessage (sent
    unsolicited, correlation 0)."""
    if not isinstance(packet, (bytes, bytearray)):
        packet = event(getattr(packet, 'OPCODE'), packet.encode())  # messages have OPCODE; structs do not
    for session in sessions:
        if not has_connection(session):
            continue
        try:
            await session.transport.send_event(packet, note=note)
        except (ConnectionError, OSError) as exc:
            logger.debug('Dropped send to a closed connection (%s): %s', note, exc)
