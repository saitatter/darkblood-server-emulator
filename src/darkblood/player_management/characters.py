"""Local character storage and the client's character struct.

Struct reader 0xA4AB30 (constructor 0x737BD0); offsets are in the client
object. Field names are only given where the value was observed in a request
or on screen; the rest are named by offset and sent as zero.
"""
from typing import AbstractSet, Any, Dict, Iterable, List, Mapping, Optional, Set, Tuple, cast
import copy
import random

from darkblood.games.entities.character import CharacterClass
from darkblood.games.entities.character import mark_base_count
from darkblood.games.game_data.client_dict import default_equipment, item_max_durability, item_stack_limit, mark_item_types
from darkblood.player_management.character_record import StoredCharacter


EQUIP_CONTAINER = 1  # item container treated as worn by the client (0x008354D0)
# Container value 2 is reserved: 0x008354D0 drops every item whose container
# is 2 without storing it, so bag ids must avoid it.
INVENTORY_BAG_CONTAINER = 3
DEFAULT_BAG_CODE = 'Ibaga0004'
DEFAULT_BAG_CAPACITY = 5


# Default face and hair from each base class's native creation request (2012).
DEFAULT_APPEARANCE: Dict[int, Tuple[int, int]] = {
    CharacterClass.WARRIOR: (0x99FFA652, 0xD81E229C),
    CharacterClass.KNIGHT: (0x7E01BF4A, 0xBC20C6CC),
    CharacterClass.HUNTER: (0x7702D102, 0xB5214D4C),
    CharacterClass.MAGE: (0x82AC9CCC, 0x0D46FBF4),
    CharacterClass.THIEF: (0x4367D5DB, 0xD9B6476A),
    CharacterClass.FIGHTER: (0x57CDA52C, 0x977B4376),
    CharacterClass.WHUNTER: (0xFE132906, 0xDFA06950),
}


# Canonical defaults of stored character fields. The store fills them in when a
# record is created or loaded, so code reading a real character can index these
# keys directly instead of repeating (and drifting on) a default per call site.
# Fields whose absence means something stay out: citadel_play_count (weekly
# initialisation in progression), delete_time, summoned_pet, guild_uid.
CHARACTER_DEFAULTS = {
    'char_class': 0,           # CharacterClass.WARRIOR
    'level': 1,
    'exp': 0,
    'gold': 0,
    'sp': 0,
    'stress': 0,
    'items': [],
    'bags': [],
    'pets': [],
    'skills': {},
    'skill_speeches': {},
    'skill_show_cooltime': [],
    'locked_skills': [],
    'quickslots': {},
    'quests_active': {},
    'quests_done': [],
    'mark_base_cnt': 0,
    'mark_bonus_cnt': 0,
    'depot_extend_remain': [0, 0],
    # Feature counters and collections (absence never meant anything else).
    'tutorial_cleared': False,
    'rebirth_coins': 3,              # free rebirth coins (refilled daily to 3)
    'daily_rebirth_recv': 0,
    'dual_skill_index': 0,
    'dual_skill_expire': 0,
    'today_cronos_stress': 0,
    'stress_week': 0,
    'stress_pcb': 0,
    'pvp_points': 0,
    'league_points': 0,
    'arena_exp': 0,
    'arena_level': 0,
    'mounted_ride_id': 0,
    # New characters start with one roulette spin (display and spin already assumed
    # 100.0; earning used to start from 0.0 and dropped the shown points).
    'roulette_points': 100.0,
    'friends': [],
    'friend_memos': {},
    'blocked_friends': {},
    'achievements': {},
    'achieve_divisions': {},
    'waypoints': [],
    'ridings': {},
    'dungeon_history': {},
    'daily_dun_enter_counts': {},
    'daily_dun_clear_counts': {},
    'league_arena': {},
    'bag_sell_enabled': {},
}


def normalize_character(char: Dict[str, Any]) -> bool:
    """Give a stored character its starter inventory and every CHARACTER_DEFAULTS
    field it lacks. Returns True if the record changed."""
    changed = ensure_inventory(cast(StoredCharacter, char))
    for key, default in CHARACTER_DEFAULTS.items():
        if key not in char:
            char[key] = copy.deepcopy(default)
            changed = True
    # Promotions use the appearance of their base class.
    appearance = DEFAULT_APPEARANCE.get(int(char['char_class']) & 0x0F)
    if appearance is not None:
        for key, default in zip(('face', 'hair'), appearance):
            if not char.get(key):
                char[key] = default
                changed = True
    return changed


def ensure_inventory(char: StoredCharacter) -> bool:
    """Give a new character its default equipment and first bag.

    Equipment is the client's default set for the job
    (DictItem:LoadDefaultEquipItem), worn in container 1. Container 3 is an
    initial 5-cell Ibaga0004 bag in UI slot 0. Returns True if the record changed.
    """
    changed = False
    job = int(char.get('char_class', 0))

    if 'bags' not in char:
        char['bags'] = [
            {'bag_id': EQUIP_CONTAINER, 'b28': 0xFF, 'w2a': 0xFFFF},
            {'bag_id': INVENTORY_BAG_CONTAINER, 'code': DEFAULT_BAG_CODE,
             'b28': 0, 'b29': DEFAULT_BAG_CAPACITY, 'w2a': 0},
        ]
        changed = True

    if 'items' not in char:
        gear = [code for code in default_equipment().get(job, []) if not code.startswith('C')]
        char['items'] = []
        equipped: Set[int] = set()
        for code in gear:
            slot = equip_slot_for(code, equipped)
            record = dict(code=code, uid=next_item_uid(char))
            if slot is None:
                record.update(container=INVENTORY_BAG_CONTAINER,
                              slot=len([i for i in char['items'] if i['container'] == INVENTORY_BAG_CONTAINER]))
            else:
                equipped.add(slot)
                record.update(container=EQUIP_CONTAINER, slot=slot)
            char['items'].append(record)
        changed = True

    from darkblood.games.handlers.skills import ensure_base_life_skills  # import cycle: handlers.skills imports player_management
    if ensure_base_life_skills(char):
        changed = True

    return changed


# Equipment container slots, from 0x0070A8C0 (slot -> character-window
# widget): 0 Slot_Weapon_1 (right hand), 1 Slot_Weapon_2 (left hand), 2 Armor,
# 3 Glove, 4 FootWear, 5 Belt, 6 Shoulder, 7 Cloak, 8 NeckLace, 9/10 EarRing,
# 11/12 Ring, 13 Helmet. Armour parts by item-id prefix, confirmed by each
# item's PartFilePath/DropImgFilePath (BODY_A, GLOVE, BOOTS, BODY_B = pants,
# SHOULDER, HELMET).
ARMOR_SLOTS = {'Abod': 2, 'Aglo': 3, 'Asho': 4, 'Abel': 5, 'Ader': 6, 'Ahel': 13}
# Accessories by prefix, from each item's DropImgFilePath in item_equip*.lua
# (Cloak_*, Necklace_*, Earring_*, Ring_*).
ACCESSORY_SLOTS = {'Aclo': (7,), 'Anec': (8,), 'Aear': (9, 10), 'Arin': (11, 12)}
# Avatar (costume) parts live in the same equipment container. Slot ->
# widget map from the character window builder (0x009E3A50 calls): 14
# HairStyle, 15 FaceType, 16 Armor_Avatar, 17 Helmet_Avatar, 18 Glove_Avatar,
# 19 FootWear_Avatar, 20 Belt_Avatar, 21 Shoulder_Avatar, 22 Cloak_Avatar,
# 23-30 rune slots. Costume ids are C + part (CbodW1N808 ... CderW1N814), also
# Cmag + part for the magic variants (CmagbodCash5).
AVATAR_SLOTS = {'bod': 16, 'hel': 17, 'glo': 18, 'sho': 19, 'bel': 20, 'der': 21, 'clo': 22}


# Rune Slate slots, DictMark:LoadSlot in mark.lua: EquipIdx -> (Type, SlotCnt).
# Type 1 slots 23-27 open with the base count (Lv 30/30/30/40/50), Type 0
# slots 28-30 with the bonus count (Agreement of Rune). A rune item fits the
# slots whose Type equals its own mark.lua Type. The client's slate view
# (0x00723DC0 loop) draws the same split: widgets 0x46-0x4A base, 0x4B-0x4D bonus.
MARK_SLOTS = {23: (1, 1), 24: (1, 2), 25: (1, 3), 26: (1, 4), 27: (1, 5),
              28: (0, 1), 29: (0, 2), 30: (0, 3)}


def mark_slot_unlocked(char: Mapping[str, Any], slot: int) -> bool:
    """Whether Rune Slate slot `slot` is open for `char` (non-rune slots are always open)."""
    if slot not in MARK_SLOTS:
        return True
    kind, cnt = MARK_SLOTS[slot]
    if kind == 1:
        open_cnt = max(int(char.get('mark_base_cnt', 0)), mark_base_count(char.get('level', 1)))
    else:
        open_cnt = int(char.get('mark_bonus_cnt', 0))
    return cnt <= open_cnt


def avatar_slot(code: str) -> Optional[int]:
    if not code.startswith('C'):
        return None
    part = code[4:7] if code.startswith('Cmag') else code[1:4]
    return AVATAR_SLOTS.get(part)
WEAPON_RIGHT, WEAPON_LEFT = 0, 1
OFFHAND_PREFIXES = ('Ashi', 'Abok', 'Wshu', 'WTof')  # shield (Knight), book (Mage), shuriken (Thief), tonfa (Fighter)


def equip_slot_for(code: str, taken: AbstractSet[int]) -> Optional[int]:
    """Equipment slot for a default item, or None if it belongs in a bag.

    Main weapons take the right hand (Slot 0). Shields (Ashi), books (Abok),
    and true dual-wield offhands (Thief shuriken Wshu, Fighter tonfa WTof)
    take the left hand (Slot 1). Single-weapon classes (Warrior, Hunter, etc.)
    never occupy Slot 1; alternate weapons (e.g. Warrior axe Waxew0000) go to the bag.
    """
    slot = ARMOR_SLOTS.get(code[:4])
    if slot is None and code.startswith(OFFHAND_PREFIXES):
        slot = WEAPON_LEFT
    elif slot is None and code.startswith('W'):
        slot = WEAPON_RIGHT
    if slot is None or slot in taken:
        return None
    return slot


def fits_equip_slot(code: str, slot: Optional[int]) -> bool:
    """Whether an item may sit in equipment slot `slot`.

    Armour with a known prefix only fits its own slot; accessories their
    slot(s); weapons fit the hands (offhand items the left hand, others the
    right). Unknown A* prefixes fit nowhere.
    """
    if code.startswith('MMrk'):
        kind = mark_item_types().get(code)
        return slot in MARK_SLOTS and MARK_SLOTS[slot][0] == kind
    part = ARMOR_SLOTS.get(code[:4])
    if part is not None:
        return slot == part
    avatar = avatar_slot(code)
    if avatar is not None:
        return slot == avatar
    if code[:4] in ACCESSORY_SLOTS:
        return slot in ACCESSORY_SLOTS[code[:4]]
    if code.startswith(OFFHAND_PREFIXES):
        return slot == WEAPON_LEFT
    if code.startswith('W'):
        return slot == WEAPON_RIGHT
    return False


def find_by_uid(records: Optional[Iterable[Dict[str, Any]]], uid: Optional[int]) -> Optional[Dict[str, Any]]:
    """The record (item, pet, ...) of `records` whose 'uid' is `uid`, or None."""
    return next((r for r in records or () if r.get('uid') == uid), None)


def clear_item_quickslots(char: StoredCharacter, item_uid: int) -> List[int]:
    """Remove bindings to one inventory UID and return the affected slot numbers."""
    quickslots = char.get('quickslots')
    if not isinstance(quickslots, dict):
        return []
    removed = []
    for key, entry in list(quickslots.items()):
        if entry.get('type') == 0 and entry.get('ref_uid') == item_uid:
            removed.append(entry.get('slot', 0))
            del quickslots[key]
    return removed


def next_item_uid(char: StoredCharacter) -> int:
    """Per-character item UID counter (UIDs only need to be unique per owner here)."""
    uid = int(char.get('next_item_uid', 1))
    char['next_item_uid'] = uid + 1
    return uid


def _stack_sizes(code: str, count: int) -> List[int]:
    """Split ``count`` of ``code`` into new-stack amounts.

    item_overlap.lua gives the stack size (item_stack_limit). Without a rule,
    equipment (has a Durability entry) takes one cell per piece and anything
    else is one stack, as before the overlap table was recovered.
    """
    limit = item_stack_limit(code)
    if limit is None:
        limit = 1 if item_max_durability(code) is not None else count
    full, rest = divmod(count, limit)
    return [limit] * full + ([rest] if rest else [])


def _stack_plan(char: Optional[Mapping[str, Any]], items: Iterable[Tuple[str, int]]) -> List[Tuple[Optional[Dict[str, Any]], str, int]]:
    """[(existing record or None, code, amount)]: top up stacks in the bags, then new cells."""
    bag_ids = {b['bag_id'] for b in _inventory_bags(char)} if char else set()
    room: Dict[int, int] = {}  # id(record) -> amount still free in that stack (shared across entries)
    plan: List[Tuple[Optional[Dict[str, Any]], str, int]] = []
    for code, count in items:
        count = max(1, int(count))
        limit = item_stack_limit(code)
        if limit and limit > 1 and char:
            for rec in char.get('items', []):
                if count <= 0:
                    break
                if rec.get('code') != code or rec.get('container') not in bag_ids:
                    continue
                key = id(rec)
                free = room.setdefault(key, limit - int(rec.get('count', 1)))
                take = min(free, count)
                if take > 0:
                    room[key] -= take
                    count -= take
                    plan.append((rec, code, take))
        if count > 0:
            plan.extend((None, code, amount) for amount in _stack_sizes(code, count))
    return plan


def slots_needed(items: Iterable[Tuple[str, int]], char: Optional[Mapping[str, Any]] = None) -> int:
    """Bag cells add_reward_items would use for [(code, count)].

    With ``char``, amounts that fit in its existing stacks need no new cell.
    """
    return sum(1 for rec, _, _ in _stack_plan(char, items) if rec is None)


def _inventory_bags(char: Mapping[str, Any]) -> List[Dict[str, Any]]:
    """Non-equipment bags in UI slot order (w2a 0..4)."""
    bags = [b for b in char.get('bags', []) if b.get('bag_id') != EQUIP_CONTAINER]
    return sorted(bags, key=lambda b: int(b.get('w2a', 0xFFFF)))


def free_cells(char: Mapping[str, Any]) -> List[Tuple[int, int]]:
    """[(container, slot)] free cells over every equipped bag, in UI order.

    A bag's capacity is its entry's b29 (BagSize, e.g. 5 for Ibaga0004).
    """
    used = {(i.get('container'), i.get('slot')) for i in char.get('items', [])}
    return [(b['bag_id'], s) for b in _inventory_bags(char)
            for s in range(int(b.get('b29', DEFAULT_BAG_CAPACITY)))
            if (b['bag_id'], s) not in used]


TEST_BAG_CODE = 'Ibaga0003'  # BagSize 20 in item_disposable.lua
UI_BAG_SLOTS = 5               # bag bar slots w2a 0..4 (0x00557860)


def grant_test_bags(char: StoredCharacter, code: str = TEST_BAG_CODE, size: int = 20) -> int:
    """Testing aid (GM /bags): every UI bag slot holds a `size`-cell bag.

    Existing bags smaller than `size` become `code`; free UI slots get a new
    bag. Bag ids avoid the equipment container 1, the reserved container 2
    and ids already in use. Returns the number of bags added or enlarged.
    The client reads bags from 2007, so the character must be selected again.
    """
    bags = char.setdefault('bags', [])
    changed = 0
    for bag in _inventory_bags(char):
        if int(bag.get('b29', DEFAULT_BAG_CAPACITY)) < size:
            bag.update(code=code, b29=size)
            changed += 1
    used_ids = {b['bag_id'] for b in bags} | {EQUIP_CONTAINER, 2}
    used_slots = {int(b.get('w2a', 0xFFFF)) for b in _inventory_bags(char)}
    for slot in range(UI_BAG_SLOTS):
        if slot in used_slots:
            continue
        bag_id = next_item_uid(char)
        while bag_id in used_ids:
            bag_id = next_item_uid(char)
        used_ids.add(bag_id)
        bags.append({'bag_id': bag_id, 'code': code, 'b28': 0, 'b29': size, 'w2a': slot})
        changed += 1
    return changed


def free_bag_slots(char: Mapping[str, Any]) -> Optional[int]:
    """Free cells over all equipped bags. None when there is no bag."""
    if not _inventory_bags(char):
        return None
    return len(free_cells(char))


def roll_random_attributes(record: Dict[str, Any]) -> bool:
    """Give an equipment record its random "effect when worn" rolls; True if it changed.

    One REF effect per slot of the item's RandomAttribute group, stored as the
    jhash values the client reads at item +0x32. Records that already rolled, or
    whose item has no group, are left alone.
    """
    if not isinstance(record, dict) or record.get('rand_attrs') is not None:
        return False
    from darkblood.core.hashing import jhash
    from darkblood.games.game_data.client_dict import random_attributes
    table = random_attributes()
    group = table['items'].get(record.get('code', ''))
    slots = table['groups'].get(group, []) if group is not None else []
    if not slots:
        return False
    record['rand_attrs'] = [jhash(random.choice(effects)) & 0xFFFFFFFF for effects in slots if effects]
    return True


def roll_missing_random_attributes(char: Optional[Mapping[str, Any]]) -> bool:
    """Roll effects for every item saved before random attributes existed; True if any changed."""
    changed = False
    for record in char.get('items', []) if char else []:
        changed = roll_random_attributes(record) or changed
    return changed


def add_reward_items(char: StoredCharacter, items: Iterable[Tuple[str, int]]) -> List[Dict[str, Any]]:
    """Store reward items in the free cells of the equipped bags, in UI order.

    Returns the stored item records. Callers check free_bag_slots first; if
    the bags are still full, the remaining items go past the last bag's
    capacity (not shown by the client). Without an equipped bag the items go
    to container -1 (client default bag 0x00828600(-1)); their display in the
    inventory window is NOT verified yet.

    Stackable items (item_overlap.lua) first top up existing stacks of the same
    code in the bags; those records are returned too, with their new count, so
    callers' item updates (keyed by uid) refresh the existing stack.
    """
    bags = _inventory_bags(char)
    cells = free_cells(char)
    last = bags[-1]['bag_id'] if bags else -1
    used = {i['slot'] for i in char.get('items', []) if i.get('container') == last}
    stored: List[Dict[str, Any]] = []
    for existing, code, amount in _stack_plan(char, items):
        if existing is not None:
            existing['count'] = int(existing.get('count', 1)) + amount
            if not any(r is existing for r in stored):
                stored.append(existing)
            continue
        if cells:
            container, slot = cells.pop(0)
        else:
            container = last
            slot = next(s for s in range(256) if s not in used)
        if container == last:
            used.add(slot)
        record = dict(code=code, uid=next_item_uid(char), container=container, slot=slot)
        if amount > 1:
            record['count'] = amount
        roll_random_attributes(record)
        char.setdefault('items', []).append(record)
        stored.append(record)
    return stored


def gold_of(char: Optional[Mapping[str, Any]]) -> int:
    """The character's AR (char['gold']); 0 for a missing character or key."""
    return int((char or {}).get('gold', 0))


def add_gold(char: StoredCharacter, amount: int) -> int:
    """Add (or with a negative amount, remove) AR, never below 0. Returns the new total."""
    char['gold'] = max(0, gold_of(char) + int(amount))
    return char['gold']


def spend_gold(char: StoredCharacter, amount: int) -> bool:
    """Remove `amount` AR if the character has it. Returns True when it was spent."""
    amount = int(amount)
    if amount < 0 or gold_of(char) < amount:
        return False
    char['gold'] = gold_of(char) - amount
    return True


def bag_item_count(char: Mapping[str, Any], code: str) -> int:
    """Total amount of `code` over the stacks in the character's inventory bags."""
    bag_ids = {b['bag_id'] for b in _inventory_bags(char)}
    return sum(int(i.get('count', 1)) for i in char.get('items', [])
               if i.get('code') == code and i.get('container') in bag_ids)


def take_bag_items(char: StoredCharacter, code: str, amount: int) -> List[Dict[str, Any]]:
    """Remove `amount` of `code` from the inventory bags (smallest stacks first).

    Returns the touched records with their new count; a fully used stack is
    removed from char['items'] and returned with count 0, the form the client
    treats as a deleted cell (fishing baits, 2527). Callers check
    bag_item_count first.
    """
    bag_ids = {b['bag_id'] for b in _inventory_bags(char)}
    stacks = sorted((i for i in char.get('items', []) if i.get('code') == code and i.get('container') in bag_ids),
                    key=lambda i: int(i.get('count', 1)))
    touched = []
    for rec in stacks:
        if amount <= 0:
            break
        have = int(rec.get('count', 1))
        take = min(have, amount)
        amount -= take
        left = have - take
        if left:
            if left > 1:
                rec['count'] = left
            else:
                rec.pop('count', None)
            touched.append(dict(rec))
        else:
            char['items'].remove(rec)
            touched.append(dict(rec, count=0))
    return touched
