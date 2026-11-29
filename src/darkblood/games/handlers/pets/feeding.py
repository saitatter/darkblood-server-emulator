"""Pet feeding: normal and cash food, the equipped auto-feed food, and pet/mount item use."""
from typing import Any, Callable, Dict, Optional
import time

from darkblood.games.network import results
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.pets.service_base import PetServiceBase
from darkblood.games.handlers.pets.mounts import build_ridings_map, mount_item_info
from darkblood.games.network import messages as proto
from darkblood.player_management.characters import find_by_uid
from darkblood.games.game_data import client_dict
from darkblood.games.handlers.pets.pets import auto_feed_item, auto_feed_pet, pet_max_energy, take_one_feed
from darkblood.player_management.character_record import StoredCharacter
from darkblood.core.serialization.wire import WireMessage


class PetFeedingHandlersMixin(PetServiceBase):
    @staticmethod
    def _pet_for_feeding(char: StoredCharacter) -> Optional[Dict[str, Any]]:
        pets = char['pets']
        summoned = find_by_uid(pets, char.get('summoned_pet'))
        if summoned is not None:
            return summoned
        return next((p for p in pets if p.get('slot', -1) == -1), None)

    async def _feed_pet(self, correlation: int, item_uid: int, special: bool, ack_cls: Callable[..., WireMessage]) -> None:
        """Eat one pet feed: add its AdjValue energy up to Max and consume the item.

        Normal feed (Type 41, 2480) clears bCashFood and special feed (Type 42,
        2482) sets it; the flag selects the Burst threshold (140 / 110) and the
        buff. Clearing it on normal feed follows the feed tooltips; the original
        server rule is not recovered. Refused, keeping the item, when the pet is
        already at Max energy.
        """
        kind = 'special' if special else 'normal'
        char = self.current_char()
        pet = self._pet_for_feeding(char) if char else None
        items = char['items'] if char else []
        food = find_by_uid(items, item_uid)
        feed = client_dict.pet_energy()['feeds'].get(food.get('code', '')) if food else None
        if pet is None:
            await self.reply(ack_cls(result=results.INVALID_STATE), correlation, note=f'pet eat {kind} refused (no pet)')
            return
        if food is None or feed is None or feed['kind'] != kind:
            await self.reply(ack_cls(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note=f'pet eat {kind} refused (item uid={item_uid} is not a {kind} feed)')
            return
        max_energy = pet_max_energy()
        current = max(0, int(pet.get('satiety', 0)))
        if current >= max_energy:
            await self.reply(ack_cls(result=results.INVALID_STATE), correlation,
                             note=f'pet eat {kind} refused (energy {current}/{max_energy})')
            return
        pet['satiety'] = min(max_energy, current + int(feed['energy']))
        pet['is_cash_food'] = bool(special)
        assert char is not None  # no character -> no food -> refused above
        update = take_one_feed(char, food)
        self.save_char()
        await self.reply(ack_cls(result=0, items=[update], satiety=pet['satiety'], **{
            'is_cash_food' if special else 'cash_food': bool(special)}), correlation,
            note=f'pet eat {kind} ack ({food.get("code")} {current} -> {pet["satiety"]}/{max_energy})')

    @packet_handler(proto.PetEatNormalReq)
    async def handle_pet_eat_normal(self, correlation: int, req: proto.PetEatNormalReq) -> None:
        # eEGS_PET_EAT_NORMAL_REQ (0x0079FBA0) -> 2481 eEGS_PET_EAT_NORMAL_ACK (0x00781260)
        await self._feed_pet(correlation, req.item_uid, False, proto.PetEatNormalAck)

    @packet_handler(proto.PetEatCashReq)
    async def handle_pet_eat_cash(self, correlation: int, req: proto.PetEatCashReq) -> None:
        # eEGS_PET_EAT_CASH_REQ (0x0079FCC0) -> 2483 eEGS_PET_EAT_CASH_ACK (0x007815F0)
        await self._feed_pet(correlation, req.item_uid, True, proto.PetEatCashAck)

    @packet_handler(proto.PetCashFoodEquipReq)
    async def handle_pet_cash_food_equip(self, correlation: int, req: proto.PetCashFoodEquipReq) -> None:
        # eEGS_PET_CASH_FOOD_EQUIP_REQ (0x007A07C0) -> 2493 eEGS_PET_CASH_FOOD_EQUIP_ACK (0x007A0A20)
        # Selects a special feed stack for auto-feeding; the stack stays in the bag.
        char = self.current_char()
        food = find_by_uid(char['items'], req.cash_food_item_uid) \
            if char else None
        feed = client_dict.pet_energy()['feeds'].get(food.get('code', '')) if food else None
        if feed is None or feed['kind'] != 'special':
            await self.reply(proto.PetCashFoodEquipAck(result=results.INVEN_ITEM_NOT_FOUND,
                                                 cash_food_item_uid=req.cash_food_item_uid),
                             correlation, note=f'pet cash food equip refused (uid={req.cash_food_item_uid})')
            return
        assert char is not None  # no character -> no food -> refused above
        char['pet_cash_food_uid'] = req.cash_food_item_uid
        self.save_char()
        await self.reply(proto.PetCashFoodEquipAck(result=0, cash_food_item_uid=req.cash_food_item_uid),
                         correlation, note=f'pet cash food equip ack (uid={req.cash_food_item_uid})')
        pet = self._pet_for_feeding(char)
        if pet is not None and char.get('summoned_pet') == pet.get('uid'):
            if await auto_feed_pet(self.session, char, pet):
                self.save_char()

    async def restore_cash_food(self) -> None:
        """Re-send the auto-feed selection after a town load (5124).

        The client clears player +0x31D on login and no login packet carries it;
        only 2493 (0x007A0A20) sets it, after finding the uid in the bag.
        """
        char = self.current_char()
        food = auto_feed_item(char) if char else None
        if food is None:
            return
        await self.send_msg(proto.PetCashFoodEquipAck(result=0, cash_food_item_uid=int(food['uid'])),
                            note=f'restore pet cash food (uid={food["uid"]})')

    @packet_handler(proto.PetCashFoodUnequipReq)
    async def handle_pet_cash_food_unequip(self, correlation: int, req: proto.PetCashFoodUnequipReq) -> None:
        # eEGS_PET_CASH_FOOD_UNEQUIP_REQ (0x007A0930) -> 2495 eEGS_PET_CASH_FOOD_UNEQUIP_ACK (0x007A0C30)
        char = self.current_char()
        if char is not None:
            char.pop('pet_cash_food_uid', None)
            self.save_char()
        await self.reply(proto.PetCashFoodUnequipAck(result=0), correlation, note='pet cash food unequip ack')

    async def apply_pet_or_mount_item(self, char: StoredCharacter, code: str) -> None:
        """When an inventory item for a pet or mount (Type=38 / ridecall*) is consumed."""
        if not char or not code:
            return
        if code.startswith('PetCall'):
            pets = char.setdefault('pets', [])
            new_uid = max((int(pet.get('uid', 0)) for pet in pets), default=0) + 1
            occupied_slots = {pet.get('slot', -1) for pet in pets}
            free_slot = next(slot for slot in range(len(pets) + 1) if slot not in occupied_slots)
            pets.append({
                'uid': new_uid,
                'code': code,
                'name': 'Pet',
                'level': 1,
                'satiety': 100,
                'slot': free_slot,
            })
            self.save_char()
            return
        minfo = mount_item_info(code)
        if minfo is not None:
            ride_code, valid_hours = minfo
            now = int(time.time())
            ridings = char.setdefault('ridings', {})
            existing = ridings.get(ride_code, {})
            base_expire = max(now, int(existing.get('expire_ts', 0)))
            ridings[ride_code] = {
                'expire_ts': base_expire + max(1, valid_hours) * 3600,
                'dye_colors': existing.get('dye_colors', []),
            }
            self.save_char()
            ridings_map = build_ridings_map(char)
            await self.send_msg(
                proto.RidingChangeListNot(ridings=ridings_map),
                note=f'riding change list not ({ride_code}, +{valid_hours}h, count={len(ridings_map)})',
            )
