"""Two-party town trades. Offers are staged until both players confirm."""
from __future__ import annotations

import time
from copy import copy, deepcopy
from dataclasses import dataclass, field
from typing import TYPE_CHECKING, Any, Dict, List, Optional, Tuple

from darkblood.core.serialization.wire import WireMessage
from darkblood.games.dispatcher import packet_handler
from darkblood.games.entities.items import EQUIPPED, Item, vacated_slot
from darkblood.games.game_data.items import untradeable_items
from darkblood.games.handlers.commerce.service_base import CommerceServiceBase
from darkblood.games.network import messages as proto, results
from darkblood.games.world import WorldPlayer
from darkblood.player_management.character_record import StoredCharacter
from darkblood.player_management.characters import clear_item_quickslots, find_by_uid, free_cells, gold_of, next_item_uid

if TYPE_CHECKING:
    from darkblood.games.session import GameSession

TRADE_CONTAINER = 3  # 0x0059B7C0 and 0x0059B990
TRADE_SLOTS = 21      # page_game_trade.xml
INVITATION_SECONDS = 30  # 0x0063F000


@dataclass
class Offer:
    player: WorldPlayer
    # Item snapshots keyed by trade slot. The original bag item remains in storage.
    items: Dict[int, Dict[str, Any]] = field(default_factory=dict)
    gold: int = 0
    locked: bool = False
    confirmed: bool = False

    @property
    def session(self) -> GameSession:
        return self.player.session

    @property
    def char(self) -> StoredCharacter:
        return self.player.char_data


@dataclass
class Trade:
    source: Offer
    target: Offer
    expires: float
    open: bool = False

    def sides(self) -> Tuple[Offer, Offer]:
        return self.source, self.target

    def detach(self) -> None:
        for offer in self.sides():
            if offer.session.commerce._trade is self:
                offer.session.commerce._trade = None


def _same_town(left: WorldPlayer, right: WorldPlayer) -> bool:
    return (left is not right and left.online and right.online
            and (left.square_id, left.layer_id) == (right.square_id, right.layer_id)
            and not (left.session.dungeon.in_dungeon or right.session.dungeon.in_dungeon))


def _return_items(offer: Offer) -> List[Item]:
    items = [find_by_uid(offer.char['items'], item['uid']) for item in offer.items.values()]
    return [Item(owner=offer.player.char_id, **item) for item in items if item is not None]


def _prepare_exchange(offer: Offer, other: Offer) -> Tuple[int, StoredCharacter, List[Item]]:
    """Build one side of the exchange without changing either live record."""
    char = deepcopy(offer.char)
    if offer.gold > gold_of(char) or not 0 <= gold_of(char) - offer.gold + other.gold < 1 << 63:
        return results.NOT_ENOUGH_AR, char, []
    for snapshot in offer.items.values():
        item = find_by_uid(char['items'], snapshot['uid'])
        if item is None or item != snapshot:
            return results.INVEN_ITEM_NOT_FOUND, char, []
        char['items'].remove(item)
        clear_item_quickslots(char, item['uid'])
    cells = free_cells(char)
    if len(cells) < len(other.items):
        return results.INVEN_FULL, char, []
    received = []
    for item, (container, slot) in zip(other.items.values(), cells):
        record = dict(item, uid=next_item_uid(char), container=container, slot=slot)
        char['items'].append(record)
        received.append(Item(owner=offer.player.char_id, **record))
    char['gold'] = gold_of(char) - offer.gold + other.gold
    return results.OK, char, received


class TradeHandlers(CommerceServiceBase):
    _trade: Optional[Trade] = None

    def _pending_trade(self) -> Optional[Trade]:
        trade = self._trade
        if trade is not None and not trade.open and time.monotonic() >= trade.expires:
            trade.detach()
        return self._trade

    def _active_offer(self) -> Optional[Tuple[Trade, Offer]]:
        trade = self._trade
        if trade is None or not trade.open:
            return None
        left, right = trade.sides()
        world = self.transport.server.services.world
        if (not _same_town(left.player, right.player)
                or any(world.get_player(o.player.char_id) is not o.player for o in trade.sides())):
            return None
        return trade, left if left.session is self.session else right

    async def _publish(self, trade: Trade, packet: WireMessage, correlation: int, note: str) -> None:
        await self.reply(packet, correlation, note=note)
        await self.send_to([o.session for o in trade.sides() if o.session is not self.session], packet, note=note)

    async def _close_trade(self, trade: Trade, correlation: int = 0, *, departing: bool = False) -> None:
        trade.detach()
        if not trade.open:
            return
        for offer in trade.sides():
            ack = proto.CancelTradeAck(items=_return_items(offer), cur_ar=gold_of(offer.char))
            if offer.session is self.session:
                if not departing:
                    await self.reply(ack, correlation, note='trade canceled')
            else:
                await self.send_to([offer.session], ack, note='trade canceled by partner')

    async def cancel_world_trade(self, *, departing: bool = False) -> None:
        if self._trade is not None:
            await self._close_trade(self._trade, departing=departing)

    @packet_handler(proto.RequestTradeReq)
    async def handle_request_trade(self, correlation: int, req: proto.RequestTradeReq) -> None:
        world = self.transport.server.services.world
        sender = world.get_player(self.char_id)
        target = world.get_player(self.char_id_from_uid(req.target_uid))
        if sender is None or sender.session is not self.session or target is None or not _same_town(sender, target):
            await self.reply(proto.RequestTradeAck(result=results.NO_EXIST_CHAR), correlation,
                             note='trade invitation refused (partner unavailable)')
            return
        if self._pending_trade() is not None or target.session.commerce._pending_trade() is not None:
            await self.reply(proto.RequestTradeAck(result=results.INVALID_STATE), correlation,
                             note='trade invitation refused (partner busy)')
            return
        self._trade = target.session.commerce._trade = Trade(
            Offer(sender), Offer(target), time.monotonic() + INVITATION_SECONDS)
        char = sender.char_data
        await self.send_to([target.session], proto.RequestTradeAck(
            target_uid=sender.char_id, target_name=char['name'], level=min(char['level'], 255),
            job=char['char_class'] & 0xFF,
        ), note=f'trade invitation ({sender.char_id} to {target.char_id})')

    @packet_handler(proto.AcceptRequestTradeReq)
    async def handle_accept_request_trade(self, correlation: int, req: proto.AcceptRequestTradeReq) -> None:
        trade = self._pending_trade()
        world = self.transport.server.services.world
        if (trade is None or trade.open or trade.target.session is not self.session
                or trade.source.player.char_id != self.char_id_from_uid(req.source_uid)
                or not _same_town(trade.source.player, trade.target.player)
                or any(world.get_player(o.player.char_id) is not o.player for o in trade.sides())):
            await self.reply(proto.AcceptRequestTradeAck(result=results.INVALID_STATE), correlation,
                             note='trade acceptance refused (no matching invitation)')
            return
        trade.open = True
        await self._publish(trade, proto.AcceptRequestTradeAck(
            source_uid=trade.source.player.char_id, target_uid=trade.target.player.char_id,
        ), correlation, 'trade opened')

    @packet_handler(proto.CancelTradeReq)
    async def handle_cancel_trade(self, correlation: int, req: proto.CancelTradeReq) -> None:
        if self._trade is not None and self._trade.open:
            await self._close_trade(self._trade, correlation)
        else:
            if self._trade is not None:
                self._trade.detach()
            await self.reply(proto.CancelTradeAck(cur_ar=gold_of(self.current_char())), correlation,
                             note='trade already closed')

    @packet_handler(proto.InsertTradeItemReq)
    async def handle_insert_trade_item(self, correlation: int, req: proto.InsertTradeItemReq) -> None:
        state = self._active_offer()
        if state is None or state[1].locked or not 0 <= req.slot < TRADE_SLOTS:
            await self.reply(proto.InsertTradeItemAck(result=results.INVALID_STATE), correlation, note='invalid trade offer')
            return
        trade, offer = state
        item = find_by_uid(offer.char['items'], req.item_uid)
        if (item is None or item['container'] == EQUIPPED
                or not any(b['bag_id'] == item['container'] for b in offer.char['bags'])):
            await self.reply(proto.InsertTradeItemAck(result=results.INVEN_ITEM_NOT_FOUND), correlation, note='trade item unavailable')
            return
        if item['code'] in untradeable_items():
            await self.reply(proto.InsertTradeItemAck(result=results.TRADE_UNEXCHANGEABLE), correlation, note='item cannot be traded')
            return
        if req.slot in offer.items or any(row['uid'] == req.item_uid for row in offer.items.values()):
            await self.reply(proto.InsertTradeItemAck(result=results.INVALID_STATE), correlation, note='duplicate trade item or slot')
            return
        offer.items[req.slot] = deepcopy(item)
        owner = self.char_id
        staked = Item(owner=owner, **dict(item, container=TRADE_CONTAINER, slot=req.slot))
        empty = vacated_slot(item['container'], item['slot'], owner)
        await self._publish(trade, proto.InsertTradeItemAck(items=[staked, empty]), correlation, 'trade item offered')

    @packet_handler(proto.DeleteTradeItemReq)
    async def handle_delete_trade_item(self, correlation: int, req: proto.DeleteTradeItemReq) -> None:
        state = self._active_offer()
        if state is None or state[1].locked:
            await self.reply(proto.DeleteTradeItemAck(result=results.INVALID_STATE), correlation, note='invalid trade offer')
            return
        trade, offer = state
        slot = next((slot for slot, item in offer.items.items() if item['uid'] == req.item_uid), None)
        item = find_by_uid(offer.char['items'], req.item_uid)
        if slot is None or item is None or item != offer.items[slot]:
            await self.reply(proto.DeleteTradeItemAck(result=results.INVEN_ITEM_NOT_FOUND), correlation, note='trade item unavailable')
            return
        if req.destination_bag_id not in (-1, item['container']):
            destination = next((cell for cell in free_cells(offer.char) if cell[0] == req.destination_bag_id), None)
            if destination is None:
                await self.reply(proto.DeleteTradeItemAck(result=results.INVEN_FULL), correlation, note='trade item return bag is full')
                return
            item['container'], item['slot'] = destination
            self.save_char()
        del offer.items[slot]
        owner = self.char_id
        ack = proto.DeleteTradeItemAck(items=[vacated_slot(TRADE_CONTAINER, slot, owner), Item(owner=owner, **item)])
        await self._publish(trade, ack, correlation, 'trade item withdrawn')

    @packet_handler(proto.UpdateTradeArReq)
    async def handle_update_trade_ar(self, correlation: int, req: proto.UpdateTradeArReq) -> None:
        state = self._active_offer()
        if state is None or state[1].locked:
            await self.reply(proto.UpdateTradeArAck(result=results.INVALID_STATE), correlation, note='invalid trade offer')
            return
        trade, offer = state
        if not 0 <= req.gold <= gold_of(offer.char):
            await self.reply(proto.UpdateTradeArAck(result=results.NOT_ENOUGH_AR), correlation, note='invalid trade AR')
            return
        offer.gold = req.gold
        await self._publish(trade, proto.UpdateTradeArAck(gold=req.gold, char_uid=self.char_id), correlation, 'trade AR offered')

    @packet_handler(proto.AcceptTradeReq)
    async def handle_accept_trade(self, correlation: int, req: proto.AcceptTradeReq) -> None:
        state = self._active_offer()
        if state is None or state[1].locked:
            await self.reply(proto.AcceptTradeAck(result=results.INVALID_STATE), correlation, note='invalid trade lock')
            return
        trade, offer = state
        offer.locked = True
        both_locked = all(o.locked for o in trade.sides())
        for side in trade.sides():
            ack = proto.AcceptTradeAck(char_uid=self.char_id, both_locked=both_locked, finally_accept_uid=side.player.char_id)
            if side.session is self.session:
                await self.reply(ack, correlation, note='trade locked')
            else:
                await self.send_to([side.session], ack, note='trade partner locked')

    @packet_handler(proto.FinallyAcceptTradeReq)
    async def handle_finally_accept_trade(self, correlation: int, req: proto.FinallyAcceptTradeReq) -> None:
        state = self._active_offer()
        if state is None or not all(o.locked for o in state[0].sides()):
            await self.reply(proto.FinallyAcceptTradeAck(result=results.INVALID_STATE), correlation, note='invalid trade confirmation')
            return
        trade, offer = state
        offer.confirmed = True
        left, right = trade.sides()
        if not (left.confirmed and right.confirmed):
            await self.reply(proto.FinallyAcceptTradeAck(), correlation, note='trade confirmation recorded')
            return
        left_result, left_char, left_items = _prepare_exchange(left, right)
        right_result, right_char, right_items = _prepare_exchange(right, left)
        if left_result or right_result:
            await self._close_trade(trade, correlation)
            return
        originals = copy(left.char), copy(right.char)
        left.char.update(left_char)
        right.char.update(right_char)
        try:
            self.store().save_chars((side.session.account, side.player.char_id) for side in trade.sides())
        except Exception:
            for side, original in zip(trade.sides(), originals):
                side.char.update(original)
                if 'next_item_uid' not in original:
                    side.char.pop('next_item_uid', None)
            await self._close_trade(trade, correlation)
            raise
        trade.detach()
        await self.reply(proto.FinallyAcceptTradeAck(), correlation, note='trade completed')
        for side, items in ((left, left_items), (right, right_items)):
            await self.send_to([side.session], proto.TradeResultNot(items=items, cur_ar=gold_of(side.char)),
                               note='trade result')
