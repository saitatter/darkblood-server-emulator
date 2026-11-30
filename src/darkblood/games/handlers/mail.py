"""Mailbox (Post) system handlers for Dark Blood Online.

Opcodes handled:
- 2219: eEGS_POST_REQUEST_LIST_REQ -> 2220 eEGS_POST_REQUEST_LIST_ACK (0x007AEF70)
- 2221: eEGS_POST_SEND_REQ -> 2222 eEGS_POST_SEND_ACK (0x00795F40)
- 2223: eEGS_POST_READ_REQ -> 2224 eEGS_POST_READ_ACK (0x0075A660)
- 2225: eEGS_POST_GET_APPEND_ITEM_REQ -> 2226 eEGS_POST_GET_APPEND_ITEM_ACK (0x0077F8E0)
- 2234: eEGS_POST_RETURN_REQ -> 2235 eEGS_POST_RETURN_ACK (0x00771470)
- 2236: eEGS_POST_DELETE_REQ -> 2237 eEGS_POST_DELETE_ACK (0x007715F0)
"""
from __future__ import annotations

import json
import sqlite3
from typing import TYPE_CHECKING, List, Optional, Tuple

from darkblood.games.entities.items import Item, UPDATE_OWNER
from darkblood.games.network import results
from darkblood.games.network import messages as proto
from darkblood.player_management.characters import (
    add_gold,
    free_cells,
    gold_of,
    next_item_uid,
)
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.base import BaseDomainService
from darkblood.games.world import GameWorldManager

if TYPE_CHECKING:
    from darkblood.player_management.character_record import StoredCharacter


class MailHandlers(BaseDomainService):
    """Mailbox / Post domain handlers."""

    def _to_post_entry(self, r: dict) -> proto.PostEntry:
        raw_items = r.get('items_json', '[]')
        items_list = json.loads(raw_items) if isinstance(raw_items, str) else (raw_items or [])
        items = []
        for it in items_list:
            if isinstance(it, Item):
                items.append(it)
            elif isinstance(it, dict):
                items.append(Item(
                    code=it.get('code', ''),
                    uid=it.get('uid', 0),
                    owner=it.get('owner', -1),
                    container=it.get('container', -1),
                    slot=it.get('slot', 0),
                    count=it.get('count', 1),
                    durability=it.get('durability'),
                    upgrade=it.get('upgrade'),
                    quality=it.get('quality', 0),
                ))
        return proto.PostEntry(
            uid=r['uid'],
            post_type=r.get('post_type', 0),
            sender_uid=r.get('sender_char_id', 0),
            is_read=bool(r.get('is_read', 0)),
            has_item=bool(r.get('has_item', 0)),
            can_return=bool(r.get('can_return', 1)),
            remain_days=r.get('remain_days', 30),
            gold=gold_of(r),
            send_time=r.get('send_time', 0),
            sender_name=r.get('sender_name', ''),
            title=r.get('title', ''),
            content=r.get('content', ''),
            items=items,
        )

    @packet_handler(proto.PostListReq)
    async def handle_post_list(self, correlation: int, req: proto.PostListReq) -> None:
        # eEGS_POST_REQUEST_LIST_REQ (0x007962F0) -> 2220 eEGS_POST_REQUEST_LIST_ACK (0x007AEF70).
        self.transport.record('post-request-list-req', req, flag=req.flag)
        char = self.current_char()
        char_id = char.get('id', self.char_id) if char else self.char_id

        inbox_rows = self.store().get_mail_inbox(char_id)
        outbox_rows = self.store().get_mail_outbox(char_id)

        inbox = {r['uid']: self._to_post_entry(r) for r in inbox_rows}
        outbox = {r['uid']: self._to_post_entry(r) for r in outbox_rows}
        unread_count = len([m for m in inbox.values() if not m.is_read])
        # The trailing bool is the request's "open the mail window" flag echoed back:
        # with it set, 0x007AEF70 opens page 0x44 (0x006EC020). The login request
        # (0x007AAC52, inside the 2007 handler) sends 0 while the town still loads;
        # opening the page then dereferences a null control (0x006241E6) and crashes.
        notify = bool(req.flag)

        ack = proto.PostListAck(result=0, inbox=inbox, outbox=outbox, unread_count=unread_count, notify=notify)
        await self.reply(ack, correlation, note=f'post list ack (inbox={len(inbox)}, outbox={len(outbox)}, unread={unread_count})')

    @staticmethod
    def _post_refusal(char: 'StoredCharacter', req: proto.PostSendReq,
                      recipient_char: Optional['StoredCharacter']) -> Optional[Tuple[proto.PostSendAck, str]]:
        """The 2222 reply refusing a post, or None when it can be sent."""
        current_gold = gold_of(char)
        if not recipient_char:
            return (proto.PostSendAck(result=results.ROUTER_NO_CHAR, remain_gold=current_gold),
                    f'post send fail ({req.recipient} not found)')
        if current_gold < req.gold:
            return proto.PostSendAck(result=1, remain_gold=current_gold), 'post send fail (insufficient gold)'
        owned = {item['uid'] for item in char['items']}
        if len(set(req.items)) != len(req.items) or any(uid not in owned for uid in req.items):
            return proto.PostSendAck(result=results.INVEN_ITEM_NOT_FOUND), 'post send refused (attachment unavailable)'
        return None

    @staticmethod
    def _detach_attachments(char: 'StoredCharacter', uids: List[int]) -> Tuple[List[dict], List[Item]]:
        """Take the attached items out of the bags: (mailed copies, cleared cells for the ack)."""
        item_by_uid = {item['uid']: item for item in char['items']}
        attached, cleared = [], []
        for uid in uids:
            item = item_by_uid[uid]
            char['items'].remove(item)
            attached.append(dict(item))
            cleared.append(Item(owner=UPDATE_OWNER, uid=-1, code='', count=0,
                                container=item['container'], slot=item['slot']))
        return attached, cleared

    @packet_handler(proto.PostSendReq)
    async def handle_post_send(self, correlation: int, req: proto.PostSendReq) -> None:
        # eEGS_POST_SEND_REQ (0x00795D70) -> 2222 eEGS_POST_SEND_ACK (0x00795F40).
        self.transport.record('post-send-req', req, recipient=req.recipient, title=req.title, gold=req.gold)
        char = await self.require_char(correlation, proto.PostSendAck)
        if char is None:
            return
        if not req.recipient:
            # Empty / test request
            await self.reply(proto.PostSendAck(result=0, remain_gold=gold_of(char)), correlation,
                             note='post send ack (default/empty)')
            return
        _, recipient_char = self.store().get_by_name(req.recipient)
        refusal = self._post_refusal(char, req, recipient_char)
        if refusal is not None:
            ack, note = refusal
            await self.reply(ack, correlation, note=note)
            return
        assert recipient_char is not None  # refused above otherwise

        sender = char.copy()
        sender['items'] = list(char['items'])
        if req.gold > 0:
            sender['gold'] = gold_of(char) - req.gold
        attached_items, cleared_slots = self._detach_attachments(sender, req.items)
        try:
            self.store().send_mail(
                sender_char_id=char['id'],
                sender_name=char.get('name', 'Sender'),
                recipient_char_id=recipient_char['id'],
                title=req.title,
                gold=req.gold,
                extra=req.extra,
                items=attached_items,
                sender_update=(self.account, sender),
            )
        except sqlite3.Error:
            await self.reply(proto.PostSendAck(result=results.INVALID_STATE), correlation,
                             note='post send refused (storage failure)')
            return
        char.update(sender)
        recipient = GameWorldManager.get().players.get(recipient_char['id'])
        if recipient is not None:
            await self.send_to([recipient.session], proto.PostNewArrivalNot(),
                               note=f'post new arrival not to {recipient_char.get("name")}')
        ack = proto.PostSendAck(result=0, items=cleared_slots, remain_gold=gold_of(char))
        await self.reply(ack, correlation, note=f'post send ack to {req.recipient}')

    @packet_handler(proto.PostReadReq)
    async def handle_post_read(self, correlation: int, req: proto.PostReadReq) -> None:
        # eEGS_POST_READ_REQ (0x007963C0) -> 2224 eEGS_POST_READ_ACK (0x0075A660).
        self.transport.record('post-read-req', req, mail_uid=req.mail_uid)
        self.store().read_mail(req.mail_uid)
        ack = proto.PostReadAck(result=0, mail_uid=req.mail_uid)
        await self.reply(ack, correlation, note=f'post read ack (uid={req.mail_uid})')

    @packet_handler(proto.PostGetAppendItemReq)
    async def handle_post_get_append_item(self, correlation: int, req: proto.PostGetAppendItemReq) -> None:
        # eEGS_POST_GET_APPEND_ITEM_REQ (0x0079664C) -> 2226 eEGS_POST_GET_APPEND_ITEM_ACK (0x0077F8E0).
        self.transport.record('post-get-append-item-req', req, mail_uid=req.mail_uid)
        char = await self.require_char(correlation, proto.PostGetAppendItemAck)
        if char is None:
            return

        cells = free_cells(char)
        claim = self.store().claim_mail_append(
            req.mail_uid, recipient_char_id=char['id'], available_slots=len(cells),
        )
        if claim is None:
            await self.reply(proto.PostGetAppendItemAck(result=results.INVEN_FULL), correlation,
                             note='post get append fail (inventory full)')
            return

        claimed_gold, claimed_items = claim
        if claimed_gold > 0:
            add_gold(char, claimed_gold)

        new_items = []
        for it, (container, slot) in zip(claimed_items, cells):
            it['uid'] = next_item_uid(char)
            it.pop('owner', None)
            it['container'] = container
            it['slot'] = slot
            char.setdefault('items', []).append(it)
            new_items.append(Item(
                code=it.get('code', ''),
                uid=it['uid'],
                owner=char['id'],
                container=container,
                slot=slot,
                count=it.get('count', 1),
                durability=it.get('durability'),
                upgrade=it.get('upgrade'),
                quality=it.get('quality', 0),
            ))

        self.save_char()
        ack = proto.PostGetAppendItemAck(result=0, mail_uid=req.mail_uid, gold=claimed_gold, items=new_items)
        await self.reply(ack, correlation, note=f'post get append item ack (uid={req.mail_uid}, gold={claimed_gold}, items={len(new_items)})')

    @packet_handler(proto.PostReturnReq)
    async def handle_post_return(self, correlation: int, req: proto.PostReturnReq) -> None:
        # eEGS_POST_RETURN_REQ (0x00A33907) -> 2235 eEGS_POST_RETURN_ACK (0x00771470).
        self.transport.record('post-return-req', req, mail_id=req.mail_id)
        if not self.store().return_mail(req.mail_id, self.char_id):
            await self.reply(proto.PostReturnAck(result=results.INVALID_STATE), correlation,
                             note=f'post return refused (mail={req.mail_id})')
            return
        ack = proto.PostReturnAck(result=0, mail_uids=[req.mail_id])
        await self.reply(ack, correlation, note=f'post return ack (mail={req.mail_id})')

    @packet_handler(proto.PostDeleteReq)
    async def handle_post_delete(self, correlation: int, req: proto.PostDeleteReq) -> None:
        # eEGS_POST_DELETE_REQ (0x007964EC) -> 2237 eEGS_POST_DELETE_ACK (0x007715F0).
        self.transport.record('post-delete-req', req, mail_uids=req.mail_uids)
        self.store().delete_mail(req.mail_uids)
        ack = proto.PostDeleteAck(result=0, mail_uids=req.mail_uids)
        await self.reply(ack, correlation, note=f'post delete ack (count={len(req.mail_uids)})')

    @packet_handler(proto.PostGetAppendArReq)
    async def handle_post_get_append_ar(self, correlation: int, req: proto.PostGetAppendArReq) -> None:
        # eEGS_POST_GET_APPEND_AR_REQ (0x00796700) -> 2249 eEGS_POST_GET_APPEND_AR_ACK (0x007967E0).
        self.transport.record('post-get-append-ar-req', req, mail_uid=req.mail_uid)
        char = await self.require_char(correlation, proto.PostGetAppendArAck)
        if char is None:
            return
        try:
            claimed_gold = self.store().claim_mail_gold(
                req.mail_uid, account=self.account, recipient_char_id=char['id'],
            )
        except sqlite3.Error:
            await self.reply(proto.PostGetAppendArAck(result=results.INVALID_STATE), correlation,
                             note='post get append ar refused (storage failure)')
            return
        if claimed_gold is None:
            await self.reply(proto.PostGetAppendArAck(result=results.INVALID_STATE), correlation,
                             note='post get append ar refused (mail unavailable)')
            return
        cur_ar = gold_of(char)
        await self.reply(
            proto.PostGetAppendArAck(result=0, mail_uid=req.mail_uid, current_ar=cur_ar),
            correlation,
            note=f'post get append ar ack (uid={req.mail_uid}, claimed={claimed_gold}, ar={cur_ar})',
        )

    @packet_handler(proto.PostSaveReq)
    async def handle_post_save(self, correlation: int, req: proto.PostSaveReq) -> None:
        # eEGS_POST_SAVE_REQ (0x007969D0) -> 2253 eEGS_POST_SAVE_ACK (0x0075A780).
        self.transport.record('post-save-req', req, mail_uid=req.mail_uid)
        self.store().save_mail(req.mail_uid)
        await self.reply(
            proto.PostSaveAck(result=0, mail_uid=req.mail_uid),
            correlation,
            note=f'post save ack (uid={req.mail_uid})',
        )
