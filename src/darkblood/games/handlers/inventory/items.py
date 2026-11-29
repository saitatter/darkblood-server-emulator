"""Item movement: drag, equip, delete, split and stat verification (item use is in consumables.py)."""
from typing import Any, Dict, List, Optional, Tuple
import struct

from darkblood.core.serialization.jser import WireError
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.base import BaseDomainService
from darkblood.games.entities.items import DEPOT_CONTAINER, EQUIPPED, Item, UPDATE_OWNER, vacated_slot
from darkblood.games.network import results
from darkblood.games.network import messages as proto
from darkblood.games.game_data.client_dict import item_stack_limit
from darkblood.player_management.character_record import StoredCharacter
from darkblood.player_management.characters import (
    find_by_uid,
    clear_item_quickslots, fits_equip_slot, free_cells, mark_slot_unlocked, next_item_uid,
)


def _amount(record: dict) -> int:
    """Stack amount of an item record (no 'count' key means 1)."""
    return int(record.get('count', 1))


def _set_amount(record: dict, amount: int) -> None:
    if amount > 1:
        record['count'] = amount
    else:
        record.pop('count', None)


class ItemHandlersMixin(BaseDomainService):
    """Item drag/equip/use/dye/delete/divide/decompose/seal and misc consumables."""

    @staticmethod
    def _locate_dragged_item(char: StoredCharacter, account_chars: Dict[int, StoredCharacter],
                             item_uid: int) -> Tuple[StoredCharacter, Optional[Dict[str, Any]]]:
        dragged = find_by_uid(char['items'], item_uid)
        if dragged is not None:
            return char, dragged
        # Item may reside in another account character's depot.
        for other in account_chars.values():
            if other is char:
                continue
            found = next(
                (i for i in other.get('items', [])
                 if i.get('uid') == item_uid and i.get('container') == DEPOT_CONTAINER),
                None,
            )
            if found is not None:
                return other, found
        return char, None

    @staticmethod
    def _resolve_drag_destination(char: StoredCharacter, account_chars: Dict[int, StoredCharacter],
                                  to_container: int) -> Tuple[StoredCharacter, int]:
        # JAppPageStorage::OnDragItem (0x00650D00) sends to_container = pjDepot->m_nCharUID
        # (whereas JAppPageInven sends bag_id and equipment uses 2042 EquipItemReq).
        bag_ids = {
            b.get('bag_id') for b in char['bags']
            if b.get('bag_id') not in (EQUIPPED, DEPOT_CONTAINER)
        }
        if to_container == DEPOT_CONTAINER:
            return account_chars.get(DEPOT_CONTAINER, char), DEPOT_CONTAINER
        if to_container in account_chars and to_container not in bag_ids:
            return account_chars[to_container], DEPOT_CONTAINER
        return char, to_container

    def _save_drag_chars(self, src_char: StoredCharacter, dest_char: StoredCharacter) -> None:
        if dest_char is src_char:
            self.store().save_char(self.account, src_char['id'])
        else:
            self.store().save_chars([(self.account, src_char['id']), (self.account, dest_char['id'])])

    @staticmethod
    def _can_merge_stacks(dragged: dict, target: dict, old_container: int, dest_container: int) -> bool:
        """Same stackable code (item_overlap.lua Count > 1), outside the equipment, target not full."""
        code = dragged.get('code')
        if not code or target.get('code') != code or EQUIPPED in (old_container, dest_container):
            return False
        limit = item_stack_limit(code)
        return bool(limit and limit > 1 and _amount(target) < limit)

    @staticmethod
    def _wire_owner(container: int, owner_char: StoredCharacter) -> int:
        """Depot records carry their character's id as owner; everything else updates in place."""
        return int(owner_char['id']) if container == DEPOT_CONTAINER else UPDATE_OWNER

    @staticmethod
    def _drag_refusal(char: StoredCharacter, dragged: dict, dest_container: int, to_slot: int) -> Optional[str]:
        """Why a drag into the equipment cannot happen, or None."""
        if dest_container == EQUIPPED and not fits_equip_slot(dragged.get('code', ''), to_slot):
            return 'item does not fit equip slot %d' % to_slot
        if dest_container == EQUIPPED and not mark_slot_unlocked(char, to_slot):
            return 'rune slot %d locked' % to_slot
        return None

    def _merge_dragged_stack(self, dragged: dict, target: dict, src_char: StoredCharacter, src_items: list,
                             old_container: int, old_slot: int) -> Tuple[Item, int, int]:
        """Move as much of `dragged` onto `target` as fits: (source cell update, moved, left)."""
        limit = item_stack_limit(dragged['code'])
        assert limit is not None
        moved = min(limit - _amount(target), _amount(dragged))
        _set_amount(target, _amount(target) + moved)
        left = _amount(dragged) - moved
        if left:
            _set_amount(dragged, left)
            return Item(owner=self._wire_owner(old_container, src_char), **dragged), moved, left
        src_items.remove(dragged)
        return vacated_slot(old_container, old_slot, owner=self._wire_owner(old_container, src_char)), moved, left

    def _place_dragged(self, dragged: dict, target: Optional[dict], src_char: StoredCharacter,
                       dest_char: StoredCharacter, old_container: int, old_slot: int,
                       dest_container: int, to_slot: int) -> List[Item]:
        """Swap with `target` (or move into the empty cell); returns the wire updates."""
        src_items, dest_items = src_char['items'], dest_char['items']
        if src_char is not dest_char:
            src_items.remove(dragged)
            dest_items.append(dragged)
            if target is not None:
                dest_items.remove(target)
                src_items.append(target)
        dragged['container'], dragged['slot'] = dest_container, to_slot
        moved = Item(owner=self._wire_owner(dest_container, dest_char), **dragged)
        if target is None:
            return [moved, vacated_slot(old_container, old_slot, owner=self._wire_owner(old_container, src_char))]
        target['container'], target['slot'] = old_container, old_slot
        return [Item(owner=self._wire_owner(old_container, src_char), **target), moved]

    @packet_handler(proto.DragItemReq)
    async def handle_drag_item(self, correlation: int, req: proto.DragItemReq) -> None:
        """Opcode 2036 (eEGS_DRAG_ITEM_REQ) -> 2037 (eEGS_DRAG_ITEM_ACK): move or swap an item between bags/depot."""
        char = await self.require_char(correlation, proto.DragItemAck)
        if char is None:
            return
        account_chars = {int(c['id']): c for c in self.store().characters(self.account) if 'id' in c}
        src_char, dragged = self._locate_dragged_item(char, account_chars, req.item_uid)
        if not dragged:
            await self.reply(proto.DragItemAck(result=results.INVEN_ITEM_NOT_FOUND), correlation, note='drag item fail (not found)')
            return
        old_container, old_slot = dragged.get('container'), dragged.get('slot')
        dest_char, dest_container = self._resolve_drag_destination(char, account_chars, req.to_container)
        refusal = self._drag_refusal(char, dragged, dest_container, req.to_slot)
        if refusal:
            await self.reply(proto.DragItemAck(result=results.INVALID_STATE), correlation, note='drag item fail (%s)' % refusal)
            return

        dest_items = dest_char.setdefault('items', [])
        src_items = src_char.setdefault('items', [])
        target = next((i for i in dest_items
                       if i.get('container') == dest_container and i.get('slot') == req.to_slot), None)
        if target is dragged:
            await self.reply(
                proto.DragItemAck(result=0, items=[Item(owner=self._wire_owner(dest_container, dest_char), **dragged)]),
                correlation, note='drag item ack (no move)',
            )
            return
        if old_container is None or old_slot is None:
            await self.reply(proto.DragItemAck(result=results.INVALID_STATE), correlation,
                             note='drag item fail (source location missing)')
            return
        if target and self._can_merge_stacks(dragged, target, old_container, dest_container):
            source_wire, moved, left = self._merge_dragged_stack(dragged, target, src_char, src_items,
                                                                 old_container, old_slot)
            wire_items = [Item(owner=self._wire_owner(dest_container, dest_char), **target), source_wire]
            note = 'drag item ack (merge uid=%d into uid=%d: +%d, %d left)' % (req.item_uid, target['uid'], moved, left)
        else:
            if target and old_container == EQUIPPED and not fits_equip_slot(target.get('code', ''), old_slot):
                await self.reply(proto.DragItemAck(result=results.INVALID_STATE), correlation,
                                 note='drag item fail (displaced item does not fit equip slot %d)' % old_slot)
                return
            wire_items = self._place_dragged(dragged, target, src_char, dest_char,
                                             old_container, old_slot, dest_container, req.to_slot)
            note = 'drag item ack (uid=%d to c=%d s=%d)' % (req.item_uid, dest_container, req.to_slot)
        self._save_drag_chars(src_char, dest_char)
        await self.reply(proto.DragItemAck(result=0, items=wire_items), correlation, note=note)
        if (old_container == DEPOT_CONTAINER) != (dest_container == DEPOT_CONTAINER):
            await self.session.quests.check_quest_item_objectives(char)


    def _unequip(self, char: StoredCharacter, item: dict) -> Optional[List[Item]]:
        """Move an equipped item to the first free bag cell; None when the bags are full."""
        free_cell = next(iter(free_cells(char)), None)
        if free_cell is None:
            return None
        old_slot = item['slot']
        item['container'], item['slot'] = free_cell
        return [Item(owner=UPDATE_OWNER, **item), vacated_slot(EQUIPPED, old_slot)]

    @staticmethod
    def _equip_target_slot(char: StoredCharacter, items: list, code: str, requested: int) -> Optional[int]:
        """The requested slot, else the first free (or first fitting) open slot for `code`."""
        if requested >= 0:
            return requested
        taken = {i.get('slot') for i in items if i.get('container') == EQUIPPED}
        fitting = [s for s in range(31) if fits_equip_slot(code, s) and mark_slot_unlocked(char, s)]
        candidates = [s for s in fitting if s not in taken] or fitting
        return candidates[0] if candidates else None

    @staticmethod
    def _equip(items: list, item: dict, target_slot: int) -> List[Item]:
        """Equip `item` in `target_slot`, swapping out what was there."""
        old_container, old_slot = item['container'], item['slot']
        previous = next((i for i in items if i.get('container') == EQUIPPED and i.get('slot') == target_slot), None)
        item['container'], item['slot'] = EQUIPPED, target_slot
        if previous and previous is not item:
            previous['container'], previous['slot'] = old_container, old_slot
            return [Item(owner=UPDATE_OWNER, **previous), Item(owner=UPDATE_OWNER, **item)]
        return [Item(owner=UPDATE_OWNER, **item), vacated_slot(old_container, old_slot)]

    @packet_handler(proto.EquipItemReq)
    async def handle_equip_item(self, correlation: int, req: proto.EquipItemReq) -> None:
        """Opcode 2042 (eEGS_EQUIP_ITEM_REQ) -> 2043 (eEGS_EQUIP_ITEM_ACK): equip or unequip a gear piece."""
        char = await self.require_char(correlation, proto.EquipItemAck)
        if char is None:
            return
        items = char['items']
        target_item = find_by_uid(items, req.item_uid)
        if not target_item:
            await self.reply(proto.EquipItemAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note='equip item fail (not found)')
            return
        if target_item.get('container') == EQUIPPED:
            wire_items = self._unequip(char, target_item)
            if wire_items is None:
                await self.reply(proto.EquipItemAck(result=results.INVEN_FULL), correlation,
                                 note='unequip item fail (bags full)')
                return
        else:
            code = target_item.get('code', '')
            target_slot = self._equip_target_slot(char, items, code, req.equip_slot)
            if target_slot is None or not fits_equip_slot(code, target_slot):
                await self.reply(proto.EquipItemAck(result=results.INVALID_STATE), correlation,
                                 note='equip item fail (%s does not fit slot %s)' % (code, target_slot))
                return
            if not mark_slot_unlocked(char, target_slot):
                await self.reply(proto.EquipItemAck(result=results.INVALID_STATE), correlation,
                                 note='equip item fail (rune slot %d locked)' % target_slot)
                return
            wire_items = self._equip(items, target_item, target_slot)
        self.save_char()
        await self.reply(proto.EquipItemAck(result=0, items=wire_items), correlation,
                         note='equip item ack (uid=%d slot=%d)' % (req.item_uid, target_item.get('slot', 0)))

    @packet_handler(proto.DeleteItemReq)
    async def handle_delete_item(self, correlation: int, req: proto.DeleteItemReq) -> None:
        """Opcode 2040 (eEGS_DELETE_ITEM_REQ) -> 2041 (eEGS_DELETE_ITEM_ACK): discard an item or stack portion."""
        char = await self.require_char(correlation, proto.DeleteItemAck, item_uid=req.item_uid, del_amount=0)
        if char is None:
            return
        items = char['items']
        target = find_by_uid(items, req.item_uid)
        if not target:
            await self.reply(proto.DeleteItemAck(result=1, item_uid=req.item_uid, del_amount=0),
                             correlation, note='delete item fail (not found)')
            return
        current_count = target.get('count', 1)
        del_amount = min(req.amount if req.amount > 0 else 1, current_count)
        removed = current_count <= del_amount
        cleared_slots = []
        if removed:
            items.remove(target)
            # Clear item quickslots bound directly to this item's UID (non-stackable items).
            # Stackable items are bound by ref_id with ref_uid=-1 and stay on the bar at 0.
            cleared_slots = clear_item_quickslots(char, req.item_uid)
        else:
            target['count'] = current_count - del_amount
        self.save_char()
        await self.reply(proto.DeleteItemAck(result=0, item_uid=req.item_uid, del_amount=del_amount),
                         correlation, note=f'delete item ack (uid={req.item_uid} amount={del_amount})')
        for slot_num in cleared_slots:
            await self.send_msg(
                proto.AssignQuickslotAck(result=0, slot_type=0, slot_num=slot_num, ref_id=-1, ref_uid=-1),
                note=f'clear deleted item quickslot (slot={slot_num})',
            )
        # Client 0x00557420 (2041 DeleteItemAck) only refreshes UI 0 (Inventory) and omits
        # UI 7 (Quickslot); an empty 2037 DragItemAck triggers 0x0077F570 to refresh [0, 7, 2, 0xc, 0xe].
        await self.send_msg(proto.DragItemAck(result=0, items=[]), note='refresh quickslot ui after delete')


    @packet_handler(proto.AlarmUpdateReq, raw=True)
    async def handle_alarm_update(self, correlation: int, body: bytes) -> None:
        """Opcode 2119 (eEGS_ALARM_UPDATE_REQ) -> 2120 (eEGS_ALARM_UPDATE_ACK): acknowledge alarm flags."""
        try:
            req = proto.AlarmUpdateReq.decode(body)
            ack = proto.AlarmUpdateAck(alarm_type=req.alarm_type, values=req.values)
        except (WireError, struct.error):
            ack = proto.AlarmUpdateAck()
        await self.reply(ack, correlation, note='alarm update ack')


    @packet_handler(proto.DivideItemReq)
    async def handle_divide_item(self, correlation: int, req: proto.DivideItemReq) -> None:
        """Opcode 2250 (eEGS_DIVIDE_ITEM_REQ) -> 2251 (eEGS_DIVIDE_ITEM_ACK): split a stacked item."""
        self.transport.record('divide-item-req', req, source_uid=req.source_item_uid,
                              container=req.dest_container, slot=req.dest_slot, count=req.count)
        char = await self.require_char(correlation, proto.DivideItemAck)
        if char is None:
            return
        account_chars = {int(c['id']): c for c in self.store().characters(self.account) if 'id' in c}
        src_char, source = self._locate_dragged_item(char, account_chars, req.source_item_uid)
        if source is None or source.get('container') == EQUIPPED:
            await self.reply(proto.DivideItemAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note=f'divide item fail (item {req.source_item_uid} not found)')
            return
        dest_char, dest_container = self._resolve_drag_destination(char, account_chars, req.dest_container)
        count = int(req.count)
        bag = next((b for b in dest_char.get('bags', []) if b.get('bag_id') == dest_container), None)
        occupied = any(i.get('container') == dest_container and i.get('slot') == req.dest_slot
                       for i in dest_char.get('items', []))
        capacity = int(bag['b29']) if bag is not None and 'b29' in bag else None
        if (not 0 < count < _amount(source) or req.dest_slot < 0 or occupied or dest_container == EQUIPPED
                or (bag is None and dest_container != DEPOT_CONTAINER)
                or (capacity is not None and req.dest_slot >= capacity)):
            await self.reply(proto.DivideItemAck(result=results.INVALID_STATE), correlation,
                             note=f'divide item fail (uid={req.source_item_uid} count={count} '
                                  f'to c={dest_container} s={req.dest_slot})')
            return
        _set_amount(source, _amount(source) - count)
        part = {k: v for k, v in source.items() if k not in ('uid', 'container', 'slot', 'count')}
        part.update(uid=next_item_uid(dest_char), container=dest_container, slot=req.dest_slot)
        _set_amount(part, count)
        dest_char.setdefault('items', []).append(part)
        self._save_drag_chars(src_char, dest_char)

        items = [Item(owner=self._wire_owner(source['container'], src_char), **source),
                 Item(owner=self._wire_owner(dest_container, dest_char), **part)]
        await self.reply(proto.DivideItemAck(result=0, items=items), correlation,
                         note=f'divide item ack (uid={req.source_item_uid}: {count} -> uid={part["uid"]} '
                              f'c={dest_container} s={req.dest_slot})')

    @packet_handler(proto.CharVerifyStatReq, raw=True)
    async def handle_char_verify_stat(self, correlation: int, body: bytes) -> None:
        """Opcode 2406 (eEGS_CHAR_VERIFY_STAT_REQ) -> 2407 (eEGS_CHAR_VERIFY_STAT_ACK): accept client combat stat report."""
        await self.reply(proto.CharVerifyStatAck(result=0), correlation, note='char verify stat ack')


