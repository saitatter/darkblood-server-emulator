"""2007 SelectCharacterAck and character details built from a stored character."""
from typing import Any, Dict, Iterable, List, Mapping, Optional, Union

from darkblood.player_management.character_record import StoredCharacter
import time

from darkblood.games.entities.character import Character
from darkblood.games.entities.items import DEPOT_CONTAINER, Bag, Item
from darkblood.games.missions.quests import ActiveQuest
from darkblood.games.handlers.skills import learned_proficiencies_for_char, learned_skill_map, proficiency_values_for_char
from darkblood.games import achievements
from darkblood.games.network import messages as proto
from darkblood.core.hashing import jhash
from darkblood.games.game_data.client_dict import pet_max_level
from darkblood.games.handlers.pets import build_ridings_map
from darkblood.games.handlers.square import waypoint_data



def build_char_details(char: Union[Character, Mapping[str, Any]]) -> bytes:
    """Serialize player details for struct 0x00A52630 using Character model."""
    c = char if isinstance(char, Character) else Character.from_dict(char)
    return c.encode_world_details()


def _build_depot_info(char_dict: StoredCharacter) -> proto.DepotInfo:
    """Build a DepotInfo entry for 2007 SelectCharacterAck (0x00A40380)."""
    char_uid = int(char_dict.get('id', 1))
    extend_remain = list(char_dict.get('depot_extend_remain', [0, 0]))
    while len(extend_remain) < 2:
        extend_remain.append(0)
    slots = [
        proto.DepotSlotInfo(active=remain > 0, slot_index=idx if remain > 0 else 0xFFFF,
                      expire_date=0, remain_sec=max(0, int(remain)))
        for idx, remain in enumerate(extend_remain[:2])
    ]
    depot_items = [
        Item(owner=char_uid, **i)
        for i in char_dict.get('items', [])
        if i.get('container') == DEPOT_CONTAINER
    ]
    return proto.DepotInfo(
        char_uid=char_uid,
        gold=int(char_dict.get('depot_gold', 0)),
        char_name=char_dict.get('name', ''),
        items=depot_items,
        slots=slots,
        share_expire_time=0,
    )


def build_select_char_ack(char: Union[Character, StoredCharacter], account_chars: Optional[Iterable[StoredCharacter]] = None,
                          account_data: Optional[Mapping[str, Any]] = None) -> bytes:
    """Serialize eEGS_SELECT_CHAR_ACK (2007) using SelectCharacterAck model.

    `char` is a stored character dict or a Character; a Character carries no
    inventory, quest or progress data, so those parts are sent empty.
    """
    c = char if isinstance(char, Character) else Character.from_dict(char)
    data = char if isinstance(char, dict) else {}
    items, depots = [], {}
    if data:
        items = [Item(owner=data.get('id', -1), **i) for i in data.get('items', [])
                 if i.get('container') != DEPOT_CONTAINER]
        for entry in (account_chars if account_chars is not None else [data]):
            if isinstance(entry, dict) and 'id' in entry:
                depots[int(entry['id'])] = _build_depot_info(entry)
    divisions, completed = achievements.total_info(data)
    card_max_slots = int((account_data or {}).get('monster_card_max_slots', 60))
    return proto.SelectCharacterAck(
        result=0,
        proficiencies=proficiency_values_for_char(data),
        character=c.world_details(),
        depots=depots,
        active_quests=sorted((ActiveQuest.from_store(q, r) for q, r in data.get('quests_active', {}).items()),
                             key=lambda q: q.uid),
        quest_special_info=_build_quest_special_info(data),
        bags=[Bag(**b) for b in data.get('bags', [])],
        items=items,
        skills=learned_skill_map(data.get('skills', {}), data.get('skill_speeches', {}),
                                 data.get('locked_skills', []), data.get('skill_show_cooltime', [])),
        quickslots=[proto.QuickSlot(*q) for q in sorted(
            (q['type'], q['slot'], q['ref_id'], q['ref_uid'])
            for q in data.get('quickslots', {}).values() if 'slot' in q)],
        daily_dun_enter_counts={jhash(k): int(v) for k, v in data.get('daily_dun_enter_counts', {}).items()},
        daily_dun_clear_counts={jhash(k): int(v) for k, v in data.get('daily_dun_clear_counts', {}).items()},
        custom_keys=str(data.get('custom_keys', '')),
        achieve_divisions=divisions,
        achieve_completed=completed,
        waypoints=_build_waypoints_map(data),
        learned_proficiencies=learned_proficiencies_for_char(data) if data else [],
        cash_items=[int(p) for p in (account_data or {}).get('cash_items', [])],
        ridings=_build_ridings_map(data),
        pets=_build_pets_map(data),
        summoned_pet_uid=nurture_pet_uid(data),
        pet_summoned=bool(data.get('summoned_pet')),
        pet_depot_slots=_build_pet_depot_slots(data),
        bulk_sell_equipment={int(k): bool(v) for k, v in data.get('sale_by_bulk_options', {}).items()},
        bulk_sell_items=list(data.get('sale_by_bulk_custom', [])),
        monster_card_add_slots=max(0, card_max_slots - 60),
        citadel_play_count=int(data.get('citadel_play_count', 3)),
        personal_store_expire_sec=max(0, int(data.get('personal_store_expire_at', 0)) - int(time.time())),
    ).encode()


def _build_quest_special_info(char: StoredCharacter) -> proto.QuestSpecialInfo:
    """Build 18-byte QuestSpecialInfo for 2007 SelectCharacterAck (0x00641E00 -> JQuestMgr::Init).

    Restores active promotion-trial temporary skills on relog so the HUD TempSkillSet activates.
    """
    if not isinstance(char, dict):
        return proto.QuestSpecialInfo()
    ts = char.get('temp_skills')
    if not isinstance(ts, dict):
        return proto.QuestSpecialInfo()
    qid = ts.get('quest_id')
    active_quests = char.get('quests_active') or {}
    if qid is None or str(qid) not in active_quests:
        return proto.QuestSpecialInfo()
    t_skills = ts.get('skills') or []
    if not t_skills:
        return proto.QuestSpecialInfo()
    qid_int = int(qid)
    qid_i32 = qid_int - 0x100000000 if qid_int >= 0x80000000 else qid_int
    return proto.QuestSpecialInfo(
        action_type=1,
        skill_1_index=int(ts.get('target_class', 0xFFFF)) & 0xFFFF,
        skill_1_value=int(t_skills[0]),
        skill_2_index=int(t_skills[1]) if len(t_skills) > 1 else -1,
        skill_2_value=qid_i32,
    )


def _build_pet_depot_slots(char: StoredCharacter, *, now: Optional[float] = None) -> List[proto.PetDepotSlotInfo]:
    """Build 4 PetDepotSlotInfo (0x1B-byte) entries for 2007 SelectCharacterAck (0x00A3EDD0 -> 0x00A1E820)."""
    pet_extend = list(char.get('pet_depot_extend', [0, 0, 0, 0]))
    while len(pet_extend) < 4:
        pet_extend.append(0)
    now = int(time.time()) if now is None else int(now)
    for index, expires_at in char.get('pet_depot_extend_expires', {}).items():
        pet_extend[int(index)] = max(0, int(expires_at) - now)
    return [
        proto.PetDepotSlotInfo(
            active=rem > 0,
            slot_index=idx if rem > 0 else 0xFFFF,
            expire_date=0,
            remain_sec=int(rem),
        )
        for idx, rem in enumerate(pet_extend)
    ]


def nurture_pet_uid(char: Mapping[str, Any]) -> int:
    """UID of the pet being trained (2007 pet block +0x0C), 0 without one.

    This is the pet in the nurture slot (slot -1), whether or not it is summoned:
    2471 (0x0079EEE0) only clears the summoned flag (player +0x31C), and a 0 here
    makes the pet window show "No Pet being trained." with the pets still owned.
    """
    pets = [p for p in char.get('pets', []) or [] if isinstance(p, dict) and 'uid' in p]
    summoned = next((p for p in pets if p['uid'] == char.get('summoned_pet')), None)
    nurture = summoned or next((p for p in pets if int(p.get('slot', -1)) == -1), None)
    return int(nurture['uid']) if nurture else 0


def normalize_pet_slots(char: StoredCharacter) -> bool:
    """Keep one pet per UID and one in the nurture slot, cap levels; True if changed.

    Older saves have two pets in slot -1 (or the same UID twice); the client shows
    one nurture pet, so the extra ones move to free storage slots (0..).
    """
    pets = char['pets']
    if not isinstance(pets, list):
        return False
    kept: List[dict] = []
    seen: Dict[Any, dict] = {}
    for pet in pets:
        if not isinstance(pet, dict) or 'uid' not in pet:
            continue
        uid = pet['uid']
        if uid in seen:
            # Same pet listed twice: keep the nurture-slot copy.
            if int(pet.get('slot', -1)) == -1 and int(seen[uid].get('slot', -1)) != -1:
                kept[kept.index(seen[uid])] = pet
                seen[uid] = pet
            continue
        seen[uid] = pet
        kept.append(pet)
    nurture_uid = nurture_pet_uid(dict(char, pets=kept))
    used = {int(p.get('slot', -1)) for p in kept if int(p.get('slot', -1)) >= 0}
    moved = False
    for pet in kept:
        if int(pet.get('slot', -1)) == -1 and pet['uid'] != nurture_uid:
            free = next(i for i in range(len(kept) + 1) if i not in used)
            pet['slot'] = free
            used.add(free)
            moved = True
    # Levels past DictPet:LoadPetStat (petlv had no cap) come back to the last level.
    max_level = pet_max_level()
    for pet in kept:
        if int(pet.get('level', 1)) > max_level:
            pet['level'], pet['exp'] = max_level, 0
            moved = True
    changed = moved or len(kept) != len(pets)
    if changed:
        char['pets'] = kept
    return changed


def _build_pets_map(char: StoredCharacter) -> Dict[int, proto.PetInfo]:
    """Build {pet_uid: PetInfo} for 2007 SelectCharacterAck (0x00A1E8C0 -> 0x00A52CF0)."""
    out = {}
    for p in char.get('pets', []) or []:
        if not isinstance(p, dict) or 'uid' not in p:
            continue
        uid = int(p['uid'])
        code = str(p.get('code') or 'PetCall001')
        out[uid] = proto.PetInfo(
            pet_uid=uid,
            pet_id=jhash(code),
            level=int(p.get('level', 1)),
            exp=int(p.get('exp', 0)),
            satiety=int(p.get('satiety', 100)),
            name=str(p.get('name') or 'Pet'),
            is_cash_food=bool(p.get('is_cash_food', False)),
            slot=int(p.get('slot', -1)),
            skills=[int(x) for x in p.get('skills') or []],
        )
    return out


def _build_ridings_map(char: Mapping[str, Any]) -> dict:
    """Build {jhash(ride_code): RidingInfo} for 2007 SelectCharacterAck (0x0076ABA0)."""
    return build_ridings_map(char)


def _build_waypoints_map(char: StoredCharacter) -> Dict[int, proto.WaypointData]:
    """Build {layer_net_id: WaypointData} for 2007 SelectCharacterAck (0x00A3EA00)."""
    out = {}
    for raw_lid in char.get('waypoints', []):
        lid = int(raw_lid)
        out[lid] = waypoint_data(lid)
    return out
