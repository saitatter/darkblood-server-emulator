"""Character details carry the guild UID the guild founding check reads."""
import struct
import unittest

import tests.common  # noqa: F401  (puts src/ on sys.path for single-file runs)
from darkblood.games.entities.character import Character


class GuildFoundingDetailsTest(unittest.TestCase):
    # A client routine reads i64 +0x1C (UID), i64 +0x24 (guild UID), +0x2C. A client routine copies
    # +0x24 into player +0x210; A client routine sets requirement bit 0x10 ("All members must
    # not be in another guild") for a party member whose +0x210 is not -1.
    def test_no_guild_is_minus_one(self):
        details = Character.from_dict({'id': 7, 'name': 'Warr'}).encode_world_details()
        self.assertIn(struct.pack('<QqQ', 7, -1, 7), details)

    def test_member_keeps_guild_uid(self):
        details = Character.from_dict({'id': 7, 'name': 'Warr', 'guild_uid': 1001}).encode_world_details()
        self.assertIn(struct.pack('<QqQ', 7, 1001, 7), details)


if __name__ == '__main__':
    unittest.main()
