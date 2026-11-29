"""Cash item table, cash packages and random boxes (item_cash.lua, item groups)."""
from typing import Dict, List, Tuple, TypedDict
import re
from functools import lru_cache

from darkblood.games.game_data.loader import (
    bundled_asset,
    tsv_rows,
    _env_override,
    _section,
    _top_entries,
    data_root,
)


ENTRY_ITEM_RE = re.compile(r'"([^"]+)",\s*(-?\d+),\s*(-?\d+)')


class CashItem(TypedDict):
    type: int
    adj: str


class RandomBoxCriteria(TypedDict):
    base_class: int
    item_type: int
    lv_min: int
    lv_max: int
    grades: List[Tuple[float, int]]


@lru_cache(maxsize=None)
def cash_items() -> Dict[str, CashItem]:
    """{ItemID: {'type': int, 'adj': str}} for item_cash.lua DictItem:LoadItem entries."""
    override = _env_override('item_cash.lua')
    tsv = bundled_asset('game/economy/cash_items.tsv', override)
    if tsv:
        out: Dict[str, CashItem] = {}
        for parts in tsv_rows(tsv):
            if len(parts) >= 3:
                out[parts[0]] = {'type': int(parts[1]), 'adj': parts[2]}
        return out

    paths = [override] if override else [
        data_root() / name for name in ('item_cash.lua', 'item_randombox.lua', 'item_disposable.lua')
    ]
    out = {}
    for path in paths:
        if not path.exists():
            continue
        text = path.read_text(encoding='utf-8', errors='replace')
        pos = 0
        while True:
            section = _section(text[pos:], 'DictItem:LoadItem')
            if not section:
                break
            for entry in _top_entries(section):
                iid = re.search(r'ItemID = "([^"]+)"', entry)
                if not iid:
                    continue
                adj = re.search(r'AdjValue = "([^"]*)"', entry)
                typ = re.search(r'\bType = (\d+)', entry)
                # Keep all items from item_cash.lua (e.g. dyes without AdjValue), and
                # any item with an AdjValue from item_randombox.lua / item_disposable.lua.
                if path.name != 'item_cash.lua' and not (adj and adj.group(1)):
                    continue
                out[iid.group(1)] = {'type': int(typ.group(1)) if typ else -1,
                                     'adj': adj.group(1) if adj else ''}
            pos = text.find(section, pos) + len(section)
    return out


@lru_cache(maxsize=None)
def cash_packages() -> Dict[str, List[Tuple[str, int]]]:
    """{GroupID: [(ItemID, count)]} from DictItem:LoadPackage (PACKAGEnnn)."""
    override = _env_override('item_cash.lua')
    tsv = bundled_asset('game/economy/cash_packages.tsv', override)
    if tsv:
        out: Dict[str, List[Tuple[str, int]]] = {}
        for parts in tsv_rows(tsv):
            if len(parts) >= 3:
                out.setdefault(parts[0], []).append((parts[1], int(parts[2])))
        return out

    paths = [override] if override else [
        data_root() / name for name in ('item_cash.lua', 'item_disposable.lua')
    ]
    out = {}
    for path in paths:
        if not path.exists():
            continue
        text = path.read_text(encoding='utf-8', errors='replace')
        pos = 0
        while True:
            section = _section(text[pos:], 'DictItem:LoadPackage')
            if not section:
                break
            for entry in _top_entries(section):
                gid = re.search(r'GroupID = "([^"]+)"', entry)
                if gid:
                    out[gid.group(1)] = [(i, int(n)) for i, n, _ in ENTRY_ITEM_RE.findall(entry)]
            pos = text.find(section, pos) + len(section)
    return out


@lru_cache(maxsize=None)
def random_boxes() -> Tuple[Dict[str, List[Tuple[float, List[str]]]], Dict[str, List[Tuple[str, int]]]]:
    """(states, groups) from DictRandomBox: states = {RandomID: [(prob, [GroupID])]},
    groups = {GroupID: [(ItemID, count)]}."""
    override = _env_override('item_cash.lua')
    st_tsv = bundled_asset('game/items/random_box_states.tsv', override)
    gr_tsv = bundled_asset('game/items/random_box_groups.tsv', override)
    if st_tsv and gr_tsv:
        states: Dict[str, List[Tuple[float, List[str]]]] = {}
        for r in tsv_rows(st_tsv):
            if len(r) >= 3:
                states.setdefault(r[0], []).append((float(r[1]), r[2].split(',') if r[2] else []))
        groups: Dict[str, List[Tuple[str, int]]] = {}
        for r in tsv_rows(gr_tsv):
            if len(r) >= 3:
                groups.setdefault(r[0], []).append((r[1], int(r[2])))
        return states, groups

    paths = [override] if override else [
        data_root() / name for name in ('item_cash.lua', 'item_randombox.lua')
    ]
    groups = {}
    states = {}
    for path in paths:
        if not path.exists():
            continue
        text = path.read_text(encoding='utf-8', errors='replace')
        pos = 0
        while True:
            section = _section(text[pos:], 'DictRandomBox:LoadRandomBoxGroup')
            if not section:
                break
            for entry in _top_entries(section):
                gid = re.search(r'GroupID = "([^"]+)"', entry)
                if gid:
                    groups[gid.group(1)] = [(i, int(n)) for i, n, _ in ENTRY_ITEM_RE.findall(entry)]
            pos = text.find(section, pos) + len(section)
        pos = 0
        while True:
            section = _section(text[pos:], 'DictRandomBox:LoadRandomBoxState')
            if not section:
                break
            for entry in _top_entries(section):
                rid = re.search(r'RandomID = "([^"]+)"', entry)
                if not rid:
                    continue
                grades = []
                for grade in 'NSRUM':
                    prob = re.search(r'\b%s_Item_Prob = ([0-9.eE+-]+)' % grade, entry)
                    glist = re.findall(r'\b%s_ItemGroup = \{([^}]*)\}' % grade, entry)
                    names = re.findall(r'"([^"]+)"', ' '.join(glist))
                    if prob and float(prob.group(1)) > 0 and names:
                        grades.append((float(prob.group(1)), names))
                states[rid.group(1)] = grades
            pos = text.find(section, pos) + len(section)
    return states, groups


@lru_cache(maxsize=None)
def random_box_criteria() -> Dict[str, RandomBoxCriteria]:
    """{RandomID: {'base_class', 'item_type', 'lv_min', 'lv_max', 'grades': [(prob, grade)]}}.

    LoadRandomBoxState entries with BaseClass/ItemType have empty *_ItemGroup
    lists: the box rolls a grade (N S R U M = 0..4, from *_Item_Prob) and
    yields an item_equip*.lua item of that ItemType (0 weapon, 1 armour,
    2 accessory) and level range. BaseClass 0..5 indexes DemandBClass; -2 is
    the opener's class. Upg_Prob / upg_*_Prob are not applied yet.
    """
    tsv = bundled_asset('game/items/random_box_criteria.tsv', _env_override('item_cash.lua'))
    if tsv:
        out_tsv: Dict[str, RandomBoxCriteria] = {}
        for r in tsv_rows(tsv):
            if len(r) >= 6:
                grades_list = [
                    (float(p), int(g))
                    for entry in (r[5].split(',') if r[5] else [])
                    for p, g in (entry.split(':', 1),)
                ]
                out_tsv[r[0]] = {
                    'base_class': int(r[1]),
                    'item_type': int(r[2]),
                    'lv_min': int(r[3]),
                    'lv_max': int(r[4]),
                    'grades': grades_list,
                }
        return out_tsv
    out: Dict[str, RandomBoxCriteria] = {}
    path = data_root() / 'item_randombox.lua'
    if not path.exists():
        return out
    text = path.read_text(encoding='utf-8', errors='replace')
    pos = 0
    while True:
        section = _section(text[pos:], 'DictRandomBox:LoadRandomBoxState')
        if not section:
            break
        for entry in _top_entries(section):
            rid = re.search(r'RandomID = "([^"]+)"', entry)
            base = re.search(r'\bBaseClass = (-?\d+)', entry)
            kind = re.search(r'\bItemType = (\d+)', entry)
            if not (rid and base and kind):
                continue
            lv_min = re.search(r'\bItemLvMin = (\d+)', entry)
            lv_max = re.search(r'\bItemLvMax = (\d+)', entry)
            grades = []
            for idx, grade in enumerate('NSRUM'):
                prob = re.search(r'\b%s_Item_Prob = ([0-9.eE+-]+)' % grade, entry)
                if prob and float(prob.group(1)) > 0:
                    grades.append((float(prob.group(1)), idx))
            out[rid.group(1)] = {
                'base_class': int(base.group(1)), 'item_type': int(kind.group(1)),
                'lv_min': int(lv_min.group(1)) if lv_min else 1,
                'lv_max': int(lv_max.group(1)) if lv_max else 99, 'grades': grades,
            }
        pos = text.find(section, pos) + len(section)
    return out
