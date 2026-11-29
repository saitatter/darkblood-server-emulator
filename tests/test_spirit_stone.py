"""Using a spirit stone (Type 55) sets the main attribute through 2582."""
import struct

from tests.common import ServerTestCase, create_request, lobby_flow, create_and_select
from darkblood.core.hashing import jhash
from darkblood.games.network import messages


class SpiritStoneTest(ServerTestCase):
    def test_blaze_stone_sends_change_main_spirit(self):
        async def scenario(client):
            from darkblood.games.session import GameSession
            await lobby_flow(client)
            char_id, _ = await create_and_select(client, 'SpiritTester')

            char = GameSession.store().get('OfflinePlayer', char_id)
            stone = dict(code='ISPR30R175', uid=902, container=3, slot=2, count=1)
            char['items'].append(stone)
            client.send_event(2038, messages.UseItemReq(item_uid=stone['uid'], use_count=1).encode())
            _, ack = await client.expect_event(2039)
            self.assertEqual(struct.unpack_from('<i', ack)[0], 0)
            _, not2582 = await client.expect_event(2582)
            item_id = messages.ChangeMainSpiritNot.decode(not2582).main_spirit_stone_item_id
            self.assertEqual(item_id & 0xFFFFFFFF, jhash('ISPR30R175'))
            self.assertEqual(char.get('main_spirit_item'), 'ISPR30R175')
            self.assertNotIn(stone, char['items'])

        self.run_async(self.with_server(scenario))
