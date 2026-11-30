"""Arena rooms and teams owned by one server (the league ladder is built from the stored characters)."""
from __future__ import annotations

from dataclasses import dataclass
from itertools import count
from typing import Dict, List, Optional, TypedDict, TYPE_CHECKING

from darkblood.games.network import messages as proto

if TYPE_CHECKING:
    from darkblood.games.session import GameSession


ArenaRoomMember = TypedDict('ArenaRoomMember', {
    'uid': int,
    'name': str,
    'class': int,
    'level': int,
    'session': 'GameSession',
})


@dataclass
class ActiveDuel:
    duel_uid: int
    challenger_id: int
    champion_id: int
    square_id: int
    layer_id: int


@dataclass
class ArenaMatch:
    participants: tuple[tuple[str, int], ...]
    result: Optional[proto.ArenaFinishGameNot] = None


class ArenaState:
    """Arena rooms, teams and active town duels for one server instance.

    Held by BootstrapServer as `server.arena` (like `dungeon_rooms`); it used to
    live in ArenaHandlers class attributes shared by every server and test.
    """

    def __init__(self) -> None:
        self.rooms: Dict[int, proto.ArenaRoomInfo] = {}
        self.room_members: Dict[int, List[ArenaRoomMember]] = {}
        self.room_matches: Dict[int, ArenaMatch] = {}
        self.teams: Dict[int, proto.ArenaTeamInfo] = {}
        self.room_ids = count(1)
        self.team_ids = count(1)
        self.duel_ids = count(1)
        self.active_duels: Dict[int, ActiveDuel] = {}
