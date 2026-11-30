"""Two game connections play different characters at the same time (multibox)."""
import asyncio
import struct
import unittest

from tests.common import HeadlessClient, ServerTestCase, lobby_flow, create_and_select
from darkblood.core.serialization import jser
from darkblood.games import session


async def _enter(client, name):
    out = await lobby_flow(client)
    char_id, _ = await create_and_select(client, name)
    return char_id, out


def _welcome_account(body):
    uid = struct.unpack_from('<Q', body, 4)[0]
    length, offset = jser.read_varuint(body, 12)
    return uid, body[offset:offset + length].decode('utf-16le')


class TwoClientsTest(ServerTestCase):
    def test_selection_is_per_connection(self):
        async def scenario(first):
            second = HeadlessClient(port=first.port)
            try:
                a, _ = await _enter(first, 'Alpha')
                b, _ = await _enter(second, 'Bravo')  # selected last
                self.assertNotEqual(a, b)

                # The first window acts after the second one selected.
                first.send_event(2044, bytes.fromhex('ffffff7f0100') + struct.pack('<iq', 0x77, -1))
                await first.expect_event(2045)
                store = session.GameSession.store()
                self.assertIn('1:0', store.get('OfflinePlayer', a).get('quickslots', {}))
                self.assertNotIn('1:0', store.get('OfflinePlayer', b).get('quickslots', {}))
            finally:
                await second.close()

        self.run_async(self.with_server(scenario))

    def test_each_client_logs_in_to_its_own_account(self):
        async def scenario(first):
            second = HeadlessClient(port=first.port, account='Player2')
            try:
                a, out_a = await _enter(first, 'Charlie')
                b, out_b = await _enter(second, 'Delta')
                self.assertEqual(_welcome_account(out_a[5020]), (1, 'OfflinePlayer'))
                uid, name = _welcome_account(out_b[5020])
                self.assertEqual(name, 'Player2')
                self.assertNotEqual(uid, 1)
                store = session.GameSession.store()
                self.assertIn(b, [c['id'] for c in store.characters('Player2')])
                self.assertNotIn(b, [c['id'] for c in store.characters('OfflinePlayer')])
                self.assertNotIn(a, [c['id'] for c in store.characters('Player2')])
            finally:
                await second.close()

        self.run_async(self.with_server(scenario))

    def test_add_friend_on_another_account(self):
        async def scenario(first):
            second = HeadlessClient(port=first.port, account='Player2')
            try:
                a, _ = await _enter(first, 'Echo')
                b, _ = await _enter(second, 'Foxtrot')
                # Live 2139 shape: prefix + J-wstring name.
                first.send_event(2139, bytes.fromhex('ffffff7f') + jser.wide_string('foxtrot'))
                _, ack = await first.expect_event(2140)
                self.assertEqual(struct.unpack_from('<iq', ack), (0, b))
                length, offset = jser.read_varuint(ack, 12)
                self.assertEqual(ack[offset:offset + length].decode('utf-16le'), 'Foxtrot')
                online = struct.unpack_from('<q', ack, offset + length + 2)[0]
                self.assertNotEqual(online, -1)

                first.send_event(2131)
                _, lst = await first.expect_event(2132)
                self.assertEqual(lst[4:6], b'\x17\x81')
                self.assertEqual(struct.unpack_from('<q', lst, 7)[0], b)

                from darkblood.games.network.messages import FriendListAddAck, FriendListUpdateReq

                first.send_event(2133, FriendListUpdateReq(char_uid=b, comment='Old memo').encode())
                await first.expect_event(2134)
                from darkblood.core.network.proudnet import square_uid

                qualified_uid = square_uid(b)
                first.send_event(2135, struct.pack('<q', qualified_uid))
                _, removed = await first.expect_event(2136)
                self.assertEqual(struct.unpack('<iq', removed), (0, qualified_uid))
                first.send_event(2139, bytes.fromhex('ffffff7f') + jser.wide_string('foxtrot'))
                _, readded = await first.expect_event(2140)
                self.assertEqual(FriendListAddAck.decode(readded).friend.memo, '')

                first.send_event(2139, bytes.fromhex('ffffff7f') + jser.wide_string('Nobody'))
                _, ack = await first.expect_event(2140)
                self.assertEqual(struct.unpack_from('<i', ack)[0], 0xCE)
            finally:
                await second.close()

        self.run_async(self.with_server(scenario))

    def test_client_requires_valid_account_ticket(self):
        async def scenario(client):
            await client.connect()
            await client.expect_event(2)
            client.send_event(2008)
            with self.assertRaises(asyncio.TimeoutError):
                await asyncio.wait_for(client.expect_event(2009), 0.1)
            client.send_event(5386, b'invalid')
            with self.assertRaises(asyncio.TimeoutError):
                await asyncio.wait_for(client.expect_event(5020), 0.1)
            client.send_event(5386, b'\x00\x88DBACC:OfflinePlayer;Message bytes=13 data=01472C68')
            _, body = await client.expect_event(5020)
            self.assertEqual(_welcome_account(body), (1, 'OfflinePlayer'))

        self.run_async(self.with_server(scenario))


if __name__ == '__main__':
    unittest.main()
