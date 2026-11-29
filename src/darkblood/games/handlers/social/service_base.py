"""Cross-mixin helpers of the social service, declared for type checking (the
guild founding mixin implements them; the admin and siege mixins use them)."""
from typing import TYPE_CHECKING, List, Optional, Tuple

from darkblood.games.handlers.base import BaseDomainService

if TYPE_CHECKING:
    from darkblood.core.serialization.wire import WireMessage
    from darkblood.games.network import messages as proto
    from darkblood.games.world import WorldPlayer
    from darkblood.player_management.character_record import GuildRecord, StoredCharacter


class SocialServiceBase(BaseDomainService):
    if TYPE_CHECKING:
        def _guild_of(self, char: Optional['StoredCharacter']) -> Optional['GuildRecord']: ...
        def _member_context(self, char_id: int) -> Tuple[Optional[str], Optional['StoredCharacter'], Optional['WorldPlayer']]: ...
        def _roster(self, guild: 'GuildRecord') -> List['proto.GuildMember']: ...
        async def _send_to_members(self, guild: 'GuildRecord', message: 'WireMessage',
                                   note: str, exclude: Optional[int] = None) -> None: ...
        async def _refresh_peer_view(self, player: Optional['WorldPlayer']) -> None: ...
        async def _send_history(self, guild: 'GuildRecord', entries: List['proto.GuildHistoryEntry'],
                                exclude: Optional[int] = None) -> None: ...
