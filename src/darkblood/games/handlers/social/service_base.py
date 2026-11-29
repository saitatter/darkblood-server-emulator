"""Cross-mixin helpers of the social service, declared for type checking (the
guild founding mixin implements them; the admin and siege mixins use them)."""
from typing import TYPE_CHECKING, Any, Dict, List, Optional, Tuple

from darkblood.games.handlers.base import BaseDomainService

if TYPE_CHECKING:
    from darkblood.core.serialization.wire import WireMessage
    from darkblood.games.network import messages as proto
    from darkblood.games.world import WorldPlayer
    from darkblood.player_management.character_record import StoredCharacter


class SocialServiceBase(BaseDomainService):
    if TYPE_CHECKING:
        def _guild_of(self, char: Optional['StoredCharacter']) -> Optional[Dict[str, Any]]: ...
        def _member_context(self, char_id: int) -> Tuple[Optional[str], Optional['StoredCharacter'], Optional['WorldPlayer']]: ...
        def _roster(self, guild: Dict[str, Any]) -> List['proto.GuildMember']: ...
        async def _send_to_members(self, guild: Dict[str, Any], message: 'WireMessage',
                                   note: str, exclude: Optional[int] = None) -> None: ...
        async def _refresh_peer_view(self, player: Optional['WorldPlayer']) -> None: ...
        async def _send_history(self, guild: Dict[str, Any], entries: List['proto.GuildHistoryEntry'],
                                exclude: Optional[int] = None) -> None: ...
