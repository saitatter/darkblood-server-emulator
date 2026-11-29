"""Character/item inspection, profile settings, achievements, security PIN and misc social handlers."""
from typing import Optional
import struct

from darkblood.core.serialization.jser import WireError
from darkblood.games import achievements
from darkblood.games.dispatcher import packet_handler
from darkblood.games.entities.character import Character
from darkblood.games.entities.items import EQUIPPED, Item
from darkblood.games.handlers.arena.league import league_arena_info, league_ladder, league_rank
from darkblood.games.handlers.skills import learned_skill_map
from darkblood.games.handlers.social.service_base import SocialServiceBase
from darkblood.games.network import messages as proto
from darkblood.games.network import results
from darkblood.player_management.character_record import StoredCharacter


class ProfileHandlers(SocialServiceBase):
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

    @packet_handler(proto.AchieveGetListReq)
    async def handle_achieve_get_list(self, correlation: int, req: proto.AchieveGetListReq) -> None:
        # eEGS_ACHIEVE_GET_LIST_REQ -> 2328 eEGS_ACHIEVE_GET_LIST_ACK (0x0079D650).
        char = self.current_char() or {}
        divisions, completed = achievements.total_info(char)
        ack = proto.AchieveGetListAck(divisions=divisions, completed=completed,
                                      completions=[proto.AchieveCompletion(h) for h in completed])
        await self.reply(ack, correlation, note=f'achieve get list ack ({len(completed)} completed)')

    @packet_handler(proto.AchieveUpdateReq, raw=True)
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
        await self.reply(proto.AchieveUpdateAck(), correlation, note='achieve update ack')
        if char is not None and completed:
            entries = [proto.AchieveEntry(h, t) for h, t in achievements.completed_entries(char, completed)]
            await self.send_msg(
                proto.AchieveCompleteNot(entries, [proto.AchieveCompletion(e.achieve_hash) for e in entries]),
                note='achievements completed: %s' % ', '.join(completed),
            )

    @packet_handler(proto.AchieveDivUpdateReq, raw=True)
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
        await self.reply(proto.AchieveDivUpdateAck(), correlation, note='achieve div update ack')
        if char is not None and completed:
            entries = [proto.AchieveEntry(h, t) for h, t in achievements.completed_entries(char, completed)]
            await self.send_msg(
                proto.AchieveCompleteNot(entries, [proto.AchieveCompletion(e.achieve_hash) for e in entries]),
                note='achievements completed: %s' % ', '.join(completed),
            )

    @packet_handler(proto.ArenaBackToSquareReq)
    async def handle_arena_back_to_square(self, correlation: int, req: proto.ArenaBackToSquareReq) -> None:
        # eERC_ARENA_BACK_TO_SQUARE_REQ -> 5166 eERC_ARENA_BACK_TO_SQUARE_ACK (0x00758550).
        await self.reply(proto.ArenaBackToSquareAck(result=0), correlation, note='arena back to square ack')

    @packet_handler(proto.SecondPassCreateReq, raw=True)
    async def handle_second_pass_create(self, correlation: int, body: bytes) -> None:
        # eERC_SECOND_PASS_CREATE_REQ -> 5257 eERC_SECOND_PASS_CREATE_ACK (0x0075B020).
        await self.reply(proto.SecondPassCreateAck(result=0), correlation, note='second pass create ack')

    @packet_handler(proto.SecondPassModifyReq, raw=True)
    async def handle_second_pass_modify(self, correlation: int, body: bytes) -> None:
        # eERC_SECOND_PASS_MODIFY_REQ -> 5259 eERC_SECOND_PASS_MODIFY_ACK (0x0075B050).
        await self.reply(proto.SecondPassModifyAck(result=0), correlation, note='second pass modify ack')

    @packet_handler(proto.SecondPassAuthReq, raw=True)
    async def handle_second_pass_auth(self, correlation: int, body: bytes) -> None:
        # eERC_SECOND_PASS_AUTH_REQ -> 5261 eERC_SECOND_PASS_AUTH_ACK (0x0075B080).
        await self.reply(proto.SecondPassAuthAck(result=0), correlation, note='second pass auth ack')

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

    @packet_handler(proto.RequestCharInfoByNickReq)
    async def handle_request_char_info_by_nick(self, correlation: int, req: proto.RequestCharInfoByNickReq) -> None:
        # eERT_REQUEST_CHAR_INFO_BY_NICK_REQ (0x00790E10) -> 6012 eERT_REQUEST_CHAR_INFO_ACK (0x00790FA0).
        self.transport.record('request-char-info-by-nick', req, target_nick=req.target_nick)
        _, target = self.store().get_by_name(req.target_nick)
        ack = self._build_char_info_ack(target, is_other=True)
        await self.reply(ack, correlation,
                         note=f'request char info by nick ack ({req.target_nick}, res={ack.result})')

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

    @packet_handler(proto.WatchEventSeenReq)
    async def handle_watch_event_seen(self, correlation: int, req: proto.WatchEventSeenReq) -> None:
        # eEGS_WATCH_EVENTSEEN_REQ -> 2694 eEGS_WATCH_EVENTSEEN_ACK (0x00655800).
        self.transport.record('watch-event-seen-req', req)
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
