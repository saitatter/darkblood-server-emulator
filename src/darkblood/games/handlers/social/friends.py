"""Friends, block list, character/item inspection, achievements and system notices."""
from typing import Optional
import struct

from darkblood.games.network import results
from darkblood.core.serialization.jser import WireError
from darkblood.games.dispatcher import packet_handler
from darkblood.games.network import messages as proto
from darkblood.games.handlers.arena.league import league_arena_info, league_ladder, league_rank
from darkblood.games.world import GameWorldManager, SQUARE_UID_MASK, square_uid
from darkblood.games import achievements
from darkblood.games.entities.character import Character
from darkblood.games.entities.items import EQUIPPED, Item
from darkblood.games.handlers.skills import learned_skill_map
from darkblood.games.handlers.social.service_base import SocialServiceBase
from darkblood.player_management.character_record import StoredCharacter


class FriendsHandlers(SocialServiceBase):
    @packet_handler(2131)
    async def handle_friend_list(self, correlation: int, body: bytes) -> None:
        # eEGS_FRIEND_LIST_REQUEST_REQ -> eEGS_FRIEND_LIST_REQUEST_ACK (2132), handler 0x7712E0:
        # u32 result (0), tag 0x17 map (0x76AE20). Empty map is b'\x17\x00'.
        char = self.current_char()
        friends = [self._friend_entry(uid) for uid in (char or {}).get('friends', [])]
        roster = {entry.uid: entry for entry in friends if entry is not None}
        ack = proto.FriendListAck(friends=roster)
        await self.reply(ack, correlation, note='friend list ack (%d)' % len(roster))
        # Live, 2131 follows 2006 by ~2 s, right before the relay JoinGroup:
        # the earliest point where a town peer sent by 5027 is displayed.
        await GameWorldManager.get().player_ready(self.session)


    def _friend_entry(self, uid: int) -> Optional[proto.FriendEntry]:
        """FriendEntry for a character of any account, or None."""
        world = GameWorldManager.get()
        owner = self.current_char() or {}
        memo = (owner.get('friend_memos') or {}).get(str(uid), '')
        _, char = self.store().get_by_id(uid)
        if char is not None:
            player = world.players.get(uid)
            online = player is not None
            return proto.FriendEntry(
                uid=uid,
                name=char.get('name', ''),
                level=int(char['level']),
                char_class=int(char['char_class']),
                location=player.square_id if player is not None else -1,
                memo=memo,
                is_online=online,
            )
        return None


    @packet_handler(2569)
    async def handle_friend_block_list_request(self, correlation: int, body: bytes) -> None:
        # eEGS_FRIEND_BLOCK_LIST_REQUEST_REQ -> 2570 (0x00772160, mapFriendBlockList).
        char = self.current_char() or {}
        block_list = {}
        for uid_key, memo in char.get('blocked_friends', {}).items():  # char may be {} (no character)
            uid = int(uid_key)
            other = self.find_char(uid) or {}
            block_list[uid] = proto.FriendEntry(uid=uid, name=other.get('name', ''),
                                          char_class=int(other.get('char_class', 0)) & 0xFF,
                                          level=min(int(other.get('level', 1)), 0xFF), memo=memo or '',
                                          is_online=False)
        await self.reply(proto.FriendBlockListRequestAck(block_list=block_list), correlation,
                         note=f'friend block list ack ({len(block_list)})')


    @packet_handler(2352)
    async def handle_ip_address(self, correlation: int, body: bytes) -> None:
        # eEGS_IP_ADDRESS_NOT: client LAN/WAN IP notification only.
        pass


    @packet_handler(2203)
    async def handle_computer_stat(self, correlation: int, body: bytes) -> None:
        # eEGS_COMPUTER_STAT_NOT: client hardware report; notification only.
        pass


    @packet_handler(0)
    async def handle_keepalive(self, correlation: int, body: bytes) -> None:
        # Application-level keepalive heartbeat sent by client periodically.
        pass


    @packet_handler(2024)
    async def handle_get_invite_list(self, correlation: int, body: bytes) -> None:
        # eEGS_GET_INVITELIST_REQ (Find user) -> 2025 eEGS_GET_INVITELIST_ACK
        # (0x006A2E10): the other online players that match the search.
        try:
            req = proto.GetInviteListReq.decode(body)
        except (WireError, struct.error):
            await self.reply(proto.GetInviteListAck(), correlation, note='invite list ack (bad request)')
            return
        square = req.square_uid & SQUARE_UID_MASK if req.square_uid >= 0 else None
        users = []
        for player in GameWorldManager.get().players.values():
            if player.char_id == self.char_id:
                continue
            record = player.char_data
            level = int(record.get('level', 1))
            char_class = int(record.get('char_class', 0)) & 0xFF
            if not req.low_level <= level <= req.high_level:
                continue
            if req.job < 7 and (char_class & 0x0F) != req.job:  # 7 = eCK_Max, taken as "any class"
                continue
            if square is not None and player.square_id != square:
                continue
            if req.layer_net_id != -1 and player.layer_id != req.layer_net_id:
                continue
            users.append(proto.RoomMemberInfo(square_uid=square_uid(player.square_id), char_uid=player.char_id,
                                        name=record.get('name', ''), char_class=char_class,
                                        stress=int(record.get('stress', 0)), level=min(level, 0xFF)))
        # Page size not recovered: everything is sent as page 0.
        ack = proto.GetInviteListAck(users=users)
        await self.reply(ack, correlation, note='invite list ack (%d users, lv %d-%d, job %d)'
                                             % (len(users), req.low_level, req.high_level, req.job))


    @packet_handler(proto.FriendListAddReq)
    async def handle_friend_list_add(self, correlation: int, req: proto.FriendListAddReq) -> None:
        # eEGS_FRIEND_LIST_ADD_REQ (0x00790000.c:1595) -> 2140 eEGS_FRIEND_LIST_ADD_ACK (0x007591A0).
        self.transport.record('friend-add', req, name=req.char_name)
        char = self.current_char()
        _, target = self.store().get_by_name(req.char_name)
        if not char or not target or target.get('id') == char.get('id'):
            await self.reply(proto.FriendListAddAck(result=results.ROUTER_NO_CHAR), correlation, note=f'friend add fail ({req.char_name} not found)')
            return
        friends = char.setdefault('friends', [])
        if target['id'] not in friends:
            friends.append(target['id'])
            self.save_char()
        entry = self._friend_entry(target['id'])
        assert entry is not None  # the target was just found by name
        ack = proto.FriendListAddAck(result=0, friend=entry)
        await self.reply(ack, correlation, note=f'friend add ack ({req.char_name})')


    @packet_handler(proto.FriendListDeleteReq)
    async def handle_friend_list_delete(self, correlation: int, req: proto.FriendListDeleteReq) -> None:
        # eEGS_FRIEND_LIST_DELETE_REQ (0x00790000.c:1824) -> 2136 eEGS_FRIEND_LIST_DELETE_ACK (0x00759560).
        self.transport.record('friend-delete', req, char_uid=req.char_uid)
        char = self.current_char()
        if char and req.char_uid in char['friends']:
            char['friends'].remove(req.char_uid)
            char['friend_memos'].pop(str(req.char_uid), None)
            self.save_char()
        ack = proto.FriendListDeleteAck(result=0, char_uid=req.char_uid)
        await self.reply(ack, correlation, note=f'friend delete ack ({req.char_uid})')


    @packet_handler(proto.FriendListUpdateReq)
    async def handle_friend_list_update(self, correlation: int, req: proto.FriendListUpdateReq) -> None:
        # eEGS_FRIEND_LIST_UPDATE_REQ (0x00790000.c:1735) -> 2134 eEGS_FRIEND_LIST_UPDATE_ACK (0x00752E80).
        self.transport.record('friend-update-req', req, char_uid=req.char_uid, comment=req.comment)
        char = self.current_char()
        if char is not None:
            char.setdefault('friend_memos', {})[str(req.char_uid)] = req.comment
            self.save_char()
        ack = proto.FriendListUpdateAck(result=0, char_uid=req.char_uid, comment=req.comment)
        await self.reply(ack, correlation, note=f'friend list update ack (uid={req.char_uid})')


    @packet_handler(proto.CharNickChangeReq)
    async def handle_char_nick_change(self, correlation: int, req: proto.CharNickChangeReq) -> None:
        # eEGS_CHAR_NICK_CHANGE_REQ -> 2311 eEGS_CHAR_NICK_CHANGE_ACK (0x00780200).
        new_name = req.new_name.strip()
        self.transport.record('char-nick-change-req', req, new_name=new_name)
        char = self.current_char()
        if not char or not new_name:
            result = results.NICK_INVALID if char else results.NO_EXIST_CHAR
            await self.reply(proto.CharNickChangeAck(result=result), correlation, note='char nick change refused')
            return
        if not self.store().rename_character(self.account, char, new_name):
            await self.reply(proto.CharNickChangeAck(result=results.NICK_ALREADY_EXISTS), correlation,
                             note='char nick change refused (name already taken)')
            return
        ack = proto.CharNickChangeAck(result=0, items=[], new_name=new_name)
        await self.reply(ack, correlation, note=f'char nick change ack ({new_name})')


    @packet_handler(proto.KeyboardSetCustomKeyReq)
    async def handle_keyboard_set_custom_key(self, correlation: int, req: proto.KeyboardSetCustomKeyReq) -> None:
        # eEGS_KEYBOARD_SET_CUSTOM_KEY_REQ (0x0045FC10) -> 2320 eEGS_KEYBOARD_SET_CUSTOM_KEY_ACK (0x00753960).
        self.transport.record('keyboard-set-custom-key-req', req, keys=req.keys)
        char = self.store().get(self.account, self.char_id)
        if char is not None:
            char['custom_keys'] = req.keys
            self.save_char()
        ack = proto.KeyboardSetCustomKeyAck(result=0, keys=req.keys)
        await self.reply(ack, correlation, note='keyboard set custom key ack')


    @packet_handler(proto.TitleChangeReq)
    async def handle_title_change(self, correlation: int, req: proto.TitleChangeReq) -> None:
        # eEGS_TITLE_CHANGE_REQ -> 2336 eEGS_TITLE_CHANGE_ACK (0x007751C0).
        self.transport.record('title-change-req', req, title_id=req.title_id)
        ack = proto.TitleChangeAck(result=0, title_id=req.title_id)
        await self.reply(ack, correlation, note=f'title change ack (title={req.title_id})')


    @packet_handler(2327)
    async def handle_achieve_get_list(self, correlation: int, body: bytes) -> None:
        # eEGS_ACHIEVE_GET_LIST_REQ -> 2328 eEGS_ACHIEVE_GET_LIST_ACK (0x0079D650).
        char = self.current_char() or {}
        divisions, completed = achievements.total_info(char)
        ack = proto.AchieveGetListAck(divisions=divisions, completed=completed,
                                completions=[proto.AchieveCompletion(h) for h in completed])
        await self.reply(ack, correlation, note=f'achieve get list ack ({len(completed)} completed)')


    @packet_handler(2444)
    async def handle_achieve_update(self, correlation: int, body: bytes) -> None:
        # eEGS_ACHIEVE_UPDATE_REQ (sender 0x007992D0): vector of u32 achievement
        # hashes completed client-side -> 2445 (u32 result, 0x0074B830), then 2330.
        self.transport.record('achieve-update', body)
        char = self.current_char()
        completed = []
        try:
            report = proto.AchieveUpdateReq.decode(body)
        except (WireError, struct.error, IndexError):
            report = None
        if char is not None and report is not None:
            completed = achievements.apply_client_completions(char, report.hashes)
            self.save_char()
        await self.reply(proto.AchieveUpdateAck(), correlation,
                         note='achieve update ack')
        if char is not None and completed:
            entries = [proto.AchieveEntry(h, t) for h, t in achievements.completed_entries(char, completed)]
            await self.send_msg(proto.AchieveCompleteNot(entries, [proto.AchieveCompletion(e.achieve_hash) for e in entries]), note='achievements completed: %s' % ', '.join(completed))


    @packet_handler(2446)
    async def handle_achieve_div_update(self, correlation: int, body: bytes) -> None:
        # eEGS_ACHIEVE_DIV_UPDATE_REQ (per-run division amounts) -> 2447
        # (0x0074B830 reads only the u32 result), then 2330 for completions.
        self.transport.record('achieve-div-update', body)
        char = self.current_char()
        completed = []
        try:
            report = proto.AchieveDivUpdateReq.decode(body)
        except (WireError, struct.error, IndexError):
            report = None
        if char is not None and report is not None:
            completed = achievements.apply_division_report(char, report.amounts)
            self.save_char()
        await self.reply(proto.AchieveDivUpdateAck(), correlation,
                         note='achieve div update ack')
        if char is not None and completed:
            entries = [proto.AchieveEntry(h, t) for h, t in achievements.completed_entries(char, completed)]
            await self.send_msg(proto.AchieveCompleteNot(entries, [proto.AchieveCompletion(e.achieve_hash) for e in entries]), note='achievements completed: %s' % ', '.join(completed))


    @packet_handler(5165)
    async def handle_arena_back_to_square(self, correlation: int, body: bytes) -> None:
        # eERC_ARENA_BACK_TO_SQUARE_REQ -> 5166 eERC_ARENA_BACK_TO_SQUARE_ACK (0x00758550).
        ack = proto.ArenaBackToSquareAck(result=0)
        await self.reply(ack, correlation, note='arena back to square ack')


    @packet_handler(5256)
    async def handle_second_pass_create(self, correlation: int, body: bytes) -> None:
        # eERC_SECOND_PASS_CREATE_REQ -> 5257 eERC_SECOND_PASS_CREATE_ACK (0x0075B020).
        ack = proto.SecondPassCreateAck(result=0)
        await self.reply(ack, correlation, note='second pass create ack')


    @packet_handler(5258)
    async def handle_second_pass_modify(self, correlation: int, body: bytes) -> None:
        # eERC_SECOND_PASS_MODIFY_REQ -> 5259 eERC_SECOND_PASS_MODIFY_ACK (0x0075B050).
        ack = proto.SecondPassModifyAck(result=0)
        await self.reply(ack, correlation, note='second pass modify ack')


    @packet_handler(5260)
    async def handle_second_pass_auth(self, correlation: int, body: bytes) -> None:
        # eERC_SECOND_PASS_AUTH_REQ -> 5261 eERC_SECOND_PASS_AUTH_ACK (0x0075B080).
        ack = proto.SecondPassAuthAck(result=0)
        await self.reply(ack, correlation, note='second pass auth ack')


    def _build_char_info_ack(self, target: Optional[StoredCharacter], is_other: bool = True) -> proto.RequestCharInfoAck:
        if target is None:
            return proto.RequestCharInfoAck(result=results.ROUTER_NO_CHAR)
        equipped = [Item(owner=target['id'], **item) for item in target.get('items', [])
                    if item.get('container') == EQUIPPED]
        passive_skills = list(learned_skill_map(
            target.get('skills', {}),
            target.get('skill_speeches', {}),
            target.get('locked_skills', []),
            target.get('skill_show_cooltime', []),
        ).values())
        guild_skills = [
            proto.GuildSkillEntry(
                skill_id=int(skill_id) & 0xFFFF,
                skill_level=int(gs.get('level', 1)),
                is_used=bool(gs.get('is_used', False)),
                remain_time=int(gs.get('remain_time', 0)),
                cool_time=int(gs.get('cool_time', 0)),
                param=int(gs.get('param', 0)),
            )
            for skill_id, gs in target.get('guild_skills', {}).items()
        ]
        league_arena = league_arena_info(target)
        ladder = league_ladder(char for _, char in self.store().all_characters())
        league_arena.rank = league_rank(ladder, target['id'])
        raw_prof = list(target.get('proficiencies', []))
        proficiencies = [float(raw_prof[i]) if i < len(raw_prof) else 0.0 for i in range(10)]
        return proto.RequestCharInfoAck(
            result=0,
            is_other=bool(is_other),
            character=Character.from_dict(target).world_details(),
            items=equipped,
            passive_skills=passive_skills,
            guild_skills=guild_skills,
            league_arena=league_arena,
            proficiencies=proficiencies,
        )


    @packet_handler(proto.RequestCharInfoReq)
    async def handle_request_char_info(self, correlation: int, req: proto.RequestCharInfoReq) -> None:
        # eERT_REQUEST_CHAR_INFO_REQ -> 6012 eERT_REQUEST_CHAR_INFO_ACK (0x00790FA0).
        self.transport.record('request-char-info-req', req, char_uid=req.char_uid)
        target_id = self.char_id_from_uid(req.char_uid)
        _, target = self.store().get_by_id(target_id)
        await self.reply(self._build_char_info_ack(target, is_other=req.is_other), correlation,
                         note=f'request char info ack (char={req.char_uid})')


    @packet_handler(proto.RequestItemInfoReq)
    async def handle_request_item_info(self, correlation: int, req: proto.RequestItemInfoReq) -> None:
        # eERT_REQUEST_ITEM_INFO_REQ -> 6029 eERT_REQUEST_ITEM_INFO_ACK (0x00766C20).
        target_id = self.char_id_from_uid(req.target_char_uid)
        target = self.find_char(req.target_char_uid)
        # nItemInfoID is matched against the target's item UIDs (assumption: low 32 bits).
        record = next((i for i in (target or {}).get('items', [])
                       if int(i.get('uid', 0)) & 0xFFFFFFFF == req.item_info_id), None)
        if target is None or record is None:
            ack = proto.RequestItemInfoAck(result=results.INVEN_ITEM_NOT_FOUND)
        else:
            ack = proto.RequestItemInfoAck(result=0, char_uid=req.target_char_uid,
                                     item=Item(owner=target.get('id', -1), **record))
        await self.reply(ack, correlation,
                         note=f'request item info ack (char={target_id}, item={req.item_info_id}, result={ack.result})')


    @packet_handler(proto.FriendBlockListAddReq)
    async def handle_friend_block_list_add(self, correlation: int, req: proto.FriendBlockListAddReq) -> None:
        # eEGS_FRIEND_BLOCK_LIST_ADD_REQ (0x007A2930) -> 2566 eEGS_FRIEND_BLOCK_LIST_ADD_ACK (0x0075B640).
        self.transport.record('friend-block-add', req, name=req.char_name)
        char = self.current_char()
        _, target = self.store().get_by_name(req.char_name)
        if not char or not target or target.get('id') == char.get('id'):
            await self.reply(proto.FriendBlockListAddAck(result=results.FRIEND_00), correlation,
                             note=f'friend block add fail ({req.char_name} not found)')
            return
        blocked = char.setdefault('blocked_friends', {})
        uid_key = str(target['id'])
        if uid_key not in blocked:
            blocked[uid_key] = ''
            self.save_char()
        entry = proto.FriendBlockEntry(
            uid=target['id'],
            name=target.get('name', ''),
            char_class=int(target.get('char_class', 0)) & 0xFF,
            level=min(int(target.get('level', 1)), 0xFF),
            memo=blocked.get(uid_key, ''),
        )
        await self.reply(proto.FriendBlockListAddAck(result=0, block=entry), correlation,
                         note=f'friend block add ack ({req.char_name})')


    @packet_handler(proto.FriendBlockListDeleteReq)
    async def handle_friend_block_list_delete(self, correlation: int, req: proto.FriendBlockListDeleteReq) -> None:
        # eEGS_FRIEND_BLOCK_LIST_DELETE_REQ (0x007A2C70) -> 2568 eEGS_FRIEND_BLOCK_LIST_DELETE_ACK (0x0075B9B0).
        self.transport.record('friend-block-delete', req, char_uid=req.char_uid)
        char = self.current_char()
        if char and str(req.char_uid) in char['blocked_friends']:
            del char['blocked_friends'][str(req.char_uid)]
            self.save_char()
        await self.reply(proto.FriendBlockListDeleteAck(result=0, char_uid=req.char_uid), correlation,
                         note=f'friend block delete ack ({req.char_uid})')


    @packet_handler(proto.FriendBlockListUpdateReq)
    async def handle_friend_block_list_update(self, correlation: int, req: proto.FriendBlockListUpdateReq) -> None:
        # eEGS_FRIEND_BLOCK_LIST_UPDATE_REQ (0x007A2F20) -> 2572 eEGS_FRIEND_BLOCK_LIST_UPDATE_ACK (0x00753C80).
        self.transport.record('friend-block-update', req, char_uid=req.char_uid, memo=req.memo)
        char = self.current_char()
        if char is not None:
            char.setdefault('blocked_friends', {})[str(req.char_uid)] = req.memo
            self.save_char()
        await self.reply(proto.FriendBlockListUpdateAck(result=0, char_uid=req.char_uid, memo=req.memo), correlation,
                         note=f'friend block update ack ({req.char_uid})')


    @packet_handler(2693)
    async def handle_watch_event_seen(self, correlation: int, body: bytes) -> None:
        # eEGS_WATCH_EVENTSEEN_REQ -> 2694 eEGS_WATCH_EVENTSEEN_ACK (0x00655800).
        self.transport.record('watch-event-seen-req', body)
        await self.reply(proto.WatchEventSeenAck(result=0), correlation, note='watch event seen ack')


    @packet_handler(proto.BanishUserReq)
    async def handle_banish_user(self, correlation: int, req: proto.BanishUserReq) -> None:
        # eERC_BANISH_USER_REQ (0x005975D0) -> 5008 eERC_BANISH_USER_ACK (0x005999A0).
        target_id = self.char_id_from_uid(req.target_uid)
        self.transport.record('banish-user-req', req, target_uid=target_id)
        room = getattr(getattr(self.session, 'dungeon', None), 'room', None)
        if room is None or room.host is not self.session:
            await self.reply(proto.BanishUserAck(result=results.INVALID_STATE), correlation, note='banish user fail (not host)')
            return
        kicked = next((m for m in list(room.members) if m.active_char_id == target_id and m is not self.session), None)
        if kicked is None:
            await self.reply(proto.BanishUserAck(result=results.INVALID_STATE), correlation, note=f'banish user fail ({target_id} not in room)')
            return
        recipients = list(room.members)
        room.members.remove(kicked)
        kicked.dungeon.room = None
        ack_msg = proto.BanishUserAck(result=0, leave_user_uid=target_id)
        await self.reply(ack_msg, correlation, note=f'banish user ack (kicked={target_id})')
        await self.send_to([m for m in recipients if m is not self.session], ack_msg,
                           note=f'banish user broadcast (kicked={target_id})')


    @packet_handler(proto.RequestCharInfoByNickReq)
    async def handle_request_char_info_by_nick(self, correlation: int, req: proto.RequestCharInfoByNickReq) -> None:
        # eERT_REQUEST_CHAR_INFO_BY_NICK_REQ (0x00790E10) -> 6012 eERT_REQUEST_CHAR_INFO_ACK (0x00790FA0).
        self.transport.record('request-char-info-by-nick', req, target_nick=req.target_nick)
        _, target = self.store().get_by_name(req.target_nick)
        ack = self._build_char_info_ack(target, is_other=True)
        await self.reply(ack, correlation,
                         note=f'request char info by nick ack ({req.target_nick}, res={ack.result})')

