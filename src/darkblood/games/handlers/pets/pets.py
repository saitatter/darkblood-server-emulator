"""Pet lifecycle and monster taming domain handlers."""
import random
import time

from darkblood.games.network import results
from darkblood.core.hashing import jhash
from darkblood.core.serialization.jser import event
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.pets.service_base import PetServiceBase
from darkblood.games.entities.items import (
    DEPOT_CONTAINER,
    EQUIPPED,
    Item,
    UPDATE_OWNER,
    take_from_stack,
    vacated_slot,
)
from darkblood.games.network import messages as proto
from darkblood.player_management.characters import gold_of, find_by_uid
from darkblood.games.game_data import client_dict
from darkblood.games.game_data.client_dict import char_level_stat
from typing import TYPE_CHECKING, Any, Dict, Iterable, List, Mapping, Optional

if TYPE_CHECKING:
    from darkblood.player_management.character_record import StoredCharacter
    from darkblood.games.session import GameSession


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


def take_one_feed(char: 'StoredCharacter', food: dict) -> Item:
    """Remove one feed from its stack; the 2481/2483 item update (zero-count tombstone when used up).

    Clears the auto-feed selection (2492) when the selected stack is used up.
    """
    if int(food.get('count', 1)) <= 1 and char.get('pet_cash_food_uid') == food.get('uid'):
        char.pop('pet_cash_food_uid', None)
    return take_from_stack(char['items'], food)


def auto_feed_item(char: 'StoredCharacter') -> Optional[Dict[str, Any]]:
    """The special feed stack selected for auto-feeding (2492), or None.

    The client keeps only its uid (player +0x31D, 0x007A0A20); the stack stays in
    the bag. A uid whose item is gone or is not a special feed is dropped.
    A stack in the depot is temporarily unavailable.
    """
    uid = char.get('pet_cash_food_uid') if char else None
    if uid is None:
        return None
    food = find_by_uid(char['items'], uid)
    feed = client_dict.pet_energy()['feeds'].get(food.get('code', '')) if food else None
    if food is None or feed is None or feed['kind'] != 'special':
        char.pop('pet_cash_food_uid', None)
        return None
    return None if food.get('container') == DEPOT_CONTAINER else food


async def auto_feed_pet(session: 'GameSession', char: 'StoredCharacter', pet: dict) -> bool:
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
        event(2483, proto.PetEatCashAck(result=0, items=[update], satiety=pet['satiety'], is_cash_food=True).encode()),
        note=f'pet auto feed ({food.get("code")} {before} -> {pet["satiety"]})',
    )
    return True


async def consume_pet_energy(session: 'GameSession', char: 'StoredCharacter', amount: int = 1) -> bool:
    """Consume Energy (satiety) from the summoned pet and send 2479 PetConsumeSatietyNot.

    Client handler 0x0079F980 stores sConsumeSatiety as the remaining value and
    auto-unsummons the pet when it reaches 0. Returns True if the pet record changed.
    """
    if not char or amount <= 0:
        return False
    pet_uid = char.get('summoned_pet')
    if not pet_uid:
        return False
    pet = find_by_uid((char['pets'] or []), pet_uid)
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
        event(2479, proto.PetConsumeSatietyNot(pet_uid=int(pet_uid), consume_satiety=new_satiety).encode()),
        note=f'pet consume satiety not (pet={pet_uid} satiety={new_satiety})',
    )
    if new_satiety > 0:
        await auto_feed_pet(session, char, pet)
    return True


async def grant_pet_exp(session: 'GameSession', char: 'StoredCharacter', exp_amount: int) -> bool:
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
    pet = find_by_uid((char['pets'] or []), pet_uid)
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
        info = proto.PetLevelUpInfo(char_uid=char_uid, pet_uid=int(pet_uid), level=level & 0xFF, exp=cur_exp)
        await session.transport.send_event(
            event(5323, proto.PetLevelUpNot(level_up_info=info).encode()),
            note=f'pet level up not (pet={pet_uid} lv={level} exp={cur_exp})',
        )
    else:
        # 5324 eERC_PET_CHANGE_EXP_NOT (0x0079EFA0 -> 0x009522A0): gain_2 > 0 required
        await session.transport.send_event(
            event(5324, proto.PetChangeExpNot(pet_uid=int(pet_uid), change_exp=cur_exp, gain_2=gain).encode()),
            note=f'pet change exp not (pet={pet_uid} +{gain} exp={cur_exp})',
        )
    return True


class PetCoreHandlersMixin(PetServiceBase):
    """Monster taming and pet hatching, summoning, feeding, evolution and storage."""

    # --- Monster Taming (2348, 2350) ---

    @packet_handler(proto.TameingMonsterInsertReq)
    async def handle_taming_monster_insert(self, correlation: int, req: proto.TameingMonsterInsertReq) -> None:
        # eEGS_TAMEING_MONSTER_INSERT_REQ (0x00799BA0) -> 2349 eEGS_TAMEING_MONSTER_INSERT_ACK (0x00771A00)
        char = await self.require_char(correlation, proto.TamingMonsterInsertAck)
        if char is None:
            return
        tamed = char.setdefault('tamed_monsters', [])
        slot = req.slot
        tamed.append({'monster_id': req.monster_id, 'slot': slot})
        self.save_char()
        await self.reply(proto.TamingMonsterInsertAck(result=0, tamed=_tamed_list(tamed)), correlation,
                         note=f'tame monster insert ack (monster={req.monster_id}, slot={slot})')

    @packet_handler(proto.TameingMonsterDeleteReq)
    async def handle_taming_monster_delete(self, correlation: int, req: proto.TameingMonsterDeleteReq) -> None:
        # eEGS_TAMEING_MONSTER_DELETE_REQ (0x00799D30) -> 2351 eEGS_TAMEING_MONSTER_DELETE_ACK (0x00771BB0)
        char = await self.require_char(correlation, proto.TamingMonsterDeleteAck)
        if char is None:
            return
        tamed = char.setdefault('tamed_monsters', [])
        for m in list(tamed):
            if m.get('slot') == req.slot and (not req.monster_id or m.get('monster_id') == req.monster_id):
                tamed.remove(m)
                break
        self.save_char()
        await self.reply(proto.TamingMonsterDeleteAck(result=0, tamed=_tamed_list(tamed), monster_id=req.monster_id & 0xFFFFFFFF),
                         correlation,
                         note=f'tame monster delete ack (slot={req.slot})')

    # --- Pets Lifecycle (2464..2511) ---

    @packet_handler(proto.PetCreateReq)
    async def handle_pet_create(self, correlation: int, req: proto.PetCreateReq) -> None:
        # eEGS_PET_CREATE_REQ (0x0079E090) -> 2465 eEGS_PET_CREATE_ACK (0x0079E620)
        char = await self.require_char(correlation, proto.PetCreateAck)
        if char is None:
            return
        items = char['items']
        egg = find_by_uid(items, req.pet_uid)
        egg_code = egg.get('code', '') if egg is not None else ''
        if (egg is None or not egg_code.startswith('Pegg') or egg.get('count', 1) <= 0
                or egg.get('container', -1) in (DEPOT_CONTAINER, EQUIPPED)):
            await self.reply(proto.PetCreateAck(result=results.INVEN_ITEM_NOT_FOUND), correlation,
                             note='pet create refused (no carried egg)')
            return

        remaining = egg.get('count', 1) - 1
        if remaining:
            egg['count'] = remaining
            egg_update = Item(owner=UPDATE_OWNER, **egg)
        else:
            items.remove(egg)
            egg_update = vacated_slot(egg['container'], egg['slot'])

        pets = char.setdefault('pets', [])
        existing_uids = {int(pet['uid']) for pet in pets}
        new_uid = req.pet_uid
        if not new_uid or new_uid in existing_uids:
            new_uid = max(existing_uids, default=0) + 1
        occupied_slots = {pet.get('slot', -1) for pet in pets}
        slot = next(index for index in range(-1, len(pets) + 1) if index not in occupied_slots)
        pet_code = 'PetCall001'
        new_pet: Dict[str, Any] = {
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
            proto.PetCreateAck(
                result=0,
                items=[egg_update],
                item_id=jhash(egg_code),
                pet=proto.PetInfo(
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

    @packet_handler(proto.PetDeleteReq)
    async def handle_pet_delete(self, correlation: int, req: proto.PetDeleteReq) -> None:
        # eEGS_PET_DELETE_REQ (0x0079E260) -> 2467 eEGS_PET_DELETE_ACK (0x0079EA50)
        char = await self.require_char(correlation, proto.PetDeleteAck)
        if char is None:
            return
        pets = char.setdefault('pets', [])
        target = find_by_uid(pets, req.pet_uid)
        if target:
            pets.remove(target)
        if char.get('summoned_pet') == req.pet_uid:
            char['summoned_pet'] = None
        self.save_char()
        await self.reply(proto.PetDeleteAck(result=0, pet_uid=req.pet_uid), correlation,
                         note=f'pet delete ack (uid={req.pet_uid})')

    async def tick_dungeon_energy(self, char: 'StoredCharacter', now: Optional[float] = None) -> bool:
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

    @packet_handler(proto.PetSummonReq)
    async def handle_pet_summon(self, correlation: int, req: proto.PetSummonReq) -> None:
        # eEGS_PET_SUMMON_REQ (0x0079E3C0) -> 2469 eEGS_PET_SUMMON_ACK (0x0079ECF0)
        # 0x0079ECF0 reads u16 sNurturePoint (satiety) and writes it via 0x009524F0.
        # In a dungeon, summoning consumes 1 Energy immediately and 1 more every 30s.
        char = await self.require_char(correlation, proto.PetSummonAck)
        if char is None:
            return
        pets = char['pets']
        active = next((p for p in pets if p.get('slot', -1) == -1), pets[0] if pets else None)
        satiety = int(active.get('satiety', 100)) if active else 100
        if active is not None and satiety <= 0:
            await self.reply(proto.PetSummonAck(result=results.INVALID_STATE), correlation,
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
        await self.reply(proto.PetSummonAck(result=0, satiety=satiety), correlation,
                         note=f'pet summon ack (satiety={satiety})')

    @packet_handler(proto.PetReleaseSummonReq)
    async def handle_pet_release_summon(self, correlation: int, req: proto.PetReleaseSummonReq) -> None:
        # eEGS_PET_RELEASE_SUMMON_REQ (0x0079E510) -> 2471 eEGS_PET_RELEASE_SUMMON_ACK (0x0079EEE0)
        char = self.current_char()
        self.pet_energy_last_tick = None
        if char:
            char['summoned_pet'] = None
            self.save_char()
        await self.reply(proto.PetReleaseSummonAck(result=0), correlation, note='pet release summon ack')

    @packet_handler(proto.PetSaveReq)
    async def handle_pet_save(self, correlation: int, req: proto.PetSaveReq) -> None:
        # eEGS_PET_SAVE_REQ -> 2474 eEGS_PET_SAVE_ACK (0x007758B0)
        await self.reply(proto.PetSaveAck(result=0, slot_index=req.slot_index), correlation,
                         note='pet save ack')

    @packet_handler(proto.PetLoadReq)
    async def handle_pet_load(self, correlation: int, req: proto.PetLoadReq) -> None:
        # eEGS_PET_LOAD_REQ (0x0079F320) -> 2476 eEGS_PET_LOAD_ACK (0x0079F560)
        char = self.current_char()
        if char is None or find_by_uid(char['pets'], req.pet_uid) is None:
            await self.reply(proto.PetLoadAck(result=results.INVALID_STATE), correlation,
                             note='pet load refused (pet missing)')
            return
        char['summoned_pet'] = req.pet_uid
        self.save_char()
        await self.reply(proto.PetLoadAck(result=0, pet_uid=req.pet_uid), correlation,
                         note=f'pet load ack (uid={req.pet_uid})')

    @packet_handler(proto.PetReplaceReq)
    async def handle_pet_replace(self, correlation: int, req: proto.PetReplaceReq) -> None:
        # eEGS_PET_REPLACE_REQ -> 2478 eEGS_PET_REPLACE_ACK (0x0079F770)
        char = self.current_char()
        if char is None or find_by_uid(char['pets'], req.pet_uid) is None:
            await self.reply(proto.PetReplaceAck(result=results.INVALID_STATE), correlation,
                             note='pet replace refused (pet missing)')
            return
        char['summoned_pet'] = req.pet_uid
        self.save_char()
        await self.reply(proto.PetReplaceAck(result=0, pet_uid=req.pet_uid), correlation,
                         note=f'pet replace ack (uid={req.pet_uid})')


    @packet_handler(proto.PetEvolutionReq)
    async def handle_pet_evolution(self, correlation: int, req: proto.PetEvolutionReq) -> None:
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
            await self.reply(proto.PetEvolutionAck(result=results.INVALID_STATE), correlation,
                             note='pet evolution refused (no pet)')
            return
        code = str(pet.get('code') or 'PetCall001')
        forms = client_dict.pet_forms()
        candidates = [form_id for form_id, form in forms.items() if form['demand_pet'] == code]
        if not candidates:
            await self.reply(proto.PetEvolutionAck(result=results.INVALID_STATE), correlation,
                             note=f'pet evolution refused ({code} has no next form)')
            return
        new_code = random.choice(candidates)
        form = forms[new_code]
        level = int(pet.get('level', 1))
        gold = gold_of(char)
        if level < form['demand_lv']:
            await self.reply(proto.PetEvolutionAck(result=results.LEVEL_NOT_MET), correlation,
                             note=f'pet evolution refused (pet lv {level} < {form["demand_lv"]})')
            return
        if gold < form['demand_ar']:
            await self.reply(proto.PetEvolutionAck(result=results.NOT_ENOUGH_AR), correlation,
                             note=f'pet evolution refused (need {form["demand_ar"]} AR, have {gold})')
            return
        assert char is not None  # no character -> no pet -> refused above
        char['gold'] = gold - form['demand_ar']
        pet['code'] = new_code
        pet['skills'] = list(form['skills'])
        self.save_char()
        await self.reply(
            proto.PetEvolutionAck(result=0, old_pet_uid=int(pet['uid']), new_pet_id=jhash(new_code) & 0xFFFFFFFF,
                            skills=list(form['skills']), cur_ar=char['gold']),
            correlation,
            note=f'pet evolution ack ({code} -> {new_code}, -{form["demand_ar"]} AR, skills={form["skills"]})',
        )

    @packet_handler(proto.PetNickChangeReq)
    async def handle_pet_nick_change(self, correlation: int, req: proto.PetNickChangeReq) -> None:
        # eEGS_PET_NICK_CHANGE_REQ (0x007A16DA) -> 2511 eEGS_PET_NICK_CHANGE_AKC (0x00781CD0)
        char = self.current_char()
        if char:
            pets = char.setdefault('pets', [])
            target = find_by_uid(pets, req.pet_uid)
            if target:
                target['name'] = req.new_name
            self.save_char()
        await self.reply(proto.PetNickChangeAck(result=0, pet_uid=req.pet_uid, new_name=req.new_name), correlation,
                         note=f'pet nick change ack (uid={req.pet_uid}, name={req.new_name})')


    # Helper for item use integration


def _tamed_list(tamed: Iterable[Mapping[str, Any]]) -> List[proto.TamedMonster]:
    """vecTameingList for 2349/2351 from the stored tamed monsters."""
    return [proto.TamedMonster(int(m.get('monster_id', 0)), int(m.get('slot', 0))) for m in tamed]
