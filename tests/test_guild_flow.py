"""Guild founding by a party of four, persistence, and the guild state sent after a town load."""
import struct

from tests.common import ServerTestCase, create_request, lobby_flow
from headless_client import HeadlessClient
from darkblood.games import guilds
from darkblood.games.network.messages import (
    GuildCreateAck,
    GuildCreateCompleteNot,
    GuildCreateProposalAck,
    GuildCreateProposalReq,
    GuildInfoNot,
    GuildPersonLeaveAck,
    GuildPersonListNot,
)
from darkblood.games.party import PartyMember
from darkblood.games.session import GameSession
from darkblood.games.world import GameWorldManager, PartyManager


async def enter_town(client, name, char_class):
    await lobby_flow(client)
    client.send_event(2012, create_request(name, char_class=char_class))
    _, created = await client.expect_event(2013)
    char_id = struct.unpack_from('<Q', created, 10)[0]
    client.send_event(2006, struct.pack('<iQ', 0x7fffffff, char_id))
    await client.expect_event(2007)
    await client.expect_event(2410)
    client.send_event(5124, struct.pack('<i', 0x7fffffff))
    await client.expect_event(5125)
    return char_id


class GuildFlowTest(ServerTestCase):
    def test_party_of_four_founds_and_keeps_a_guild(self):
        async def scenario(leader):
            GameWorldManager._instance = GameWorldManager()
            pm = PartyManager._instance = PartyManager()
            store = GameSession.store()
            others = [HeadlessClient(port=leader.port) for _ in range(3)]
            try:
                ids = [await enter_town(leader, 'GLeader', 1)]
                for i, client in enumerate(others):
                    ids.append(await enter_town(client, 'GMember%d' % i, 2 + i))
                chars = [store.get_by_id(cid)[1] for cid in ids]
                for char in chars:
                    char['level'] = 20
                chars[0]['gold'] = 1_500_000

                party = pm.create_party(ids[0], 'GLeader')
                for cid in ids[1:]:
                    party.members[cid] = PartyMember(char_id=cid, char_name=str(cid))
                    pm.player_party[cid] = party.party_id

                # A member below level 20 is refused with JERI_ROOM_12 through 5122.
                chars[3]['level'] = 19
                leader.send_event(5121, GuildCreateProposalReq(guild_name='Bravo').encode())
                _, refused = await leader.expect_event(5122)
                self.assertEqual(GuildCreateProposalAck.decode(refused).result, 131)
                chars[3]['level'] = 20

                leader.send_event(5121, GuildCreateProposalReq(guild_name='Bravo').encode())
                _, ack = await leader.expect_event(2151)
                created = GuildCreateAck.decode(ack)
                self.assertEqual((created.result, created.guild_name), (0, 'Bravo'))
                self.assertEqual(created.remain_gold, 500_000)
                for client in others:
                    _, done = await client.expect_event(5123)
                    self.assertEqual(GuildCreateCompleteNot.decode(done).new_guild_uid, created.guild_uid)
                for client, cid in zip([leader, *others], ids):
                    _, info = await client.expect_event(2157)
                    guild = GuildInfoNot.decode(info).guild
                    self.assertEqual((guild.guild_uid, guild.guild_state, guild.leader_uid),
                                     (created.guild_uid, 1, ids[0]))
                    _, roster = await client.expect_event(2158)
                    members = GuildPersonListNot.decode(roster).members
                    self.assertEqual(sorted(m.char_uid for m in members), sorted(ids))

                record = store.guild(created.guild_uid)
                self.assertEqual(record['master_id'], ids[0])
                self.assertEqual(record['members'][str(ids[0])]['grade'], guilds.GRADE_MASTER)
                for char in chars:
                    self.assertEqual((char['guild_uid'], char['guild_name']), (created.guild_uid, 'Bravo'))

                # Founding again: the leader is already in a guild.
                leader.send_event(5121, GuildCreateProposalReq(guild_name='Other').encode())
                _, again = await leader.expect_event(5122)
                self.assertEqual(GuildCreateProposalAck.decode(again).result, guilds.ALREADY_IN_GUILD)

                # Character details carry the guild UID (+0x24) after reselecting.
                others[0].send_event(2006, struct.pack('<iQ', 0x7fffffff, ids[1]))
                _, details = await others[0].expect_event(2007)
                self.assertIn(struct.pack('<QqQ', ids[1], created.guild_uid, ids[1]), details)
                others[0].send_event(5124, struct.pack('<i', 0x7fffffff))
                _, info = await others[0].expect_event(2157)
                self.assertEqual(GuildInfoNot.decode(info).guild.name, 'Bravo')

                # A member leaves; the master may not.
                others[2].send_event(2162, struct.pack('<i', 0x7fffffff))
                _, left = await others[2].expect_event(2163)
                self.assertEqual(GuildPersonLeaveAck.decode(left).result, 0)
                self.assertNotIn(str(ids[3]), store.guild(created.guild_uid)['members'])
                self.assertNotIn('guild_uid', chars[3])
                leader.send_event(2162, struct.pack('<i', 0x7fffffff))
                _, master_left = await leader.expect_event(2163)
                self.assertEqual(GuildPersonLeaveAck.decode(master_left).result, guilds.MASTER_CANNOT_LEAVE)
            finally:
                for client in others:
                    await client.close()

        self.run_async(self.with_server(scenario))

    def test_party_room_members_count_for_founding(self):
        """Invitees who joined the leader's town party room (5003) count as the party."""
        async def scenario(leader):
            from types import SimpleNamespace
            from darkblood.games.handlers.dungeon.rooms import DungeonRoom
            world = GameWorldManager._instance = GameWorldManager()
            PartyManager._instance = PartyManager()
            store = GameSession.store()
            others = [HeadlessClient(port=leader.port) for _ in range(3)]
            leader_session = None
            try:
                ids = [await enter_town(leader, 'RLeader', 1)]
                for i, client in enumerate(others):
                    ids.append(await enter_town(client, 'RMember%d' % i, 2 + i))
                chars = [store.get_by_id(cid)[1] for cid in ids]
                for char in chars:
                    char['level'] = 20
                chars[0]['gold'] = guilds.FOUND_COST
                sessions = [world.get_player(cid).session for cid in ids]
                leader_session = sessions[0]
                room = DungeonRoom(info=SimpleNamespace(name="RLeader's Party"), host=leader_session)
                for session, char in zip(sessions, chars):
                    room.members[session] = char
                leader_session.dungeon.room = room

                leader.send_event(5121, GuildCreateProposalReq(guild_name='Roomies').encode())
                _, ack = await leader.expect_event(2151)
                self.assertEqual(GuildCreateAck.decode(ack).result, 0)
                for client in others:
                    await client.expect_event(5123)
            finally:
                if leader_session is not None:
                    leader_session.dungeon.room = None
                for client in others:
                    await client.close()

        self.run_async(self.with_server(scenario))
