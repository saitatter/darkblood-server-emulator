"""Party invite refusals carry the client's JERI_* result codes (shown via 0x00AB29C0)."""
import unittest

import tests.common  # noqa: F401  (puts src/ on sys.path for single-file runs)
from darkblood.games.network import results
from darkblood.games.party import PartyManager


class PartyInviteResultTest(unittest.TestCase):
    def setUp(self):
        self.pm = PartyManager()

    def test_target_already_in_party_is_already_join_char(self):
        self.pm.create_party(301, 'OtherLeader')
        self.pm.invite_player(301, 302)
        self.pm.accept_invite(302, self.pm.get_player_party(301), 'Member')
        res, _ = self.pm.invite_player(101, 302)
        self.assertEqual(res, results.ALREADY_JOIN_CHAR)  # not 1 "Unavailable character."

    def test_missing_or_self_target_is_no_exist_char(self):
        self.assertEqual(self.pm.invite_player(101, 0)[0], results.NO_EXIST_CHAR)
        self.assertEqual(self.pm.invite_player(101, 101)[0], results.NO_EXIST_CHAR)

    def test_full_party_and_non_leader(self):
        party = self.pm.create_party(101, 'Leader')
        for member in (102, 103, 104):
            self.pm.invite_player(101, member)
            self.pm.accept_invite(member, party, 'M%d' % member)
        self.assertEqual(self.pm.invite_player(101, 105)[0], results.JOIN_FAIL_ROOM_FULL)
        self.assertEqual(self.pm.invite_player(102, 106)[0], results.INVALID_STATE)


if __name__ == '__main__':
    unittest.main()
