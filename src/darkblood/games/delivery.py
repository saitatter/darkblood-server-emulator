"""Sending events to other connected sessions."""
import logging

from darkblood.core.serialization.jser import event

logger = logging.getLogger(__name__)


def has_connection(session) -> bool:
    return session is not None and getattr(session, 'transport', None) is not None


async def send_to(sessions, packet, note: str = None):
    """Send one event to each session, skipping sessions without a transport or
    whose connection dropped. `packet` is event bytes or a WireMessage (sent
    unsolicited, correlation 0)."""
    if hasattr(packet, 'OPCODE'):
        packet = event(packet.OPCODE, packet.encode())
    for session in sessions:
        if not has_connection(session):
            continue
        try:
            await session.transport.send_event(packet, note=note)
        except (ConnectionError, OSError) as exc:
            logger.debug('Dropped send to a closed connection (%s): %s', note, exc)
