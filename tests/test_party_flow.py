"""Automated flow tests for Multiplayer Spatial Movement and Party Management (Milestone P6)."""
import struct
import unittest

from tests.common import ServerTestCase, create_request, lobby_flow, create_and_select
from darkblood.core.serialization.jser import event
from darkblood.games.network.messages.party import (
    PartyAcceptInviteAck, PartyAcceptInviteNot, PartyAcceptInviteReq,
    PartyInviteAck, PartyInviteNot, PartyInviteReq,
)
from darkblood.games.party import town_party
from darkblood.player_management.characters import normalize_character
from darkblood.games.world import GameWorldManager, PartyManager
from headless_client import HeadlessClient
from types import SimpleNamespace
from unittest.mock import AsyncMock, patch


def normalized(char):
    """A stub character shaped like a stored one (the store normalizes records)."""
    normalize_character(char)
    return char


class PartyInvitationStateTest(ServerTestCase):
    def test_member_invite_leaves_the_join_request_pending_for_the_host(self):
        from darkblood.games.handlers.social import SocialHandlers

        host = SimpleNamespace(active_char_id=1, char_id=1, current_char=lambda: normalized({'id': 1}))
        member = SimpleNamespace(active_char_id=2, char_id=2, current_char=lambda: normalized({'id': 2}),
                                 transport=SimpleNamespace(send_event=AsyncMock()))
        requester = SimpleNamespace(dungeon=SimpleNamespace(room=None, join_room=AsyncMock()))
        room = SimpleNamespace(host=host, join_requests={3: (requester, 27)})
        host.dungeon = member.dungeon = SimpleNamespace(room=room)

        async def scenario():
            with patch.object(PartyManager, 'invite_player', return_value=(12, None)):
                await SocialHandlers(member)._invite_to_party(9, 3, '')
            self.assertIn(3, room.join_requests)
            requester.dungeon.join_room.assert_not_awaited()

            await SocialHandlers(host)._invite_to_party(10, 3, '')
            requester.dungeon.join_room.assert_awaited_once_with(room, 27)
            self.assertNotIn(3, room.join_requests)

        self.run_async(scenario())


class PartyWireMessagesTest(unittest.TestCase):
    """Unit tests for spatial movement and party wire message serialization."""

    def test_party_management_messages(self):
        # Party invite req / ack / not
        inv_req = PartyInviteReq(target_uid=7777)
        self.assertEqual(PartyInviteReq.decode(inv_req.encode()).target_uid, 7777)


        inv_ack = PartyInviteAck(result=0).encode()
        self.assertEqual(PartyInviteAck.decode(inv_ack).result, 0)

        inv_not = PartyInviteNot(inviter_uid=6666, inviter_square_uid=4, inviter_name='LeaderX').encode()
        self.assertEqual(inv_not, (
            bytes.fromhex('00 0400000000000000 0a1a000000000000 00000000 8e')
            + 'LeaderX'.encode('utf-16le')
            + bytes.fromhex('00000000') + b'\xff' * 16 + b'\x00' * 83
            + b'\x80' + b'\xff' * 10
        ))
        dec_not = PartyInviteNot.decode(inv_not)
        self.assertEqual(dec_not.inviter_uid, 6666)
        self.assertEqual(dec_not.inviter_square_uid, 4)
        self.assertEqual(dec_not.inviter_name, 'LeaderX')

        # Accept invite req / ack / not
        acc_req = PartyAcceptInviteReq(host_uid=6666).encode()
        self.assertEqual(PartyAcceptInviteReq.decode(acc_req).host_uid, 6666)

        acc_ack = PartyAcceptInviteAck(result=0).encode()
        self.assertEqual(PartyAcceptInviteAck.decode(acc_ack).result, 0)

        acc_not = PartyAcceptInviteNot(party_id=1, member_uid=7777, member_name='WarriorY', is_leader=False).encode()
        dec_acc_not = PartyAcceptInviteNot.decode(acc_not)
        self.assertEqual(dec_acc_not.party_id, 1)
        self.assertEqual(dec_acc_not.member_uid, 7777)
        self.assertEqual(dec_acc_not.member_name, 'WarriorY')
        self.assertFalse(dec_acc_not.is_leader)


class MultiplayerAndPartyFlowTest(ServerTestCase):
    """End-to-end integration flow tests with multi-client network sessions."""

    def test_town_join_and_leave_notifications(self):
        """Verify the server announces peers joining and leaving a town square."""
        async def scenario(client1):
            world = GameWorldManager._instance = GameWorldManager()

            # Client 1 joins square as "Runner1"
            await lobby_flow(client1)
            char_id1, _ = await create_and_select(client1, 'Runner1', char_class=1)
            await client1.expect_event(2410)
            # The town has loaded (5124): peers already there are sent now.
            client1.send_event(5124, struct.pack('<i', 0x7fffffff))
            await client1.expect_event(5125)

            # Client 2 joins square as "Watcher2"
            client2 = HeadlessClient(port=client1.port)
            try:
                await lobby_flow(client2)
                char_id2, _ = await create_and_select(client2, 'Watcher2', char_class=2)
                await client2.expect_event(2410)
                # The town has loaded (5124): peers already there are sent now.
                client2.send_event(5124, struct.pack('<i', 0x7fffffff))
                await client2.expect_event(5125)

                # Client 1 gets the layer spawn (5027, 5096) once Watcher2 is ready for town peers.
                await client1.expect_event(5027)
                await client1.expect_event(5096)

                # Client 2 leaves square (Opcode 5032)
                client2.send_event(5032, b'')
                await client2.expect_event(5033)

                # Client 1 should receive layer leave notification (Opcode 5039)
                _, leave_payload = await client1.expect_event(5039)
                leave_res, leave_uid = struct.unpack_from('<Iq', leave_payload, 0)
                self.assertEqual(leave_res, 0)
                self.assertEqual(leave_uid, char_id2)
            finally:
                await client2.close()

            world.unregister_player(char_id1)

        self.run_async(self.with_server(scenario))

    def test_party_lifecycle_invite_and_accept(self):
        """End-to-end party management flow across multiple connected clients."""
        async def scenario(client1):
            world = GameWorldManager._instance = GameWorldManager()
            pm = PartyManager.get()
            pm.parties.clear()
            pm.player_party.clear()

            # Client 1: Party Leader "Hero1"
            await lobby_flow(client1)
            char_id1, _ = await create_and_select(client1, 'Hero1', char_class=1)
            await client1.expect_event(2410)
            # The town has loaded (5124): peers already there are sent now.
            client1.send_event(5124, struct.pack('<i', 0x7fffffff))
            await client1.expect_event(5125)

            # Client 2: Member "Hero2"
            client2 = HeadlessClient(port=client1.port)
            # Client 3: Member "Hero3"
            client3 = HeadlessClient(port=client1.port)

            try:
                await lobby_flow(client2)
                char_id2, _ = await create_and_select(client2, 'Hero2', char_class=2)
                await client2.expect_event(2410)
                # The town has loaded (5124): peers already there are sent now.
                client2.send_event(5124, struct.pack('<i', 0x7fffffff))
                await client2.expect_event(5125)

                await lobby_flow(client3)
                char_id3, _ = await create_and_select(client3, 'Hero3', char_class=3)
                await client3.expect_event(2410)
                # The town has loaded (5124): peers already there are sent now.
                client3.send_event(5124, struct.pack('<i', 0x7fffffff))
                await client3.expect_event(5125)

                # Acceptance by host UID cannot create a party on its own.
                client3.send_event(5054, PartyAcceptInviteReq(host_uid=char_id1).encode())
                _, rejection = await client3.expect_event(5055)
                self.assertNotEqual(PartyAcceptInviteAck.decode(rejection).result, 0)
                self.assertIsNone(pm.get_player_party(char_id1))

                # 1. Leader invites Client 2 by nickname (5092, prefix + J-wstring; the
                # length is a byte-count varint whose bit 7 ends it). Errors reply 5050;
                # success sends 5051 only (0x00758700 prints result=0 as an error).
                client1.send_event(5092, bytes.fromhex('ffffff7f') + bytes([0x86]) + 'Hero3'[:3].encode('utf-16le'))
                _, unknown = await client1.expect_event(5050)
                self.assertNotEqual(PartyInviteAck.decode(unknown).result, 0)  # "Her" is no character
                client1.send_event(5092, bytes.fromhex('ffffff7f') + bytes([0x8a]) + 'Hero2'.encode('utf-16le'))
                _, not5051 = await client2.expect_event(5051)
                self.assertEqual(PartyInviteNot.decode(not5051).inviter_uid, char_id1)

                # 2. Client 2 accepts (5054 carries the host's square UID, then its UID).
                # With no party room yet the server opens one on the host (5002) and
                # joins Client 2 to it; the room is the party the client shows.
                client2.send_event(5054, struct.pack('<iqq', 0x7fffffff, 0x12345678, char_id1))
                _, ack5055 = await client2.expect_event(5055)
                self.assertEqual(PartyAcceptInviteAck.decode(ack5055).result, 0)
                _, not5056 = await client1.expect_event(5056)
                self.assertEqual(PartyAcceptInviteNot.decode(not5056).member_uid, char_id2)
                await client1.expect_event(5002)
                host_session = world.get_player(char_id1).session
                self.assertEqual(town_party(host_session), (char_id1, sorted([char_id1, char_id2])))

                # 3. Client 3 is invited by nickname; the notice now names the room,
                # and accepting joins it.
                client1.send_event(5092, bytes.fromhex('ffffff7f') + bytes([0x8a]) + 'Hero3'.encode('utf-16le'))
                _, not5051_c3 = await client3.expect_event(5051)
                invite = PartyInviteNot.decode(not5051_c3)
                self.assertEqual(invite.inviter_uid, char_id1)
                self.assertGreater(invite.room_uid, 0)
                client3.send_event(5054, struct.pack('<iqq', 0x7fffffff, 0x12345678, char_id1))
                await client3.expect_event(5004)
                self.assertEqual(town_party(host_session), (char_id1, sorted([char_id1, char_id2, char_id3])))
            finally:
                await client2.close()
                await client3.close()

            world.unregister_player(char_id1)

        self.run_async(self.with_server(scenario))


if __name__ == '__main__':
    unittest.main()
