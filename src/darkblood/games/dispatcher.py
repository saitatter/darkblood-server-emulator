"""Route client JEvents to asynchronous domain handlers."""

import logging
from typing import TYPE_CHECKING, Any, Awaitable, Callable, Dict, Optional, Set, Tuple, Type, TypeVar, Union

from darkblood.core.serialization.jser import WireError

if TYPE_CHECKING:
    from darkblood.core.serialization.wire import WireMessage


logger = logging.getLogger(__name__)
Handler = Callable[[Any, int, Any], Awaitable[None]]
_F = TypeVar('_F', bound=Callable[..., Any])


def packet_handler(opcode_or_msg: Union[int, Type['WireMessage']], raw: bool = False) -> Callable[[_F], _F]:
    """Register an async controller method as the handler for an opcode or WireMessage.

    With a request class the dispatcher decodes the body and calls
    ``handler(correlation, req)``; with an int opcode, or ``raw=True``, the
    handler gets the undecoded body bytes.
    """
    opcode = getattr(opcode_or_msg, 'OPCODE', opcode_or_msg)
    if not isinstance(opcode, int):
        raise TypeError(f'packet_handler expects an int opcode or WireMessage class, got {opcode_or_msg!r}')
    request_type = None if raw or isinstance(opcode_or_msg, int) else opcode_or_msg

    def decorator(fn: _F) -> _F:
        opcodes = getattr(fn, '_packet_opcodes', ())
        setattr(fn, '_packet_opcodes', (*opcodes, opcode))
        setattr(fn, '_packet_requests', {**getattr(fn, '_packet_requests', {}), opcode: request_type})
        return fn

    return decorator


class PacketDispatcher:
    def __init__(self) -> None:
        self._handlers: Dict[int, Tuple[Optional[str], Handler, Optional[Type['WireMessage']]]] = {}

    def register_controller(self, controller_type: type, session_attr: Optional[str] = None) -> None:
        for name in dir(controller_type):
            handler = getattr(controller_type, name)
            opcodes = getattr(handler, '_packet_opcodes', None)
            if opcodes is None:
                if name.startswith('on_') and name[3:].isdigit():
                    opcodes = (int(name[3:]),)
                else:
                    continue
            for opcode in opcodes:
                if opcode in self._handlers:
                    _, previous, _ = self._handlers[opcode]
                    if previous is handler:
                        continue
                    raise ValueError(f'Opcode {opcode} registered by {previous.__qualname__} and {handler.__qualname__}')
                request_type = getattr(handler, '_packet_requests', {}).get(opcode)
                self._handlers[opcode] = (session_attr, handler, request_type)

    def routes(self) -> Dict[int, Handler]:
        """{opcode: handler function} of every registered handler."""
        return {opcode: handler for opcode, (_, handler, _) in self._handlers.items()}

    def opcodes(self) -> Set[int]:
        return set(self._handlers)

    async def dispatch(self, session: Any, opcode: int, correlation: int, body: bytes) -> None:
        route = self._handlers.get(opcode)
        if route is None:
            session.transport.record('unhandled-event', body, opcode=opcode)
            return
        session_attr, handler, request_type = route
        controller = getattr(session, session_attr) if session_attr else session
        try:
            payload = request_type.decode(body) if request_type is not None else body
            await handler(controller, correlation, payload)
        except WireError as exc:
            # Generated decoders are strict. A body that does not match its
            # schema is recorded and dropped; the connection stays open.
            logger.warning('Malformed opcode %d body (%s): %s', opcode, exc, body.hex())
            session.transport.record('bad-request', body, opcode=opcode, error=str(exc))
        except Exception:
            logger.exception('Error handling opcode %d', opcode)
            raise
