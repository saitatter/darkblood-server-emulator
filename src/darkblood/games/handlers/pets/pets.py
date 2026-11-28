"""Pet lifecycle and monster taming domain handlers."""
import random
import struct
import time

from darkblood.games.network import results
from darkblood.core.hashing import jhash
from darkblood.core.serialization.jser import event
from darkblood.games.dispatcher import packet_handler
from darkblood.games.entities.items import DEPOT_CONTAINER, EQUIPPED, Item, UPDATE_OWNER
from darkblood.games.handlers.pets.mounts import build_ridings_map, mount_item_info
from darkblood.games.network.messages.pets import (
    PetCashFoodEquipAck,
    PetCashFoodEquipReq,
    PetCashFoodUnequipAck,
    PetChangeExpNot,
    PetConsumeSatietyNot,
    PetCreateAck,
    PetCreateReq,
    PetDeleteAck,
    PetDeleteReq,
    PetEatCashAck,
    PetEatCashReq,
    PetEatNormalAck,
    PetEatNormalReq,
    PetEvolutionAck,
    PetEvolutionReq,
    PetExtendDepotAck,
    PetExtendDepotReq,
    PetInfo,
    PetLevelUpNot,
    PetLoadAck,
    PetLoadReq,
    PetNickChangeAck,
    PetNickChangeReq,
    PetReleaseSummonAck,
    PetReleaseSummonReq,
    PetReplaceAck,
    PetReplaceReq,
    PetSaveAck,
    PetSaveReq,
    PetSummonAck,
    PetSummonReq,
    PetSwitchStorageAck,
    PetSwitchStorageReq,
    RidingChangeListNot,
    TameingMonsterDeleteReq,
    TameingMonsterInsertReq,
    TamingMonsterDeleteAck,
    TamingMonsterInsertAck,
)
from darkblood.games.network.messages import (
    TamedMonster,
)
from darkblood.player_management.characters import gold_of
from darkblood.games.game_data import client_dict
from darkblood.games.game_data.client_dict import char_level_stat


PET_DUNGEON_ENERGY_INTERVAL = 30.0


def pet_satiety_config() -> dict:
    """DictPet:LoadPetSatiety: Max 150, Burst 140, BurstCash 110 (client_dict.pet_energy)."""
    return client_dict.pet_energy()['satiety']


def pet_max_energy() -> int:
    return int(pet_satiety_config()['Max'])


def pet_in_premium_burst(pet: dict) -> bool:
    """Premium Burst Mode: special feed eaten (bCashFood) and energy >= BurstCash.

    Feed tooltips (ItemTip_Ptfc1S65 / Ptfc1Cash94): in Burst Mode the Premium
    Effect raises pet skill cool-down speed by 50% and pet EXP by 100%.
    """
    return bool(pet.get('is_cash_food')) and         int(pet.get('satiety', 0)) >= int(pet_satiety_config()['BurstCash'])


def take_one_feed(char: dict, food: dict) -> Item:
    """Remove one feed from its stack; the 2481/2483 item update (zero-count tombstone when used up).

    Clears the auto-feed selection (2492) when the selected stack is used up.
    """
    count = int(food.get('count', 1)) - 1
    if count <= 0:
        char.get('items', []).remove(food)
        if char.get('pet_cash_food_uid') == food.get('uid'):
            char.pop('pet_cash_food_uid', None)
        return Item(owner=UPDATE_OWNER, uid=0, code='', container=food.get('container', 1),
                    slot=food.get('slot', 0), count=0)
    food['count'] = count
    return Item(owner=UPDATE_OWNER, **food)


def auto_feed_item(char: dict):
    """The special feed stack selected for auto-feeding (2492), or None.

    The client keeps only its uid (player +0x31D, 0x007A0A20); the stack stays in
    the bag. A uid whose item is gone or is not a special feed is dropped.
    A stack in the depot is temporarily unavailable.
    """
    uid = char.get('pet_cash_food_uid') if char else None
    if uid is None:
        return None
    food = next((i for i in char.get('items', []) if i.get('uid') == uid), None)
    feed = client_dict.pet_energy()['feeds'].get(food.get('code', '')) if food else None
    if feed is None or feed['kind'] != 'special':
        char.pop('pet_cash_food_uid', None)
        return None
    return None if food.get('container') == DEPOT_CONTAINER else food


async def auto_feed_pet(session, char: dict, pet: dict) -> bool:
    """Eat one selected special feed when energy is below BurstCash (ItemTip_Ptfc1S65:
    "Auto Feeds when Energy is less than 110").

    Sent as an unsolicited 2483: its handler 0x007815F0 applies the item vector and
    the satiety/bCashFood pair without a pending request.
    """
    if int(pet.get('satiety', 0)) >= int(pet_satiety_config()['BurstCash']):
        return False
    food = auto_feed_item(char)
    if food is None:
        return False
    energy = int(client_dict.pet_energy()['feeds'][food['code']]['energy'])
    before = int(pet.get('satiety', 0))
    pet['satiety'] = min(pet_max_energy(), before + energy)
    pet['is_cash_food'] = True
    update = take_one_feed(char, food)
    await session.transport.send_event(
        event(2483, PetEatCashAck(result=0, items=[update], satiety=pet['satiety'], is_cash_food=True).encode()),
        note=f'pet auto feed ({food.get("code")} {before} -> {pet["satiety"]})',
    )
    return True


async def consume_pet_energy(session, char: dict, amount: int = 1) -> bool:
    """Consume Energy (satiety) from the summoned pet and send 2479 PetConsumeSatietyNot.

    Client handler 0x0079F980 stores sConsumeSatiety as the remaining value and
    auto-unsummons the pet when it reaches 0. Returns True if the pet record changed.
    """
    if not char or amount <= 0:
        return False
    pet_uid = char.get('summoned_pet')
    if not pet_uid:
        return False
    pet = next((p for p in (char.get('pets') or []) if p.get('uid') == pet_uid), None)
    if pet is None:
        return False
    cur = max(0, int(pet.get('satiety', 0)))
    new_satiety = max(0, cur - int(amount))
    pet['satiety'] = new_satiety
    if new_satiety <= 0:
        char['summoned_pet'] = None
        if hasattr(session, 'pets'):
            session.pets.pet_energy_last_tick = None
    await session.transport.send_event(
        event(2479, PetConsumeSatietyNot(pet_uid=int(pet_uid), consume_satiety=new_satiety).encode()),
        note=f'pet consume satiety not (pet={pet_uid} satiety={new_satiety})',
    )
    if new_satiety > 0:
        await auto_feed_pet(session, char, pet)
    return True


async def grant_pet_exp(session, char: dict, exp_amount: int) -> bool:
    """Grant EXP to the character's currently summoned pet and send 5324 / 5323 notifications.

    Uses the UPExp curve of DictPet:LoadPetStat up to its last level (80).
    Every kill grants pet EXP. UI_QA_178 ("level difference is below 20 level between
    you and the pet") is not applied: read literally it stops a new pet on a high-level
    character from ever levelling, and the original server rule is not recovered (owner
    decision, 2026-11-28). Premium Burst Mode (special feed and energy >= BurstCash) doubles it.
    Returns True if the pet record was updated.
    """
    if not char or exp_amount <= 0:
        return False
    pet_uid = char.get('summoned_pet')
    if not pet_uid:
        return False
    pet = next((p for p in (char.get('pets') or []) if p.get('uid') == pet_uid), None)
    if pet is None:
        return False

    max_level = client_dict.pet_max_level()
    level = max(1, int(pet.get('level', 1)))
    if level >= max_level:
        return False

    gain = max(1, int(exp_amount))
    if pet_in_premium_burst(pet):
        gain *= 2
    cur_exp = max(0, int(pet.get('exp', 0))) + gain
    leveled_up = False
    exp_table = client_dict.pet_level_exp()
    while level < max_level:
        up_exp = max(1, int(exp_table.get(level) or char_level_stat(0, level)['upexp']))
        if cur_exp >= up_exp:
            cur_exp -= up_exp
            level += 1
            leveled_up = True
        else:
            break
    if level >= max_level:
        cur_exp = 0

    pet['level'] = level
    pet['exp'] = cur_exp
    char_uid = int(char.get('id', 0))

    if leveled_up:
        # 5323 eERC_PET_LEVEL_UP_NOT (0x007754E0 -> 0x00A48B80 -> 0x00952300): 21 raw bytes <qqBi
        payload = struct.pack('<qqBi', char_uid, int(pet_uid), level & 0xFF, cur_exp)
        await session.transport.send_event(
            event(5323, PetLevelUpNot(level_up_info=payload).encode()),
            note=f'pet level up not (pet={pet_uid} lv={level} exp={cur_exp})',
        )
    else:
        # 5324 eERC_PET_CHANGE_EXP_NOT (0x0079EFA0 -> 0x009522A0): gain_2 > 0 required
        await session.transport.send_event(
            event(5324, PetChangeExpNot(pet_uid=int(pet_uid), change_exp=cur_exp, gain_2=gain).encode()),
            note=f'pet change exp not (pet={pet_uid} +{gain} exp={cur_exp})',
        )
    return True


class PetCoreHandlersMixin:
    """Monster taming and pet hatching, summoning, feeding, evolution and storage."""

    # --- Monster Taming (2348, 2350) ---

    @packet_handler(TameingMonsterInsertReq)
    async def handle_taming_monster_insert(self, correlation, body):
        # eEGS_TAMEING_MONSTER_INSERT_REQ (0x00799BA0) -> 2349 eEGS_TAMEING_MONSTER_INSERT_ACK (0x00771A00)
        req = TameingMonsterInsertReq.decode(body)
        char = self.current_char()
        if not char:
            await self.reply(TamingMonsterInsertAck(result=results.NO_EXIST_CHAR), correlation, note='tame monster insert fail (no char)')
            return
        tamed = char.setdefault('tamed_monsters', [])
        slot = req.slot
        tamed.append({'monster_id': req.monster_id, 'slot': slot})
        self.save_char()
        await self.reply(TamingMonsterInsertAck(result=0, tamed=_tamed_list(tamed)), correlation,
                         note=f'tame monster insert ack (monster={req.monster_id}, slot={slot})')

    @packet_handler(TameingMonsterDeleteReq)
    async def handle_taming_monster_delete(self, correlation, body):
        # eEGS_TAMEING_MONSTER_DELETE_REQ (0x00799D30) -> 2351 eEGS_TAMEING_MONSTER_DELETE_ACK (0x00771BB0)
        req = TameingMonsterDeleteReq.decode(body)
        char = self.current_char()
        if not char:
            await self.reply(TamingMonsterDeleteAck(result=results.NO_EXIST_CHAR), correlation, note='tame monster delete fail (no char)')
            return
        tamed = char.setdefault('tamed_monsters', [])
        for m in list(tamed):
            if m.get('slot') == req.slot and (not req.monster_id or m.get('monster_id') == req.monster_id):
                tamed.remove(m)
                break
        self.save_char()
        await self.reply(TamingMonsterDeleteAck(result=0, tamed=_tamed_list(tamed), monster_id=req.monster_id & 0xFFFFFFFF),
                         correlation,
                         note=f'tame monster delete ack (slot={req.slot})')

    # --- Pets Lifecycle (2464..2511) ---

    @packet_handler(PetCreateReq)
    async def handle_pet_create(self, correlation, body):
        # eEGS_PET_CREATE_REQ (0x0079E090) -> 2465 eEGS_PET_CREATE_ACK (0x0079E620)
        req = PetCreateReq.decode(body)
        char = self.current_char()
        if not char:
            await self.reply(PetCreateAck(result=results.NO_EXIST_CHAR), correlation, note='pet create fail (no char)')
            return
        items = char.get('items', [])
        egg = next((i for i in items if i.get('uid') == req.pet_uid), None)
        egg_code = egg.get('code', '') if egg is not None else ''
        if (not egg_code.startswith('Pegg') or egg.get('count', 1) <= 0
                or egg.get('container') in (DEPOT_CONTAINER, EQUIPPED)):
            await self.reply(PetCreateAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note='pet create refused (no carried egg)')
            return

        remaining = egg.get('count', 1) - 1
        if remaining:
            egg['count'] = remaining
            egg_update = Item(owner=UPDATE_OWNER, **egg)
        else:
            items.remove(egg)
            egg_update = Item(owner=UPDATE_OWNER, uid=0, code='', count=0,
                              container=egg['container'], slot=egg['slot'])

        pets = char.setdefault('pets', [])
        existing_uids = {int(pet['uid']) for pet in pets}
        new_uid = req.pet_uid
        if not new_uid or new_uid in existing_uids:
            new_uid = max(existing_uids, default=0) + 1
        occupied_slots = {pet.get('slot', -1) for pet in pets}
        slot = next(index for index in range(-1, len(pets) + 1) if index not in occupied_slots)
        pet_code = 'PetCall001'
        new_pet = {
            'uid': new_uid,
            'code': pet_code,
            'name': 'Pet',
            'level': 1,
            'exp': 0,
            'satiety': 100,
            'slot': slot,
        }
        pets.append(new_pet)
        self.save_char()
        await self.reply(
            PetCreateAck(
                result=0,
                items=[egg_update],
                item_id=jhash(egg_code),
                pet=PetInfo(
                    pet_uid=new_uid,
                    pet_id=jhash(pet_code),
                    level=new_pet['level'],
                    exp=new_pet['exp'],
                    satiety=new_pet['satiety'],
                    name=new_pet['name'],
                    is_cash_food=False,
                    slot=new_pet['slot'],
                ),
            ),
            correlation,
            note=f'pet create ack (uid={new_uid} egg={egg_code} pet={pet_code})',
        )

    @packet_handler(PetDeleteReq)
    async def handle_pet_delete(self, correlation, body):
        # eEGS_PET_DELETE_REQ (0x0079E260) -> 2467 eEGS_PET_DELETE_ACK (0x0079EA50)
        req = PetDeleteReq.decode(body)
        char = self.current_char()
        if not char:
            await self.reply(PetDeleteAck(result=results.NO_EXIST_CHAR), correlation, note='pet delete fail (no char)')
            return
        pets = char.setdefault('pets', [])
        target = next((p for p in pets if p.get('uid') == req.pet_uid), None)
        if target:
            pets.remove(target)
        if char.get('summoned_pet') == req.pet_uid:
            char['summoned_pet'] = None
        self.save_char()
        await self.reply(PetDeleteAck(result=0, pet_uid=req.pet_uid), correlation,
                         note=f'pet delete ack (uid={req.pet_uid})')

    async def tick_dungeon_energy(self, char: dict, now: float = None) -> bool:
        """Consume 1 Energy every 30 seconds while a pet is summoned in a dungeon."""
        if not char or not char.get('summoned_pet'):
            self.pet_energy_last_tick = None
            return False
        now = time.time() if now is None else float(now)
        if self.pet_energy_last_tick is None:
            self.pet_energy_last_tick = now
            return False
        changed = False
        while now - self.pet_energy_last_tick >= PET_DUNGEON_ENERGY_INTERVAL:
            self.pet_energy_last_tick += PET_DUNGEON_ENERGY_INTERVAL
            if await consume_pet_energy(self.session, char, 1):
                changed = True
            if not char.get('summoned_pet'):
                self.pet_energy_last_tick = None
                break
        return changed

    @packet_handler(PetSummonReq)
    async def handle_pet_summon(self, correlation, body):
        # eEGS_PET_SUMMON_REQ (0x0079E3C0) -> 2469 eEGS_PET_SUMMON_ACK (0x0079ECF0)
        # 0x0079ECF0 reads u16 sNurturePoint (satiety) and writes it via 0x009524F0.
        # In a dungeon, summoning consumes 1 Energy immediately and 1 more every 30s.
        PetSummonReq.decode(body)
        char = self.current_char()
        if not char:
            await self.reply(PetSummonAck(result=results.NO_EXIST_CHAR), correlation, note='pet summon fail (no char)')
            return
        pets = char.get('pets', [])
        active = next((p for p in pets if p.get('slot', -1) == -1), pets[0] if pets else None)
        satiety = int(active.get('satiety', 100)) if active else 100
        if active is not None and satiety <= 0:
            await self.reply(PetSummonAck(result=results.INVALID_STATE), correlation,
                             note='pet summon fail (no energy)')
            return
        in_dungeon = getattr(self.session.dungeon, 'in_dungeon', False)
        if active is not None and in_dungeon:
            satiety = max(0, satiety - 1)
            active['satiety'] = satiety
            self.pet_energy_last_tick = time.time() if satiety > 0 else None
        elif active is not None:
            active['satiety'] = satiety
        char['summoned_pet'] = active['uid'] if (active and satiety > 0) else (0 if not active else None)
        self.save_char()
        await self.reply(PetSummonAck(result=0, satiety=satiety), correlation,
                         note=f'pet summon ack (satiety={satiety})')

    @packet_handler(PetReleaseSummonReq)
    async def handle_pet_release_summon(self, correlation, body):
        # eEGS_PET_RELEASE_SUMMON_REQ (0x0079E510) -> 2471 eEGS_PET_RELEASE_SUMMON_ACK (0x0079EEE0)
        char = self.current_char()
        self.pet_energy_last_tick = None
        if char:
            char['summoned_pet'] = None
            self.save_char()
        await self.reply(PetReleaseSummonAck(result=0), correlation, note='pet release summon ack')

    @packet_handler(PetSaveReq)
    async def handle_pet_save(self, correlation, body):
        # eEGS_PET_SAVE_REQ -> 2474 eEGS_PET_SAVE_ACK (0x007758B0)
        req = PetSaveReq.decode(body)
        await self.reply(PetSaveAck(result=0, slot_index=req.slot_index), correlation,
                         note='pet save ack')

    @packet_handler(PetLoadReq)
    async def handle_pet_load(self, correlation, body):
        # eEGS_PET_LOAD_REQ (0x0079F320) -> 2476 eEGS_PET_LOAD_ACK (0x0079F560)
        req = PetLoadReq.decode(body)
        char = self.current_char()
        if char and req.pet_uid:
            char['summoned_pet'] = req.pet_uid
            self.save_char()
        await self.reply(PetLoadAck(result=0, pet_uid=req.pet_uid), correlation,
                         note=f'pet load ack (uid={req.pet_uid})')

    @packet_handler(PetReplaceReq)
    async def handle_pet_replace(self, correlation, body):
        # eEGS_PET_REPLACE_REQ -> 2478 eEGS_PET_REPLACE_ACK (0x0079F770)
        req = PetReplaceReq.decode(body)
        char = self.current_char()
        if char and req.pet_uid:
            char['summoned_pet'] = req.pet_uid
            self.save_char()
        await self.reply(PetReplaceAck(result=0, pet_uid=req.pet_uid), correlation,
                         note=f'pet replace ack (uid={req.pet_uid})')

    @staticmethod
    def _pet_for_feeding(char):
        pets = char.get('pets', [])
        summoned = next((p for p in pets if p.get('uid') == char.get('summoned_pet')), None)
        if summoned is not None:
            return summoned
        return next((p for p in pets if p.get('slot', -1) == -1), None)

    async def _feed_pet(self, correlation, item_uid, special, ack_cls):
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
        items = char.get('items', []) if char else []
        food = next((i for i in items if i.get('uid') == item_uid), None)
        feed = client_dict.pet_energy()['feeds'].get(food.get('code', '')) if food else None
        if pet is None:
            await self.reply(ack_cls(result=results.INVALID_STATE), correlation, note=f'pet eat {kind} refused (no pet)')
            return
        if feed is None or feed['kind'] != kind:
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
        update = take_one_feed(char, food)
        self.save_char()
        await self.reply(ack_cls(result=0, items=[update], satiety=pet['satiety'], **{
            'is_cash_food' if special else 'cash_food': bool(special)}), correlation,
            note=f'pet eat {kind} ack ({food.get("code")} {current} -> {pet["satiety"]}/{max_energy})')

    @packet_handler(PetEatNormalReq)
    async def handle_pet_eat_normal(self, correlation, body):
        # eEGS_PET_EAT_NORMAL_REQ (0x0079FBA0) -> 2481 eEGS_PET_EAT_NORMAL_ACK (0x00781260)
        req = PetEatNormalReq.decode(body)
        await self._feed_pet(correlation, req.item_uid, False, PetEatNormalAck)

    @packet_handler(PetEvolutionReq)
    async def handle_pet_evolution(self, correlation, body):
        """2484 (0x0079FE00, no fields) -> 2485 (0x0079FEF0): evolve the nurture pet.

        The client unsummons the pet (2470) before asking. The new form is one of the
        DictPet:LoadPet forms whose DemandPet is the pet's form, picked at random
        (the egg branches into six kinds, adults into two; the request names none, so
        the choice is the server's: random is inferred). Requires the form's DemandLv
        and DemandAr; the pet keeps its level and EXP. 0x0079FEF0 writes nCurAr to the
        player (+0x70) and gives the pet nNewPetID and vecSkill (0x00955FB0), so a
        wrong ID leaves the pet without a definition.
        """
        char = self.current_char()
        pet = self._pet_for_feeding(char) if char else None
        if pet is None:
            await self.reply(PetEvolutionAck(result=results.INVALID_STATE), correlation,
                             note='pet evolution refused (no pet)')
            return
        code = str(pet.get('code') or 'PetCall001')
        forms = client_dict.pet_forms()
        candidates = [form_id for form_id, form in forms.items() if form['demand_pet'] == code]
        if not candidates:
            await self.reply(PetEvolutionAck(result=results.INVALID_STATE), correlation,
                             note=f'pet evolution refused ({code} has no next form)')
            return
        new_code = random.choice(candidates)
        form = forms[new_code]
        level = int(pet.get('level', 1))
        gold = gold_of(char)
        if level < form['demand_lv']:
            await self.reply(PetEvolutionAck(result=results.LEVEL_NOT_MET), correlation,
                             note=f'pet evolution refused (pet lv {level} < {form["demand_lv"]})')
            return
        if gold < form['demand_ar']:
            await self.reply(PetEvolutionAck(result=results.NOT_ENOUGH_AR), correlation,
                             note=f'pet evolution refused (need {form["demand_ar"]} AR, have {gold})')
            return
        char['gold'] = gold - form['demand_ar']
        pet['code'] = new_code
        pet['skills'] = list(form['skills'])
        self.save_char()
        await self.reply(
            PetEvolutionAck(result=0, old_pet_uid=int(pet['uid']), new_pet_id=jhash(new_code) & 0xFFFFFFFF,
                            skills=list(form['skills']), cur_ar=char['gold']),
            correlation,
            note=f'pet evolution ack ({code} -> {new_code}, -{form["demand_ar"]} AR, skills={form["skills"]})',
        )

    @packet_handler(PetNickChangeReq)
    async def handle_pet_nick_change(self, correlation, body):
        # eEGS_PET_NICK_CHANGE_REQ (0x007A16DA) -> 2511 eEGS_PET_NICK_CHANGE_AKC (0x00781CD0)
        req = PetNickChangeReq.decode(body)
        char = self.current_char()
        if char:
            pets = char.setdefault('pets', [])
            target = next((p for p in pets if p.get('uid') == req.pet_uid), None)
            if target:
                target['name'] = req.new_name
            self.save_char()
        await self.reply(PetNickChangeAck(result=0, pet_uid=req.pet_uid, new_name=req.new_name), correlation,
                         note=f'pet nick change ack (uid={req.pet_uid}, name={req.new_name})')

    @packet_handler(2482)
    async def handle_pet_eat_cash(self, correlation, body):
        # eEGS_PET_EAT_CASH_REQ (0x0079FCC0) -> 2483 eEGS_PET_EAT_CASH_ACK (0x007815F0)
        req = PetEatCashReq.decode(body)
        await self._feed_pet(correlation, req.item_uid, True, PetEatCashAck)

    @packet_handler(2492)
    async def handle_pet_cash_food_equip(self, correlation, body):
        # eEGS_PET_CASH_FOOD_EQUIP_REQ (0x007A07C0) -> 2493 eEGS_PET_CASH_FOOD_EQUIP_ACK (0x007A0A20)
        # Selects a special feed stack for auto-feeding; the stack stays in the bag.
        req = PetCashFoodEquipReq.decode(body)
        char = self.current_char()
        food = next((i for i in char.get('items', []) if i.get('uid') == req.cash_food_item_uid), None) \
            if char else None
        feed = client_dict.pet_energy()['feeds'].get(food.get('code', '')) if food else None
        if feed is None or feed['kind'] != 'special':
            await self.reply(PetCashFoodEquipAck(result=results.INVEN_ITEM_NOT_FOUND,
                                                 cash_food_item_uid=req.cash_food_item_uid),
                             correlation, note=f'pet cash food equip refused (uid={req.cash_food_item_uid})')
            return
        char['pet_cash_food_uid'] = req.cash_food_item_uid
        self.save_char()
        await self.reply(PetCashFoodEquipAck(result=0, cash_food_item_uid=req.cash_food_item_uid),
                         correlation, note=f'pet cash food equip ack (uid={req.cash_food_item_uid})')
        pet = self._pet_for_feeding(char)
        if pet is not None and char.get('summoned_pet') == pet.get('uid'):
            if await auto_feed_pet(self.session, char, pet):
                self.save_char()

    async def restore_cash_food(self):
        """Re-send the auto-feed selection after a town load (5124).

        The client clears player +0x31D on login and no login packet carries it;
        only 2493 (0x007A0A20) sets it, after finding the uid in the bag.
        """
        char = self.current_char()
        food = auto_feed_item(char) if char else None
        if food is None:
            return
        await self.send_msg(PetCashFoodEquipAck(result=0, cash_food_item_uid=int(food['uid'])),
                            note=f'restore pet cash food (uid={food["uid"]})')

    @packet_handler(2494)
    async def handle_pet_cash_food_unequip(self, correlation, body):
        # eEGS_PET_CASH_FOOD_UNEQUIP_REQ (0x007A0930) -> 2495 eEGS_PET_CASH_FOOD_UNEQUIP_ACK (0x007A0C30)
        char = self.current_char()
        if char is not None:
            char.pop('pet_cash_food_uid', None)
            self.save_char()
        await self.reply(PetCashFoodUnequipAck(result=0), correlation, note='pet cash food unequip ack')

    @packet_handler(2498)
    async def handle_pet_extend_depot(self, correlation, body):
        # eEGS_PET_EXTEND_DEPOT_REQ (0x007A1030) -> 2499 eEGS_PET_EXTEND_DEPOT_ACK (0x00781990)
        req = PetExtendDepotReq.decode(body)
        extend_time = 30 * 86400
        wire_items = []
        char = self.current_char()
        if char is not None:
            pet_extend = list(char.get('pet_depot_extend', [0, 0, 0, 0]))
            slot = max(0, int(req.depot_slot_index))
            while len(pet_extend) <= slot:
                pet_extend.append(0)
            now = int(time.time())
            deadlines = char.setdefault('pet_depot_extend_expires', {})
            key = str(slot)
            previous_deadline = int(deadlines.get(key, now + int(pet_extend[slot])))
            deadlines[key] = max(now, previous_deadline) + extend_time
            pet_extend[slot] = deadlines[key] - now
            char['pet_depot_extend'] = pet_extend
            items = char.get('items', [])
            used = next((i for i in items if i.get('uid') == req.item_uid), None)
            if used is not None:
                rem = int(used.get('count', 1)) - 1
                if rem <= 0:
                    items.remove(used)
                    wire_items.append(Item(
                        owner=UPDATE_OWNER,
                        uid=0,
                        code='',
                        container=used.get('container', 3),
                        slot=used.get('slot', 0),
                        count=0,
                    ))
                else:
                    used['count'] = rem
                    wire_items.append(Item(owner=UPDATE_OWNER, **used))
            self.save_char()
        await self.reply(
            PetExtendDepotAck(result=0, depot_slot_index=req.depot_slot_index,
                              extend_time=extend_time, items=wire_items),
            correlation, note=f'pet extend depot ack (slot={req.depot_slot_index}, time={extend_time})',
        )

    @packet_handler(2500)
    async def handle_pet_switch_storage(self, correlation, body):
        # eEGS_PET_SWITCH_STORAGE_REQ (0x007A0D00) -> 2501 eEGS_PET_SWITCH_STORAGE_ACK (0x007A0E30)
        req = PetSwitchStorageReq.decode(body)
        char = self.current_char()
        source_slot, target_slot = req.move_slot_index, req.target_slot_index
        if char and min(source_slot, target_slot) >= 0 and source_slot != target_slot:
            pets_by_slot = {pet.get('slot', -1): pet for pet in char.get('pets', [])}
            source = pets_by_slot.get(source_slot)
            target = pets_by_slot.get(target_slot)
            if source is not None:
                source['slot'] = target_slot
            if target is not None:
                target['slot'] = source_slot
            if source is not None or target is not None:
                self.save_char()

        await self.reply(
            PetSwitchStorageAck(result=0, move_slot_index=req.move_slot_index,
                                target_slot_index=req.target_slot_index),
            correlation, note=f'pet switch storage ack ({req.move_slot_index}->{req.target_slot_index})',
        )

    # Helper for item use integration
    async def apply_pet_or_mount_item(self, char, code):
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
                RidingChangeListNot(ridings=ridings_map),
                note=f'riding change list not ({ride_code}, +{valid_hours}h, count={len(ridings_map)})',
            )


def _tamed_list(tamed):
    """vecTameingList for 2349/2351 from the stored tamed monsters."""
    return [TamedMonster(int(m.get('monster_id', 0)), int(m.get('slot', 0))) for m in tamed]
