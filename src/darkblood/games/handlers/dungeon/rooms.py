"""Dungeon room creation, joining, leaving, host promotion, gate selection and map code."""
from typing import Dict, Iterable, Optional, Set, Tuple, TYPE_CHECKING, Union
import struct
from dataclasses import dataclass, field, replace

from darkblood.core.network.proudnet import relay_address
from darkblood.core.serialization.jser import WireError, event
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.dungeon.service_base import DungeonServiceBase
from darkblood.games.entities.character import Character
from darkblood.games.network import results
from darkblood.games.network import messages as proto
from darkblood.games.world import square_uid
from darkblood.games.progression import apply_dungeon_penalty
from darkblood.core.serialization.wire import WireMessage
from darkblood.player_management.character_record import StoredCharacter

if TYPE_CHECKING:
    from darkblood.games.session import GameSession


@dataclass
class DungeonRoom:
    info: proto.RoomInfo
    host: 'GameSession'
    members: Dict['GameSession', StoredCharacter] = field(default_factory=dict)
    started: bool = False
    # Shared run state (reset at the host's 5013): monster kills already credited
    # ((monster id, instance) from 5063) and the floor drops all members see.
    dead: Set[Tuple[int, int]] = field(default_factory=set)
    floor_drops: Dict[int, str] = field(default_factory=dict)
    floor_gold: Dict[int, int] = field(default_factory=dict)
    next_drop_uid: int = 0
    # 5047 join requests waiting for the host: char id -> (session, correlation).
    join_requests: Dict[int, Tuple['GameSession', int]] = field(default_factory=dict)
    loot_mode: int = 0  # Native host defaults to random looting (mode 0); 1 is free for all.


class DungeonRoomHandlers(DungeonServiceBase):
    @packet_handler(proto.RoomInfoListReq, raw=True)
    async def handle_get_room_info_list(self, correlation: int, body: bytes) -> None:
        # eEGS_GET_ROOMINFOLIST_REQ (sender 0x7AB140), written as
        # "nPage << bWait << nGateID << nMapID << sDiff" (live: page 0,
        # wait 0/1, the gate hash, -1, -1) -> 2011 with the open rooms.
        req = proto.RoomInfoListReq.try_decode(body) or proto.RoomInfoListReq()
        wait_only, gate, map_id = req.wait_only, req.gate_id, req.map_id  # page and diff unused (one page)
        rooms = []
        for room in self.transport.server.dungeon_rooms.values():
            info = room.info
            if info.name == '_singleplay' or not room.members:
                continue
            if wait_only and room.started:
                continue
            if gate != -1 and info.gate_id != gate:
                continue
            if map_id != -1 and info.map_id != map_id:
                continue
            rooms.append(self._room_info(room))
        # Page size of the client list is not recovered: everything on one page.
        # The last field is shown plus one (live: 1 displayed "1 / 2"), so it is
        # the last page index.
        ack = proto.RoomInfoListAck(show_only_wait=wait_only, page=0, rooms=rooms, pages=0)
        await self.reply(ack, correlation, note='room info list ack (%d rooms)' % len(rooms))


    @packet_handler(proto.RoomMemInfoReq, raw=True)
    async def handle_room_member_info(self, correlation: int, body: bytes) -> None:
        # eERC_ROOM_MEM_INFO_REQ (Find party row click) -> 5061. The client
        # waits for it before offering the join; member vectors not recovered.
        try:
            room_uid = proto.RoomMemInfoReq.decode(body).room_uid
        except (WireError, struct.error):
            room_uid = -1
        room = self.transport.server.dungeon_rooms.get(room_uid)
        result = results.OK if room is not None and room.members else results.ROOM_NOT_EXISTS
        members = []
        if room is not None:
            for member, record in room.members.items():
                members.append(self._member_info(member, record))
        ack = proto.RoomMemInfoAck(result=result, room_uid=room_uid, members=members)
        await self.reply(ack, correlation, note='room member info ack (%d, result %d)' % (room_uid, result))


    def _member_info(self, session: 'GameSession', record: StoredCharacter) -> proto.RoomMemberInfo:
        return proto.RoomMemberInfo(
            square_uid=square_uid(getattr(session, 'square_id', 1) or 1),
            char_uid=int(record.get('id', 0)),
            name=record.get('name', ''),
            char_class=int(record.get('char_class', 0)) & 0xFF,
            stress=int(record.get('stress', 0)),
            level=min(int(record.get('level', 1)), 0xFF))


    @packet_handler(proto.ChangeRoomInfoReq, raw=True)
    async def handle_change_room_info(self, correlation: int, body: bytes) -> None:
        # eERC_CHANGE_ROOMINFO_REQ (Party info OK) -> 5012. The request is a whole
        # jRoomInfo; the client locks input until the ack arrives (froze without it).
        try:
            req = proto.ChangeRoomInfoReq.decode(body).room
        except (WireError, struct.error):
            await self.reply(proto.ChangeRoomInfoAck(result=results.INVALID_STATE), correlation, note='change room info refused (bad request)')
            return
        room = self.room
        if room is None or room.host is not self.session:
            await self.reply(proto.ChangeRoomInfoAck(result=results.INVALID_STATE), correlation, note='change room info refused (not host)')
            return
        info = room.info
        info.name = req.name
        if len(room.members) <= req.max_users <= 4:
            info.max_users = req.max_users
        # The host's client applies gate/map/diff itself before sending (0x0063BAC3);
        # keep them for the room list (2011) and later joiners (5004).
        info.gate_id, info.map_id, info.diff = req.gate_id, req.map_id, req.diff
        # 5012 on a member updates only the title and max users (0x0058432D);
        # no recovered message pushes gate/map/diff to members already in the room.
        await self._reply_and_sync(proto.ChangeRoomInfoAck(result=0, room=self._room_info(room)), correlation,
                                   'change room info ack (%s, max %d)' % (info.name, info.max_users),
                                   'change room info (member sync)')


    @packet_handler(proto.ChangeItemObtainReq, raw=True)
    async def handle_change_item_obtain(self, correlation: int, body: bytes) -> None:
        # eERC_CHANGE_ITEM_OBTAIN_REQ (looting mode button) -> 5089 (i32 result, bool).
        # Echoing the mode alternates the two modes (see the 5089 schema notes).
        try:
            mode = proto.ChangeItemObtainReq.decode(body).mode
        except (WireError, struct.error):
            return
        room = self.room
        if room is not None:
            if room.host is not self.session:
                return
            room.loot_mode = int(mode)
        await self._reply_and_sync(proto.ChangeItemObtainAck(mode=mode), correlation,
                                   'change item obtain ack (mode=%d)' % mode, 'change item obtain (member sync)')


    @packet_handler(proto.RequestJoinRoomReq, raw=True)
    async def handle_request_join_room(self, correlation: int, body: bytes) -> None:
        # eERC_REQUEST_JOIN_ROOM_REQ (View party info "Join"). The request goes
        # to the room host as 5048 (requester's member entry); the host's
        # confirmation popup continues the flow: its Accept sends 5049 for the
        # requester (AcceptJoinRoomREQ, 0x0063A6CD), which joins it directly.
        try:
            room_uid = proto.RequestJoinRoomReq.decode(body).room_uid
        except (WireError, struct.error):
            return
        room = self.transport.server.dungeon_rooms.get(room_uid)
        char = self.current_char()
        if room is None or char is None or not room.members:
            self.transport.record('request-join-room-refused', body, room_uid=room_uid)
            return
        host = room.host
        room.join_requests[int(char['id'])] = (self.session, correlation)
        ack = proto.RequestJoinRoomAck(room_uid=room_uid, requester=self._member_info(self.session, char))
        await self.send_to([host], ack, 'request join room (%s -> room %d)' % (char.get('name'), room_uid))


    @packet_handler(proto.CreateRoomReq, raw=True)
    async def handle_create_room(self, correlation: int, body: bytes) -> None:
        # eERC_CREATE_ROOM_REQ (sender 0x0058B060) -> 5002 CREATE_ROOM_ACK.
        char = await self.require_char(correlation, proto.CreateRoomAck)
        if char is None:
            return
        try:
            req = proto.CreateRoomReq.decode(body)
        except WireError:
            await self.reply(proto.CreateRoomAck(result=results.INVALID_STATE), correlation, note='create room refused (invalid request)')
            return
        await self.leave_room()
        server = self.transport.server
        info = proto.RoomInfo(room_id=next(server.room_ids), name=req.name, gate_id=req.gate_id, map_id=req.map_id,
                        diff=req.diff, max_users=req.max_users if 0 < req.max_users <= 4 else 4, cur_users=1,
                        host_uid=char['id'])
        self.room = DungeonRoom(info, self.session, {self.session: char})
        server.dungeon_rooms[info.room_id] = self.room
        ack = proto.CreateRoomAck(room=info, relay=relay_address())
        await self.reply(ack, correlation, note='create room ack (%s)' % req.name)


    @packet_handler(proto.JoinRoomReq, raw=True)
    async def handle_join_room(self, correlation: int, body: bytes) -> None:
        try:
            req = proto.JoinRoomReq.decode(body)
        except WireError:
            room = None
        else:
            room = self.transport.server.dungeon_rooms.get(req.room_id)
        await self.join_room(room, correlation)


    async def join_room(self, room: Optional[DungeonRoom], correlation: int = 0) -> None:
        """Join `room` and answer with 5004 (shared by 5003 and the 5054 invite accept)."""
        char = self.current_char()
        result = results.OK
        if char is None:
            result = results.NO_EXIST_CHAR
        elif room is None or room.info.name == '_singleplay':
            result = results.ROOM_NOT_EXISTS
        elif room is not self.room:
            if self.room is not None or any(record['id'] == char['id'] for record in room.members.values()):
                result = results.INVALID_STATE
            elif room.started:
                result = results.ALREADY_PLAY_GAME
            elif len(room.members) >= room.info.max_users:
                result = results.JOIN_FAIL_ROOM_FULL
        if result:
            await self.reply(proto.JoinRoomAck(result=result), correlation, note='join room refused (%d)' % result)
            return

        assert char is not None and room is not None  # refused above otherwise
        is_new = self.room is not room
        peers = [member for member in room.members if member is not self.session]
        room.members[self.session] = char
        self.room = room
        roster = [proto.RoomMember(Character.from_dict(record).world_details()) for record in room.members.values()]
        ack = proto.JoinRoomAck(room=self._room_info(room), host_uid=room.info.host_uid,
                                members=roster, relay=relay_address(),
                                free_item_obtain=room.loot_mode == 1, all_char_same_rate=True)
        await self.reply(ack, correlation, note='join room ack')
        if is_new and self.room is room:
            joined = proto.RoomMemberJoinedNot(
                proto.RoomMember(Character.from_dict(char).world_details()), all_char_same_rate=True,
            )
            await self._notify_room(room, peers, event(5035, joined.encode()), 'room member joined')


    async def _reply_and_sync(self, message: WireMessage, correlation: int, note: str, sync_note: str, sync: bool = True) -> None:
        """Answer the requester, then send the same message to the other members of its room."""
        await self.reply(message, correlation, note=note)
        room = self.room
        if sync and room is not None:
            await self._notify_room(room, [m for m in room.members if m is not self.session], message, sync_note)

    async def _notify_room(self, room: DungeonRoom, peers: Iterable['GameSession'], packet: Union[bytes, WireMessage], note: str) -> None:
        """Send to the peers that are still in `room`."""
        await self.send_to([peer for peer in peers if peer.dungeon.room is room], packet, note)


    async def leave_room(self) -> None:
        room = self.room
        if room is None:
            return
        self.room = None
        char = room.members.pop(self.session)
        notice = event(5036, proto.RoomMemberLeftNot(char_uid=char['id']).encode())
        peers = list(room.members)
        if not peers:
            self.transport.server.dungeon_rooms.pop(room.info.room_id, None)
            return
        promoted_host_uid = None
        if self.session is room.host:
            new_host = peers[0]
            room.host = new_host
            promoted_host_uid = room.members[new_host]['id']
            room.info.host_uid = promoted_host_uid
        await self._notify_room(room, peers, notice, 'room member left')
        if promoted_host_uid is not None:
            # 5022 promotes the remaining member so they can edit party settings / start runs.
            host_notice = event(5022, proto.ChangeRoomHostAck(new_host_uid=promoted_host_uid).encode())
            await self._notify_room(room, peers, host_notice, f'change room host ({promoted_host_uid})')


    @packet_handler(proto.ChangeRoomHostReq, raw=True)
    async def handle_change_room_host(self, correlation: int, body: bytes) -> None:
        # eERC_CHANGE_ROOMHOST_REQ (JAppPageGameRoom::ChangeHostREQ 0x0058D4C0) -> 5022
        # to every member. Only the host of a room that has not started may hand over.
        try:
            new_host_uid = proto.ChangeRoomHostReq.decode(body).new_host_uid
        except (WireError, struct.error):
            await self.reply(proto.ChangeRoomHostAck(result=results.INVALID_STATE), correlation,
                             note='change room host refused (bad request)')
            return
        room = self.room
        target = None
        if room is None:
            result = results.ROOM_NOT_EXISTS
        elif room.host is not self.session or room.started:
            result = results.INVALID_STATE
        else:
            target = next((member for member, record in room.members.items()
                           if int(record['id']) == new_host_uid), None)
            result = results.NO_EXIST_CHAR if target is None else results.OK
        if result:
            await self.reply(proto.ChangeRoomHostAck(result=result), correlation,
                             note='change room host refused (%d)' % result)
            return
        assert room is not None and target is not None
        room.host = target
        room.info.host_uid = new_host_uid
        await self._reply_and_sync(proto.ChangeRoomHostAck(new_host_uid=new_host_uid), correlation,
                                   'change room host ack (%d)' % new_host_uid, 'change room host (%d)' % new_host_uid)


    @staticmethod
    def _room_info(room: DungeonRoom) -> proto.RoomInfo:
        """jRoomInfo with the live member count and state.

        State 8 is a joinable waiting room: View party info enables Join only
        when +0x30 == 8 (0x0062E422). 1 and 2 show "PLAY" (live), anything else
        "FULL".
        """
        state = 1 if room.started else (8 if len(room.members) < room.info.max_users else 0)
        return replace(room.info, cur_users=len(room.members), state=state)


    def _current_char(self) -> Optional[StoredCharacter]:
        char = self.current_char()
        return char


    @packet_handler(proto.LeaveRoomReq)
    async def handle_leave_room(self, correlation: int, req: proto.LeaveRoomReq) -> None:
        # eERC_LEAVE_ROOM_REQ (0x0058B240) -> 5006 eERC_LEAVE_ROOM_ACK (0x00598A00).
        # In town/gate this only leaves the party room. Inside a dungeon (eAS_GamePlay,
        # JAppStateGamePlay__OnBtn_GamePlayExit 0x006CE740), the client sends 5005
        # without 5045 and relies on 5046 (BackToSquareAck) to transition back to town,
        # plus 2085 (ChangeDungeonPenaltyNot) when abandoning before dungeon clear.
        was_in_dungeon = self.in_dungeon
        was_cleared = self.dungeon_cleared
        self.in_dungeon = False
        self.dungeon_cleared = False
        await self.leave_room()
        ack = proto.LeaveRoomAck(result=0)
        await self.reply(ack, correlation, note='leave room ack')
        if was_in_dungeon:
            back_ack = proto.BackToSquareAck(
                square_uid=square_uid(self.session.square_id),
                layer_net_id=self.session.square._town_layer(),
                cur_ar=self.session.square._current_gold(),
            )
            await self.send_msg(back_ack, note='back to square ack (dungeon exit)')
            await self.session.square._sync_passive_stress()
            if not was_cleared:
                char = self.current_char()
                if char is not None:
                    pen = apply_dungeon_penalty(char, penalty_type=0)
                    self.save_char()
                    await self.transport.send_event(
                        event(2085, pen.encode()),
                        note=f'change dungeon penalty not (leave count={pen.penalty_level}, elapsed={pen.duration}s)',
                    )


    @packet_handler(proto.ChangeTeamReq)
    async def handle_change_team(self, correlation: int, req: proto.ChangeTeamReq) -> None:
        # eERC_CHANGE_TEAM_REQ -> 5016 eERC_CHANGE_TEAM_ACK.
        self.transport.record('change-team-req', req, team_id=req.team_id)
        ack = proto.ChangeTeamAck(result=0, team_id=req.team_id)
        await self.reply(ack, correlation, note=f'change team ack (team={req.team_id})')


    @packet_handler(proto.TrainingJoinRoomReq)
    async def handle_training_join_room(self, correlation: int, req: proto.TrainingJoinRoomReq) -> None:
        # eERC_TRAINING_JOIN_ROOM_REQ (0x00798F80) -> 5237 eERC_TRAINING_JOIN_ROOM_ACK (0x0075AEC0).
        await self.reply(proto.TrainingJoinRoomAck(result=0), correlation, note='training join room ack')


    @packet_handler(proto.TrainingLeaveRoomReq)
    async def handle_training_leave_room(self, correlation: int, req: proto.TrainingLeaveRoomReq) -> None:
        # eERC_TRAINING_LEAVE_ROOM_REQ (0x007990D0) -> 5239 eERC_TRAINING_LEAVE_ROOM_ACK (0x0074B830).
        # 0x0074B830 only reads result and returns 1 without transitioning back to town;
        # follow with 5046 BackToSquareAck (like 5005 dungeon exit) to return to town.
        await self.reply(proto.TrainingLeaveRoomAck(result=0), correlation, note='training leave room ack')
        back_ack = proto.BackToSquareAck(
            square_uid=square_uid(self.session.square_id),
            layer_net_id=self.session.square._town_layer(),
            cur_ar=self.session.square._current_gold(),
        )
        await self.send_msg(back_ack, note='back to square ack (training exit)')

