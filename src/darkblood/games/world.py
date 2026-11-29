"""Multi-client Game World Manager and Party Subsystem.

Coordinates town square channels, player visibility
broadcasts (Opcode 5096 UpdateCharInfoNot), layer join/leave notices (5038/5039),
and party management (Opcodes 2100-2107, 5049-5056).
"""
import logging
from dataclasses import dataclass, field
from typing import TYPE_CHECKING, Any, Dict, List, Optional, Set, Tuple

from darkblood.games.delivery import has_connection, send_to
from darkblood.core.network.proudnet import SQUARE_UID_MASK, square_uid
from darkblood.core.serialization.jser import event
from darkblood.games.entities.character import Character, layer_net_id
from darkblood.games.network import messages as proto
from darkblood.games.party import Party, PartyManager, PartyMember

if TYPE_CHECKING:
    from darkblood.player_management.character_record import StoredCharacter  # session imports world
    from darkblood.games.session import GameSession

logger = logging.getLogger(__name__)

__all__ = [
    'GameWorldManager',
    'Party',
    'PartyManager',
    'PartyMember',
    'SQUARE_UID_MASK',
    'WorldPlayer',
    'square_uid',
]


@dataclass
class WorldPlayer:
    """Connected character in the active game world."""
    session: 'GameSession'
    char_id: int
    char_data: 'StoredCharacter'
    square_id: int = 1
    layer_id: int = field(default_factory=layer_net_id)
    x: float = 0.0
    y: float = 0.0
    z: float = 0.0
    angle: float = 0.0
    # Set from 2006 until the client is ready for town peers. Live timing:
    # 5027 sent 1 ms after 2006 (before the client's 2219) was never shown;
    # 5027 at +0.9 s (after 2219, before the relay JoinGroup) was shown;
    # 5027 only after 5124 (+10 s, after JoinGroup) was not shown either.
    # 2131 (+2 s, just before JoinGroup) ends the wait; 5124 is a fallback.
    loading: bool = False

    @property
    def online(self) -> bool:
        """The player still has a live connection to send to."""
        return has_connection(self.session)


class GameWorldManager:
    """World presence of the connected players (one per game server, see services)."""

    def __init__(self) -> None:
        self.players: Dict[int, WorldPlayer] = {}  # char_id -> WorldPlayer
        self._squares: Dict[int, Dict[int, Set[int]]] = {}

    @classmethod
    def get(cls) -> 'GameWorldManager':
        from darkblood.games import services  # services builds this class
        return services.current().world

    def register_player(self, session: 'GameSession', char_id: int, char_data: 'StoredCharacter', square_id: int = 1) -> WorldPlayer:
        """Register a character entering the world."""
        # Re-entering a square or replacing a connection keeps party membership.
        previous = self.players.get(char_id)
        if previous:
            self._remove_presence(previous)

        player = WorldPlayer(
            session=session,
            char_id=char_id,
            char_data=char_data,
            square_id=square_id
        )
        # The client enters town on the layer from 2007/5046, i.e. the stored one.
        stored_layer = (char_data or {}).get('join_layer_net_id')
        if stored_layer is not None:
            player.layer_id = stored_layer
        self.players[char_id] = player
        self._add_presence(player)
        party = PartyManager.get().get_player_party(char_id)
        if party:
            party.members[char_id].session = session
        return player

    def _add_presence(self, player: WorldPlayer) -> None:
        layers = self._squares.setdefault(player.square_id, {})
        layers.setdefault(player.layer_id, set()).add(player.char_id)

    def _remove_presence(self, player: WorldPlayer) -> None:
        layers = self._squares[player.square_id]
        occupants = layers[player.layer_id]
        occupants.remove(player.char_id)
        if not occupants:
            del layers[player.layer_id]
        if not layers:
            del self._squares[player.square_id]

    def change_layer(self, session: 'GameSession', layer_id: int) -> Tuple[Optional[WorldPlayer], Optional[int]]:
        char_id = session.active_char_id
        player = self.players.get(char_id) if char_id is not None else None
        if player is None or player.session is not session:
            return None, None
        previous_layer = player.layer_id
        if previous_layer != layer_id:
            self._remove_presence(player)
            player.layer_id = layer_id
            self._add_presence(player)
        return player, previous_layer

    def unregister_player(self, char_id: int, session: Optional['GameSession'] = None) -> Optional[WorldPlayer]:
        """Remove player on disconnect or return to character select."""
        player = self.players.get(char_id)
        if session is not None and (player is None or player.session is not session):
            return None
        player = self.players.pop(char_id, None)
        if player:
            self._remove_presence(player)
        # Also clean up any active party membership
        PartyManager.get().leave_party(char_id)
        return player

    def get_player(self, char_id: int) -> Optional[WorldPlayer]:
        return self.players.get(char_id)

    def find_player_by_name(self, name: str) -> Optional[WorldPlayer]:
        """Online player whose character name matches `name` (case-insensitive)."""
        wanted = (name or '').strip('\x00').strip().lower()
        if not wanted:
            return None
        return next((p for p in self.players.values()
                     if (p.char_data.get('name') or '').lower() == wanted), None)

    def get_players_in_square(self, square_id: int, layer_id: Optional[int] = None) -> List[WorldPlayer]:
        layers = self._squares.get(square_id, {})
        groups = layers.values() if layer_id is None else (layers.get(layer_id, ()),)
        return [self.players[cid] for occupants in groups for cid in occupants]

    async def broadcast_to_square(self, square_id: int, ev: bytes, exclude_char_id: Optional[int] = None,
                                  note: str = "", layer_id: Optional[int] = None) -> None:
        """Broadcast an event payload to all players in a square channel."""
        for p in self.get_players_in_square(square_id, layer_id):
            if p.char_id == exclude_char_id or self.players.get(p.char_id) is not p:
                continue
            if layer_id is not None and p.layer_id != layer_id:
                continue
            if p.loading:
                continue
            await send_to([p.session], ev, note=note)

    async def broadcast_player_spawn(self, new_player: WorldPlayer) -> None:
        """Broadcast Opcode 5027 (eERC_JOIN_LAYER_NOT) and Opcode 5096 (eERC_UPDATE_CHAR_INFO_NOT)
        for mutual player visibility in the town square.

        5027 instantiates the JUser entity (JNetUserMgr::SetPeerInfo_At via Reader 0x00A494B0).
        5096 updates the 3D model, visual equipment (0x00A52630), and guild name.
        """
        new_char = town_character(new_player)
        new_p_data: Dict[str, Any] = dict(
            char_id=new_player.char_id,
            name=new_char.name,
            char_class=new_char.char_class,
            level=new_char.level,
            x=new_player.x,
            y=new_player.y,
            z=new_player.z,
            guild_uid=new_char.guild_uid,
            guild_name=new_char.guild_name,
            server_bits=square_uid(new_player.square_id),
        )

        if new_player.loading:
            return  # announced both ways once ready (player_ready)

        # 1. Notify others in square of newcomer
        layer_not_ev = event(5027, proto.JoinLayerNot(players=[proto.PageCharTemp(**new_p_data)]).encode())
        await self.broadcast_to_square(
            new_player.square_id,
            layer_not_ev,
            exclude_char_id=new_player.char_id,
            layer_id=new_player.layer_id,
            note=f"join layer not 5027 for {new_char.name} ({new_player.char_id})"
        )

        new_details = proto.UpdateCharInfoNot(character=new_char.world_details(),
                                        guild_name=new_char.guild_name).encode()
        spawn_ev = event(5096, new_details)
        await self.broadcast_to_square(
            new_player.square_id,
            spawn_ev,
            exclude_char_id=new_player.char_id,
            layer_id=new_player.layer_id,
            note=f"update char info 5096 for {new_char.name} ({new_player.char_id})"
        )

        # 2. Send existing players in square to newcomer
        await self.send_existing_players(new_player)

    async def player_ready(self, session: 'GameSession') -> None:
        """5124 after a town load: the client can now show its peers."""
        player = self.players.get(getattr(session, 'active_char_id', None) or 0)
        if player is None or player.session is not session or not player.loading:
            return
        player.loading = False
        await self.broadcast_player_spawn(player)

    async def send_existing_players(self, new_player: WorldPlayer) -> None:
        if new_player.loading:
            return
        existing_players = []
        for existing in self.get_players_in_square(new_player.square_id, new_player.layer_id):
            if existing.char_id == new_player.char_id or existing.loading:
                continue
            existing_players.append((existing, town_character(existing)))

        if existing_players:
            ex_data_list: List[Dict[str, Any]] = [
                dict(
                    char_id=ep.char_id,
                    name=ec.name,
                    char_class=ec.char_class,
                    level=ec.level,
                    x=ep.x,
                    y=ep.y,
                    z=ep.z,
                    guild_uid=ec.guild_uid,
                    guild_name=ec.guild_name,
                    server_bits=square_uid(ep.square_id),
                )
                for ep, ec in existing_players
            ]
            try:
                await new_player.session.transport.send_event(
                    event(5027, proto.JoinLayerNot(players=[proto.PageCharTemp(**p) for p in ex_data_list]).encode()),
                    note=f"join layer not 5027 with {len(ex_data_list)} players for newcomer"
                )
            except (ConnectionError, OSError) as e:
                logger.debug("Failed sending 5027 to newcomer: %s", e)

            for ep, ec in existing_players:
                details = proto.UpdateCharInfoNot(character=ec.world_details(), guild_name=ec.guild_name).encode()
                try:
                    await new_player.session.transport.send_event(
                        event(5096, details),
                        note=f"update char info 5096 for {ec.name} ({ep.char_id}) to newcomer"
                    )
                except (ConnectionError, OSError) as e:
                    logger.debug("Failed sending 5096 to newcomer: %s", e)

    async def broadcast_layer_leave(self, player: WorldPlayer, layer_id: int) -> None:
        """5039 removes the departed character from the old layer on the client."""
        await self.broadcast_to_square(
            player.square_id,
            event(5039, proto.LeaveLayerNot(result=0, char_uid=player.char_id).encode()),
            exclude_char_id=player.char_id,
            layer_id=layer_id,
            note=f"leave layer not ({player.char_id})",
        )

    async def broadcast_player_departure(self, player: WorldPlayer) -> None:
        await self.broadcast_layer_leave(player, player.layer_id)

    async def remove_session_player(self, session: 'GameSession') -> None:
        """Send departure once, for the session that owns the registration."""
        char_id = session.active_char_id
        if char_id is None:
            return
        player = self.unregister_player(char_id, session=session)
        if player is not None:
            await session.commerce.cancel_world_trade(departing=True)
            await session.social.send_guild_departure(player)
            await self.broadcast_player_departure(player)

def town_character(player: 'WorldPlayer') -> Character:
    """Character details for peers, carrying the player's current town layer.

    The details (0x00A52630) include nJoinLayerNetID (+0x5F). It used to
    carry the stored default layer, so after a 5030 layer change the peer's
    JUser reported a different layer than the viewer and stayed hidden.
    """
    char = Character.from_dict(player.char_data)
    if player.layer_id is not None:
        char.join_layer_net_id = player.layer_id
    return char
