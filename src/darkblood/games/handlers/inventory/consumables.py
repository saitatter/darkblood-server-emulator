"""Item use: consumables, cash boxes, dyes, Life Water, seals, decomposition and point/skill items."""
from typing import TYPE_CHECKING, Any, cast, Dict, Iterable, List, Optional, Tuple
import random
import struct
import time
from darkblood.core.hashing import jhash
from darkblood.core.serialization.jser import event
from darkblood.games import loot
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.base import BaseDomainService
from darkblood.games.entities.items import Item, UPDATE_OWNER, take_from_stack, vacated_slot
from darkblood.games.handlers.pets.cards import free_monster_card_slots
from darkblood.games.network import results
from darkblood.games.network import messages as proto
from darkblood.player_management.characters import (
    find_by_uid,
    add_reward_items,
    free_bag_slots,
    gold_of,
    slots_needed,
)
from darkblood.games.game_data import client_dict
from darkblood.games.progression import clear_dungeon_penalty, life_water_cost, add_ap, rune_slate_notices
from darkblood.games.entities.character import mark_base_count

if TYPE_CHECKING:
    from darkblood.player_management.character_record import StoredCharacter

# Dual Skill Activation Order items (Type=54 in item_cash.lua / item_disposable.lua): ItemID -> AdjValue (days).
DUAL_SKILL_ITEM_DAYS = {
    'IDSk1Cash269': 30,
    'IDSk20S159': 10,
    'IDSk20R434': 30,
}

# Spirit stones (Type=55, DictItem:LoadSpiritStone in item_disposable.lua). Using one
# sets the character's main attribute: the client waits for 2582 (handler 0x007A42F0
# stores nMainSpiritStoneItemID at +0x134 and prints UI_3139 "The main attribute has
# been set as %s attribute."); 2039 alone only prints GAME_216 "[%s] used.".
SPIRIT_STONE_ITEMS = frozenset({
    'ISPR30R161', 'ISPR30R162', 'ISPR30R163',  # Cold, Chaos, Blaze
    'ISPR30R173', 'ISPR30R174', 'ISPR30R175',  # Cold, Chaos, Blaze (event)
})


def _signed_i32(value: int) -> int:
    return value - 0x100000000 if value >= 0x80000000 else value


def _dye_block(dye: proto.DyeInfo) -> List[int]:
    """2210 DyeInfo (part, effect, colour) -> stored DyeBlock order [part, colour, effect]."""
    return [dye.part, dye.color & 0xFFFFFFFF, dye.effect & 0xFFFFFFFF]


class ConsumableHandlersMixin(BaseDomainService):
    async def _apply_special_consumable(self, char: 'StoredCharacter', item_str_code: str, item_code: int, use_count: int) -> None:
        """Apply side effects of special consumable items (Book of AP, Dual Skill, Agreement of Rune, Pets/Mounts)."""
        if item_str_code == 'Ispaa0001':
            add_ap(char, max(1, use_count))
            self.save_char()
            await self.send_msg(
                proto.InsertApNot(current_ap=char['sp'], total_ap=char['total_ap']),
                note='book of ap used (+%d AP -> sp=%d total=%d)' % (max(1, use_count), char['sp'], char['total_ap']),
            )
        elif item_str_code in DUAL_SKILL_ITEM_DAYS:
            add_days = DUAL_SKILL_ITEM_DAYS[item_str_code] * max(1, int(use_count))
            now = int(time.time())
            base_expire = max(now, int(char['dual_skill_expire']))
            new_expire = base_expire + add_days * 86400
            char['dual_skill_expire'] = new_expire
            remain_sec = new_expire - now
            cur_idx = int(char['dual_skill_index'])
            self.save_char()
            await self.send_msg(
                proto.DualSkillActiveNot(
                    extend_time=remain_sec,
                    add_day=add_days,
                    cur_dual_skill_index=cur_idx,
                    item_id=item_code,
                ),
                note=f'dual skill active not (+{add_days}d, remain={remain_sec}s, idx={cur_idx})',
            )
        elif item_str_code in SPIRIT_STONE_ITEMS:
            char['main_spirit_item'] = item_str_code
            self.save_char()
            await self.send_msg(
                proto.ChangeMainSpiritNot(main_spirit_stone_item_id=_signed_i32(item_code)),
                note=f'change main spirit not ({item_str_code})',
            )
        elif item_str_code == 'IAMk1R190':
            char['mark_active'] = True
            base_cnt = max(int(char['mark_base_cnt']), mark_base_count(char['level']), 3)
            bonus_cnt = min(3, int(char['mark_bonus_cnt']) + max(1, int(use_count)))
            char['mark_base_cnt'] = base_cnt
            char['mark_bonus_cnt'] = bonus_cnt
            self.save_char()
            for notice in rune_slate_notices(char, base_cnt):
                await self.send_msg(notice, note=f'rune slate {notice.OPCODE} (IAMk1R190 base={base_cnt}, bonus={bonus_cnt})')
        await self.session.pets.apply_pet_or_mount_item(char, item_str_code)
        await self.session.life.use_fishing_proficiency_item(char, item_str_code, use_count)
        await self.session.life.use_fishing_permit_item(char, item_str_code, use_count)

    def _store_booster_cards(
        self, account_book: dict, contents: Iterable[Tuple[str, int]]
    ) -> Tuple[proto.MonsterCardChangeListNot, List[str]]:
        cards = account_book.setdefault('monster_cards', [])
        album = account_book.setdefault('monster_card_album', [])
        next_uid = max((int(c.get('uid', 0)) for c in cards), default=0) + 1
        new_cards = []
        new_album_codes = []
        for item_code, qty in contents:
            card_code = item_code[1:] if item_code.startswith('MCard') else item_code
            if card_code not in album:
                album.append(card_code)
                new_album_codes.append(card_code)
            for _ in range(max(1, int(qty))):
                uid = next_uid
                next_uid += 1
                cards.append({'uid': uid, 'code': card_code, 'level': 1, 'owner_uid': 0})
                new_cards.append(proto.MonsterCardInfo(card_uid=uid, card_id=jhash(card_code), level=1, owner_uid=0))
        self.store().save_account_data(self.account)
        return proto.MonsterCardChangeListNot(new_cards=new_cards, from_random_card=True), new_album_codes

    async def _grant_opened_box_contents(self, char: 'StoredCharacter', box_code: str, contents: list, box_kind: str) -> None:
        stored = add_reward_items(char, contents)
        self.save_char()
        wire_items = [Item(owner=UPDATE_OWNER, **i) for i in stored]
        await self.send_msg(
            proto.DragItemAck(result=0, items=wire_items),
            note='cash box opened (%s -> %s)' % (box_code, ', '.join(i['code'] for i in stored)),
        )
        if box_kind == 'random_box':
            reward_code, reward_count = contents[0]
            reward_hash = jhash(reward_code)
            if reward_hash >= 0x80000000:
                reward_hash -= 0x100000000
            await self.send_msg(
                proto.RandomboxResultItemNot(item_code=reward_hash, count=reward_count, is_jackpot=True),
                note='random box result (%s x%d)' % (reward_code, reward_count),
            )

    def _use_refusal(self, char: 'StoredCharacter', code: str, use_count: int) -> Optional[Tuple[int, str]]:
        """(result, note) refusing a use before any box is rolled, or None."""
        if self.session.life.fishing_proficiency_item_at_cap(char, code):
            return results.INVALID_STATE, 'fishing proficiency item refused (already at cap)'
        if code == 'IAMk1R190' and int(char['mark_bonus_cnt']) >= 3:
            return results.INVALID_STATE, 'rune agreement refused (all bonus slots unlocked)'
        if use_count <= 0:
            return results.INVALID_STATE, 'use item refused (no units selected)'
        return None

    @staticmethod
    def _box_refusal(char: 'StoredCharacter', used_item: dict, remaining: int, code: str, contents: list,
                     box_kind: str, card_book: Optional[dict]) -> Optional[Tuple[int, str]]:
        """(result, note) refusing to open a box whose contents cannot be delivered, or None."""
        if box_kind == 'monster_card' and not contents:
            return results.INVALID_STATE, 'monster card booster refused (no card reward)'
        if box_kind == 'random_box' and not contents:
            # Keep the box rather than consuming it for nothing.
            return results.INVALID_STATE, f'random box refused ({code}: no item in its table)'
        if contents and box_kind != 'monster_card':
            inventory: Any = char
            if remaining <= 0:  # the box's own cell frees up
                inventory = dict(char, items=[item for item in char['items'] if item is not used_item])
            free = free_bag_slots(inventory)
            needed = slots_needed(contents, inventory)
            if free is not None and needed > free:
                return results.INVEN_FULL, 'use item fail (bag full: need %d, free %d)' % (needed, free)
        if card_book is not None:
            card_count = sum(max(1, int(qty)) for _, qty in contents)
            if card_count > free_monster_card_slots(card_book):
                return results.INVEN_FULL, 'monster card booster refused (account book full)'
        return None

    async def _announce_card_booster(self, card_reward: Tuple[Any, list], code: str) -> None:
        change, new_album_codes = card_reward
        await self.send_msg(change, note=f'monster card booster opened ({code})')
        for card_code in new_album_codes:
            await self.send_msg(proto.MonsterCardInsertAlbumNot(album_card_id=jhash(card_code)),
                                note=f'monster card album insert ({card_code})')

    @packet_handler(proto.UseItemReq)
    async def handle_use_item(self, correlation: int, req: proto.UseItemReq) -> None:
        """Opcode 2038 (eEGS_USE_ITEM_REQ) -> 2039 (eEGS_USE_ITEM_ACK): consume an item, open cash boxes or pet/mount items."""
        char = await self.require_char(correlation, proto.UseItemAck)
        if char is None:
            return
        used_item = find_by_uid(char['items'], req.item_uid)
        if not used_item:
            await self.reply(proto.UseItemAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note='use item fail (not found)')
            return
        code = used_item.get('code', '')
        available = used_item.get('count', 1)
        use_count = min(available, req.use_count)
        refusal = self._use_refusal(char, code, use_count)
        contents: List[Tuple[str, int]] = []
        box_kind, card_book = '', None
        if refusal is None:
            contents, box_kind = self._cash_box_contents(code, use_count, char)
            card_book = self.store().account_data(self.account) if box_kind == 'monster_card' else None
            refusal = self._box_refusal(char, used_item, available - use_count, code, contents, box_kind, card_book)
        if refusal is not None:
            result, note = refusal
            await self.reply(proto.UseItemAck(result=result), correlation, note=note)
            return
        item_code = jhash(code)
        # At zero the cell is cleared with a zero-count record (as for 2211 dye).
        updated = [take_from_stack(char['items'], used_item, use_count)]
        self.save_char()
        # Reserve the shared slots before a network write can yield to another character.
        card_reward = self._store_booster_cards(card_book, contents) if card_book is not None else None

        await self.reply(proto.UseItemAck(result=0, items=updated, item_id=item_code, use_count=use_count),
                         correlation, note='use item ack (uid=%d code=%08x)' % (req.item_uid, item_code))
        await self._apply_special_consumable(char, code, item_code, use_count)
        if card_reward is not None:
            await self._announce_card_booster(card_reward, code)
        elif contents:
            await self._grant_opened_box_contents(char, code, contents, box_kind)

    @packet_handler(proto.UseDyeingItemReq, raw=True)
    async def handle_use_dyeing_item(self, correlation: int, body: bytes) -> None:
        """Opcode 2210 (eEGS_USE_DYEING_ITEM_REQ) -> 2211 (eEGS_USE_DYEING_ITEM_ACK): apply hair/skin/item dye and consume it."""
        try:
            req = proto.UseDyeingItemReq.decode(body)
        except struct.error:
            await self.reply(proto.UseDyeingItemAck(result=results.INVALID_STATE), correlation,
                             note='use dyeing item fail (bad request)')
            return
        char = self.current_char()
        items = char['items'] if char else []
        dye_item = find_by_uid(items, req.dye_uid)
        if dye_item is None:
            await self.reply(proto.UseDyeingItemAck(result=results.INVEN_ITEM_NOT_FOUND, dye=proto.DyeBlock(*_dye_block(req.dye))), correlation,
                             note='use dyeing item fail (uid %d not found)' % req.dye_uid)
            return
        update = take_from_stack(items, dye_item)
        dye_info = client_dict.dye_items().get(dye_item.get('code', ''), {})
        removal = dye_info.get('pattern') == client_dict.DYE_REMOVAL_PATTERN
        slot = {'hair': 'hair_dye', 'skin': 'skin_dye'}.get(dye_info.get('kind', ''))
        items_update = [update]
        if slot and req.target_uid == -1 and char is not None:
            cast(Dict[str, Any], char)[slot] = None if removal else _dye_block(req.dye)
        elif req.target_uid != -1 and removal:
            # Dye Removal (ColorPattern 4) clears the selected part only: the coloring page
            # sends its part index (0x00516590 -> 0x00505E30, page +0x22C), the same index
            # it reads the item's +0x0C block by (Lua_OnBtn_StartDyeing 0x0051B830, default case).
            target = find_by_uid(items, req.target_uid)
            if target is not None:
                dyes = target.setdefault('dyes', {})
                dyes.pop(str(req.dye.part), None)
                items_update.append(Item(owner=UPDATE_OWNER, **target))
        elif req.target_uid != -1:
            # Item dye: 0x00515B40 copies the dye onto the character only for hair (2) and
            # skin (3); an item takes its colour from the record in the 2211 item vector,
            # so the target goes back with the dye in its +0x0C block. part 0/1 is read as
            # the Dyeing_out/Dyeing_in position (inferred: a weapon dye sent part 1).
            target = find_by_uid(items, req.target_uid)
            if target is not None and req.dye.part < 2:
                dyes = target.setdefault('dyes', {})
                dyes[str(req.dye.part)] = _dye_block(req.dye)
                items_update.append(Item(owner=UPDATE_OWNER, **target))
        self.save_char()
        await self.reply(proto.UseDyeingItemAck(result=0, dye=proto.DyeBlock(*_dye_block(req.dye)), items=items_update), correlation,
                         note='use dyeing item ack (%s target=%d color=%08x)' % (
                             dye_item.get('code'), req.target_uid, req.dye.color))

    def _cash_box_contents(self, code: str, use_count: int = 1, char: Optional['StoredCharacter'] = None) -> Tuple[List[Tuple[str, int]], str]:
        info = client_dict.cash_items().get(code)
        if not info or not info['adj']:
            return [], ''
        adj = info['adj']
        if adj.startswith('PACKAGE'):
            return list(client_dict.cash_packages().get(adj, [])), 'package'
        states, groups = client_dict.random_boxes()
        grades = states.get(adj)
        if not grades:
            # Equipment boxes (BaseClass/ItemType states) have no item groups: the
            # item is generated from item_equip*.lua (loot.roll_random_box_equipment).
            criteria = client_dict.random_box_criteria().get(adj)
            if criteria is None:
                return [], ''
            reward = loot.roll_random_box_equipment(criteria, int((char or {}).get('char_class', 0)))
            return ([reward] if reward else []), 'random_box'
        weights = [p for p, _ in grades]
        # Type 58 items are sent to the card collection through 2603.
        kind = 'monster_card' if info.get('type') == 58 else 'random_box'
        rewards = []
        for _ in range(use_count if kind == 'monster_card' else 1):
            _, names = random.choices(grades, weights=weights)[0]
            pool = [entry for name in names for entry in groups.get(name, [])]
            if not pool:
                return [], kind
            rewards.append(random.choice(pool))
        return rewards, kind

    @packet_handler(proto.BuyLifeWaterReq)
    async def handle_buy_life_water(self, correlation: int, req: proto.BuyLifeWaterReq) -> None:
        """Opcode 2086 (eEGS_BUY_LIFE_WATER_REQ) -> 2087 (eEGS_BUY_LIFE_WATER_ACK): cure dungeon penalty for AR."""
        self.transport.record('buy-life-water-req', req, flag=req.flag)
        char = await self.require_char(correlation, proto.BuyLifeWaterAck, flag=req.flag, remain_currency=0)
        if char is None:
            return
        penalty_type = 1 if req.flag else 0
        gold = gold_of(char)
        cost = life_water_cost(char, penalty_type=penalty_type)
        if cost > gold:
            await self.reply(proto.BuyLifeWaterAck(result=results.NOT_ENOUGH_AR, flag=req.flag, remain_currency=gold),
                             correlation, note=f'buy life water refused (need {cost} AR, have {gold})')
            return
        gold -= cost
        char['gold'] = gold
        clear_not = clear_dungeon_penalty(char, penalty_type=penalty_type)
        self.save_char()
        await self.reply(proto.BuyLifeWaterAck(result=0, flag=req.flag, remain_currency=gold),
                         correlation, note=f'buy life water ack (flag={req.flag}, -{cost} AR)')
        if cost > 0:
            await self.transport.send_event(
                event(2085, clear_not.encode()),
                note=f'clear dungeon penalty (type={penalty_type})',
            )

    @packet_handler(proto.SealItemReq)
    async def handle_seal_item(self, correlation: int, req: proto.SealItemReq) -> None:
        """Opcode 2147 (eEGS_SEAL_ITEM_REQ) -> 2148 (eEGS_SEAL_ITEM_ACK): seal a tradable equipment piece."""
        char = self.current_char()
        items = char['items'] if char else []
        target = find_by_uid(items, req.item_uid)
        if not target:
            await self.reply(proto.SealItemAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note=f'seal item fail (uid={req.item_uid} not found)')
            return
        await self.reply(proto.SealItemAck(result=0, items=[Item(owner=UPDATE_OWNER, **target)]), correlation,
                         note=f'seal item ack (uid={req.item_uid})')

    @packet_handler(proto.UseSelectedSkillChangeItemReq)
    async def handle_use_selected_skill_change_item(self, correlation: int, req: proto.UseSelectedSkillChangeItemReq) -> None:
        """Opcode 2428 (eEGS_USE_SELECTED_SKILL_CHANGE_ITEM_REQ) -> 2429: reset/change a selected skill via item."""
        char = self.current_char()
        sp = char['sp'] if char else 0
        await self.reply(
            proto.UseSelectedSkillChangeItemAck(result=0, margin_ap=sp, learned_skills={}, items=[], quickslots=[]),
            correlation, note=f'use selected skill change item ack (item={req.item_uid})')

    @packet_handler(proto.ItemDecomposeReq)
    async def handle_item_decompose(self, correlation: int, req: proto.ItemDecomposeReq) -> None:
        """Opcode 2545 (eEGS_ITEM_DECOMPOSE_REQ) -> 2546 (eEGS_ITEM_DECOMPOSE_ACK): dismantle an item."""
        char = self.current_char()
        items = char['items'] if char else []
        target = find_by_uid(items, req.item_uid)
        if not target:
            await self.reply(proto.ItemDecomposeAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note=f'item decompose fail (uid={req.item_uid} not found)')
            return
        items.remove(target)
        self.save_char()
        vacated = vacated_slot(target['container'], target['slot'])
        await self.reply(proto.ItemDecomposeAck(result=0, items=[vacated]), correlation,
                         note=f'item decompose ack (uid={req.item_uid})')

    @packet_handler(proto.UseItemLeaguePointAddReq)
    async def handle_use_league_point_item(self, correlation: int, req: proto.UseItemLeaguePointAddReq) -> None:
        """Opcode 2573 (eEGS_USE_ITEM_LEAGUE_POINT_ADD_REQ) -> 2574: consume an item that awards league points."""
        char = self.current_char()
        items = char['items'] if char else []
        target = find_by_uid(items, req.item_uid)
        if not target:
            await self.reply(proto.UseItemLeaguePointAddAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note=f'use league point item fail (uid={req.item_uid} not found)')
            return
        update = take_from_stack(items, target)
        assert char is not None  # no character -> no items -> refused above
        char['league_points'] = char['league_points'] + 100
        self.save_char()
        await self.reply(
            proto.UseItemLeaguePointAddAck(result=0, items=[update], league_point=char['league_points']),
            correlation, note=f'use league point item ack (uid={req.item_uid} pts={char["league_points"]})')

    @packet_handler(proto.UseArenaSpItemReq)
    async def handle_use_arena_sp_item(self, correlation: int, req: proto.UseArenaSpItemReq) -> None:
        """Opcode 2709 (eEGS_USE_ARENA_SP_ITEM_REQ) -> 2710 (eEGS_USE_ARENA_SP_ITEM_ACK): consume an arena SP item."""
        self.transport.record('use-arena-sp-item-req', req, item_uid=req.item_uid)
        # Not implemented: refused (JERI_INVALID_STATE) rather than acknowledged as a
        # success that changes nothing (the client would show a result it never got).
        await self.reply(proto.UseArenaSpItemAck(result=results.INVALID_STATE, consumed_items=[], arena_sp=100), correlation,
                         note=f'use arena sp item ack (item={req.item_uid})')
