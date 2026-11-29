"""Monster stats, loot tables, money drops, dungeon maps and gate listings."""
from typing import Any, Dict, List, Optional, Sequence, Tuple, TypedDict
import re
from functools import lru_cache
from darkblood.core.hashing import jhash
from darkblood.games.game_data.loader import (
    bundled_asset,
    ASSETS_DIR, tsv_rows, _env_override, _section, _top_entries, data_root,
)


class Monster(TypedDict):
    id: str
    hp: float
    lv: int
    exp: float
    drop_cnt: int


class LootRule(TypedDict):
    mon_id: str
    looting_id: str
    prob: float
    ave_hp: float
    adjust_hp: bool
    rotate: int


class Waypoint(TypedDict):
    square: str
    layer: int
    id: str
    id_hash: int
    name: str
    x: int
    y: int


class DungeonEntryRule(TypedDict):
    dungeon_id: str
    enter_item_id: str
    enter_item_amount: int
    enter_limit: int
    clear_limit: int
    is_citadel: bool


@lru_cache(maxsize=None)
def monsters() -> Dict[int, Monster]:
    """{jhash(ID) & 0xFFFFFFFF: {'id', 'exp', 'lv', 'drop_cnt'}} from monster.lua."""
    override = _env_override('monster.lua')
    tsv = bundled_asset('game/world/monsters.tsv', override)
    if tsv:
        out: Dict[int, Monster] = {}
        for parts in tsv_rows(tsv):
            if len(parts) >= 5:
                monster_id, hp_col, level_col, exp_col, drop_col = parts[:5]
                out[jhash(monster_id) & 0xFFFFFFFF] = {
                    'id': monster_id,
                    'hp': float(hp_col),
                    'lv': int(level_col),
                    'exp': float(exp_col),
                    'drop_cnt': int(drop_col),
                }
        return out

    path = override or (data_root() / 'monster.lua')
    if not path.exists():
        return {}
    out = {}
    for entry in _top_entries(path.read_text(encoding='utf-8', errors='replace')):
        mid = re.search(r'\bID = "([^"]+)"', entry)
        if not mid:
            continue
        exp = re.search(r'\bExp = ([0-9.]+)', entry)
        lv = re.search(r'\bLv = (\d+)', entry)
        drop = re.search(r'\bDropCnt = (\d+)', entry)
        hp = re.search(r'\bHP = ([0-9.]+)', entry)
        out[jhash(mid.group(1)) & 0xFFFFFFFF] = {
            'id': mid.group(1), 'exp': float(exp.group(1)) if exp else 0.0,
            'lv': int(lv.group(1)) if lv else 1, 'drop_cnt': int(drop.group(1)) if drop else 0,
            'hp': float(hp.group(1)) if hp else 0.0}
    return out


@lru_cache(maxsize=None)
def looting() -> Tuple[Dict[str, List[LootRule]], Dict[str, Tuple[str, List[str]]], Dict[str, List[str]]]:
    """Loot tables from itemlooting.lua (DictItemDrop).

    Returns (mon_looting, looting_items, groups):
      mon_looting   {DungeonID: [{'looting_id', 'prob', 'ave_hp', 'adjust_hp', 'rotate'}]}
      looting_items {LootingID: (OneItemID or '', [GroupID])}
      groups        {GroupID: [ItemID]}
    """
    override = _env_override('itemlooting.lua')
    mon_tsv = bundled_asset('game/world/looting_monsters.tsv', override)
    items_tsv = bundled_asset('game/world/looting_items.tsv', override)
    groups_tsv = bundled_asset('game/world/looting_groups.tsv', override)
    if mon_tsv and items_tsv and groups_tsv:
        mon_out: Dict[str, List[LootRule]] = {}
        for r in tsv_rows(mon_tsv):
            if len(r) >= 7:
                mon_out.setdefault(r[0], []).append({
                    'mon_id': r[1],
                    'looting_id': r[2],
                    'prob': float(r[3]),
                    'ave_hp': float(r[4]),
                    'adjust_hp': r[5] == '1',
                    'rotate': int(r[6]),
                })
        items_out: Dict[str, Tuple[str, List[str]]] = {}
        for r in tsv_rows(items_tsv):
            if len(r) >= 3:
                items_out[r[0]] = (r[1], r[2].split(',') if r[2] else [])
        groups_out: Dict[str, List[str]] = {}
        for r in tsv_rows(groups_tsv):
            if len(r) >= 2:
                groups_out[r[0]] = r[1].split(',') if r[1] else []
        return mon_out, items_out, groups_out

    path = override or (data_root() / 'itemlooting.lua')
    if not path.exists():
        return {}, {}, {}
    text = path.read_text(encoding='utf-8', errors='replace')
    groups = {}
    for entry in _top_entries(_section(text, 'DictItemDrop:LoadLootingItemGroup')):
        gid = re.search(r'GroupID = "([^"]+)"', entry)
        if gid:
            groups[gid.group(1)] = re.findall(r'"([^"]+)",\s*\d+', entry.split('Item = {', 1)[-1])
    items = {}
    for entry in _top_entries(_section(text, 'DictItemDrop:LoadLootingItem')):
        lid = re.search(r'LootingID = "([^"]+)"', entry)
        if not lid:
            continue
        one = re.search(r'OneItemID = "([^"]*)"', entry)
        glist = re.search(r'ItemGroup = \{([^}]*)\}', entry)
        items[lid.group(1)] = (one.group(1) if one else '',
                               re.findall(r'"([^"]+)"', glist.group(1)) if glist else [])
    mon: Dict[str, List[LootRule]] = {}
    pos = 0
    while True:
        section = _section(text[pos:], 'DictItemDrop:LoadMonLooting')
        if not section:
            break
        for entry in _top_entries(section):
            did = re.search(r'DungeonID = "([^"]+)"', entry)
            lid = re.search(r'LootingID = "([^"]+)"', entry)
            prob = re.search(r'UsuallyProb = ([0-9.eE+-]+)', entry)
            if not (did and lid and prob):
                continue
            ave = re.search(r'AveMonHP = ([0-9.]+)', entry)
            adj = re.search(r'AdjustProbByMonHP = (\d+)', entry)
            rot = re.search(r'\bRotateCount = (\d+)', entry)
            mon_id = re.search(r'MonID = "([^"]+)"', entry)
            mon.setdefault(did.group(1), []).append({
                'mon_id': mon_id.group(1) if mon_id else '',
                'looting_id': lid.group(1), 'prob': float(prob.group(1)),
                'ave_hp': float(ave.group(1)) if ave else 0.0,
                'adjust_hp': bool(adj and adj.group(1) == '1'),
                'rotate': int(rot.group(1)) if rot else 1})
        pos = text.find(section, pos) + len(section)
    return mon, items, groups


@lru_cache(maxsize=None)
def money_drops() -> Dict[str, Tuple[float, float]]:
    """{item id: (GoldMin, GoldMax)} for AR drop items."""
    override = _env_override('item_moneysetting.lua')
    tsv = bundled_asset('game/world/money_drops.tsv', override)
    if tsv:
        out = {}
        for parts in tsv_rows(tsv):
            if len(parts) >= 3:
                out[parts[0]] = (float(parts[1]), float(parts[2]))
        return out

    path = override or (data_root() / 'item_moneysetting.lua')
    if not path.exists():
        return {}
    out = {}
    for entry in _top_entries(path.read_text(encoding='utf-8', errors='replace')):
        iid = re.search(r'ItemID = "([^"]+)"', entry)
        lo = re.search(r'GoldMin = ([0-9.]+)', entry)
        hi = re.search(r'GoldMax = ([0-9.]+)', entry)
        if iid and lo and hi:
            out[iid.group(1)] = (float(lo.group(1)), float(hi.group(1)))
    return out


@lru_cache(maxsize=None)
def dungeon_maps() -> Dict[str, Tuple[str, int, str]]:
    """MapID -> (DungeonID, Difficult, QuestLink) from DictMap:LoadMap.

    Each dungeon has up to 30 maps: PlayOrder 0..3 are the difficulties
    (Difficult 0..3), later ones quest variants with a QuestLink.
    """
    override = _env_override('maplist.lua')
    tsv = bundled_asset('game/world/dungeon_maps.tsv', override)
    if tsv:
        out = {}
        for parts in tsv_rows(tsv):
            if len(parts) >= 4:
                out[parts[0]] = (parts[1], int(parts[2]), parts[3])
        return out
    path = override or (data_root() / 'maplist.lua')
    if not path.exists():
        return {}
    section = _section(path.read_text(encoding='utf-8', errors='replace'), 'DictMap:LoadMap')
    out = {}
    for entry in _top_entries(section):
        fields = dict(re.findall(r'^    (\w+) = "?([^",]*)"?,?$', entry, re.M))
        if 'MapID' in fields and 'DungeonID' in fields:
            out[fields['MapID']] = (fields['DungeonID'], int(fields.get('Difficult') or 0),
                                    fields.get('QuestLink', ''))
    return out


_QUEST_COPY_IGNORED = {'MapID', 'PlayOrder', 'QuestLink', 'Money'}


@lru_cache(maxsize=None)
def dungeon_map_copies() -> Dict[str, str]:
    """Quest MapID -> regular MapID it duplicates (same DungeonID and Difficult,
    same file, monsters and stats; only MapID, PlayOrder, QuestLink and Money
    differ). Quest maps with their own content are not listed."""
    override = _env_override('maplist.lua')
    tsv = bundled_asset('game/world/dungeon_maps.tsv', override)
    if tsv:
        out = {}
        for parts in tsv_rows(tsv):
            if len(parts) >= 5 and parts[4]:
                out[parts[0]] = parts[4]
        return out
    path = override or (data_root() / 'maplist.lua')
    if not path.exists():
        return {}
    section = _section(path.read_text(encoding='utf-8', errors='replace'), 'DictMap:LoadMap')
    entries = {}
    for entry in _top_entries(section):
        fields = dict(re.findall(r'^    (\w+) = (.*?),?$', entry, re.M))
        map_id = fields.get('MapID', '').strip('"')
        if map_id:
            entries[map_id] = fields
    out = {}
    for map_id, fields in entries.items():
        if not fields.get('QuestLink', '').strip('"'):
            continue
        for other_id, other in entries.items():
            if other.get('QuestLink', '').strip('"') or other.get('DungeonID') != fields.get('DungeonID')                     or other.get('Difficult') != fields.get('Difficult'):
                continue
            keys = (set(fields) | set(other)) - _QUEST_COPY_IGNORED
            if all(fields.get(k) == other.get(k) for k in keys):
                out[map_id] = other_id
            break
    return out


@lru_cache(maxsize=None)
def gate_dungeons() -> Dict[str, List[str]]:
    """Mapping: gate_id ("Act1_G1") -> list of dungeon_ids (["Act1_G1_A1", ...])."""
    override = _env_override('maplist.lua')
    tsv = bundled_asset('game/world/map_gates.tsv', override)
    if tsv:
        out = {}
        for parts in tsv_rows(tsv):
            if len(parts) >= 2:
                gate_id = parts[0]
                dlist = parts[1].split(',') if parts[1] else []
                out[gate_id] = dlist
        return out

    path = override or (data_root() / 'maplist.lua')
    if not path.exists():
        return {}
    text = path.read_text(encoding='utf-8', errors='replace')
    section = _section(text, 'DictMap:LoadGate')
    out = {}
    for entry in _top_entries(section):
        gid = re.search(r'GateID = "([^"]+)"', entry)
        if not gid:
            continue
        dlist = re.findall(r'"([^"]+)"', entry.split('DungeonID = {', 1)[-1].split('}', 1)[0]) if 'DungeonID = {' in entry else []
        out[gid.group(1)] = dlist
    return out


@lru_cache(maxsize=None)
def dungeon_rewards() -> Tuple[Dict[str, Dict[str, Any]], Dict[str, List[Sequence[Any]]]]:
    """End-of-dungeon card reward tables from dungeonreward.lua.

    Returns (prizes, dungeons):
      prizes   {PrizeCode: {'items': [[code, count], ...], 'kind': str, 'level': int, 'grade': int}}
      dungeons {DungeonID: [[prize_code, [n_prob, s_prob, r_prob, u_prob]], ...]}
    """
    override = _env_override('dungeonreward.lua')
    prizes_tsv = bundled_asset('game/world/dungeon_reward_prizes.tsv', override)
    dungeons_tsv = bundled_asset('game/world/dungeon_reward_dungeons.tsv', override)
    if prizes_tsv and dungeons_tsv:
        prizes_out: Dict[str, Dict[str, Any]] = {}
        for r in tsv_rows(prizes_tsv):
            if len(r) >= 5:
                items_list = [
                    [code, int(cnt)]
                    for entry in (r[4].split(',') if r[4] else [])
                    for code, cnt in (entry.split(':', 1),)
                ]
                prizes_out[r[0]] = {
                    'items': items_list,
                    'kind': r[1],
                    'level': int(r[2]),
                    'grade': int(r[3]),
                }
        dungeons_out: Dict[str, List[Sequence[Any]]] = {}
        for r in tsv_rows(dungeons_tsv):
            if len(r) >= 6:
                dungeons_out.setdefault(r[0], []).append(
                    [r[1], [float(r[2]), float(r[3]), float(r[4]), float(r[5])]]
                )
        return prizes_out, dungeons_out

    path = override or (data_root() / 'dungeonreward.lua')
    if not path.exists():
        return {}, {}
    text = path.read_text(encoding='utf-8', errors='replace')
    prizes = {}
    for entry in _top_entries(_section(text, 'DictMap:LoadItemPrize')):
        pcode = re.search(r'PrizeCode = "([^"]+)"', entry)
        if not pcode:
            continue
        code = pcode.group(1)
        items = [[m[0], int(m[1])] for m in re.findall(r'\{"([^"]+)",\s*(\d+)\}', entry)]
        lvl = re.search(r'\bLevel = (\d+)', entry)
        grd = re.search(r'\bGrade = (\d+)', entry)
        kind = code.split('_Group_', 1)[0] if '_Group_' in code and not items else ''
        prizes[code] = {
            'items': items,
            'kind': kind,
            'level': int(lvl.group(1)) if lvl else 1,
            'grade': int(grd.group(1)) if grd else 0,
        }
    dungeons: Dict[Any, Any] = {}
    for entry in _top_entries(_section(text, 'DictMap:LoadRewardItemGroup')):
        did = re.search(r'DungeonID = "([^"]+)"', entry)
        pcode = re.search(r'ItemPrizeCode = "([^"]+)"', entry)
        if not (did and pcode):
            continue
        probs = []
        for col in ('N_Prob', 'S_Prob', 'R_Prob', 'U_Prob'):
            m = re.search(rf'\b{col} = ([0-9.eE+-]+)', entry)
            probs.append(float(m.group(1)) if m else 0.0)
        dungeons.setdefault(did.group(1), []).append([pcode.group(1), probs])
    return prizes, dungeons


@lru_cache(maxsize=None)
def _waypoint_asset() -> Tuple[Dict[int, Waypoint], Dict[str, Dict[str, int]], Dict[int, float]]:
    """Load town waypoint coordinates, localization keys, and portal cost tables."""
    wp_path = ASSETS_DIR / 'game/world/waypoints.tsv'
    costs_path = ASSETS_DIR / 'game/world/waypoint_costs.tsv'
    ratios_path = ASSETS_DIR / 'game/world/waypoint_level_ratios.tsv'
    if not wp_path.is_file():
        return {}, {}, {}
    by_layer: Dict[int, Waypoint] = {}
    for r in tsv_rows(wp_path):
        if len(r) >= 6:
            key = ((jhash(r[0]) & 0xFFFFFFFF) << 32) | (int(r[1]) & 0xFFFFFFFF)
            by_layer[key] = {
                'square': r[0],
                'layer': int(r[1]),
                'id': r[2],
                'id_hash': jhash(r[2]) & 0xFFFFFFFF,
                'name': r[3],
                'x': int(r[4]),
                'y': int(r[5]),
            }
    costs: Dict[str, Dict[str, int]] = {}
    if costs_path.is_file():
        for r in tsv_rows(costs_path):
            if len(r) >= 3:
                costs.setdefault(r[0], {})[r[1]] = int(r[2])
    ratios: Dict[int, float] = {}
    if ratios_path.is_file():
        for r in tsv_rows(ratios_path):
            if len(r) >= 2:
                ratios[int(r[0])] = float(r[1])
    return by_layer, costs, ratios


def waypoint_info(layer_net_id: int) -> Optional[Waypoint]:
    """Return waypoint metadata dict for a packed layer_net_id, or None."""
    by_layer, _, _ = _waypoint_asset()
    return by_layer.get(int(layer_net_id))


def portal_cost(start_wp_id: str, dest_wp_id: str, level: int = 1) -> int:
    """Compute waypoint teleport AR cost matching DictSquarePortal::GetCost (0x00A688E0).

    0x00A68A72: int(int(base_cost) * float32(level_ratio) + 0.5).
    """
    if not start_wp_id or not dest_wp_id or start_wp_id == dest_wp_id:
        return 0
    _, costs, ratios = _waypoint_asset()
    base = costs.get(start_wp_id, {}).get(dest_wp_id)
    if base is None:
        return 0
    lv = max(1, min(int(level), max(ratios) if ratios else 1))
    ratio = ratios.get(lv, 1.0)
    return max(0, int(int(base) * ratio + 0.5))


@lru_cache(maxsize=None)
def dungeon_entry_rules() -> Dict[str, DungeonEntryRule]:
    """MapID -> {dungeon_id, enter_item_id, enter_item_amount, enter_limit, clear_limit, is_citadel}."""
    tsv = ASSETS_DIR / 'game/world/dungeon_entry_rules.tsv'
    if not tsv.is_file():
        return {}
    out: Dict[str, DungeonEntryRule] = {}
    for r in tsv_rows(tsv):
        if len(r) >= 7:
            out[r[0]] = {
                'dungeon_id': r[1],
                'enter_item_id': r[2],
                'enter_item_amount': int(r[3]),
                'enter_limit': int(r[4]),
                'clear_limit': int(r[5]),
                'is_citadel': r[6] == '1',
            }
    return out


def dungeon_entry_rule(map_id: str) -> Optional[DungeonEntryRule]:
    """Return entry rule dict for a dungeon MapID, or None if unrestricted."""
    if not map_id:
        return None
    return dungeon_entry_rules().get(map_id)



