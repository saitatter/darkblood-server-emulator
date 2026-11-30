"""Friends list, block list and online player search handlers."""
from typing import Optional
import struct

from darkblood.core.serialization.jser import WireError
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.social.service_base import SocialServiceBase
from darkblood.games.network import messages as proto
from darkblood.games.network import results
from darkblood.games.world import GameWorldManager, SQUARE_UID_MASK, square_uid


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
            block_list[uid] = proto.FriendEntry(
                uid=uid, name=other.get('name', ''),
                char_class=int(other.get('char_class', 0)) & 0xFF,
                level=min(int(other.get('level', 1)), 0xFF), memo=memo or '',
                is_online=False,
            )
        await self.reply(proto.FriendBlockListRequestAck(block_list=block_list), correlation,
                         note=f'friend block list ack ({len(block_list)})')

    @packet_handler(proto.GetInviteListReq, raw=True)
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
            users.append(proto.RoomMemberInfo(
                square_uid=square_uid(player.square_id), char_uid=player.char_id,
                name=record.get('name', ''), char_class=char_class,
                stress=int(record.get('stress', 0)), level=min(level, 0xFF),
            ))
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
            await self.reply(proto.FriendListAddAck(result=results.ROUTER_NO_CHAR), correlation,
                             note=f'friend add fail ({req.char_name} not found)')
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
        friend_id = self.char_id_from_uid(req.char_uid)
        if char is None or friend_id not in char['friends']:
            await self.reply(proto.FriendListUpdateAck(result=results.INVALID_STATE, char_uid=req.char_uid),
                             correlation, note='friend memo refused (entry missing)')
            return
        char.setdefault('friend_memos', {})[str(friend_id)] = req.comment
        self.save_char()
        ack = proto.FriendListUpdateAck(result=0, char_uid=req.char_uid, comment=req.comment)
        await self.reply(ack, correlation, note=f'friend list update ack (uid={req.char_uid})')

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
