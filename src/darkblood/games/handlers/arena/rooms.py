"""Arena: Arena channels (2304/2305) and room management (2306/2307, 5145-5154)."""
from __future__ import annotations

from darkblood.games.network import results
from darkblood.games.network import messages as proto
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.arena.service_base import ArenaServiceBase
from darkblood.core.network.proudnet import relay_address
from darkblood.games.entities.character import layer_net_id


ARENA_CHANNELS = (
    (101, 'Colosseum Channel 1', 45),
    (102, 'Gladiator Channel 2', 20),
)


# ArenaLobby.map defines its entrance on layer 1. The Act1 default is layer 0.
ARENA_LOBBY_LAYER_ID = layer_net_id('ArenaLobby', 1)


class ArenaRoomHandlers(ArenaServiceBase):
    # Arena Channels / Square (Opcodes 2304 / 2305)

    @packet_handler(proto.ArenaSquareListReq)
    async def handle_arena_square_list(self, correlation: int, req: proto.ArenaSquareListReq) -> None:
        """Opcode 2304 -> 2305.

        Client handler: 0x004B7E80 -> 0x004B67F0.
        Returns the list of arena channels / square lobbies.
        """
        self.transport.record('arena-squarelist-req', req)
        squares = [
            proto.ArenaSquare(square_id=uid, name=name, load=load)
            for uid, name, load in ARENA_CHANNELS
        ]
        ack = proto.ArenaSquareListAck(result=0, squares=squares)
        await self.reply(ack, correlation, note='arena square list ack')

    @packet_handler(proto.ArenaJoinSquareReq)
    async def handle_arena_join_square(self, correlation: int, req: proto.ArenaJoinSquareReq) -> None:
        """Confirm the selected Arena channel and send the lobby's entry layer."""
        if await self.require_char(correlation, proto.ArenaJoinSquareAck) is None:
            return
        if not any(req.channel_uid == uid for uid, _, _ in ARENA_CHANNELS):
            await self.reply(proto.ArenaJoinSquareAck(result=results.INVALID_STATE), correlation,
                             note=f'arena channel refused (uid={req.channel_uid})')
            return
        self._current_arena_square_id = req.channel_uid
        # 0x0075AC00 connects Relay Client #1 to m_spArenaSquareP2PAddr so 5143
        # (0x006A3E50 -> FUN_00944b60(1)) can JoinGroup and finish loading the Arena lobby.
        await self.send_msg(proto.ArenaSquareChangeRelayAddressNot(p2p_address=relay_address()),
                            note=f'arena square relay address (uid={req.channel_uid})')
        await self.reply(proto.ArenaJoinSquareAck(square_id=req.channel_uid), correlation,
                         note=f'arena channel selected (uid={req.channel_uid})')
        # The native client loads the lobby before sending any 5142 request.
        # Preserve the u64 layer ID's bits in 5143's signed wire field.
        arena_layer = int.from_bytes(ARENA_LOBBY_LAYER_ID.to_bytes(8, 'little'), 'little', signed=True)
        await self._send_arena_layer(req.channel_uid, arena_layer)

    @packet_handler(proto.ArenaLeaveSquareReq)
    async def handle_arena_leave_square(self, correlation: int, req: proto.ArenaLeaveSquareReq) -> None:
        """Leave the Arena square and return to town (5139 -> 5140)."""
        self.leave_room()
        self._current_arena_square_id = None
        await self.reply(proto.ArenaLeaveSquareAck(result=0), correlation, note='arena leave square ack')

    # Arena Room Management (Opcodes 2306 / 2307, 5145-5154)

    @packet_handler(proto.ArenaGetRoomListReq)
    async def handle_arena_get_room_list(self, correlation: int, req: proto.ArenaGetRoomListReq) -> None:
        """Opcode 2306 -> 2307 / 2449.

        Client handler: 0x004C6080 -> 0x004B96D0.
        Returns list of open arena match rooms.
        """
        self.transport.record('arena-get-roomlist-req', req, page=req.page,
                              waiting_only=req.waiting_only)
        rooms = list(self.arena.rooms.values())
        ack = proto.ArenaGetRoomListAck(result=0, flag=True, room_count=len(rooms), rooms=rooms)
        await self.reply(ack, correlation, note='arena get room list ack')

    @packet_handler(proto.ArenaCreateRoomReq)
    async def handle_arena_create_room(self, correlation: int, req: proto.ArenaCreateRoomReq) -> None:
        """Opcode 5153 (eERC_ARENA_CREATE_ROOM_REQ) -> 5154 (eERC_ARENA_CREATE_ROOM_ACK).

        Client handler: 0x004C6080 -> 0x004BCCE0.
        Creates an arena PvP match room.
        """
        char_uid, char_name, char_class, char_level = self._get_active_char_info()
        room = req.room
        while room.room_id <= 0 or room.room_id in self.arena.rooms:
            room.room_id = next(self.arena.room_ids)
        if not room.room_name:
            room.room_name = f"{char_name}'s Colosseum"
        self.leave_room()
        room.host_uid = char_uid
        room.team_id = self._current_arena_team_id or 1
        self.arena.room_members[room.room_id] = [{
            'uid': char_uid,
            'name': char_name,
            'class': char_class,
            'level': char_level,
            'session': self.session,
        }]
        self.arena.rooms[room.room_id] = room
        self._current_arena_room_id = room.room_id

        self.transport.record('arena-create-room-req', req, room_id=room.room_id, name=room.room_name)
        ack = proto.ArenaCreateRoomAck(result=0, room=room)
        await self.reply(ack, correlation, note=f'arena create room ack (id={room.room_id}, name={room.room_name})')

    @packet_handler(proto.ArenaJoinRoomReq)
    async def handle_arena_join_room(self, correlation: int, req: proto.ArenaJoinRoomReq) -> None:
        """Opcode 5145 (eERC_ARENA_JOIN_ROOM_REQ) -> 5146 (eERC_ARENA_JOIN_ROOM_ACK).

        Client handler: 0x004C6080 -> 0x004C5380.
        Joins an existing arena PvP match room.
        """
        char_uid, char_name, char_class, char_level = self._get_active_char_info()
        room = self.arena.rooms.get(req.room_id)
        if not room:
            await self.reply(proto.ArenaJoinRoomAck(result=results.ROOM_NOT_EXISTS), correlation,
                             note=f'arena join room refused (room={req.room_id} no longer exists)')
            return

        members = self.arena.room_members.setdefault(room.room_id, [])
        existing = next((m for m in members if m['uid'] == char_uid), None)
        if existing is None and room.max_players and len(members) >= room.max_players:
            await self.reply(proto.ArenaJoinRoomAck(result=results.JOIN_FAIL_ROOM_FULL), correlation,
                             note=f'arena join room refused (room={req.room_id} full)')
            return
        if self._current_arena_room_id != room.room_id:
            self.leave_room()
        if existing is None:
            members.append({
                'uid': char_uid,
                'name': char_name,
                'class': char_class,
                'level': char_level,
                'session': self.session,
            })
        else:
            existing['session'] = self.session
        self._current_arena_room_id = room.room_id

        self.transport.record('arena-join-room-req', req, room_id=req.room_id)
        ack = proto.ArenaJoinRoomAck(result=0, room=room, host_uid=room.host_uid, relay=relay_address())
        await self.reply(ack, correlation, note=f'arena join room ack (room={room.room_id})')

    @packet_handler(proto.ArenaLeaveRoomReq)
    async def handle_arena_leave_room(self, correlation: int, req: proto.ArenaLeaveRoomReq) -> None:
        """Opcode 5148 (eERC_ARENA_LEAVE_ROOM_REQ) -> 5149 (eERC_ARENA_LEAVE_ROOM_ACK).

        Client handler: 0x004BB5B0.
        Leaves current match room and updates player count.
        """
        self.leave_room()
        self.transport.record('arena-leave-room-req', req)
        ack = proto.ArenaLeaveRoomAck(result=0)
        await self.reply(ack, correlation, note='arena leave room ack')

    def leave_room(self) -> None:
        """Release this session's membership and hand over the room if it remains open."""
        room_id, self._current_arena_room_id = self._current_arena_room_id, None
        if room_id is None:
            return
        room = self.arena.rooms.get(room_id)
        if room is None:
            return
        members = self.arena.room_members.get(room_id, [])
        leaving = next((m for m in members if m.get('session') is self.session), None)
        if leaving is None:
            return
        members.remove(leaving)
        if not members:
            self.arena.rooms.pop(room_id, None)
            self.arena.room_members.pop(room_id, None)
        elif room.host_uid == leaving['uid']:
            room.host_uid = members[0]['uid']

    @packet_handler(proto.ArenaGetInviteListReq)
    async def handle_arena_get_invite_list(self, correlation: int, req: proto.ArenaGetInviteListReq) -> None:
        """Opcode 2308 (eEGS_ARENA_GET_INVITELIST_REQ) -> 2309 (eEGS_ARENA_GET_INVITELIST_ACK).

        Client handler: 0x004C5200 -> 0x004B4680.
        Returns pending arena match invitations.
        """
        ack = proto.ArenaGetInviteListAck(result=0)
        await self.reply(ack, correlation, note='arena get invite list ack')
