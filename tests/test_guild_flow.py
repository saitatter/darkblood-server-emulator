"""Guild founding by a party of four, persistence, and the guild state sent after a town load."""
import struct

from tests.common import ServerTestCase, lobby_flow, create_and_select
from headless_client import HeadlessClient
from darkblood.games import guilds
from darkblood.games.network.messages import (
    GuildCreateAck,
    GuildCreateCompleteNot,
    GuildCreateProposalAck,
    GuildCreateProposalReq,
    GuildGradeDelegationAck,
    GuildGradeDelegationReq,
    GuildHistoryNot,
    GuildInfoNot,
    GuildInviteAck,
    GuildInviteNot,
    GuildInviteReq,
    GuildMoneyInReq,
    GuildMoneyOutReq,
    GuildNoticeDeleteAck,
    GuildNoticeDeleteReq,
    GuildNoticeModifyAck,
    GuildNoticeModifyReq,
    GuildPersonGradeModifyAck,
    GuildPersonGradeModifyReq,
    GuildPersonLeaveAck,
    GuildPersonListNot,
)
from darkblood.games.party import PartyMember
from darkblood.games.session import GameSession
from darkblood.games.world import GameWorldManager, PartyManager


async def enter_town(client, name, char_class):
    await lobby_flow(client)
    char_id, _ = await create_and_select(client, name, char_class=char_class)
    await client.expect_event(2410)
    client.send_event(5124, struct.pack('<i', 0x7fffffff))
    await client.expect_event(5125)
    return char_id


class GuildFlowTest(ServerTestCase):
    def test_party_of_four_founds_and_keeps_a_guild(self):
        async def scenario(leader):
            pm = PartyManager.get()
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
                    self.assertEqual([m.square_uid for m in members], [1] * 4)
                    _, history = await client.expect_event(2159)
                    full = GuildHistoryNot.decode(history)
                    self.assertTrue(full.full_history)
                    self.assertEqual([e.history_type for e in full.entries],
                                     [guilds.HISTORY_FOUND] + [guilds.HISTORY_JOIN] * 3)

                record = store.guild(created.guild_uid)
                self.assertEqual(record['master_id'], ids[0])
                self.assertEqual(record['members'][str(ids[0])]['grade'], guilds.GRADE_MASTER)
                for char in chars:
                    self.assertEqual((char['guild_uid'], char['guild_name']), (created.guild_uid, 'Bravo'))

                leader.send_event(2179, GuildMoneyInReq(amount=550).encode())
                await leader.expect_event(2180)
                for client in [leader, *others]:
                    _, info = await client.expect_event(2157)
                    self.assertEqual(GuildInfoNot.decode(info).guild.funds, 550)
                    _, history = await client.expect_event(2159)
                    update = GuildHistoryNot.decode(history)
                    self.assertFalse(update.full_history)
                    self.assertEqual([(e.history_type, e.actor_uid) for e in update.entries],
                                     [(guilds.HISTORY_DEPOSIT, 550)])
                leader.send_event(2181, GuildMoneyOutReq(amount=50).encode())
                await leader.expect_event(2182)
                for client in [leader, *others]:
                    _, info = await client.expect_event(2157)
                    self.assertEqual(GuildInfoNot.decode(info).guild.funds, 500)
                    _, history = await client.expect_event(2159)
                    self.assertEqual(GuildHistoryNot.decode(history).entries[0].history_type,
                                     guilds.HISTORY_WITHDRAW)

                leader.send_event(2164, GuildPersonGradeModifyReq(member_uids=[ids[1]], new_grade=3).encode())
                _, grade = await leader.expect_event(2165)
                self.assertEqual(GuildPersonGradeModifyAck.decode(grade).result, 0)
                for client in [leader, *others]:
                    _, roster = await client.expect_event(2158)
                    self.assertEqual([(m.char_uid, m.grade) for m in GuildPersonListNot.decode(roster).members],
                                     [(ids[1], guilds.GRADE_ASSISTANT)])
                    _, history = await client.expect_event(2159)
                    row = GuildHistoryNot.decode(history).entries[0]
                    self.assertEqual((row.history_type, row.actor_uid, row.target_uid),
                                     (guilds.HISTORY_GRADE, guilds.GRADE_MEMBER, guilds.GRADE_ASSISTANT))
                self.assertEqual(chars[1]['guild_grade'], guilds.GRADE_ASSISTANT)

                # Founding again: the leader is already in a guild.
                leader.send_event(5121, GuildCreateProposalReq(guild_name='Other').encode())
                _, again = await leader.expect_event(5122)
                self.assertEqual(GuildCreateProposalAck.decode(again).result, guilds.ALREADY_IN_GUILD)

                # Leaving and reentering updates other members' location.
                others[0].send_event(5037, b'')
                await others[0].expect_event(5038)
                others[0].send_event(2006, struct.pack('<iQ', 0x7fffffff, ids[1]))
                _, details = await others[0].expect_event(2007)
                self.assertIn(struct.pack('<QqQ', ids[1], created.guild_uid, ids[1]), details)
                others[0].send_event(5124, struct.pack('<i', 0x7fffffff))
                _, info = await others[0].expect_event(2157)
                self.assertEqual(GuildInfoNot.decode(info).guild.name, 'Bravo')
                _, history = await others[0].expect_event(2159)
                self.assertEqual(GuildHistoryNot.decode(history).entries[-1].history_type, guilds.HISTORY_GRADE)
                for expected_square in (-1, 1):
                    _, roster = await leader.expect_event(2158)
                    entry = GuildPersonListNot.decode(roster).members[0]
                    self.assertEqual((entry.char_uid, entry.square_uid), (ids[1], expected_square))

                # A member leaves; the master may not.
                others[2].send_event(2162, struct.pack('<i', 0x7fffffff))
                _, left = await others[2].expect_event(2163)
                self.assertEqual(GuildPersonLeaveAck.decode(left).result, 0)
                self.assertNotIn(str(ids[3]), store.guild(created.guild_uid)['members'])
                self.assertNotIn('guild_uid', chars[3])
                leader.send_event(2162, struct.pack('<i', 0x7fffffff))
                _, master_left = await leader.expect_event(2163)
                self.assertEqual(GuildPersonLeaveAck.decode(master_left).result, guilds.MASTER_CANNOT_LEAVE)

                # Re-inviting the guildless player uses a J-wstring name and delivers 6015.
                leader.send_event(2160, GuildInviteReq(char_name='GMember2').encode())
                _, inv_ack = await leader.expect_event(2161)
                self.assertEqual(GuildInviteAck.decode(inv_ack).result, 0)
                _, inv_not = await others[2].expect_event(6015)
                invite = GuildInviteNot.decode(inv_not)
                self.assertEqual((invite.guild_uid, invite.guild_name, invite.invite_name),
                                 (created.guild_uid, 'Bravo', 'GLeader'))

                # Registering and deleting a guild notice broadcasts 2157 to all members.
                active_members = [leader, others[0], others[1]]
                leader.send_event(2185, GuildNoticeModifyReq(notice='Raid at 20:00').encode())
                _, mod_ack = await leader.expect_event(2186)
                self.assertEqual(GuildNoticeModifyAck.decode(mod_ack).result, 0)
                for client in active_members:
                    _, info = await client.expect_event(2157)
                    guild_info = GuildInfoNot.decode(info).guild
                    self.assertEqual(guild_info.notice, 'Raid at 20:00')
                    self.assertGreater(guild_info.notice_time, 0)

                leader.send_event(2188, GuildNoticeDeleteReq().encode())
                _, del_ack = await leader.expect_event(2189)
                self.assertEqual(GuildNoticeDeleteAck.decode(del_ack).result, 0)
                for client in active_members:
                    _, info = await client.expect_event(2157)
                    guild_info = GuildInfoNot.decode(info).guild
                    self.assertEqual((guild_info.notice, guild_info.notice_time), ('', 0))

                # Delegating master updates master_id, swaps grades and broadcasts 2157 + 2158 + 2159.
                leader.send_event(2173, GuildGradeDelegationReq(target_uid=ids[1]).encode())
                _, delg_ack = await leader.expect_event(2174)
                self.assertEqual(GuildGradeDelegationAck.decode(delg_ack).result, 0)
                self.assertEqual(store.guild(created.guild_uid)['master_id'], ids[1])
                self.assertEqual(chars[0]['guild_grade'], guilds.GRADE_MEMBER)
                self.assertEqual(chars[1]['guild_grade'], guilds.GRADE_MASTER)
                for client in active_members:
                    _, info = await client.expect_event(2157)
                    self.assertEqual(GuildInfoNot.decode(info).guild.leader_uid, ids[1])
                    _, roster = await client.expect_event(2158)
                    grades = {m.char_uid: m.grade for m in GuildPersonListNot.decode(roster).members}
                    self.assertEqual(grades, {ids[0]: guilds.GRADE_MEMBER, ids[1]: guilds.GRADE_MASTER})
                    _, history = await client.expect_event(2159)
                    self.assertEqual([e.history_type for e in GuildHistoryNot.decode(history).entries],
                                     [guilds.HISTORY_GRADE, guilds.HISTORY_GRADE])
            finally:
                for client in others:
                    await client.close()

        self.run_async(self.with_server(scenario))

    def test_party_room_members_count_for_founding(self):
        """Invitees who joined the leader's town party room (5003) count as the party."""
        async def scenario(leader):
            from types import SimpleNamespace
            from darkblood.games.handlers.dungeon.rooms import DungeonRoom
            world = GameWorldManager.get()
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
