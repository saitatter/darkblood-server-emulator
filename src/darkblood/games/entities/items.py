"""Items and bag containers (client structs 0x00A53F50 / 0x00A1EC30)."""
from __future__ import annotations

from dataclasses import dataclass
from typing import Any, ClassVar, Dict, List, Mapping, Optional, Sequence, Tuple, Union

from darkblood.core.hashing import jhash
from darkblood.core.serialization.jser import to_i32
from darkblood.core.serialization.wire import *  # noqa: F403
from darkblood.games.game_data.client_dict import item_max_durability, mark_items, mark_penalty_ids


EQUIPPED = 1  # item container id treated as "worn" by 0x008354D0
DEPOT_CONTAINER = 2  # item container id handled by JDepotMgr (0x009411A0) and skipped by inventory (0x008354D0)

# Owner for item records in incremental updates (2037, 2039, 2043, rewards,
# shop). Per-item apply 0x008354D0 ignores a record whose i64 owner (+0xAB)
# differs from the inventory owner 0x007F9330 unless either is -1.
UPDATE_OWNER = -1


# Item dye block (10 bytes, reader 0x00A49BB0), same layout as DyeBlock of 2211:
# u16 part (0xFFFF = undyed), +2 ARGB colour, +6 effect id. AdjustDyeingToMesh
# (0x00828CF0) colours the mesh from +2 through 0x00825CD0 (alpha 0 = no dye);
# the coloring page reads +6 for an already dyed part. The 2210 request carries
# the effect and colour the other way round (see DyeInfo).
# The item keeps two at +0x0C: Dyeing_out (position 0) and Dyeing_in (position 1)
# (names from the Lua export 0x00785D00); +0x6B holds the same pair for LookItemID.
# The constructor 0x004AAA00 fills unused blocks with 0xFF bytes.
NO_DYE = (0xFFFF, 0xFFFFFFFF, 0xFFFFFFFF)
ITEM_DYE_POSITIONS = 2


@dataclass
class ItemDye(WireMessage):
    part: u16 = 0xFFFF
    color: h32 = 0xFFFFFFFF
    effect: h32 = 0xFFFFFFFF


def item_dye_blocks(dyes: Optional[Mapping[Union[str, int], Sequence[int]]]) -> List[ItemDye]:
    """Stored dyes ({position: [part, color, effect]}) -> the +0x0C array.

    None (never dyed) sends an empty array; a dict, even an empty one after a
    Dye Removal, sends both blocks so removed colours go back to 0xFF defaults.
    """
    if dyes is None:
        return []
    blocks = []
    for pos in range(ITEM_DYE_POSITIONS):
        part, color, effect = dyes.get(str(pos)) or dyes.get(pos) or NO_DYE
        blocks.append(ItemDye(part, color & 0xFFFFFFFF, effect & 0xFFFFFFFF))
    return blocks


def rune_options(code: str, uid: int, stored: Optional[Mapping[str, Any]] = None) -> Tuple[int, float, int, float]:
    """(MarkAdvanID, MarkAdvanRate, MarkPenalID, MarkPenalRate) of a rune, or the -1 defaults.

    Field names from the Lua item builder (0x006741F0): +0x7F MarkAdvanID,
    +0x83 MarkAdvanRate, +0x87 MarkPenalID, +0x8B MarkPenalRate; ids are
    jhash of DictMark AdvantageID / PenaltyID (record type 0 / 1, 0x009D3050).
    The Rune Slate draws each slot from both records (0x00723CD0), so a rune
    with -1 ids shows an empty slot. The advantage is the item's AdjValue.
    HYPOTHESIS: the penalty is a per-item roll (stored as `mark`); without one
    it is picked by uid. The rate meaning is unrecovered; 1.0 is sent.
    """
    info = mark_items().get(code) if code else None
    if info is None:
        return -1, -1.0, -1, -1.0
    stored = stored or {}
    penalties = mark_penalty_ids()
    adv = stored.get('adv') or info[1]
    pnt = stored.get('pnt') or (penalties[int(uid) % len(penalties)] if penalties else '')
    return (jhash(adv) & 0xFFFFFFFF if adv else -1, float(stored.get('adv_rate', 1.0)),
            jhash(pnt) & 0xFFFFFFFF if pnt else -1, float(stored.get('pnt_rate', 1.0)))


@dataclass
class Item(WireMessage):
    """Item struct 0x00A53F50 (0xE4 bytes in memory), used by 2007, 2077, 2116...

    Base field names come from the Lua item builder 0x006741F0: +0 Amount,
    +2 UpgStep, +4 Quality (sent 0 = base tier), +6 RCHold, +7 Durability (f32).
    Empty cells (vacated slot in a move/equip diff) encode uid -1 / code -1
    per the outer constructor 0x004AAB20.
    """
    code: str
    uid: i64
    owner: i64 = -1
    container: i64 = -1
    slot: u8 = 0
    count: u16 = 1
    durability: Optional[float] = None  # None -> the item's max Durability from the client tables
    upgrade: Optional[int] = None       # None -> 0xFFFF (un-upgraded); 0..20 -> UpgStep
    quality: u16 = 0          # 0 = base tier (+4 Quality)
    dyes: Optional[dict] = None         # {position: [part, color, effect]}; 0 Dyeing_out, 1 Dyeing_in
    rand_attrs: Optional[list] = None   # rolled RandomAttribute effect hashes (+0x32, reader 0x004D6E60)
    mark: Optional[dict] = None         # rune options {adv, adv_rate, pnt, pnt_rate} (see rune_options)

    _WIRE_LAYOUT: ClassVar[tuple] = (
        Computed(Array[ItemDye], lambda s: item_dye_blocks(s.dyes)),  # +0x0C Dyeing_out/in (0x00A4B250)
        Const(EmptyArray),                      # +0x6B Dyeing_out/in_Look (0x00A4B250)
        'count',                                # +0 Amount
        Computed(u16, lambda s: (int(s.upgrade) & 0xFFFF) if s.upgrade is not None else 0xFFFF),  # +2 UpgStep
        Computed(u16, lambda s: int(s.quality) & 0xFFFF),  # +4 Quality (0 = base tier)
        Computed(f32, lambda s: s.current_durability()),  # +7 Durability
        Const(boolean, False),                  # +6 RCHold
        Const(u16, 0xFFFF),                     # +0x20
        Const(EmptyVector),                     # +0x22 (0x0084FC60)
        Computed(Vector[h32], lambda s: [int(v) & 0xFFFFFFFF for v in s.rand_attrs or []]),  # +0x32 random effects
        Const(u32, 0),                          # +0x97
        Const(i64, 0),                          # +0x9B
        Const(i64, 0),                          # +0xA3 time64
        Const(boolean, False),                  # 0x00A53630.bool
        Const(EmptyVector),                     # 0x00A53630.vector
        Const(EmptyVector),                     # +0x53
        Const(i32, -1),                         # +0x63
        Const(i32, -1),                         # +0x67
        Computed(h32, lambda s: rune_options(s.code, s.uid, s.mark)[0] & 0xFFFFFFFF),  # +0x7F MarkAdvanID
        Computed(f32, lambda s: rune_options(s.code, s.uid, s.mark)[1]),  # +0x83 MarkAdvanRate
        Computed(h32, lambda s: rune_options(s.code, s.uid, s.mark)[2] & 0xFFFFFFFF),  # +0x87 MarkPenalID
        Computed(f32, lambda s: rune_options(s.code, s.uid, s.mark)[3]),  # +0x8B MarkPenalRate
        Const(i32, -1),                         # +0x8F
        Const(i32, -1),                         # +0x93
        Const(u8, 0),                           # +0x0B
        'owner',                                # +0xAB owner character UID
        Computed(i64, lambda s: s.uid if s.code else -1),
        Computed(h32, lambda s: (jhash(s.code) & 0xFFFFFFFF) if s.code else 0xFFFFFFFF),
        'container',                            # +0xBF container
        'slot',                                 # +0xC7 slot index
        Const(wstr, ''),                        # +0xC8
    )

    def current_durability(self) -> float:
        maximum = item_max_durability(self.code)
        max_cap = float(int(maximum)) if maximum is not None else None
        if self.durability is not None:
            val = float(self.durability)
            return min(val, max_cap) if max_cap is not None else val
        return max_cap if max_cap is not None else 100.0


@dataclass
class Bag(WireMessage):
    """Container entry of the 2007 bag vector (0x00558010 -> 0x005499F0 -> 0x00A1EC30, 0x2F bytes)."""
    bag_id: i64 = -1
    code: int = -1  # int hash, or item id string (hashed)
    b28: u8 = 0
    b29: u8 = 0
    w2a: u16 = 0xFFFF
    f2c: bool = False
    f2d: bool = False
    f2e: bool = True
    name: wstr = ''

    _WIRE_LAYOUT: ClassVar[tuple] = (
        'bag_id',
        Computed(i32, lambda s: to_i32(jhash(s.code)) if isinstance(s.code, str)
                 else (to_i32(s.code) if s.code != -1 else -1)),
        'name',
        'b28',
        'b29',
        'w2a',
        'f2c',
        'f2d',
        'f2e',
    )


def vacated_slot(container: int, slot: int, owner: int = UPDATE_OWNER) -> Item:
    """Zero-count record that clears a bag or equipment cell on the client."""
    return Item(owner=owner, uid=0, code='', container=container, slot=slot, count=0)


def take_from_stack(items: List[Dict[str, Any]], record: Dict[str, Any], amount: int = 1) -> Item:
    """Remove `amount` units of the stored `record`; at zero it leaves `items`.
    Returns the wire update for the cell (the stack, or vacated_slot)."""
    left = int(record.get('count', 1)) - int(amount)
    if left <= 0:
        items.remove(record)
        return vacated_slot(record.get('container', 1), record.get('slot', 0))
    record['count'] = left
    return Item(owner=UPDATE_OWNER, **record)
