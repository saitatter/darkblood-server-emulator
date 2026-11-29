"""Sending events to other connected sessions."""
import logging
from typing import TYPE_CHECKING, Any, Iterable, Optional, Union

from darkblood.core.serialization.jser import event

if TYPE_CHECKING:
    from darkblood.core.serialization.wire import WireMessage

logger = logging.getLogger(__name__)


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
