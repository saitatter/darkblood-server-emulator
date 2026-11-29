"""Trade invitations, cancellation and atomic exchange over the game connection."""
import struct

from tests.common import ServerTestCase
from tests.test_guild_flow import enter_town
from headless_client import HeadlessClient
from darkblood.core.network.proudnet import square_uid
from darkblood.games.entities.items import Item, vacated_slot
from darkblood.games.network import messages as msg, results
from darkblood.games.session import GameSession
from darkblood.player_management.characters import free_cells, next_item_uid
from darkblood.player_management.store import SqliteCharacterStore


class TradeFlowTest(ServerTestCase):
    def test_trade_requires_two_players_and_persists_item_and_ar_exchange(self):
        async def scenario(source):
            target = HeadlessClient(port=source.port)
            try:
                left_id = await enter_town(source, 'TraderLeft', 2)
                right_id = await enter_town(target, 'TraderRight', 3)
                store = GameSession.store()
                account, left = store.get_by_id(left_id)
                _, right = store.get_by_id(right_id)
                left['gold'], right['gold'] = 600, 200
                bag, slot = free_cells(left)[0]
                item = dict(uid=next_item_uid(left), code='Ipot30S', container=bag, slot=slot, count=3)
                left['items'].append(item)

                async def invite():
                    source.send_event(5069, msg.RequestTradeReq(target_uid=square_uid(right_id)).encode())
                    corr, body = await target.expect_event(5070)
                    invitation = msg.RequestTradeAck.decode(body)
                    self.assertEqual((corr, invitation.target_uid, invitation.target_name, invitation.job),
                                     (0, left_id, 'TraderLeft', 2))
                    source.send_event(5071, msg.AcceptRequestTradeReq(source_uid=right_id).encode())
                    _, body = await source.expect_event(5072)
                    self.assertEqual(msg.AcceptRequestTradeAck.decode(body).result, results.INVALID_STATE)
                    target.send_event(5071, msg.AcceptRequestTradeReq(source_uid=left_id).encode())
                    for client in (source, target):
                        _, body = await client.expect_event(5072)
                        ack = msg.AcceptRequestTradeAck.decode(body)
                        self.assertEqual((ack.result, ack.source_uid, ack.target_uid), (0, left_id, right_id))

                async def stake_item():
                    source.send_event(5075, msg.InsertTradeItemReq(item_uid=item['uid'], slot=4).encode())
                    expected = msg.InsertTradeItemAck(items=[
                        Item(owner=left_id, **dict(item, container=3, slot=4)),
                        vacated_slot(bag, slot, left_id),
                    ]).encode()
                    for client in (source, target):
                        _, body = await client.expect_event(5076)
                        self.assertEqual(body, expected)

                await invite()
                await stake_item()
                target.send_event(5073, b'')
                _, body = await source.expect_event(5074)
                self.assertEqual(body, msg.CancelTradeAck(items=[Item(owner=left_id, **item)], cur_ar=600).encode())
                _, body = await target.expect_event(5074)
                self.assertEqual(body, msg.CancelTradeAck(cur_ar=200).encode())

                await invite()
                await stake_item()
                source.send_event(5079, msg.UpdateTradeArReq(gold=150).encode())
                for client in (source, target):
                    _, body = await client.expect_event(5080)
                    self.assertEqual(struct.unpack('<iqq', body), (0, 150, left_id))
                source.send_event(5081, b'')
                for client in (source, target):
                    _, body = await client.expect_event(5082)
                    self.assertEqual(struct.unpack('<iq?', body), (0, left_id, False))
                target.send_event(5081, b'')
                for client, cid in ((source, left_id), (target, right_id)):
                    _, body = await client.expect_event(5082)
                    self.assertEqual(struct.unpack('<iq?q', body), (0, right_id, True, cid))
                source.send_event(5083, b'')
                await source.expect_event(5084)
                self.assertIn(item, left['items'])
                self.assertEqual((left['gold'], right['gold']), (600, 200))
                target.send_event(5083, b'')
                await target.expect_event(5084)
                _, body = await source.expect_event(6010)
                self.assertEqual(body, msg.TradeResultNot(cur_ar=450).encode())
                _, body = await target.expect_event(6010)
                [received] = [row for row in right['items'] if row['code'] == item['code']]
                self.assertEqual(body, msg.TradeResultNot(items=[Item(owner=right_id, **received)], cur_ar=350).encode())
                self.assertNotIn(item, left['items'])
                self.assertEqual(received['count'], 3)
                with SqliteCharacterStore(db_path=store.path) as reopened:
                    self.assertEqual(reopened.get(account, left_id)['gold'], 450)
                    persisted = reopened.get_by_id(right_id)[1]
                    self.assertEqual(persisted['gold'], 350)
                    self.assertIn(received, persisted['items'])
            finally:
                await target.close()

        self.run_async(self.with_server(scenario))
