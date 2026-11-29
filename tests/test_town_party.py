"""town_party: the party room the client shows, merged with legacy PartyManager members."""
import unittest
from types import SimpleNamespace

from darkblood.games.handlers.dungeon.rooms import DungeonRoom
from darkblood.games.party import PartyManager, PartyMember, town_party


class _Session:
    """Hashable stand-in: room members are keyed by session."""
    def __init__(self, char_id, room=None):
        self.active_char_id = char_id
        self.dungeon = SimpleNamespace(room=room)


session = _Session


class TownPartyTest(unittest.TestCase):
    def setUp(self):
        previous = PartyManager._instance
        self.addCleanup(setattr, PartyManager, '_instance', previous)
        self.pm = PartyManager._instance = PartyManager()

    def test_no_party(self):
        self.assertIsNone(town_party(session(1)))
        solo = DungeonRoom(info=SimpleNamespace(name='_singleplay'), host=None)
        self.assertIsNone(town_party(session(1, solo)))

    def test_room_members_with_host_as_leader(self):
        host, guest = session(1), session(2)
        room = DungeonRoom(info=SimpleNamespace(name="A's Party"), host=host)
        room.members[host] = {'id': 1}
        room.members[guest] = {'id': 2}
        host.dungeon.room = guest.dungeon.room = room
        self.assertEqual(town_party(guest), (1, [1, 2]))

    def test_room_and_legacy_party_are_merged(self):
        host = session(1)
        room = DungeonRoom(info=SimpleNamespace(name="A's Party"), host=host)
        room.members[host] = {'id': 1}
        host.dungeon.room = room
        party = self.pm.create_party(1, 'A')
        party.members[3] = PartyMember(char_id=3, char_name='C')
        self.pm.player_party[3] = party.party_id
        self.assertEqual(town_party(host), (1, [1, 3]))

    def test_legacy_party_only(self):
        party = self.pm.create_party(5, 'E')
        party.members[6] = PartyMember(char_id=6, char_name='F')
        self.pm.player_party[6] = party.party_id
        self.assertEqual(town_party(session(6)), (5, [5, 6]))


if __name__ == '__main__':
    unittest.main()
