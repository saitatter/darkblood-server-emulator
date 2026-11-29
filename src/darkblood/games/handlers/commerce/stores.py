"""NPC store catalog, buying, selling, buyback, beauty shop, roulette and durability."""
import time
import random

from darkblood.games.network import results
from darkblood.core.hashing import jhash
from darkblood.core.serialization.jser import strip_prefix
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.commerce.service_base import CommerceServiceBase
from darkblood.games.entities.items import DEPOT_CONTAINER, EQUIPPED, Item, UPDATE_OWNER
from darkblood.games.network import messages as proto
from darkblood.player_management.characters import (
    find_by_uid,
    add_gold,
    add_reward_items,
    clear_item_quickslots,
    free_bag_slots,
    gold_of,
    spend_gold,
    slots_needed,
    next_item_uid,
)
from darkblood.games.game_data import client_dict
from darkblood.games.game_data.client_dict import item_field, item_max_durability
from typing import List, Optional, TYPE_CHECKING, Tuple

if TYPE_CHECKING:
    from darkblood.player_management.character_record import StoredCharacter

# Exact reward table from roulette.lua (DictRoulette:LoadReward).
# Tuple: (id, reward_type, value, rate, notify)
# reward_type 0 = AR share of jackpot (float), 1 = item code (str).
ROULETTE_REWARDS = (
    ('moneyreward1', 0, 0.99, 2.564102564e-8, True),
    ('moneyreward2', 0, 0.50, 1.282051282e-6, True),
    ('moneyreward3', 0, 0.25, 6.41025641e-6, True),
    ('moneyreward4', 0, 0.10, 1.282051282e-5, True),
    ('moneyreward5', 0, 0.05, 3.205128205e-4, True),
    ('moneyreward6', 0, 0.01, 0.005128205128, False),
    ('itemreward7',  1, 'IRanAEtc150R435', 0.12, False),
    ('itemreward8',  1, 'Igal1Cash6',      0.18, False),
    ('itemreward9',  1, 'Isal1Cash1',      0.21, False),
    ('itemreward10', 1, 'IRanAEtc150R436', 0.15, False),
    ('itemreward11', 1, 'IhppmppFS173',    0.153, False),
    ('itemreward12', 1, 'IhppmppFS172',    0.23153074, False),
)
_ROULETTE_JACKPOT_FLOOR = 100_000
_ROULETTE_JACKPOT_AR = 1_000_000
_ROULETTE_SPIN_COST = 100.0
# DictRoulette:LoadRoulettePoint (roulette.lua)
ROULETTE_POINT_VALUES = {
    0: 0.7,   # Monster kill
    1: 10.0,  # Dungeon clear
    2: 6.0,   # Quest completion
    3: 1.0,   # Misc / PvP / crafting
}
# DictRoulette:LoadSavingAr (SavingArType = 0)
ROULETTE_SAVING_AR_RATE = 0.2
ROULETTE_POINTS_CAP = 100.0


def add_roulette_points(char: 'StoredCharacter', point_type: int) -> float:
    """Increment char['roulette_points'] by roulette.lua SavingPointType value (capped at 100.0)."""
    gain = ROULETTE_POINT_VALUES.get(point_type, 0.0)
    cur = float(char['roulette_points'])
    new_pts = min(ROULETTE_POINTS_CAP, round(cur + gain, 2))
    char['roulette_points'] = new_pts
    return new_pts


def contribute_roulette_jackpot(ar_amount: int) -> int:
    """Add 20% of AR (DictRoulette:LoadSavingAr) to the server jackpot pool."""
    global _ROULETTE_JACKPOT_AR
    if ar_amount > 0:
        _ROULETTE_JACKPOT_AR += max(1, int(ar_amount * ROULETTE_SAVING_AR_RATE))
    return _ROULETTE_JACKPOT_AR


def store_record(item: str, stock: int = -1, price: Optional[int] = None) -> proto.StoreRecord:
    """Store record for an item id; price defaults to the item's BuyPrice.

    The stock is clamped to i16 (storelist.lua -1 = unlimited)."""
    if price is None:
        price = item_field(item, 'BuyPrice', 0)
    return proto.StoreRecord(item_hash=jhash(item), price=price & 0xFFFFFFFF,
                       stock=max(-0x8000, min(0x7FFF, stock)))


class StoreHandlers(CommerceServiceBase):
    def _shop_char(self) -> Optional['StoredCharacter']:
        return self.current_char()


    def _repurchase_list(self) -> List[proto.RepurchaseItem]:
        """Items sold by the selected character as RepurchaseItem entries (2066 vecRePur)."""
        sold = self._repurchase_items_by_character.get(self.char_id, {})
        return [proto.RepurchaseItem(item=Item(owner=0, **record), price=price, sell_time=sold_at)
                for record, price, sold_at in sold.values()]

    @packet_handler(proto.GetStoreInfoReq, raw=True)
    async def handle_get_store_info(self, correlation: int, body: bytes) -> None:
        # eEGS_GET_STORE_INFO_REQ (i32, u32 npc id; observed when talking to a
        # shop NPC) -> eEGS_GET_STORE_INFO_ACK 2066: empty store.
        req = proto.GetStoreInfoReq.try_decode(body)
        npc_id = req.npc_id if req is not None else 0
        npc, items = client_dict.items_for_npc(npc_id)
        ack = proto.StoreInfoAck(npc_id=npc_id, records=[store_record(i, c) for i, c in items],
                           repurchase=self._repurchase_list())
        await self.reply(ack, correlation, note='store info ack (%s, %d items)' % (npc or '%08x' % npc_id, len(items)))


    @staticmethod
    def _store_item(store_id: int, item_hash: int) -> Tuple[Optional[str], int]:
        """(item code, stock) of a hashed item id: the NPC's own list first, then any store."""
        _, npc_items = client_dict.items_for_npc(store_id & 0xFFFFFFFF)
        lists = [npc_items, *client_dict.store_items().values()]
        for items in lists:
            for code, stock in items:
                if jhash(code) == item_hash:
                    return code, stock
        return None, -1

    @packet_handler(proto.BuyItemReq)
    async def handle_buy_item(self, correlation: int, req: proto.BuyItemReq) -> None:
        # eEGS_BUY_ITEM_REQ (0x0078F720) -> 2068 eEGS_BUY_ITEM_ACK (0x0077E2F0).
        self.transport.record('buy-item-req', req, store_id=req.store_id, item_id=req.item_id, count=req.count)
        char = await self.require_char(correlation, proto.BuyItemAck)
        if char is None:
            return
        req_hash = req.item_id & 0xFFFFFFFF
        item_code, item_stock = self._store_item(req.store_id, req_hash)
        if not item_code:
            await self.reply(proto.BuyItemAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note=f'buy item fail (unknown item {req_hash:#010x})')
            return
        count = max(1, req.count)
        free = free_bag_slots(char)
        if free is not None and slots_needed([(item_code, count)], char) > free:
            await self.reply(proto.BuyItemAck(result=results.INVEN_FULL), correlation, note='buy item fail (inventory full)')
            return
        unit_price = client_dict.item_field(item_code, 'BuyPrice', 0)
        cost = unit_price * count
        if not spend_gold(char, cost):
            await self.reply(proto.BuyItemAck(result=results.NOT_ENOUGH_AR), correlation,
                             note='buy item fail (insufficient gold)')
            return
        if cost > 0:
            contribute_roulette_jackpot(cost)
        new_items = add_reward_items(char, [(item_code, count)])
        self.save_char()
        ack = proto.BuyItemAck(
            result=0,
            store_record=store_record(item_code, stock=item_stock, price=unit_price).encode(),
            npc_id=req.store_id & 0xFFFFFFFF,
            gold=gold_of(char),
            items=[Item(owner=UPDATE_OWNER, **i) for i in new_items],
            item_id=jhash(item_code),
            item_num=count,
            pvp_point=char['pvp_points'],
            league_point=char['league_points'],
        )
        await self.reply(ack, correlation, note=f'buy item ack (code={item_code} count={count} gold={gold_of(char)})')


    @staticmethod
    def _take_sold(char: 'StoredCharacter', target: dict, del_cnt: int) -> Tuple[Item, List[int]]:
        """Remove `del_cnt` of the sold stack: (bag cell update, quickslots cleared)."""
        curr = target.get('count', 1)
        if curr > del_cnt:
            target['count'] = curr - del_cnt
            return Item(owner=UPDATE_OWNER, **target), []
        char['items'].remove(target)
        # 0x008354D0 overwrites bag->slots[slot]; an empty cell (code='', uid=-1)
        # clears the slot so the sold item disappears from the bag immediately.
        empty = Item(code='', uid=-1, owner=UPDATE_OWNER, container=target.get('container', 3),
                     slot=target.get('slot', 0), count=0)
        return empty, clear_item_quickslots(char, target['uid'])

    async def _clear_sold_quickslots(self, cleared_slots: List[int]) -> None:
        for slot in cleared_slots:
            await self.send_msg(proto.AssignQuickslotAck(slot_type=0, slot_num=slot, ref_id=-1, ref_uid=-1),
                                note=f'clear sold item quickslot (slot={slot})')
        if cleared_slots:
            await self.send_msg(proto.DragItemAck(), note='refresh quickslot ui after sale')

    @packet_handler(proto.SellItemReq)
    async def handle_sell_item(self, correlation: int, req: proto.SellItemReq) -> None:
        # eEGS_SELL_ITEM_REQ (0x00780000.c:10700) -> 2070 eEGS_SELL_ITEM_ACK (0x0077E8E0).
        self.transport.record('sell-item-req', req, npc_id=req.npc_id, item_uid=req.item_uid, count=req.count)
        char = await self.require_char(correlation, proto.SellItemAck)
        if char is None:
            return
        target = find_by_uid(char['items'], req.item_uid)
        if not target:
            await self.reply(proto.SellItemAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note='sell item fail (not found)')
            return
        del_cnt = min(max(1, req.count), target.get('count', 1))
        whole_stack = target.get('count', 1) <= del_cnt
        sold_record = dict(target, count=del_cnt)
        updated_item, cleared_slots = self._take_sold(char, target, del_cnt)
        earned = item_field(target.get('code', ''), 'SellPrice', 0) * del_cnt
        char['gold'] = char_gold = gold_of(char) + earned
        self.save_char()

        # The repurchase list keeps the sold stack; a partial sale needs its own uid.
        sold_record['uid'] = sold_record['uid'] if whole_stack else next_item_uid(char)
        sold_at = int(time.time())
        self._repurchase_items_by_character.setdefault(char['id'], {})[sold_record['uid']] = (sold_record, earned, sold_at)
        # On_eEGS_SELL_ITEM_ACK (0x0077E8E0 -> 0x0059F370) looks up repurchase_item's
        # item_id via 0x009E5440 and dereferences it unconditionally (0x0059F3B8).
        ack = proto.SellItemAck(result=0, items=[updated_item], gold=char_gold,
                                repurchase_item=Item(owner=0, **sold_record), repurchase_price=earned,
                                sell_time=sold_at)
        await self.reply(ack, correlation, note=f'sell item ack (uid={req.item_uid} code={target.get("code")} '
                                                f'del={del_cnt} price={earned} gold={char_gold})')
        await self._clear_sold_quickslots(cleared_slots)


    @packet_handler(proto.RepurchaseItemReq)
    async def handle_repurchase_item(self, correlation: int, req: proto.RepurchaseItemReq) -> None:
        # eEGS_REPURCHASE_ITEM_REQ (0x0078F8A0) -> 2072 eEGS_REPURCHASE_ITEM_ACK (0x0077EC30 -> 0x0059F7F0).
        self.transport.record('repurchase-item-req', req, item_uid=req.item_uid)
        char = await self.require_char(correlation, proto.RepurchaseItemAck)
        if char is None:
            return
        repurchase_map = self._repurchase_items_by_character.get(char['id'], {})
        entry = repurchase_map.get(req.item_uid)
        if not entry:
            await self.reply(proto.RepurchaseItemAck(result=results.INVEN_ITEM_NOT_FOUND), correlation, note=f'repurchase fail (unknown {req.item_uid})')
            return
        sold_record, price, _sold_at = entry
        char_gold = gold_of(char)
        if char_gold < price:
            await self.reply(proto.RepurchaseItemAck(result=results.NOT_ENOUGH_AR), correlation,
                             note=f'repurchase fail (need {price} AR, have {char_gold})')
            return
        rewards = [(sold_record['code'], sold_record.get('count', 1))]
        if free_bag_slots(char) == 0 and slots_needed(rewards, char):
            await self.reply(proto.RepurchaseItemAck(result=results.INVEN_FULL), correlation,
                             note='repurchase fail (inventory full)')
            return

        added = add_reward_items(char, rewards)
        if not added:
            await self.reply(proto.RepurchaseItemAck(result=results.INVEN_FULL), correlation,
                             note='repurchase fail (placement failed)')
            return
        attributes = {key: sold_record[key] for key in ('durability', 'upgrade', 'quality') if key in sold_record}
        for item in added:
            item.update(attributes)
        repurchase_map.pop(req.item_uid, None)
        char_gold -= price
        char['gold'] = char_gold
        self.save_char()

        wire_items = [Item(owner=UPDATE_OWNER, **r) for r in added]
        await self.reply(
            proto.RepurchaseItemAck(result=0, item_uid=req.item_uid, items=wire_items, gold=char_gold),
            correlation,
            note=f'repurchase item ack (item={req.item_uid} price={price} gold={char_gold})',
        )


    @packet_handler(proto.BagChangeSellEnableReq, raw=True)
    async def handle_bag_change_sell_enable(self, correlation: int, body: bytes) -> None:
        # eEGS_BAG_CHANGE_SELL_ENABLE_REQ.
        req = proto.BagChangeSellEnableReq.try_decode(strip_prefix(body))
        if req is None:
            await self.reply(proto.BagChangeSellEnableAck(result=results.INVALID_STATE), correlation,
                             note='bag sell enable refused (incomplete request)')
            return

        bag_id, enabled = req.bag_id, req.enabled
        char = self._shop_char()
        if char is None:
            result = results.NO_EXIST_CHAR
        elif not any(bag['bag_id'] == bag_id for bag in char['bags']):
            result = results.INVEN_ITEM_NOT_FOUND
        else:
            char.setdefault('bag_sell_enabled', {})[str(bag_id)] = enabled
            self.save_char()
            result = results.OK
        await self.reply(proto.BagChangeSellEnableAck(result=result, bag_uid=bag_id, enabled=enabled),
                         correlation, note=f'bag sell enable ({bag_id}, {enabled}, result={result})')


    @packet_handler(2390)
    async def handle_roulette_manager_info(self, correlation: int, body: bytes) -> None:
        # eEGS_ROULETTE_MANAGER_INFO_REQ -> eEGS_ROULETTE_MANAGER_INFO_ACK (2391), handler 0x0062CBC0.
        # Also sync current roulette_points via 2389 now that Page_RoulettePoint (0x0E) is loaded
        # (sending 2389 during 2006/2007 character select crashes at 0x00B01946 with NULL widget).
        ack = proto.RouletteManagerInfoAck(manager_id=1, active=True, jackpot_ar=_ROULETTE_JACKPOT_AR)
        await self.reply(ack, correlation, note=f'roulette manager info ack (jackpot={_ROULETTE_JACKPOT_AR})')
        char = self.current_char()
        if char is not None:
            pts = float(char['roulette_points'])
            await self.send_msg(proto.RoulettePointInsertNot(roulette_points=pts),
                                note=f'roulette point not (pts={pts:.1f})')


    @packet_handler(proto.DurabilityChangeReq)
    async def handle_durability_change(self, correlation: int, req: proto.DurabilityChangeReq) -> None:
        # eEGS_DURABILITY_CHANGE_REQ (0x00792AC0) -> 2144 eEGS_DURABILITY_CHANGE_ACK (0x00774AE0).
        self.transport.record('durability-change-req', req, count=len(req.durabilities))
        char = self.current_char()
        broken_uids = []
        changed = False
        if char is not None and req.durabilities:
            items_by_uid = {int(it.get('uid', -1)): it for it in char['items']}
            for item_uid, new_dur in req.durabilities.items():
                item = items_by_uid.get(int(item_uid))
                if item is None:
                    continue
                max_dur = item_max_durability(item.get('code', ''))
                clamped = max(0.0, float(new_dur))
                if max_dur is not None:
                    clamped = min(clamped, float(max_dur))
                item['durability'] = clamped
                changed = True
                if clamped <= 0.0:
                    broken_uids.append(int(item_uid))
            if changed:
                self.save_char()
        ack = proto.DurabilityChangeAck(result=0, changed_item_uids=broken_uids)
        await self.reply(ack, correlation, note=f'durability change ack (updated={len(req.durabilities)}, broken={len(broken_uids)})')


    @packet_handler(proto.BeautyShopCareReq)
    async def handle_beauty_shop_care(self, correlation: int, req: proto.BeautyShopCareReq) -> None:
        # eEGS_BEAUTYSHOP_CARE_REQ (0x0079B730) -> 2417 eEGS_BEAUTYSHOP_CARE_ACK (0x0079B3A0).
        char = self.current_char()
        cur_ar = gold_of(char)
        if char is not None:
            char['beauty_style_slots'] = list(req.info.style_slots)
            self.save_char()
        await self.reply(proto.BeautyShopCareAck(result=0, info=req.info, cur_ar=cur_ar, items=[]),
                         correlation, note='beauty shop care ack')


    @packet_handler(proto.SellItemAllReq)
    async def handle_sell_item_all(self, correlation: int, req: proto.SellItemAllReq) -> None:
        # eEGS_SELL_ITEM_ALL_REQ (0x007A4BB0) -> 2591 eEGS_SELL_ITEM_ALL_ACK (0x007845B0).
        char = await self.require_char(correlation, proto.SellItemAllAck)
        if char is None:
            return

        enabled = char['bag_sell_enabled']
        selected_bags = {
            bag['bag_id'] for bag in char['bags']
            if bag['bag_id'] not in (EQUIPPED, DEPOT_CONTAINER) and enabled.get(str(bag['bag_id']))
        }
        items = char['items']
        repurchase = []
        updates = []
        deleted = []
        earned = 0
        sold_at = int(time.time())
        for item in list(items):
            if item.get('container') not in selected_bags:
                continue
            price = item_field(item['code'], 'SellPrice', 0) * item.get('count', 1)
            if price <= 0:
                continue
            items.remove(item)
            uid = item['uid']
            self._repurchase_items_by_character.setdefault(char['id'], {})[uid] = (dict(item), price, sold_at)
            repurchase.append(proto.RepurchaseItem(item=Item(owner=0, **item), price=price, sell_time=sold_at))
            updates.append(Item(owner=UPDATE_OWNER, code='', uid=-1, count=0,
                                container=item['container'], slot=item['slot']))
            deleted.append(uid)
            earned += price

        cur_ar = gold_of(char)
        if deleted:
            cur_ar = add_gold(char, earned)
            sold_uids = set(deleted)
            quickslots = char['quickslots']
            for key, entry in list(quickslots.items()):
                if entry.get('type') == 0 and entry.get('ref_uid') in sold_uids:
                    del quickslots[key]
            self.save_char()
        await self.reply(proto.SellItemAllAck(result=0, items=updates, cur_ar=cur_ar,
                                       repurchase=repurchase, deleted_item_uids=deleted),
                         correlation, note=f'sell item all ack (sold={len(deleted)}, ar={cur_ar})')


    @packet_handler(proto.RouletteRollDiceReq, raw=True)
    async def handle_roulette_roll_dice(self, correlation: int, body: bytes) -> None:
        # eEGS_ROULETTE_ROLL_DICE_REQ -> 2387 eEGS_ROULETTE_ROLL_DICE_ACK (0x0062C850).
        global _ROULETTE_JACKPOT_AR

        char = self.current_char()
        weights = [entry[3] for entry in ROULETTE_REWARDS]
        entry_id, reward_type, value, _, notify = random.choices(ROULETTE_REWARDS, weights=weights, k=1)[0]
        reward_hash = jhash(entry_id)

        reward_rate = 0.0
        reward_ar = 0
        reward_items = []
        reward_count = 0
        wire_items = []

        if reward_type == 0:
            reward_rate = float(value)
            reward_ar = max(1, int(_ROULETTE_JACKPOT_AR * reward_rate))
            _ROULETTE_JACKPOT_AR = max(_ROULETTE_JACKPOT_FLOOR, _ROULETTE_JACKPOT_AR - reward_ar)
            if char is not None:
                add_gold(char, reward_ar)
        else:
            item_code = str(value)
            reward_items = [item_code]
            reward_count = 1
            if char is not None:
                new_items = add_reward_items(char, [(item_code, 1)])
                wire_items = [Item(owner=UPDATE_OWNER, **i) for i in new_items]

        cur_ar = gold_of(char)
        pts = float((char or {}).get('roulette_points', _ROULETTE_SPIN_COST))
        if pts >= _ROULETTE_SPIN_COST:
            pts = max(0.0, pts - _ROULETTE_SPIN_COST)
        if char is not None:
            char['roulette_points'] = pts
            self.save_char()

        await self.reply(
            proto.RouletteRollDiceAck(
                result=0,
                reward_id=reward_hash,
                reward_type=reward_type,
                reward_rate=reward_rate,
                jackpot_ar=_ROULETTE_JACKPOT_AR,
                reward_count=reward_count,
                reward_ar=reward_ar,
                reward_items=reward_items,
                notify=notify,
                cur_ar=cur_ar,
            ),
            correlation,
            note=f'roulette roll dice ack ({entry_id}, ar={reward_ar}, items={reward_items})',
        )
        if wire_items:
            await self.send_msg(proto.DragItemAck(result=0, items=wire_items), note=f'roulette item grant ({reward_items[0]})')
        await self.send_msg(proto.RoulettePointInsertNot(roulette_points=pts), note=f'roulette point not (pts={pts:.1f})')


    @packet_handler(proto.RouletteNoticeReq)
    async def handle_roulette_notice(self, correlation: int, req: proto.RouletteNoticeReq) -> None:
        # eEGS_ROULETTE_NOTICE_REQ -> 2389 eEGS_ROULETTE_POINT_INSERT_NOT (0x0063C390).
        char = self.current_char()
        pts = float((char or {}).get('roulette_points', _ROULETTE_SPIN_COST))
        await self.send_msg(proto.RoulettePointInsertNot(roulette_points=pts), note=f'roulette point not (pts={pts:.1f})')


    @packet_handler(proto.StorageShareReq)
    async def handle_storage_share(self, correlation: int, req: proto.StorageShareReq) -> None:
        # eEGS_STORAGE_SHARE_REQ -> 2531 eEGS_STORAGE_SHARE_ACK (0x0064EFB0).
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        await self.reply(proto.StorageShareAck(result=results.INVALID_STATE, items=[]), correlation,
                         note=f'storage share ack (item={req.item_uid})')

