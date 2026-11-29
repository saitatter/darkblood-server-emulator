"""Shared access to the owning game session."""
from typing import TYPE_CHECKING, Any, Callable, Optional

from darkblood.core.serialization.jser import event
from darkblood.core.serialization.wire import WireMessage
from darkblood.games import delivery

if TYPE_CHECKING:  # session imports every handler module
    from darkblood.games.session import GameSession
    from darkblood.player_management.character_record import StoredCharacter
    from darkblood.player_management.store import SqliteCharacterStore
from darkblood.core.network.proudnet import SQUARE_UID_MASK


class BaseDomainService:
    def __init__(self, session: 'GameSession') -> None:
        self.session = session

    @property
    def transport(self) -> delivery.GameTransport:
        return self.session.transport

    @property
    def account(self) -> str:
        return self.session.account

    @property
    def char_id(self) -> int:
        return self.session.char_id

    def current_char(self) -> Optional['StoredCharacter']:
        return self.session.current_char()

    async def require_char(self, correlation: int, ack_type: Callable[..., WireMessage],
                           **fields: Any) -> Optional['StoredCharacter']:
        """The active character, or None after answering `ack_type` with
        JERI_NO_EXIST_CHAR (plus `fields`) because none is selected."""
        char = self.current_char()
        if char is None:
            from darkblood.games.network import results
            await self.reply(ack_type(result=results.NO_EXIST_CHAR, **fields), correlation,
                             note=f'{ack_type.__name__} refused (no character)')
        return char

    def store(self) -> 'SqliteCharacterStore':
        return self.session.store()

    @staticmethod
    def char_id_from_uid(uid: Optional[int]) -> int:
        """Character id inside a client UID.

        Peers are announced with the server key (31) in bits 54-58, so the
        client sends e.g. 0x07C0000000000001 for character 1. Live 2026-11-21:
        the unmasked lookup found no player, so no 5051 reached the invitee.
        """
        return int(uid) & SQUARE_UID_MASK if uid and uid > 0 else int(uid or 0)

    def find_char(self, uid: Optional[int]) -> Optional['StoredCharacter']:
        """Stored character dict for a client UID (any account), or None."""
        _, char = self.store().get_by_id(self.char_id_from_uid(uid))
        return char

    def save_char(self) -> None:
        """Persist only the active character when one is selected, else fall back to full save."""
        if self.session.active_char_id is not None:
            self.store().save_char(self.account, self.session.active_char_id)
        else:
            self.store().save()

    async def reply(self, message: WireMessage, correlation: int = 0, note: Optional[str] = None, compress: bool = False,
                    opcode: Optional[int] = None) -> None:
        """Encode a typed WireMessage and send it as a JEvent reply. `opcode`
        overrides message.OPCODE for a layout the client reads under two opcodes."""
        await self.transport.send_event(
            event(message.OPCODE if opcode is None else opcode, message.encode(), correlation, compress=compress),
            note=note,
        )

    send_to = staticmethod(delivery.send_to)

    async def send_msg(self, message: WireMessage, note: Optional[str] = None, compress: bool = False) -> None:
        """Encode a typed WireMessage (using its OPCODE) and send it as an unsolicited notice."""
        await self.reply(message, correlation=0, note=note, compress=compress)
