"""Pet data from pet.lua and the feed items: satiety, forms, levels."""
from typing import Any, Dict
import re
from functools import lru_cache

from darkblood.games.game_data.loader import (
    bundled_asset,
    tsv_rows,
    _env_override,
    _top_entries,
    data_root,
)


PET_FEED_TYPES = {41: 'normal', 42: 'special'}  # item Type of pet feeds (Petfn / Petfc delay)


# DictPet:LoadPetSatiety defaults (pet.lua), used when neither the asset nor the Lua is present.
PET_SATIETY_DEFAULTS = {'Max': 150, 'Burst': 140, 'BurstCash': 110, 'Consume': 1, 'Summon': 1,
                        'BurstBuff': '1notsk', 'CashBurstBuff': '2notsk'}


@lru_cache(maxsize=None)
def pet_energy() -> Dict[str, Dict[str, Any]]:
    """{'satiety': DictPet:LoadPetSatiety entry, 'feeds': {ItemID: {'energy', 'kind'}}}.

    Max is the energy cap (150). Burst Mode needs Burst (140) energy, or BurstCash
    (110) when the pet ate special feed (bCashFood); the client picks the
    threshold by that flag (0x00A773B0: cash ? cfg+0x40 : cfg+0x3E). Feeds are
    the Type 41 (normal, 2480) / 42 (special, 2482) items; AdjValue is the energy
    they restore.
    """
    override = _env_override('pet.lua')
    sat_tsv = bundled_asset('game/pets/pet_satiety.tsv', override)
    feeds_tsv = bundled_asset('game/pets/pet_feeds.tsv', override)
    if sat_tsv and feeds_tsv:
        satiety_out: Dict[str, Any] = {}
        for r in tsv_rows(sat_tsv):
            if len(r) >= 2:
                satiety_out[r[0]] = int(r[1]) if r[1].lstrip('-').isdigit() else r[1]
        feeds_out = {
            r[0]: {'energy': int(r[1]), 'kind': r[2]}
            for r in tsv_rows(feeds_tsv) if len(r) >= 3
        }
        return {'satiety': satiety_out, 'feeds': feeds_out}
    from darkblood.games.game_data.loader import lua_table
    satiety = dict(PET_SATIETY_DEFAULTS)
    pet_lua = data_root() / 'pet.lua'
    if pet_lua.is_file():
        rows = lua_table(pet_lua.read_text(encoding='utf-8', errors='replace'), 'DictPet:LoadPetSatiety')
        if isinstance(rows, list) and rows and isinstance(rows[0], dict):
            satiety.update(rows[0])
    feeds = {}
    for name in ('item_disposable.lua', 'item_cash.lua'):
        path = data_root() / name
        if not path.is_file():
            continue
        for entry in _top_entries(path.read_text(encoding='utf-8', errors='replace')):
            kind = re.search(r'\n\s*Type = (\d+)', entry)
            iid = re.search(r'ItemID = "([^"]+)"', entry)
            adj = re.search(r'\bAdjValue = (\d+)', entry)
            if kind and iid and adj and int(kind.group(1)) in PET_FEED_TYPES:
                feeds[iid.group(1)] = {'energy': int(adj.group(1)), 'kind': PET_FEED_TYPES[int(kind.group(1))]}
    return {'satiety': satiety, 'feeds': feeds}


@lru_cache(maxsize=None)
def pet_forms() -> Dict[str, Dict[str, Any]]:
    """{ID: {'demand_pet', 'demand_lv', 'demand_ar', 'type', 'skills'}} from DictPet:LoadPet (pet.lua).

    An evolution (2484) turns a pet of form DemandPet into one of the forms that
    name it, when the pet has DemandLv and the player DemandAr; SkillID lists the
    new form's pet skills (2485 vecSkill, PetInfo +0x31).
    """
    tsv = bundled_asset('game/pets/pet_forms.tsv', _env_override('pet.lua'))
    if tsv:
        return {
            r[0]: {
                'demand_pet': r[1],
                'demand_lv': int(r[2]),
                'demand_ar': int(r[3]),
                'type': int(r[4]),
                'skills': [int(s) for s in r[5].split(',')] if len(r) >= 6 and r[5] else [],
            }
            for r in tsv_rows(tsv) if len(r) >= 5
        }
    from darkblood.games.game_data.loader import lua_table
    path = data_root() / 'pet.lua'
    if not path.is_file():
        return {}
    rows = lua_table(path.read_text(encoding='utf-8', errors='replace'), 'DictPet:LoadPet')
    out = {}
    for row in rows if isinstance(rows, list) else []:
        if not isinstance(row, dict) or 'ID' not in row:
            continue
        skills = row.get('SkillID') or []
        out[row['ID']] = {
            'demand_pet': row.get('DemandPet', ''),
            'demand_lv': int(row.get('DemandLv', 0)),
            'demand_ar': int(row.get('DemandAr', 0)),
            'type': int(row.get('Type', -1)),
            'skills': [int(x) for x in (skills if isinstance(skills, list) else [])],
        }
    return out


@lru_cache(maxsize=None)
def pet_level_exp() -> Dict[int, float]:
    """{level: UPExp} from DictPet:LoadPetStat (pet.lua): EXP to reach the next level, Lv 1..80.

    The pet curve matches the character curve only at low levels (Lv 59: pet
    3,791,811 vs character 2,353,181,997,883), so pet EXP uses its own table.
    """
    tsv = bundled_asset('game/pets/pet_level_exp.tsv', _env_override('pet.lua'))
    if tsv:
        return {int(r[0]): float(r[1]) for r in tsv_rows(tsv) if len(r) >= 2}
    from darkblood.games.game_data.loader import lua_table
    path = data_root() / 'pet.lua'
    if not path.is_file():
        return {}
    rows = lua_table(path.read_text(encoding='utf-8', errors='replace'), 'DictPet:LoadPetStat')
    return {int(r['Lv']): float(r.get('UPExp', 0)) for r in rows if isinstance(r, dict) and 'Lv' in r}


def pet_max_level() -> int:
    """Highest pet level in DictPet:LoadPetStat (80); 80 when the table is missing."""
    table = pet_level_exp()
    return max(table) if table else 80
