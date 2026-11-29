"""Guild creation, roster, bank, skills, broker, siege and citadel handlers."""
import time

from darkblood.core.serialization.jser import event
from darkblood.games import guilds
from darkblood.games.dispatcher import packet_handler
from darkblood.games.network.messages import (
    CitadelRoundClearAck,
    CitadelRoundClearReq,
    CurrentGuildSkillNot,
    GuildAllSkillInitAck,
    GuildAllSkillInitReq,
    GuildBrokerBidAck,
    GuildBrokerBidReq,
    GuildBrokerListAck,
    GuildBrokerReturnPointAck,
    GuildBrokerReturnPointReq,
    GuildCreateAck,
    GuildCreateCompleteNot,
    GuildCreateProposalAck,
    GuildCreateProposalReq,
    GuildCreateReq,
    GuildDismissalStartAck,
    GuildDismissalStopAck,
    GuildFalloutStartAck,
    GuildFalloutStopAck,
    GuildInfoNot,
    GuildGradeDelegationAck,
    GuildGradeDelegationReq,
    GuildInviteAck,
    GuildInviteNot,
    GuildInviteReq,
    GuildLearnSkillAck,
    GuildLearnSkillReq,
    GuildLevelUpAck,
    GuildLevelUpReq,
    GuildMoneyInAck,
    GuildMoneyInReq,
    GuildMoneyOutAck,
    GuildMoneyOutReq,
    GuildNameChangeAck,
    GuildNameChangeReq,
    GuildNoticeDeleteAck,
    GuildNoticeDeleteReq,
    GuildNoticeModifyAck,
    GuildNoticeModifyReq,
    GuildPersonArenaGradeModifyAck,
    GuildPersonArenaGradeModifyReq,
    GuildPersonExpulsionAck,
    GuildPersonExpulsionCompleteNot,
    GuildPersonExpulsionReq,
    GuildPersonGradeModifyAck,
    GuildPersonGradeModifyReq,
    GuildPersonIntroductionAck,
    GuildPersonIntroductionReq,
    GuildPersonJoinAck,
    GuildPersonJoinReq,
    GuildPersonLeaveAck,
    GuildPersonLeaveReq,
    GuildPersonListNot,
    GuildPersonSiegeTeamIdxModifyAck,
    GuildPersonSiegeTeamIdxModifyReq,
    GuildSiegeChangeOfficerAck,
    GuildSiegeChangeOfficerReq,
    GuildSkillChangeUseStateAck,
    GuildSkillChangeUseStateReq,
    GuildSkillEntry,
    GuildSkillNot,
    GuildSupplyGetRewardAck,
    GuildSupplyGetRewardReq,
    GuildViewedNoticeNot,
    RefuseGuildInviteForwardNot,
    RefuseGuildInviteNot,
    SiegeTeamMembers,
    UpdateCharInfoNot,
)
from darkblood.games.network import results
from darkblood.player_management.characters import add_gold, gold_of, spend_gold
from darkblood.games.party import PartyManager
from darkblood.games.world import GameWorldManager, _town_character


class GuildHandlers:
    # ------------------------------------------------------------ shared state

    def _guild_of(self, char):
        uid = guilds.guild_uid_of(char)
        return self.store().guild(uid) if uid > 0 else None

    def _member_context(self, char_id):
        """(account, char, world player or None) of a guild member, online or not."""
        player = GameWorldManager.get().get_player(int(char_id))
        account, char = self.store().get_by_id(int(char_id))
        if player is not None and player.char_data is not None:
            char = player.char_data
        return account, char, player

    def _roster(self, guild):
        entries = []
        for cid in guilds.member_ids(guild):
            _, char, player = self._member_context(cid)
            if char is None:
                continue
            record = guild['members'][str(cid)]
            entries.append(guilds.roster_entry(char, record, player.square_id if player else None))
        return entries

    async def _send_to_members(self, guild, message, note, exclude=None):
        world = GameWorldManager.get()
        sessions = [p.session for p in (world.get_player(cid) for cid in guilds.member_ids(guild))
                    if p is not None and p.char_id != exclude]
        await self.send_to(sessions, message, note=note)

    async def _refresh_peer_view(self, player):
        """5096 to the member's town so peers show the new guild name above it."""
        if player is None or player.loading:
            return
        char = _town_character(player)
        ev = event(5096, UpdateCharInfoNot(character=char, guild_name=char.guild_name).encode())
        await GameWorldManager.get().broadcast_to_square(
            player.square_id, ev, exclude_char_id=player.char_id, layer_id=player.layer_id,
            note=f'update char info 5096 (guild) {char.name}')

    async def send_guild_state(self):
        """2157 + 2158 for the active character (after a town load), and its online
        entry to the other members."""
        char = self.current_char()
        if char is None or not guilds.in_guild(char):
            return
        guild = self._guild_of(char)
        if guild is None or str(int(char['id'])) not in guild['members']:
            guilds.remove_member(None, char)  # guild deleted or member removed while offline
            self.save_char()
            return
        await self.send_msg(GuildInfoNot(guild=guilds.guild_info(guild)), note=f'guild info not ({guild["name"]})')
        roster = self._roster(guild)
        await self.send_msg(GuildPersonListNot(members=roster), note=f'guild person list not ({len(roster)})')
        mine = [e for e in roster if e.char_uid == int(char['id'])]
        if mine:
            await self._send_to_members(guild, GuildPersonListNot(members=mine),
                                        note=f'guild member online ({char.get("name")})', exclude=int(char['id']))

    async def _found_guild(self, name, master, others, correlation, cost):
        """Create the guild, answer 2151 (founder) / 5123 (others), then 2157 + 2158."""
        store = self.store()
        guild = store.create_guild(name, guilds.new_guild_record(name, master))
        if guild is None:
            return guilds.NAME_IN_USE
        if cost:
            spend_gold(master, cost)
        guilds.add_member(guild, master, guilds.GRADE_MASTER)
        for _, char, _ in others:
            guilds.add_member(guild, char, guilds.GRADE_MEMBER)
        store.save_guild(guild)
        self.save_char()
        for account, char, _ in others:
            store.save_char(account, int(char['id']))
        await self.reply(GuildCreateAck(result=0, guild_uid=guild['uid'], guild_name=name,
                                        remain_gold=gold_of(master)),
                         correlation, note=f'guild create ack ({name} uid={guild["uid"]})')
        done = GuildCreateCompleteNot(new_guild_uid=guild['uid'], guild_name=name)
        await self.send_to([p.session for _, _, p in others if p is not None], done,
                           note=f'guild create complete not ({name})')
        await self._send_to_members(guild, GuildInfoNot(guild=guilds.guild_info(guild)),
                                    note=f'guild info not ({name})')
        await self._send_to_members(guild, GuildPersonListNot(members=self._roster(guild)),
                                    note=f'guild person list not ({name})')
        world = GameWorldManager.get()
        for cid in guilds.member_ids(guild):
            await self._refresh_peer_view(world.get_player(cid))
        return 0

    # ---------------------------------------------------------------- founding

    @packet_handler(5121)
    async def handle_guild_create_proposal(self, correlation, body):
        """5121 eERC_GUILD_CREATE_PROPOSAL_REQ (JUserClient::CreateGuildREQ 0x007935F0,
        sent by the founding window after TryCreateGuild 0x005A5450 passes 0x00929C50).

        Refusals answer 5122 with a JERI code; success answers 2151 / 5123 (5122 with
        result 0 only logs "Never get here~!" in 0x00759750).
        """
        req = GuildCreateProposalReq.decode(body)
        name = req.guild_name.strip()
        self.transport.record('guild-proposal-req', body, name=name)
        char = self.current_char()
        result, others = self._founding_party(char)
        if not result:
            result = guilds.found_refusal(char, [c for _, c, _ in others], name, self.store())
        if not result:
            result = await self._found_guild(name, char, others, correlation, guilds.FOUND_COST)
        if result:
            await self.reply(GuildCreateProposalAck(result=result), correlation,
                             note=f'guild create refused ({name}: result={result})')

    def _founding_party(self, char):
        """(result, other members) for the founder's party: the leader with 3 others."""
        if char is None:
            return results.NO_EXIST_CHAR, []
        my_id = int(char['id'])
        # The client's party list (0x00929C50) is the town party room: invitees with a
        # room UID join it through 5003, others through 5054 (PartyManager). Live
        # 2026-11-29: Mage1 and Hunter1 joined Warr's room by 5003, so the
        # PartyManager party alone had two members and founding was refused.
        ids = set()
        party = PartyManager.get().get_player_party(my_id)
        if party is not None and party.leader_id == my_id:
            ids.update(party.member_ids())
        room = self.session.dungeon.room
        if room is not None and room.host is self.session:
            ids.update(int(member['id']) for member in room.members.values())
        ids.add(my_id)
        if len(ids) < guilds.FOUND_PARTY_SIZE:
            return results.INVALID_STATE, []
        others = []
        for cid in sorted(ids):
            if cid == my_id:
                continue
            account, member, player = self._member_context(cid)
            if member is None or player is None:
                return results.NO_EXIST_CHAR, []
            others.append((account, member, player))
        return 0, others

    @packet_handler(2150)
    async def handle_guild_create(self, correlation, body):
        """2150 eEGS_GUILD_CREATE_REQ -> 2151 (0x00793720). No client sender is
        recovered (the founding window sends 5121); kept as a solo, free founding."""
        req = GuildCreateReq.decode(body)
        name = req.guild_name.strip('\x00').strip()
        self.transport.record('guild-create-req', body, name=name)
        char = self.current_char()
        result = results.NO_EXIST_CHAR if char is None else 0
        if not result:
            if not name or len(name) > guilds.NAME_MAX_LEN:
                result = results.NICK_INVALID
            elif guilds.in_guild(char):
                result = guilds.ALREADY_IN_GUILD
        if not result:
            result = await self._found_guild(name, char, [], correlation, 0)
        if result:
            await self.reply(GuildCreateAck(result=result), correlation, note=f'guild create refused ({result})')

    # -------------------------------------------------------------- membership

    @packet_handler(2155)
    async def handle_guild_person_join(self, correlation, body):
        # eEGS_GUILD_PERSON_JOIN_REQ (0x00793DF0) -> 2156 eEGS_GUILD_PERSON_JOIN_ACK (0x0075A220).
        req = GuildPersonJoinReq.decode(body)
        self.transport.record('guild-join-req', body, guild_uid=req.guild_uid)
        char = self.current_char()
        guild = self.store().guild(req.guild_uid) if req.guild_uid > 0 else None
        if char is None:
            result = results.NO_EXIST_CHAR
        elif guilds.in_guild(char):
            result = guilds.MEMBER_IN_GUILD
        elif guild is None:
            result = results.INVALID_STATE
        else:
            result = 0
        if result:
            await self.reply(GuildPersonJoinAck(result=result), correlation, note=f'guild join refused ({result})')
            return
        guilds.add_member(guild, char, guilds.GRADE_MEMBER)
        self.store().save_guild(guild)
        self.save_char()
        await self.reply(GuildPersonJoinAck(result=0), correlation, note=f'guild person join ack ({guild["name"]})')
        await self.send_guild_state()
        await self._refresh_peer_view(GameWorldManager.get().get_player(int(char['id'])))

    @packet_handler(2160)
    async def handle_guild_invite(self, correlation, body):
        # eEGS_GUILD_INVITE_REQ -> 2161 eEGS_GUILD_INVITE_ACK (0x00759870)
        # + 6015 eERT_GUILD_INVITE_REQ (0x00759AB0) delivered to online invitee.
        req = GuildInviteReq.decode(body)
        target_name = req.char_name.strip('\x00').strip()
        self.transport.record('guild-invite-req', body, target=target_name)
        char = self.current_char()
        guild = self._guild_of(char)
        target = next((p for p in GameWorldManager.get().players.values()
                       if p.char_data.get('name', '').lower() == target_name.lower()), None)
        if guild is None:
            result = results.INVALID_STATE
        elif target is None or not target.session or not getattr(target.session, 'transport', None):
            result = results.NO_EXIST_CHAR
        elif guilds.in_guild(target.char_data):
            result = guilds.MEMBER_IN_GUILD
        else:
            result = 0
        if result:
            await self.reply(GuildInviteAck(result=result), correlation, note=f'guild invite refused ({result})')
            return
        _, master, _ = self._member_context(guild['master_id'])
        notice = GuildInviteNot(
            recv_char_nick=target.char_data.get('name', target_name),
            guild_uid=guild['uid'],
            guild_name=guild['name'],
            invite_name=char.get('name', ''),
            master_name=(master or {}).get('name', ''),
            guild_lv=int(guild.get('level', 1)),
            member_count=len(guild['members']),
        ).encode()
        await target.session.transport.send_event(event(6015, notice), note=f'guild invite not to {target_name}')
        await self.reply(GuildInviteAck(result=0), correlation, note=f'guild invite ack (target={target_name})')

    @packet_handler(2162)
    async def handle_guild_person_leave(self, correlation, body):
        # eEGS_GUILD_PERSON_LEAVE_REQ (0x00790000.c:2761) -> 2163 eEGS_GUILD_PERSON_LEAVE_ACK (0x00759CA0).
        GuildPersonLeaveReq.decode(body)
        self.transport.record('guild-leave-req', body)
        char = self.current_char()
        guild = self._guild_of(char)
        if char is None or guild is None:
            await self.reply(GuildPersonLeaveAck(result=results.INVALID_STATE), correlation,
                             note='guild leave refused (no guild)')
            return
        if int(guild['master_id']) == int(char['id']):
            await self.reply(GuildPersonLeaveAck(result=guilds.MASTER_CANNOT_LEAVE), correlation,
                             note='guild leave refused (master)')
            return
        guilds.remove_member(guild, char)
        self.store().save_guild(guild)
        self.save_char()
        await self.reply(GuildPersonLeaveAck(result=0), correlation, note=f'guild person leave ack ({guild["name"]})')
        await self._send_to_members(guild, GuildPersonListNot(members=[guilds.removed_entry(char['id'])]),
                                    note=f'guild member left ({char.get("name")})')
        await self._refresh_peer_view(GameWorldManager.get().get_player(int(char['id'])))


    @packet_handler(2179)
    async def handle_guild_money_in(self, correlation, body):
        # eEGS_GUILD_MONEY_IN_REQ (0x00790000.c:3031) -> 2180 eEGS_GUILD_MONEY_IN_ACK (0x00794250).
        req = GuildMoneyInReq.decode(body)
        self.transport.record('guild-money-in-req', body, amount=req.amount)
        char = self.current_char()
        guild = self._guild_of(char)
        deposit = max(0, req.amount)
        if guild is None:
            await self.reply(GuildMoneyInAck(result=results.INVALID_STATE), correlation,
                             note='guild money in refused (no guild)')
            return
        if not spend_gold(char, deposit):
            await self.reply(GuildMoneyInAck(result=results.NOT_ENOUGH_AR), correlation,
                             note=f'guild money in refused (need {deposit} AR, have {gold_of(char)})')
            return
        guild['money'] = guild_money = int(guild.get('money', 0)) + deposit
        self.store().save_guild(guild)
        self.save_char()
        # remain_gold is the player's own AR: 0x00794250 writes it to player +0x70.
        ack = GuildMoneyInAck(result=0, remain_gold=gold_of(char))
        await self.reply(ack, correlation, note=f'guild money in ack (deposited={req.amount} guild_money={guild_money})')


    @packet_handler(2181)
    async def handle_guild_money_out(self, correlation, body):
        # eEGS_GUILD_MONEY_OUT_REQ (0x00790000.c:3141) -> 2182 eEGS_GUILD_MONEY_OUT_ACK (0x00794470).
        req = GuildMoneyOutReq.decode(body)
        self.transport.record('guild-money-out-req', body, amount=req.amount)
        char = self.current_char()
        guild = self._guild_of(char)
        if guild is None:
            await self.reply(GuildMoneyOutAck(result=results.INVALID_STATE), correlation,
                             note='guild money out refused (no guild)')
            return
        if req.amount > int(guild.get('money', 0)):
            # JERI_GUILD_40 "Exceeds the total amount of guild funds."
            await self.reply(GuildMoneyOutAck(result=260), correlation,
                             note=f'guild money out refused ({req.amount} > {guild.get("money", 0)})')
            return
        withdraw = max(0, req.amount)
        guild['money'] = guild_money = int(guild.get('money', 0)) - withdraw
        add_gold(char, withdraw)
        self.store().save_guild(guild)
        self.save_char()
        # remain_gold is the player's own AR: 0x00794470 writes it to player +0x70.
        ack = GuildMoneyOutAck(result=0, remain_gold=gold_of(char))
        await self.reply(ack, correlation, note=f'guild money out ack (withdrawn={req.amount} remain_guild_money={guild_money})')


    @packet_handler(2183)
    async def handle_guild_level_up(self, correlation, body):
        # eEGS_GUILD_LEVEL_UP_REQ (0x00790000.c:3250) -> 2184 eEGS_GUILD_LEVEL_UP_ACK (0x00753380).
        req = GuildLevelUpReq.decode(body)
        self.transport.record('guild-level-up-req', body)
        guild = self._guild_of(self.current_char())
        new_level = 1
        if guild is not None:
            guild['level'] = new_level = int(guild.get('level', 1)) + 1
            self.store().save_guild(guild)
        ack = GuildLevelUpAck(result=0, new_level=new_level)
        await self.reply(ack, correlation, note=f'guild level up ack (new_level={new_level})')


    @packet_handler(2185)
    async def handle_guild_notice_modify(self, correlation, body):
        # eEGS_GUILD_NOTICE_MODIFY_REQ (0x00790000.c:3278) -> 2186 eEGS_GUILD_NOTICE_MODIFY_ACK (0x0075A120).
        req = GuildNoticeModifyReq.decode(body)
        self.transport.record('guild-notice-modify-req', body, notice=req.notice)
        guild = self._guild_of(self.current_char())
        if guild is not None:
            guild['notice'] = req.notice
            guild['notice_time'] = int(time.time())
            self.store().save_guild(guild)
        ack = GuildNoticeModifyAck(result=0)
        await self.reply(ack, correlation, note='guild notice modify ack')


    @packet_handler(2188)
    async def handle_guild_notice_delete(self, correlation, body):
        # eEGS_GUILD_NOTICE_DELETE_REQ (0x00790000.c:3388) -> 2189 eEGS_GUILD_NOTICE_DELETE_ACK (0x0074B830).
        req = GuildNoticeDeleteReq.decode(body)
        self.transport.record('guild-notice-delete-req', body)
        guild = self._guild_of(self.current_char())
        if guild is not None:
            guild['notice'] = ''
            guild['notice_time'] = 0
            self.store().save_guild(guild)
        ack = GuildNoticeDeleteAck(result=0)
        await self.reply(ack, correlation, note='guild notice delete ack')


    @packet_handler(2214)
    async def handle_guild_all_skill_init(self, correlation, body):
        # eEGS_GUILD_ALL_SKILL_INIT_REQ -> 2215 eEGS_GUILD_ALL_SKILL_INIT_ACK (0x00752D80).
        req = GuildAllSkillInitReq.decode(body)
        self.transport.record('guild-all-skill-init-req', body)
        char = self.current_char()
        if char:
            char['guild_skills'] = {}
            self.save_char()
        ack = GuildAllSkillInitAck(result=0, param=0)
        await self.reply(ack, correlation, note='guild all skill init ack')


    @packet_handler(2314)
    async def handle_guild_name_change(self, correlation, body):
        # eEGS_GUILD_NAME_CHANGE_REQ -> 2315 eEGS_GUILD_NAME_CHANGE_ACK (0x00780590).
        req = GuildNameChangeReq.decode(body)
        new_name = req.new_name.strip()
        self.transport.record('guild-name-change-req', body, new_name=new_name)
        char = self.current_char()
        if char is None or not new_name:
            result = results.NO_EXIST_CHAR if char is None else results.INVALID_STATE
            await self.reply(GuildNameChangeAck(result=result), correlation, note='guild name change refused')
            return
        char['guild_name'] = new_name
        self.save_char()
        ack = GuildNameChangeAck(result=0, items=[], new_name=new_name)
        await self.reply(ack, correlation, note=f'guild name change ack ({new_name})')


    @packet_handler(2164)
    async def handle_guild_person_grade_modify(self, correlation, body):
        # eEGS_GUILD_PERSON_GRADE_MODIFY_REQ -> 2165 eEGS_GUILD_PERSON_GRADE_MODIFY_ACK (0x00753170).
        req = GuildPersonGradeModifyReq.decode(body)
        member_uid = req.member_uids[0] if req.member_uids else 0
        self.transport.record('guild-person-grade-modify-req', body, member_uids=req.member_uids, new_grade=req.new_grade)
        ack = GuildPersonGradeModifyAck(result=0, member_uid=member_uid, new_grade=req.new_grade)
        await self.reply(ack, correlation, note=f'guild person grade modify ack (member={member_uid})')


    @packet_handler(2166)
    async def handle_guild_fallout_start(self, correlation, body):
        # eEGS_GUILD_FALLOUT_START_REQ (0x00793EA0) -> 2167 eEGS_GUILD_FALLOUT_START_ACK (0x00759D60).
        char = self.current_char()
        if char is not None:
            char['guild_fallout'] = True
            self.save_char()
        await self.reply(GuildFalloutStartAck(result=0), correlation, note='guild fallout start ack')


    @packet_handler(2168)
    async def handle_guild_fallout_stop(self, correlation, body):
        # eEGS_GUILD_FALLOUT_STOP_REQ (0x00793FA0) -> 2169 eEGS_GUILD_FALLOUT_STOP_ACK (0x0074B830).
        char = self.current_char()
        if char is not None:
            char.pop('guild_fallout', None)
            self.save_char()
        await self.reply(GuildFalloutStopAck(result=0), correlation, note='guild fallout stop ack')


    @packet_handler(2173)
    async def handle_guild_grade_delegation(self, correlation, body):
        # eEGS_GUILD_GRADE_DELEGATION_REQ (0x00794020) -> 2174 eEGS_GUILD_GRADE_DELEGATION_ACK (0x0074B830).
        req = GuildGradeDelegationReq.decode(body)
        self.transport.record('guild-grade-delegation-req', body, target_uid=req.target_uid)
        await self.reply(GuildGradeDelegationAck(result=0), correlation,
                         note=f'guild grade delegation ack (target={req.target_uid})')


    @packet_handler(2175)
    async def handle_guild_person_expulsion(self, correlation, body):
        # eEGS_GUILD_PERSON_EXPULSION_REQ (0x007940D0) -> 2176 eEGS_GUILD_PERSON_EXPULSION_ACK (0x0074B830).
        req = GuildPersonExpulsionReq.decode(body)
        self.transport.record('guild-person-expulsion-req', body, member_uids=req.member_uids)
        char = self.current_char()
        guild = self._guild_of(char)
        if guild is None or int(guild['master_id']) != int(char['id']):
            await self.reply(GuildPersonExpulsionAck(result=results.INVALID_STATE), correlation,
                             note='guild expulsion refused (not the master)')
            return
        removed = []
        for uid in req.member_uids:
            cid = self.char_id_from_uid(uid)
            if cid == int(guild['master_id']) or str(cid) not in guild['members']:
                continue
            account, member, target = self._member_context(cid)
            guild['members'].pop(str(cid), None)
            removed.append(guilds.removed_entry(cid))
            if member is not None:
                guilds.remove_member(None, member)
                self.store().save_char(account, cid)
            if target and target.session and getattr(target.session, 'transport', None):
                await target.session.transport.send_event(
                    event(6017, GuildPersonExpulsionCompleteNot().encode()),
                    note=f'guild expulsion complete not ({uid})',
                )
                await self._refresh_peer_view(target)
        self.store().save_guild(guild)
        if removed:
            await self._send_to_members(guild, GuildPersonListNot(members=removed),
                                        note=f'guild members expelled ({len(removed)})')
        await self.reply(GuildPersonExpulsionAck(result=0), correlation,
                         note=f'guild person expulsion ack (count={len(req.member_uids)})')


    @packet_handler(2187)
    async def handle_guild_viewed_notice(self, correlation, body):
        # eEGS_GUILD_VIEWED_NOTICE_NOT (0x00794700): fire-and-forget.
        req = GuildViewedNoticeNot.decode(body)
        self.transport.record('guild-viewed-notice-not', body, notice_time=req.notice_time)


    @packet_handler(2190)
    async def handle_guild_dismissal_start(self, correlation, body):
        # eEGS_GUILD_DISMISSAL_START_REQ (0x007947A0) -> 2191 eEGS_GUILD_DISMISSAL_START_ACK (0x0074B830).
        char = self.current_char()
        if char is not None:
            char['guild_dismissal'] = True
            self.save_char()
        await self.reply(GuildDismissalStartAck(result=0), correlation, note='guild dismissal start ack')


    @packet_handler(2192)
    async def handle_guild_dismissal_stop(self, correlation, body):
        # eEGS_GUILD_DISMISSAL_STOP_REQ (0x00794820) -> 2193 eEGS_GUILD_DISMISSAL_STOP_ACK (0x0074B830).
        char = self.current_char()
        if char is not None:
            char.pop('guild_dismissal', None)
            self.save_char()
        await self.reply(GuildDismissalStopAck(result=0), correlation, note='guild dismissal stop ack')


    @packet_handler(2206)
    async def handle_guild_learn_skill(self, correlation, body):
        # eEGS_GUILD_LEARN_SKILL_REQ (0x00794B10) -> 2207 eEGS_GUILD_LEARN_SKILL_ACK (0x0074B820).
        req = GuildLearnSkillReq.decode(body)
        char = self.current_char()
        entries = []
        if char is not None:
            skills = char.setdefault('guild_skills', {})
            skills[str(req.skill_id)] = {'level': req.skill_level, 'is_used': False}
            self.save_char()
            entries = [
                GuildSkillEntry(skill_id=int(sid) & 0xFFFF, skill_level=int(info.get('level', 1)),
                                is_used=bool(info.get('is_used', False)))
                for sid, info in skills.items()
            ]
        await self.reply(GuildLearnSkillAck(result=0), correlation,
                         note=f'guild learn skill ack (skill={req.skill_id} lv={req.skill_level})')
        await self.send_msg(GuildSkillNot(flag=True, skills=entries), note='guild skill not')


    @packet_handler(2208)
    async def handle_guild_skill_change_use_state(self, correlation, body):
        # eEGS_GUILD_SKILL_CHANGE_USE_STATE_REQ (0x00794BC0) -> 2209 eEGS_GUILD_SKILL_CHANGE_USE_STATE_ACK (0x0074B820).
        req = GuildSkillChangeUseStateReq.decode(body)
        char = self.current_char()
        active = []
        guild_uid = 0
        if char is not None:
            guild_uid = guilds.guild_uid_of(char)
            skills = char.setdefault('guild_skills', {})
            entry = skills.setdefault(str(req.skill_id), {'level': 1, 'is_used': False})
            entry['is_used'] = not bool(entry.get('is_used', False))
            self.save_char()
            active = [
                GuildSkillEntry(skill_id=int(sid) & 0xFFFF, skill_level=int(info.get('level', 1)), is_used=True)
                for sid, info in skills.items() if info.get('is_used')
            ]
        await self.reply(GuildSkillChangeUseStateAck(result=0), correlation,
                         note=f'guild skill use state ack (skill={req.skill_id})')
        await self.send_msg(
            CurrentGuildSkillNot(guild_uid=guild_uid, send_char_uid=self.char_id or 0, use_skills=active),
            note='current guild skill not',
        )


    @packet_handler(2218)
    async def handle_refuse_guild_invite(self, correlation, body):
        # eEGS_REFUSE_GUILD_INVITE_NOT (0x00795000) -> forwards 6019 to online inviter.
        req = RefuseGuildInviteNot.decode(body)
        char = self.current_char()
        my_nick = char.get('name', '') if char else ''
        inviter = next((p for p in GameWorldManager.get().players.values()
                        if p.char_data.get('name', '').lower() == req.inviter_name.lower()), None)
        if inviter and inviter.session and getattr(inviter.session, 'transport', None):
            fwd = RefuseGuildInviteForwardNot(my_nick=req.inviter_name, refuser_nick=my_nick).encode()
            await inviter.session.transport.send_event(event(6019, fwd),
                                                       note=f'refuse guild invite forward to {req.inviter_name}')


    @packet_handler(2674)
    async def handle_guild_person_introduction(self, correlation, body):
        # eEGS_GUILD_PERSON_INTRODUTION_REQ (0x007A67D0) -> 2675 eEGS_GUILD_PERSON_INTRODUTION_ACK (0x0075CCA0).
        req = GuildPersonIntroductionReq.decode(body)
        char = self.current_char()
        if char is not None:
            char['guild_greeting'] = req.greeting
            char['guild_memo'] = req.memo
            self.save_char()
        await self.reply(GuildPersonIntroductionAck(result=0, greeting=req.greeting, memo=req.memo), correlation,
                         note='guild person introduction ack')


    @packet_handler(2678)
    async def handle_guild_broker_list(self, correlation, body):
        # eEGS_GUILD_BROKER_LIST_REQ (0x007A6880) -> 2679 eEGS_GUILD_BROKER_LIST_ACK (0x00776950).
        await self.reply(GuildBrokerListAck(result=0, brokers={}, remain_second=3600), correlation,
                         note='guild broker list ack')


    @packet_handler(2680)
    async def handle_guild_broker_bid(self, correlation, body):
        # eEGS_GUILD_BROKER_BID_REQ (0x007A6900) -> 2681 eEGS_GUILD_BROKER_BID_ACK (0x0075D040).
        req = GuildBrokerBidReq.decode(body)
        await self.reply(GuildBrokerBidAck(result=0, broker_id=req.broker_id, bid_point=req.bid_point), correlation,
                         note=f'guild broker bid ack (id={req.broker_id} pts={req.bid_point})')


    @packet_handler(2682)
    async def handle_guild_broker_return_point(self, correlation, body):
        # eEGS_GUILD_BROKER_RETURN_POINT_REQ (0x007A6A50) -> 2683 eEGS_GUILD_BROKER_RETURN_POINT_ACK (0x0075D180).
        req = GuildBrokerReturnPointReq.decode(body)
        await self.reply(GuildBrokerReturnPointAck(result=0, broker_id=req.broker_id, return_point=0), correlation,
                         note=f'guild broker return point ack (id={req.broker_id})')


    @packet_handler(2684)
    async def handle_guild_supply_get_reward(self, correlation, body):
        # eEGS_GUILD_SUPPLY_GET_REWARD_REQ (0x007A6AF0) -> 2685 eEGS_GUILD_SUPPLY_GET_REWARD_ACK (0x00783F70).
        req = GuildSupplyGetRewardReq.decode(body)
        await self.reply(GuildSupplyGetRewardAck(result=0, supply_reward_uid=req.supply_reward_uid, items=[]),
                         correlation, note=f'guild supply get reward ack (uid={req.supply_reward_uid})')


    @packet_handler(2426)
    async def handle_guild_person_arena_grade_modify(self, correlation, body):
        # eEGS_GUILD_PERSON_ARENA_GRADE_MODIFY_REQ -> 2427 eEGS_GUILD_PERSON_ARENA_GRADE_MODIFY_ACK (0x00771D70).
        req = GuildPersonArenaGradeModifyReq.decode(body)
        await self.reply(
            GuildPersonArenaGradeModifyAck(result=0, char_uids=req.char_uids, arena_permission=req.arena_permission),
            correlation, note=f'guild arena grade modify ack (count={len(req.char_uids)})',
        )


    @packet_handler(2450)
    async def handle_guild_siege_change_officer(self, correlation, body):
        # eEGS_GUILD_SIEGE_CHANGE_OFFICER_REQ -> 2451 eEGS_GUILD_SIEGE_CHANGE_OFFICER_ACK (0x0076CA40).
        req = GuildSiegeChangeOfficerReq.decode(body)
        await self.reply(
            GuildSiegeChangeOfficerAck(result=0, change_char_uid=req.change_char_uid, changed_chars={}),
            correlation, note=f'guild siege change officer ack (uid={req.change_char_uid})',
        )


    @packet_handler(2453)
    async def handle_guild_person_siege_team_idx_modify(self, correlation, body):
        # eEGS_GUILD_PERSON_SIEGE_TEAMIDX_MODIFY_REQ (0x0079DE80) -> 2454 ACK (0x0077C550).
        req = GuildPersonSiegeTeamIdxModifyReq.decode(body)
        teams = {}
        for char_uid, team_idx in req.team_changes.items():
            teams.setdefault(team_idx, []).append(char_uid)
        team_map = {idx: SiegeTeamMembers(member_uids=uids) for idx, uids in teams.items()}
        await self.reply(
            GuildPersonSiegeTeamIdxModifyAck(result=0, team_char_list=team_map),
            correlation, note=f'guild siege team modify ack ({len(req.team_changes)} changes)',
        )


    @packet_handler(2599)
    async def handle_citadel_round_clear(self, correlation, body):
        # eEGS_CITADEL_ROUND_CLEAR_REQ (0x007A4D80) -> 2600 eEGS_CITADEL_ROUND_CLEAR_ACK (0x0075BF20).
        req = CitadelRoundClearReq.decode(body)
        await self.reply(
            CitadelRoundClearAck(result=0, next_round=req.cur_round + 1),
            correlation, note=f'citadel round clear ack (next={req.cur_round + 1})',
        )

