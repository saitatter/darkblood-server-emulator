"""Guild founding, membership, invites and the shared guild state (2157 / 2158)."""
from typing import Any, Dict, List, Optional, Tuple

from darkblood.core.serialization.jser import event
from darkblood.core.serialization.wire import WireMessage
from darkblood.games import guilds
from darkblood.games.dispatcher import packet_handler
from darkblood.games.network import messages as proto
from darkblood.games.network import results
from darkblood.player_management.characters import gold_of, spend_gold
from darkblood.games.party import town_party
from darkblood.games.world import GameWorldManager, WorldPlayer, town_character
from darkblood.games.handlers.social.service_base import SocialServiceBase
from darkblood.player_management.character_record import StoredCharacter


FoundingMember = Tuple[str, StoredCharacter, WorldPlayer]


class GuildHandlers(SocialServiceBase):
    # ------------------------------------------------------------ shared state

    def _guild_of(self, char: Optional[StoredCharacter]) -> Optional[Dict[str, Any]]:
        uid = guilds.guild_uid_of(char)
        return self.store().guild(uid) if uid > 0 else None

    def _member_context(self, char_id: int) -> Tuple[Optional[str], Optional[StoredCharacter], Optional[WorldPlayer]]:
        """(account, char, world player or None) of a guild member, online or not."""
        player = GameWorldManager.get().get_player(int(char_id))
        account, char = self.store().get_by_id(int(char_id))
        if player is not None and player.char_data is not None:
            char = player.char_data
            if account is None:
                account = player.session.account
        return account, char, player

    def _roster(self, guild: Dict[str, Any]) -> List[proto.GuildMember]:
        entries = []
        for cid in guilds.member_ids(guild):
            _, char, player = self._member_context(cid)
            if char is None:
                continue
            record = guild['members'][str(cid)]
            entries.append(guilds.roster_entry(char, record, player.square_id if player and player.online else None))
        return entries

    async def _send_to_members(self, guild: Dict[str, Any], message: WireMessage, note: str, exclude: Optional[int] = None) -> None:
        world = GameWorldManager.get()
        sessions = [p.session for p in (world.get_player(cid) for cid in guilds.member_ids(guild))
                    if p is not None and p.char_id != exclude]
        await self.send_to(sessions, message, note=note)

    async def _refresh_peer_view(self, player: Optional[WorldPlayer]) -> None:
        """5096 to the member's town so peers show the new guild name above it."""
        if player is None or player.loading:
            return
        char = town_character(player)
        ev = event(5096, proto.UpdateCharInfoNot(character=char.world_details(), guild_name=char.guild_name).encode())
        await GameWorldManager.get().broadcast_to_square(
            player.square_id, ev, exclude_char_id=player.char_id, layer_id=player.layer_id,
            note=f'update char info 5096 (guild) {char.name}')

    async def _send_history(self, guild: Dict[str, Any], entries: List[proto.GuildHistoryEntry],
                            exclude: Optional[int] = None) -> None:
        await self._send_to_members(guild, proto.GuildHistoryNot(entries=entries),
                                    note='guild history update', exclude=exclude)

    async def send_guild_departure(self, player: WorldPlayer) -> None:
        char = player.char_data
        guild = self._guild_of(char)
        if guild is None or str(player.char_id) not in guild['members']:
            return
        entry = guilds.roster_entry(char, guild['members'][str(player.char_id)], None)
        await self._send_to_members(guild, proto.GuildPersonListNot(members=[entry]),
                                    note=f'guild member offline ({char["name"]})', exclude=player.char_id)

    async def send_guild_state(self) -> None:
        """Guild information, roster and history after town load, and the online
        entry to the other members."""
        char = self.current_char()
        if char is None or not guilds.in_guild(char):
            return
        guild = self._guild_of(char)
        if guild is None or str(int(char['id'])) not in guild['members']:
            guilds.remove_member(None, char)  # guild deleted or member removed while offline
            self.save_char()
            return
        await self.send_msg(proto.GuildInfoNot(guild=guilds.guild_info(guild)), note=f'guild info not ({guild["name"]})')
        roster = self._roster(guild)
        await self.send_msg(proto.GuildPersonListNot(members=roster), note=f'guild person list not ({len(roster)})')
        _, master, _ = self._member_context(guild['master_id'])
        await self.send_msg(guilds.full_history(guild, (master or {}).get('name', '')), note='guild history')
        mine = [e for e in roster if e.char_uid == int(char['id'])]
        if mine:
            await self._send_to_members(guild, proto.GuildPersonListNot(members=mine),
                                        note=f'guild member online ({char.get("name")})', exclude=int(char['id']))

    async def _found_guild(self, name: str, master: StoredCharacter, others: List[FoundingMember], correlation: int, cost: int) -> int:
        """Create the guild, answer 2151 (founder) / 5123 (others), then 2157 + 2158."""
        store = self.store()
        guild = store.create_guild(name, guilds.new_guild_record(name, master))
        if guild is None:
            return guilds.NAME_IN_USE
        if cost:
            spend_gold(master, cost)
        guilds.add_member(guild, master, guilds.GRADE_MASTER)
        guilds.append_history(guild, guilds.HISTORY_FOUND, master['name'], when=guild['created'])
        for _, char, _ in others:
            guilds.add_member(guild, char, guilds.GRADE_MEMBER)
            guilds.append_history(guild, guilds.HISTORY_JOIN, char['name'])
        store.save_chars([(self.account, master['id']), *((account, char['id']) for account, char, _ in others)],
                         guild=guild)
        await self.reply(proto.GuildCreateAck(result=0, guild_uid=guild['uid'], guild_name=name,
                                        remain_gold=gold_of(master)),
                         correlation, note=f'guild create ack ({name} uid={guild["uid"]})')
        done = proto.GuildCreateCompleteNot(new_guild_uid=guild['uid'], guild_name=name)
        await self.send_to([p.session for _, _, p in others if p is not None], done,
                           note=f'guild create complete not ({name})')
        await self._send_to_members(guild, proto.GuildInfoNot(guild=guilds.guild_info(guild)),
                                    note=f'guild info not ({name})')
        await self._send_to_members(guild, proto.GuildPersonListNot(members=self._roster(guild)),
                                    note=f'guild person list not ({name})')
        await self._send_to_members(guild, guilds.full_history(guild, master['name']), note='guild history')
        world = GameWorldManager.get()
        for cid in guilds.member_ids(guild):
            await self._refresh_peer_view(world.get_player(cid))
        return 0

    # ---------------------------------------------------------------- founding

    @packet_handler(proto.GuildCreateProposalReq)
    async def handle_guild_create_proposal(self, correlation: int, req: proto.GuildCreateProposalReq) -> None:
        """5121 eERC_GUILD_CREATE_PROPOSAL_REQ (JUserClient::CreateGuildREQ 0x007935F0,
        sent by the founding window after TryCreateGuild 0x005A5450 passes 0x00929C50).

        Refusals answer 5122 with a JERI code; success answers 2151 / 5123 (5122 with
        result 0 only logs "Never get here~!" in 0x00759750).
        """
        name = req.guild_name.strip()
        self.transport.record('guild-proposal-req', req, name=name)
        char = self.current_char()
        result, others = self._founding_party(char)
        if not result:
            assert char is not None  # _founding_party refuses a missing character
            result = guilds.found_refusal(char, [c for _, c, _ in others], name, self.store())
        if char is not None and not result:
            result = await self._found_guild(name, char, others, correlation, guilds.FOUND_COST)
        if result:
            await self.reply(proto.GuildCreateProposalAck(result=result), correlation,
                             note=f'guild create refused ({name}: result={result})')

    def _founding_party(self, char: Optional[StoredCharacter]) -> Tuple[int, List[FoundingMember]]:
        """(result, other members) for the founder's party: the leader with 3 others."""
        if char is None:
            return results.NO_EXIST_CHAR, []
        my_id = int(char['id'])
        # The client's party list (0x00929C50) is the town party room. Live
        # 2026-11-29: Mage1 and Hunter1 joined Warr's room through 5003 and were
        # missing from the PartyManager party, so founding was refused.
        party = town_party(self.session)
        if party is None or party[0] != my_id or len(party[1]) < guilds.FOUND_PARTY_SIZE:
            return results.INVALID_STATE, []
        ids = party[1]
        others = []
        for cid in ids:
            if cid == my_id:
                continue
            account, member, player = self._member_context(cid)
            if account is None or member is None or player is None:
                return results.NO_EXIST_CHAR, []
            others.append((account, member, player))
        return 0, others

    @packet_handler(proto.GuildCreateReq)
    async def handle_guild_create(self, correlation: int, req: proto.GuildCreateReq) -> None:
        """2150 eEGS_GUILD_CREATE_REQ -> 2151 (0x00793720). No client sender is
        recovered (the founding window sends 5121); kept as a solo, free founding."""
        name = req.guild_name.strip('\x00').strip()
        self.transport.record('guild-create-req', req, name=name)
        char = self.current_char()
        result = results.NO_EXIST_CHAR if char is None else 0
        if not result:
            if not name or len(name) > guilds.NAME_MAX_LEN:
                result = results.NICK_INVALID
            elif guilds.in_guild(char):
                result = guilds.ALREADY_IN_GUILD
        if char is not None and not result:
            result = await self._found_guild(name, char, [], correlation, 0)
        if result:
            await self.reply(proto.GuildCreateAck(result=result), correlation, note=f'guild create refused ({result})')

    # -------------------------------------------------------------- membership

    @packet_handler(proto.GuildPersonJoinReq)
    async def handle_guild_person_join(self, correlation: int, req: proto.GuildPersonJoinReq) -> None:
        # eEGS_GUILD_PERSON_JOIN_REQ (0x00793DF0) -> 2156 eEGS_GUILD_PERSON_JOIN_ACK (0x0075A220).
        self.transport.record('guild-join-req', req, guild_uid=req.guild_uid)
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
            await self.reply(proto.GuildPersonJoinAck(result=result), correlation, note=f'guild join refused ({result})')
            return
        assert guild is not None and char is not None  # result 0 above
        guilds.add_member(guild, char, guilds.GRADE_MEMBER)
        entry = guilds.append_history(guild, guilds.HISTORY_JOIN, char['name'])
        self.store().save_chars([(self.account, char['id'])], guild=guild)
        await self.reply(proto.GuildPersonJoinAck(result=0), correlation, note=f'guild person join ack ({guild["name"]})')
        await self.send_guild_state()
        await self._send_history(guild, [entry], exclude=char['id'])
        await self._refresh_peer_view(GameWorldManager.get().get_player(int(char['id'])))

    @packet_handler(proto.GuildInviteReq)
    async def handle_guild_invite(self, correlation: int, req: proto.GuildInviteReq) -> None:
        # eEGS_GUILD_INVITE_REQ -> 2161 eEGS_GUILD_INVITE_ACK (0x00759870)
        # + 6015 eERT_GUILD_INVITE_REQ (0x00759AB0) delivered to online invitee.
        target_name = req.char_name.strip('\x00').strip()
        self.transport.record('guild-invite-req', req, target=target_name)
        char = self.current_char()
        guild = self._guild_of(char)
        target = GameWorldManager.get().find_player_by_name(target_name)
        if guild is None:
            result = results.INVALID_STATE
        elif target is None or not target.online:
            result = results.NO_EXIST_CHAR
        elif guilds.in_guild(target.char_data):
            result = guilds.MEMBER_IN_GUILD
        else:
            result = 0
        if result:
            await self.reply(proto.GuildInviteAck(result=result), correlation, note=f'guild invite refused ({result})')
            return
        assert guild is not None and target is not None and char is not None  # result 0 above
        _, master, _ = self._member_context(guild['master_id'])
        notice = proto.GuildInviteNot(
            recv_char_nick=target.char_data.get('name', target_name),
            guild_uid=guild['uid'],
            guild_name=guild['name'],
            invite_name=char.get('name', ''),
            master_name=(master or {}).get('name', ''),
            guild_lv=int(guild.get('level', 1)),
            member_count=len(guild['members']),
        )
        await self.send_to([target.session], notice, note=f'guild invite not to {target_name}')
        await self.reply(proto.GuildInviteAck(result=0), correlation, note=f'guild invite ack (target={target_name})')

    @packet_handler(proto.GuildPersonLeaveReq)
    async def handle_guild_person_leave(self, correlation: int, req: proto.GuildPersonLeaveReq) -> None:
        # eEGS_GUILD_PERSON_LEAVE_REQ (0x00790000.c:2761) -> 2163 eEGS_GUILD_PERSON_LEAVE_ACK (0x00759CA0).
        self.transport.record('guild-leave-req', req)
        char = self.current_char()
        guild = self._guild_of(char)
        if char is None or guild is None:
            await self.reply(proto.GuildPersonLeaveAck(result=results.INVALID_STATE), correlation,
                             note='guild leave refused (no guild)')
            return
        if int(guild['master_id']) == int(char['id']):
            await self.reply(proto.GuildPersonLeaveAck(result=guilds.MASTER_CANNOT_LEAVE), correlation,
                             note='guild leave refused (master)')
            return
        guilds.remove_member(guild, char)
        entry = guilds.append_history(guild, guilds.HISTORY_LEAVE, char['name'])
        self.store().save_chars([(self.account, char['id'])], guild=guild)
        await self.reply(proto.GuildPersonLeaveAck(result=0), correlation, note=f'guild person leave ack ({guild["name"]})')
        await self._send_to_members(guild, proto.GuildPersonListNot(members=[guilds.removed_entry(char['id'])]),
                                    note=f'guild member left ({char.get("name")})')
        await self._send_history(guild, [entry])
        await self._refresh_peer_view(GameWorldManager.get().get_player(int(char['id'])))


    @packet_handler(proto.GuildPersonExpulsionReq)
    async def handle_guild_person_expulsion(self, correlation: int, req: proto.GuildPersonExpulsionReq) -> None:
        # eEGS_GUILD_PERSON_EXPULSION_REQ (0x007940D0) -> 2176 eEGS_GUILD_PERSON_EXPULSION_ACK (0x0074B830).
        self.transport.record('guild-person-expulsion-req', req, member_uids=req.member_uids)
        char = self.current_char()
        guild = self._guild_of(char)
        if char is None or guild is None or int(guild['master_id']) != int(char['id']):
            await self.reply(proto.GuildPersonExpulsionAck(result=results.INVALID_STATE), correlation,
                             note='guild expulsion refused (not the master)')
            return
        removed = []
        changes = []
        history = []
        targets = []
        for uid in req.member_uids:
            cid = self.char_id_from_uid(uid)
            if cid == int(guild['master_id']) or str(cid) not in guild['members']:
                continue
            account, member, target = self._member_context(cid)
            guild['members'].pop(str(cid), None)
            removed.append(guilds.removed_entry(cid))
            if member is not None and account is not None:
                guilds.remove_member(None, member)
                changes.append((account, cid))
                history.append(guilds.append_history(guild, guilds.HISTORY_EXPULSION, member['name']))
            if target is not None:
                targets.append(target)
        self.store().save_chars(changes, guild=guild)
        for target in targets:
            await self.send_to([target.session], proto.GuildPersonExpulsionCompleteNot(),
                               note=f'guild expulsion complete not ({target.char_id})')
            await self._refresh_peer_view(target)
        if removed:
            await self._send_to_members(guild, proto.GuildPersonListNot(members=removed),
                                        note=f'guild members expelled ({len(removed)})')
        if history:
            await self._send_history(guild, history)
        await self.reply(proto.GuildPersonExpulsionAck(result=0), correlation,
                         note=f'guild person expulsion ack (count={len(req.member_uids)})')


    @packet_handler(proto.RefuseGuildInviteNot)
    async def handle_refuse_guild_invite(self, correlation: int, req: proto.RefuseGuildInviteNot) -> None:
        # eEGS_REFUSE_GUILD_INVITE_NOT (0x00795000) -> forwards 6019 to online inviter.
        char = self.current_char()
        my_nick = char.get('name', '') if char else ''
        inviter = GameWorldManager.get().find_player_by_name(req.inviter_name)
        if inviter is not None:
            fwd = proto.RefuseGuildInviteForwardNot(my_nick=req.inviter_name, refuser_nick=my_nick)
            await self.send_to([inviter.session], fwd, note=f'refuse guild invite forward to {req.inviter_name}')
