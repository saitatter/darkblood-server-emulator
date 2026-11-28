"""Item prices, durabilities, starter gear, cash packages, random boxes and life water."""
import json
import re
from functools import lru_cache
from darkblood.games.game_data.loader import (
    bundled_asset,
    ASSETS_DIR, tsv_rows, _env_override, _section, _top_entries, data_root,
)


@lru_cache(maxsize=None)
def default_equipment():
    """Job -> [item ids] from DictItem:LoadDefaultEquipItem."""
    override = _env_override('defaultequipitem.lua')
    tsv = bundled_asset('starter_equipment.tsv', override)
    if tsv:
        out = {}
        for parts in tsv_rows(tsv):
            if len(parts) >= 2:
                out.setdefault(int(parts[0]), []).append(parts[1])
        return out

    path = override or (data_root() / 'defaultequipitem.lua')
    out, section, job, inside = {}, None, None, False
    if not path.exists():
        return out
    for line in path.read_text(encoding='utf-8', errors='replace').splitlines():
        if line.startswith('assert(DictItem:'):
            section = line[len('assert(DictItem:'):].split('(')[0]
            continue
        if section != 'LoadDefaultEquipItem':
            continue
        if line.startswith('    Job = '):
            job = int(line.split('=')[1].strip().rstrip(','))
            continue
        if line.startswith('    ItemList = {'):
            inside = True
            out[job] = []
            continue
        if inside:
            if line.startswith('    }'):
                inside = False
                continue
            m = NAME_RE.match(line)
            if m:
                out[job].append(m.group(1))
    return out


ITEM_FIELD_RE = re.compile(r'^ {4}(\w+) = (-?\d+),?$')

# Non-item_*.lua files that also hold DictItem:LoadItem tables (crafting
# materials and ores, fish and bait, arena potions, skill runes, monster
# cards). Only their LoadItem sections are items; the rest are recipes etc.
EXTRA_ITEM_FILES = ('making.lua', 'fishing.lua', 'arena.lua', 'mark.lua', 'monstercard.lua')


def _load_item_section_lines(lines):
    """Lines inside `assert(DictItem:LoadItem({ ... }), ...)` sections only."""
    out, inside = [], False
    for line in lines:
        if not inside:
            inside = 'DictItem:LoadItem({' in line and 'DictItem:LoadItem({})' not in line
            continue
        if line.startswith('})'):
            inside = False
            continue
        out.append(line)
    return out


@lru_cache(maxsize=None)
def item_int_fields():
    """{item id: {field: int}} for integer top-level fields (BuyPrice, SellPrice, BagSize, RepairPrice)."""
    tsv = ASSETS_DIR / 'item_fields.tsv'
    if tsv.is_file():
        out = {}
        for parts in tsv_rows(tsv):
            if len(parts) >= 4:
                out[parts[0]] = {
                    'BuyPrice': int(parts[1]),
                    'SellPrice': int(parts[2]),
                    'BagSize': int(parts[3]),
                    'RepairPrice': int(parts[4]) if len(parts) >= 5 else 0,
                }
        return out

    out = {}
    root = data_root()
    if not root.exists():
        return out
    paths = sorted(root.glob('item_*.lua')) + [root / name for name in EXTRA_ITEM_FILES]
    for path in paths:
        if not path.is_file():
            continue
        item_id = None
        fields = {}
        lines = path.read_text(encoding='utf-8', errors='replace').splitlines()
        if path.name in EXTRA_ITEM_FILES:
            lines = _load_item_section_lines(lines)
        for line in lines:
            if line.startswith('  {'):
                if item_id is not None and fields:
                    out.setdefault(item_id, {}).update(fields)
                item_id = None
                fields = {}
                continue
            if line.startswith('  }'):
                if item_id is not None and fields:
                    out.setdefault(item_id, {}).update(fields)
                item_id = None
                fields = {}
                continue
            m = ITEM_ID_RE.match(line)
            if m:
                item_id = m.group(1)
                continue
            m = ITEM_FIELD_RE.match(line)
            if m:
                fields[m.group(1)] = int(m.group(2))
        if item_id is not None and fields:
            out.setdefault(item_id, {}).update(fields)
    return out


def item_field(code: str, name: str, default=None):
    """One integer field of an item's dictionary entry (see item_int_fields)."""
    return item_int_fields().get(code, {}).get(name, default)


ITEM_EQUIP_FILES = ('item_equip1_15lv.lua', 'item_equip20_27lv.lua', 'item_equip30_37lv.lua',
                    'item_equip40_47lv.lua', 'item_equip50_57lv.lua')


DURABILITY_RE = re.compile(r'^ {4}Durability = ([\d.]+),?$')


ITEM_ID_RE = re.compile(r'^ {4}ItemID = "([^"]+)",?$')


@lru_cache(maxsize=None)
def item_durabilities():
    """Returns {item id: max Durability} truncated to integer as the client loads it into short (+0xBE)."""
    tsv = ASSETS_DIR / 'item_durabilities.tsv'
    if tsv.is_file():
        out = {}
        for parts in tsv_rows(tsv):
            if len(parts) >= 2:
                out[parts[0]] = float(int(float(parts[1])))
        return out

    out = {}
    for name in ITEM_EQUIP_FILES:
        path = data_root() / name
        if not path.exists():
            continue
        durability = None
        for line in path.read_text(encoding='utf-8', errors='replace').splitlines():
            if line.startswith('  {'):
                durability = None
                continue
            m = DURABILITY_RE.match(line)
            if m:
                # Client stores dict max durability in a 16-bit short (+0xBE), truncating decimals.
                durability = float(int(float(m.group(1))))
                continue
            m = ITEM_ID_RE.match(line)
            if m and durability is not None:
                out[m.group(1)] = durability
    return out


def item_max_durability(code: str):
    """Max durability of an equipment item, or None when the table lacks it."""
    return item_durabilities().get(code)


@lru_cache(maxsize=1)
def life_water_prices():
    """{level: [step0, step1, step2, step3, step4]} AR costs from DictDunPenalty:LoadLifeWater."""
    tsv = ASSETS_DIR / 'life_water.tsv'
    if tsv.is_file():
        out = {}
        for parts in tsv_rows(tsv):
            if len(parts) >= 6:
                out[int(parts[0])] = [int(x) for x in parts[1:6]]
        return out
    path = data_root() / 'dungeonpenalty.lua'
    if not path.is_file():
        return {}
    text = path.read_text(encoding='utf-8', errors='replace')
    m = re.search(r'LoadLifeWater\(\{(.*)\}\)', text, re.S)
    if not m:
        return {}
    out = {}
    for lv_s, step_s in re.findall(r'LV = (\d+),\s*step = \{([^}]+)\}', m.group(1)):
        nums = [int(x) for x in re.findall(r'\d+', step_s)]
        if len(nums) >= 5:
            out[int(lv_s)] = nums[:5]
    return out


TUTORIAL_REWARD_RE = re.compile(r'\{RewardItemAmount = (\d+), RewardItemID = "([^"]+)"\}')


@lru_cache(maxsize=None)
def tutorial_rewards():
    """{'complete': [(item, n)], 'skip': [(item, n)]}."""
    override = _env_override('tutorialreward.lua')
    tsv = bundled_asset('tutorial_rewards.tsv', override)
    if tsv:
        out = {'complete': [], 'skip': []}
        for parts in tsv_rows(tsv):
            if len(parts) >= 3:
                out.setdefault(parts[0], []).append((parts[1], int(parts[2])))
        return out

    out = {'complete': [], 'skip': []}
    path = override or (data_root() / 'tutorialreward.lua')
    if not path.exists():
        return out
    text = path.read_text(encoding='utf-8', errors='replace')
    for key, loader in (('complete', 'CompleteLoad'), ('skip', 'SkipLoad')):
        start = text.find('DictTutorialReward:%s({' % loader)
        if start == -1:
            continue
        end = text.find('}),', start)
        out[key] = [(item, int(n)) for n, item in TUTORIAL_REWARD_RE.findall(text[start:end])]
    return out


ENTRY_ITEM_RE = re.compile(r'"([^"]+)",\s*(-?\d+),\s*(-?\d+)')


@lru_cache(maxsize=None)
def cash_items():
    """{ItemID: {'type': int, 'adj': str}} for item_cash.lua DictItem:LoadItem entries."""
    override = _env_override('item_cash.lua')
    tsv = bundled_asset('cash_items.tsv', override)
    if tsv:
        out = {}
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
def cash_packages():
    """{GroupID: [(ItemID, count)]} from DictItem:LoadPackage (PACKAGEnnn)."""
    override = _env_override('item_cash.lua')
    tsv = bundled_asset('cash_packages.tsv', override)
    if tsv:
        out = {}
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
def random_boxes():
    """(states, groups) from DictRandomBox: states = {RandomID: [(prob, [GroupID])]},
    groups = {GroupID: [(ItemID, count)]}."""
    override = _env_override('item_cash.lua')
    json_path = bundled_asset('random_boxes.json', override)
    if json_path:
        data = json.loads(json_path.read_text(encoding='utf-8'))
        states = {}
        for rid, grades in data.get('states', {}).items():
            states[rid] = [
                (float(g['prob']), g['groups']) if isinstance(g, dict) else (float(g[0]), list(g[1]))
                for g in grades
            ]
        groups = {}
        for gid, items in data.get('groups', {}).items():
            groups[gid] = [(item, int(cnt)) for item, cnt in items]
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
def random_box_criteria():
    """{RandomID: {'base_class', 'item_type', 'lv_min', 'lv_max', 'grades': [(prob, grade)]}}.

    LoadRandomBoxState entries with BaseClass/ItemType have empty *_ItemGroup
    lists: the box rolls a grade (N S R U M = 0..4, from *_Item_Prob) and
    yields an item_equip*.lua item of that ItemType (0 weapon, 1 armour,
    2 accessory) and level range. BaseClass 0..5 indexes DemandBClass; -2 is
    the opener's class. Upg_Prob / upg_*_Prob are not applied yet.
    """
    json_path = bundled_asset('random_boxes.json', _env_override('item_cash.lua'))
    if json_path:
        data = json.loads(json_path.read_text(encoding='utf-8'))
        if 'criteria' in data:
            return {rid: dict(c, grades=[(float(p), int(g)) for p, g in c['grades']])
                    for rid, c in data['criteria'].items()}
    out = {}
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


@lru_cache(maxsize=None)
def equip_base_class_masks():
    """{ItemID: DemandBClass} (7 chars, one per base class) for equipment entries."""
    tsv = ASSETS_DIR / 'equip_index.tsv'
    if tsv.is_file():
        rows = list(tsv_rows(tsv))
        if rows and all(len(r) >= 5 for r in rows):
            return {r[0]: r[4] for r in rows}
    out = {}
    for name in ITEM_EQUIP_FILES:
        path = data_root() / name
        if not path.exists():
            continue
        for entry in _top_entries(path.read_text(encoding='utf-8', errors='replace')):
            iid = re.search(r'ItemID = "([^"]+)"', entry)
            cls = re.search(r'DemandBClass = "([01]+)"', entry)
            if iid:
                out[iid.group(1)] = cls.group(1) if cls else ''
    return out


@lru_cache(maxsize=None)
def equip_index():
    """[(ItemID, Grade, DemandLv, Demand1Class)] for equipment entries."""
    tsv = ASSETS_DIR / 'equip_index.tsv'
    if tsv.is_file():
        out = []
        for parts in tsv_rows(tsv):
            if len(parts) >= 4:
                out.append((parts[0], int(parts[1]), int(parts[2]), parts[3]))
        return out

    out = []
    for name in ITEM_EQUIP_FILES:
        path = data_root() / name
        if not path.exists():
            continue
        for entry in _top_entries(path.read_text(encoding='utf-8', errors='replace')):
            iid = re.search(r'ItemID = "([^"]+)"', entry)
            if not iid:
                continue
            grade = re.search(r'\bGrade = (\d+)', entry)
            lv = re.search(r'\bDemandLv = (\d+)', entry)
            cls = re.search(r'Demand1Class = "([01]+)"', entry)
            out.append((iid.group(1), int(grade.group(1)) if grade else 0,
                        int(lv.group(1)) if lv else 1, cls.group(1) if cls else ''))
    return out



OVERLAP_RE = re.compile(r'\{([^{}]*)\}')
OVERLAP_FIELD_RE = re.compile(r'(\w+) = "?([^",\n]*)"?')


@lru_cache(maxsize=None)
def item_overlap_rules():
    """[(code prefix, max stack)] from DictItem:LoadOverlap, longest prefix first.

    item_overlap.lua keys each rule by CodeID + SubID, the leading characters of
    an ItemID (IMnr20N -> "I" + "Mnr", Count 1000). Count is the stack size.
    """
    override = _env_override('item_overlap.lua')
    tsv = bundled_asset('item_overlap.tsv', override)
    rules = []
    if tsv:
        rules = [(parts[0], int(parts[1])) for parts in tsv_rows(tsv) if len(parts) >= 2]
    else:
        path = override or (data_root() / 'item_overlap.lua')
        if path.exists():
            text = path.read_text(encoding='utf-8', errors='replace')
            for block in OVERLAP_RE.findall(text):
                fields = dict(OVERLAP_FIELD_RE.findall(block))
                if 'CodeID' in fields and 'Count' in fields:
                    rules.append((fields['CodeID'] + fields.get('SubID', ''), int(fields['Count'])))
    return sorted(set(rules), key=lambda r: (-len(r[0]), r[0]))


def item_stack_limit(code: str):
    """Max stack size of an item from item_overlap.lua, or None when no rule matches."""
    for prefix, count in item_overlap_rules():
        if code.startswith(prefix):
            return max(1, count)
    return None


PET_FEED_TYPES = {41: 'normal', 42: 'special'}  # item Type of pet feeds (Petfn / Petfc delay)
# DictPet:LoadPetSatiety defaults (pet.lua), used when neither the asset nor the Lua is present.
PET_SATIETY_DEFAULTS = {'Max': 150, 'Burst': 140, 'BurstCash': 110, 'Consume': 1, 'Summon': 1,
                        'BurstBuff': '1notsk', 'CashBurstBuff': '2notsk'}


@lru_cache(maxsize=None)
def pet_energy():
    """{'satiety': DictPet:LoadPetSatiety entry, 'feeds': {ItemID: {'energy', 'kind'}}}.

    Max is the energy cap (150). Burst Mode needs Burst (140) energy, or BurstCash
    (110) when the pet ate special feed (bCashFood); the client picks the
    threshold by that flag (0x00A773B0: cash ? cfg+0x40 : cfg+0x3E). Feeds are
    the Type 41 (normal, 2480) / 42 (special, 2482) items; AdjValue is the energy
    they restore.
    """
    json_path = bundled_asset('pet_energy.json', _env_override('pet.lua'))
    if json_path:
        return json.loads(json_path.read_text(encoding='utf-8'))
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
def pet_forms():
    """{ID: {'demand_pet', 'demand_lv', 'demand_ar', 'type', 'skills'}} from DictPet:LoadPet (pet.lua).

    An evolution (2484) turns a pet of form DemandPet into one of the forms that
    name it, when the pet has DemandLv and the player DemandAr; SkillID lists the
    new form's pet skills (2485 vecSkill, PetInfo +0x31).
    """
    json_path = bundled_asset('pet_forms.json', _env_override('pet.lua'))
    if json_path:
        return json.loads(json_path.read_text(encoding='utf-8'))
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
def pet_level_exp():
    """{level: UPExp} from DictPet:LoadPetStat (pet.lua): EXP to reach the next level, Lv 1..80.

    The pet curve matches the character curve only at low levels (Lv 59: pet
    3,791,811 vs character 2,353,181,997,883), so pet EXP uses its own table.
    """
    json_path = bundled_asset('pet_level_exp.json', _env_override('pet.lua'))
    if json_path:
        return {int(k): float(v) for k, v in json.loads(json_path.read_text(encoding='utf-8')).items()}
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


DYE_KINDS = {0: 'weapon', 1: 'avatar', 2: 'hair', 3: 'skin', 4: 'mount', 5: 'pet'}  # dye item Type
DYE_REMOVAL_PATTERN = 4  # ColorPattern of the "... Dye Removal" items


@lru_cache(maxsize=None)
def dye_items():
    """{ItemID: {'kind', 'pattern'}} for dye items (ColorPattern in item_cash/item_disposable.lua).

    Type picks what the dye colours (DYE_KINDS); ColorPattern 4 marks the removal
    items (Item_IdyeW1Cash23 "Weapon Dye Removal", ...), 0..3 the colour patterns.
    """
    json_path = bundled_asset('dye_items.json', _env_override('item_cash.lua'))
    if json_path:
        return json.loads(json_path.read_text(encoding='utf-8'))
    out = {}
    for name in ('item_cash.lua', 'item_disposable.lua'):
        path = data_root() / name
        if not path.is_file():
            continue
        for entry in _top_entries(path.read_text(encoding='utf-8', errors='replace')):
            iid = re.search(r'ItemID = "([^"]+)"', entry)
            pattern = re.search(r'\bColorPattern = (\d+)', entry)
            kind = re.search(r'\n\s*Type = (\d+)', entry)
            if iid and pattern and kind:
                out[iid.group(1)] = {'kind': DYE_KINDS.get(int(kind.group(1)), kind.group(1)),
                                     'pattern': int(pattern.group(1))}
    return out


@lru_cache(maxsize=None)
def random_attributes():
    """{'items': {ItemID: GroupID}, 'groups': {GroupID: [[effect, ...] per slot]}}.

    Equipment with RandomAttribute = "REG..." gets one effect per slot of its
    group: DictItem:LoadRandomAttribute lists the same GroupID once per slot,
    each with the "REF..." effects it can roll. The item keeps the rolled effect
    hashes in its +0x32 vector<u32> (reader 0x004D6E60); while that vector is
    empty the tooltip (0x00687012) prints UI_1355 "Effect when worn: Undecided"
    once per slot. No weights are given, so a slot's effects are equally likely.
    """
    json_path = bundled_asset('random_attributes.json', _env_override('item_equip1_15lv.lua'))
    if json_path:
        return json.loads(json_path.read_text(encoding='utf-8'))
    from darkblood.games.game_data.loader import lua_tables
    items, groups = {}, {}
    for name in ITEM_EQUIP_FILES:
        path = data_root() / name
        if not path.exists():
            continue
        text = path.read_text(encoding='utf-8', errors='replace')
        for row in lua_tables(text, 'DictItem:LoadRandomAttribute'):
            if isinstance(row, dict) and row.get('GroupID'):
                groups.setdefault(row['GroupID'], []).append(list(row.get('RandomAttribute') or []))
        for entry in _top_entries(text):
            iid = re.search(r'ItemID = "([^"]+)"', entry)
            group = re.search(r'\bRandomAttribute = "([^"]+)"', entry)
            if iid and group:
                items[iid.group(1)] = group.group(1)
    return {'items': items, 'groups': groups}


@lru_cache(maxsize=None)
def mark_items():
    """{rune item id: (Type, AdjValue)} from mark.lua DictItem:LoadItem.

    Type 1 = 151 skill runes, 0 = 30 runes; it matches the Type of the
    DictMark:LoadSlot slot the rune may sit in (see characters.MARK_SLOTS).
    AdjValue is the rune's DictMark:LoadAdvantage id (item +0x7F MarkAdvanID).
    """
    override = _env_override('mark.lua')
    tsv = bundled_asset('mark_items.tsv', override)
    if tsv:
        return {r[0]: (int(r[1]), r[2] if len(r) >= 3 else '') for r in tsv_rows(tsv) if len(r) >= 2}
    path = data_root() / 'mark.lua'
    if not path.is_file():
        return {}
    out = {}
    lines = _load_item_section_lines(path.read_text(encoding='utf-8', errors='replace').splitlines())
    for entry in re.split(r'\n  \{\n', '\n' + '\n'.join(lines)):
        iid = re.search(r'ItemID = "([^"]+)"', entry)
        kind = re.search(r'^ {4}Type = (\d+)', entry, re.M)
        adv = re.search(r'AdjValue = "([^"]+)"', entry)
        if iid and kind:
            out[iid.group(1)] = (int(kind.group(1)), adv.group(1) if adv else '')
    return out


@lru_cache(maxsize=None)
def mark_penalty_ids():
    """PenaltyID list of mark.lua DictMark:LoadPenalty, in file order (Pnt000..Pnt009)."""
    override = _env_override('mark.lua')
    tsv = bundled_asset('mark_penalties.tsv', override)
    if tsv:
        return [r[0] for r in tsv_rows(tsv) if r and r[0]]
    path = data_root() / 'mark.lua'
    if not path.is_file():
        return []
    return re.findall(r'PenaltyID = "([^"]+)"', path.read_text(encoding='utf-8', errors='replace'))


def mark_item_types():
    """{rune item id: Type} (see mark_items)."""
    return {iid: kind for iid, (kind, _) in mark_items().items()}
