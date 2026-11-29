"""Frontend flow: server/channel lists, character list, creation and selection."""
from typing import Optional
import datetime
import time

from darkblood.games.network import results
from darkblood.core.network.proudnet import RELAY_PORT
from darkblood.core.serialization.jser import event
from darkblood.games.entities.character import Character, delete_seconds_left
from darkblood.games.entities.items import EQUIPPED, Item
from darkblood.games.handlers.skills import ensure_base_life_skills
from darkblood.games.config import CHAR_SLOTS, SERVERS, SQUARES
from darkblood.games.handlers.character_select import build_select_char_ack, normalize_pet_slots
from darkblood.games.network import messages as proto
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.base import BaseDomainService
from darkblood.core import options
from darkblood.games.world import GameWorldManager
from darkblood.player_management.characters import roll_missing_random_attributes
from darkblood.games.progression import active_penalty_notice, refresh_character_timers

# Pending deletion delay: the client's own text says characters are held for
# 2 days (UI_PUB_006). The client receives the seconds left, not a date.
CHAR_DELETE_DELAY = 2 * 24 * 3600


DEFAULT_ACCOUNT = 'OfflinePlayer'
ACCOUNT_TICKET = b'DBACC:'


def account_from_auth(body: bytes) -> Optional[str]:
    """Account name from a 5386 eERC_AUTHENTICATE_STEAM_GAMEUSER_REQ body.

    Built by 0x0078A160 after 2 eE_ACCEPT_NOT (handler 0x007AE730): it holds
    the SteamID (SteamUser +8) and the auth ticket (SteamUser +0x34). The
    shim's ticket is "DBACC:" + account name (DARKBLOOD_ACCOUNT); the exact
    field layout around it is not recovered, so the marker is searched.
    """
    pos = body.find(ACCOUNT_TICKET)
    if pos < 0:
        return None
    name = bytearray()
    # Live body (2026-11-17): 00 88 "DBACC:Player2;" then unrelated text
    # ("... bytes=13 data=...") without a separator, so the shim ends the
    # name with ';'.
    for b in body[pos + len(ACCOUNT_TICKET):]:
        if b == 0x3B or not 0x20 < b < 0x7f or len(name) >= 32:
            break
        name.append(b)
    return name.decode('ascii') or None


def welcome(account: str = DEFAULT_ACCOUNT, account_uid: int = 1) -> bytes:
    """5020 eERC_AUTHENTICATE_GAMEUSER_ACK greeting (0x96AF60 / 0xA519A0)."""
    now = datetime.datetime.now()
    return event(5020, proto.AuthenticateGameUserAck(
        result=0, account_uid=account_uid, account=account,
        # nAuthLevel=1 unlocks the native GM console (JAppPageCheat / 0x004EF790).
        auth_level=1 if options.get('gm_mode') else 0,
        # m_bAdultUser=True unlocks the Blood Effect in client options.
        adult_user=bool(options.get('adult_content')),
        year=now.year, month=now.month, day=now.day, hour=now.hour, minute=now.minute, second=now.second,
    ).encode())


class FrontendHandlers(BaseDomainService):
    """Server/channel lists, character list, creation and selection."""

    @packet_handler(2402)
    async def handle_get_server_list(self, correlation: int, body: bytes) -> None:
        """Opcode 2402 (eEGS_DB_LIST_GET_REQ) -> 2403 (eEGS_DB_LIST_GET_ACK).

        Client handler: 0x00775340.
        Returns the list of game server clusters (world entries) with status,
        population, and display tags.
        """
        # The u16 after the name is the account's character count on that
        # server: the row filler 0x0062E760 prints it, or UI_191 ("None")
        # when it is below 1. Single offline server, so all characters count.
        char_count = len(self.store().characters(self.account))
        servers = {key: proto.GameServer(**dict(entry, u16=char_count)) for key, entry in SERVERS}
        await self.reply(proto.DbListAck(result=0, servers=servers), correlation, note='DB list ack')

    @packet_handler(2001)
    async def handle_knock_square_list(self, correlation: int, body: bytes) -> None:
        """Opcode 2001 (eEGS_KNOCK_SQUARELIST_REQ) -> 2002 (eEGS_KNOCK_SQUARELIST_ACK).

        Client handler: 0x00757810.
        Pings square cluster before requesting the channel list. Result 0 proceeds.
        """
        await self.reply(proto.KnockSquareListAck(), correlation,
                         note='knock square list ack')

    @packet_handler(2021)
    async def handle_get_square_list(self, correlation: int, body: bytes) -> None:
        """Opcode 2021 (eEGS_SQUARELIST_REQ) -> 2022 (eEGS_SQUARELIST_ACK).

        Client handler: 0x0077A550.
        Returns available channels (squares) and current player density loads.
        """
        squares = [proto.ChannelSquare(**square) for square in SQUARES]
        await self.reply(proto.SquareListAck(result=0, squares=squares), correlation, note='square list ack')

    @packet_handler(proto.JoinSquareReq, raw=True)
    async def handle_join_square(self, correlation: int, body: bytes) -> None:
        """Opcode 5028 (eERC_JOIN_SQUARE_REQ) -> 5029 (eERC_JOIN_SQUARE_ACK).

        Client handler: 0x00757AD0.
        Connects the client session to a chosen town channel and delivers relay address.
        """
        req = proto.JoinSquareReq.try_decode(body)
        square_id = req.square_id if req is not None else 1
        self.session.square_id = square_id
        await self.reply(proto.JoinSquareAck(result=0, square_id=square_id), correlation, note='join square ack')
        # eERC_SQUARE_CHANGE_RELAY_ADDRESS_NOT (5134)
        await self.send_msg(proto.RelayAddressNot(port=RELAY_PORT), note='relay address not')
        world = GameWorldManager.get()
        previous = world.get_player(self.char_id)
        if previous and previous.session is self.session and previous.square_id != square_id:
            player = world.register_player(self.session, previous.char_id, previous.char_data, square_id=square_id)
            await self.session.commerce.cancel_world_trade()
            await world.broadcast_player_departure(previous)
            await world.broadcast_player_spawn(player)

    @packet_handler(2008)
    async def handle_get_char_list(self, correlation: int, body: bytes) -> None:
        """Opcode 2008 (eEGS_GET_CHARLIST_REQ) -> 2009 (eEGS_GET_CHARLIST_ACK).

        Client handler: 0x0077CFA0.
        Serializes character slots for the account, including 3D model appearances,
        levels, classes, and equipped gear previews.
        """
        now = int(time.time())
        for char in self.store().characters(self.account):
            if char.get('delete_time') and char['delete_time'] <= now:
                self.store().delete(self.account, char['id'])
        await self._send_character_list(correlation)

    async def _send_character_list(self, correlation: int) -> None:
        chars = self.store().characters(self.account)
        # Second vector: Item records (0x004B94C0) copied by 0x00538DF0 into
        # the character-select item list. Sent empty, every model showed the
        # bare class default (only the class weapon/shield). Worn items carry
        # their character's id as owner so each model gets its own gear.
        worn = [Item(owner=char['id'], **item) for char in chars
                for item in char['items'] if item.get('container') == EQUIPPED]
        ack = proto.CharListAck(result=0, characters=[Character.from_dict(c).lobby_entry() for c in chars],
                                worn_items=worn, slots=CHAR_SLOTS)
        await self.reply(ack, correlation, note='char list ack (%d)' % len(chars))

    @packet_handler(proto.SelectCharacterReq, raw=True)
    async def handle_select_character(self, correlation: int, body: bytes) -> None:
        """Opcode 2006 (eEGS_SELECT_CHAR_REQ) -> 2007 (eEGS_SELECT_CHAR_ACK).

        Client handler: 0x007AA4B0.
        Loads full character data (attributes, active quests, equipment, inventory bags)
        and sends quest completion history refresh (2410).
        """
        req = proto.SelectCharacterReq.try_decode(body)
        char_id = req.char_id if req is not None else 0
        char = self.store().get(self.account, char_id)
        if char is None:
            await self.reply(proto.SelectCharacterAck(result=results.NO_EXIST_CHAR), correlation,
                             note='select char fail (no character)')
            return
        world = GameWorldManager.get()
        await self.session.commerce.cancel_world_trade(departing=True)
        if self.session.active_char_id != char_id:
            self.session.arena.leave_room()
            await self.session.dungeon.leave_room()
            await world.remove_session_player(self.session)
        self.session.active_char_id = char_id
        dirty = refresh_character_timers(char)
        if ensure_base_life_skills(char):
            dirty = True
        if normalize_pet_slots(char):
            dirty = True
        if roll_missing_random_attributes(char):
            dirty = True
        if dirty:
            self.save_char()
        ack = build_select_char_ack(
            char,
            account_chars=self.store().characters(self.account),
            account_data=self.store().account_data(self.account),
        )
        await self.transport.send_event(event(2007, ack, correlation),
                                        note='select char ack (%d)' % char_id)
        done = [int(q) for q in char['quests_done']]
        await self.send_msg(proto.QuestHistoryNot(quest_ids=done), note='quest history not (%d)' % len(done))
        for ptype in (0, 1):
            pen_not = active_penalty_notice(char, penalty_type=ptype)
            if pen_not is not None:
                await self.transport.send_event(
                    event(2085, pen_not.encode()),
                    note=f'restore dungeon penalty (type={ptype}, count={pen_not.penalty_level}, '
                         f'step={pen_not.penalty_id}, elapsed={pen_not.duration}s)',
                )
        self.session.start_timer_loop()
        # Register in GameWorldManager and broadcast mutual character spawns
        player = world.register_player(self.session, char_id, char, square_id=self.session.square_id)
        player.loading = True  # town load starts now; peers follow its 5124
        await world.broadcast_player_spawn(player)

    @packet_handler(proto.CreateCharacterReq)
    async def handle_create_character(self, correlation: int, req: proto.CreateCharacterReq) -> None:
        """Opcode 2012 (eEGS_CREATE_CHARACTER_REQ) -> 2013 (eEGS_CREATE_CHARACTER_ACK).

        Client handler: 0x00758070.
        Validates unique name and custom sliders, creates character record, and assigns
        starter weapon and class armor set.
        """
        request = dict(char_class=req.char_class, name=req.name, face=req.face, hair=req.hair,
                       body=list(req.body_sliders), extra=req.extra)
        self.transport.record('create-character', req, **{k: str(v) for k, v in request.items()})
        char = self.store().create(self.account, request)
        if char is None:
            ack = proto.CreateCharacterAck(result=results.NO_EXIST_CHAR)  # code 1: name already taken
        else:
            ack = proto.CreateCharacterAck(result=0, character=Character.from_dict(char).lobby_entry())
        await self.reply(ack, correlation, note='create character ack')
        if char is not None:
            # 2013 adds the new model. Only 2009 applies its worn-item previews.
            await self._send_character_list(correlation)

    @packet_handler(proto.DeleteCharacterReq)
    async def handle_delete_character(self, correlation: int, req: proto.DeleteCharacterReq) -> None:
        """Opcode 2014 (eEGS_DELETE_CHARACTER_REQ) -> 2015 (eEGS_DELETE_CHARACTER_ACK).

        Client handler: 0x00758370. Sent by DeleteSelectedCharacter(true)
        (0x006F1DD0 -> 0x007892D0) after the second confirmation box.
        The client then marks the slot as pending deletion (0x006F02E0: +0x5D = 1,
        +0x5E = complete_time) and offers "Cancel Delete" (2246).
        The record is kept until the delay ends (purged by handle_get_char_list).
        complete_time is the number of seconds left: the list passes +0x5E to
        the duration formatter 0x0074F1D0 (divides by 86400/3600/60).
        """
        self.transport.record('delete-character', req, char_uid=req.char_uid)
        char = self.store().get(self.account, req.char_uid)
        complete_time = 0
        if char:
            if not char.get('delete_time'):
                char['delete_time'] = int(time.time()) + CHAR_DELETE_DELAY
                self.save_char()
            complete_time = delete_seconds_left(char['delete_time'])
        ack = proto.DeleteCharacterAck(result=results.OK if char else results.NO_EXIST_CHAR, char_uid=req.char_uid,
                                 complete_time=complete_time)
        await self.reply(ack, correlation, note=f'delete character ack ({req.char_uid}, {complete_time} s left)')

    @packet_handler(proto.CheatSystemDeleteCharacterReq)
    async def handle_cheat_system_delete_character(self, correlation: int, req: proto.CheatSystemDeleteCharacterReq) -> None:
        """Opcode 2244 (eEGS_CHEAT_SYSTEM_DELETE_CHARACTER_REQ) -> 2245 (0x0075A9C0).

        Sent by the "Instant Delete" button on character select. Immediately deletes
        the character record (bypassing the 48h delay) and replies with 2245.
        """
        self.transport.record('cheat-delete-character', req, char_uid=req.char_uid)
        deleted = self.store().delete(self.account, req.char_uid)
        if deleted and self.char_id == req.char_uid:
            # The deleted character leaves the world before the session forgets it.
            await GameWorldManager.get().remove_session_player(self.session)
            self.session.active_char_id = None
        await self.reply(
            proto.CheatSystemDeleteCharacterAck(result=results.OK if deleted else results.NO_EXIST_CHAR, char_uid=req.char_uid),
            correlation,
            note=f'cheat system delete character ack ({req.char_uid}, deleted={deleted})',
        )

    @packet_handler(2246)
    async def handle_undelete_character(self, correlation: int, body: bytes) -> None:
        """Opcode 2246 (eEGS_UNDELETE_CHARACTER_REQ) -> 2247 (eEGS_UNDELETE_CHARACTER_ACK).

        Sent by UndeleteSelectedCharacter (0x006F1FE0 -> 0x00796BA0), body like
        2014 (live: ffffff7f + i64 uid). Handler 0x0075A8A0 clears the slot's
        pending deletion on result 0.
        """
        req = proto.DeleteCharacterReq.decode(body)
        char = self.store().get(self.account, req.char_uid)
        if char:
            char.pop('delete_time', None)
            self.save_char()
        ack = proto.UndeleteCharacterAck(result=results.OK if char else results.NO_EXIST_CHAR, char_uid=req.char_uid)
        await self.reply(ack, correlation, note=f'undelete character ack ({req.char_uid})')

    @packet_handler(proto.CharNickChangeByIntegrateReq)
    async def handle_char_nick_change_by_integrate(self, correlation: int, req: proto.CharNickChangeByIntegrateReq) -> None:
        """Opcode 2323 (eEGS_CHAR_NICK_CHANGE_BY_INTEGRATE_REQ) -> 2324 (0x0075AD10)."""
        new_nick = req.new_nick.strip()
        char = self.store().get(self.account, req.char_uid)
        if not char or not new_nick:
            result = results.NO_EXIST_CHAR if not char else results.NICK_INVALID
            await self.reply(proto.CharNickChangeByIntegrateAck(result=result), correlation,
                             note='char nick change by integrate fail')
            return
        char['name'] = new_nick
        self.store().save_char(self.account, req.char_uid)
        await self.reply(proto.CharNickChangeByIntegrateAck(result=0, char_uid=req.char_uid, new_nick=new_nick),
                         correlation, note=f'char nick change by integrate ack ({new_nick})')

    @packet_handler(proto.EventDeleteCharacterReq)
    async def handle_event_delete_character(self, correlation: int, req: proto.EventDeleteCharacterReq) -> None:
        """Opcode 2404 (eEGS_EVENT_DELETE_CHARACTER_REQ) -> 2405 (0x0075AF00)."""
        deleted = self.store().delete(self.account, req.char_uid)
        await self.reply(
            proto.EventDeleteCharacterAck(result=results.OK if deleted else results.NO_EXIST_CHAR, delete_char_uid=req.char_uid),
            correlation, note=f'event delete character ack ({req.char_uid}, deleted={deleted})',
        )

    @packet_handler(proto.CharSlotExtendReq)
    async def handle_char_slot_extend(self, correlation: int, req: proto.CharSlotExtendReq) -> None:
        """Opcode 2441 (eEGS_CHARSLOT_EXTEND_REQ) -> 2442 (0x00781000)."""
        self.transport.record('char-slot-extend-req', req, item_uid=req.item_uid)
        await self.reply(proto.CharSlotExtendAck(result=0, limit_create_char=CHAR_SLOTS, items=[]), correlation,
                         note='char slot extend ack')

    @packet_handler(proto.ImpliedJoinLayerReq)
    async def handle_implied_join_layer(self, correlation: int, req: proto.ImpliedJoinLayerReq) -> None:
        """Opcode 5128 (eERC_IMPLIED_JOIN_LAYER_REQ, 0x00797480) -> 5031 JoinLayerAck."""
        await self.session.square.handle_join_layer(correlation, proto.JoinLayerReq(layer_net_id=req.layer_net_id).encode())
