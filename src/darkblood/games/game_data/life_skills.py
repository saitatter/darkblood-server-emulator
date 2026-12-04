"""Life-skill targets: fishing holes, gathering nodes and crafting stations.

Sources (client dict files):
- DictTarget:LoadFishing / LoadGathering / LoadMaking: the target kinds, keyed by
  (ResourceNum, ResourceIdx) as the town map objects reference them.
- DictKairo:LoadGathering: what a gathering node yields (ge000NN, sent in 2177).
- DictKairo:LoadFishing + DictRandomBox:LoadRandomBoxGroup (fishing.lua): the
  weighted catch groups of each fishing hole.
- DictSkill:LoadSkill (fishing.lua, gathering.lua): MaxProficiency per skill level.
- DictItem:LoadItem (fishing.lua) Type 45: fishing baits; AdjValue is the casting time
  reduction in seconds (the fishing page shows "Casting time reduced by N s").
- DictItem:LoadItem (fishing.lua) Type 46: caught fish that raise the fishing
  proficiency by AdjValue when used ("Increases the proficiency of the fisher by N").

The town map objects themselves come from assets/game/life_skills/gtargets.tsv
(tools/client_data/extract_gtargets.py).
"""
from functools import lru_cache
from typing import cast, Dict, List, Optional, Tuple, TypedDict

from darkblood.games.game_data.loader import (
    _env_override,
    bundled_asset,
    data_root,
    lua_tables,
    tsv_rows,
)

FISHING = 'fishing'
GATHERING = 'gathering'
MAKING = 'making'
BAIT_ITEM_TYPE = 45
PROFICIENCY_ITEM_TYPE = 46
PERMIT_ITEM_TYPE = 47
FISHING_PROFICIENCY = 9    # ProficiencyType of DictKairo:LoadFishing and the 9009 Fishing skill
FISHING_PERMIT_DURATION_SEC = 1800  # 30 minutes per Type 47 permit (accumulates on reuse)


class TargetKind(TypedDict):
    kind: str
    id: str
    resource_num: int
    resource_idx: int
    always_show: bool
    demand_lv: int
    req_skill: int
    req_skill_lv: int
    req_proficiency: float
    req_item: str
    enable_rate: float
    regen_second: int
    regen_prob: float


class FishingKairo(TypedDict):
    id: str
    target: str
    proficiency_type: int
    max_time: int
    groups: List[Tuple[str, float]]
    add_groups: List[Tuple[str, str, float]]


class MakingRecipe(TypedDict):
    id: str
    target: str
    proficiency_type: int
    req_skill: int
    req_skill_lv: int
    req_proficiency: float
    buy_price: int
    success_rate: float
    success_up: float
    fail_up: float
    req_items: List[Tuple[str, int]]
    items: List[Tuple[str, int, float]]
    fail_items: List[Tuple[str, int, float]]


def _read(name: str) -> str:
    path = _env_override(name) or (data_root() / name)
    return path.read_text(encoding='utf-8', errors='replace') if path.exists() else ''


def _from_lua() -> dict:
    fishing, gathering, making = _read('fishing.lua'), _read('gathering.lua'), _read('making.lua')
    targets = []
    for kind, text, loader in ((FISHING, fishing, 'DictTarget:LoadFishing'),
                               (GATHERING, gathering, 'DictTarget:LoadGathering'),
                               (MAKING, making, 'DictTarget:LoadMaking')):
        for t in lua_tables(text, loader):
            targets.append(dict(
                kind=kind, id=t['ID'], resource_num=int(t['ResourceNum']), resource_idx=int(t['ResourceIdx']),
                always_show=bool(t.get('AlwaysShow', 1)), demand_lv=int(t.get('DemandLv', 0)),
                req_skill=int(t.get('ReqSkillIdx', 0)), req_skill_lv=int(t.get('ReqSkillLv', 0)),
                req_proficiency=float(t.get('ReqProficiency', 0)), req_item=t.get('ReqItemID', ''),
                enable_rate=float(t.get('EnableRate', 1)), regen_second=int(t.get('RegenSecond', 0)),
                regen_prob=float(t.get('RegenProb', 1)),
            ))
    gathering_kairo = [dict(
        id=k['ID'], target=k['TargetID'], proficiency_type=int(k['ProficiencyType']),
        proficiency_up=float(k.get('SuccessProficiencyUp', 0)), jackpot_prob=float(k.get('AddProb', 0)),
        items=[[code, int(count), float(prob)] for code, count, prob in k.get('ItemIN', [])],
        jackpot_items=[[code, int(count), float(prob)] for code, count, prob in k.get('ItemAddIN', [])],
        req_items=list(k.get('ReqItem', [])),
    ) for k in lua_tables(gathering, 'DictKairo:LoadGathering')]
    fishing_kairo = [dict(
        id=k['ID'], target=k['TargetID'], proficiency_type=int(k['ProficiencyType']),
        max_time=int(k.get('MaxTime', 60)),
        groups=[[gid, float(prob)] for gid, prob in k.get('ItemGroup', [])],
        add_groups=[[bg, ig, float(prob)] for bg, ig, prob in k.get('AddGroup', [])],
    ) for k in lua_tables(fishing, 'DictKairo:LoadFishing')]
    boost_groups = {
        g['Boost_GroupID']: list(g.get('Item', []))
        for g in lua_tables(fishing, 'DictKairo:LoadBoostItemGroup')
        if g.get('Boost_GroupID')
    }
    fish_groups = {g['GroupID']: [[code, int(count), float(prob)] for code, count, prob in g.get('ResultItem', [])]
                   for g in lua_tables(fishing, 'DictRandomBox:LoadRandomBoxGroup')}
    all_skills = (lua_tables(fishing, 'DictSkill:LoadSkill') + lua_tables(gathering, 'DictSkill:LoadSkill')
                  + lua_tables(making, 'DictSkill:LoadSkill'))
    # Profession levels (Type "p": 9000-9009): proficiency cap and learning requirements.
    skills = [dict(skill=int(s['NameIndex']), level=int(s['Lv']), max_proficiency=float(s.get('MaxProficiency', 0)),
                   proficiency_type=int(s['ProficiencyType']), id=s.get('ID', ''),
                   demand_lv=int(s.get('DemandLv', 0)), demand_proficiency=float(s.get('DemandProficiency', 0)))
              for s in all_skills if 'ProficiencyType' in s]
    # Recipe skills (Type "m", e.g. 10032 "Wmake33"): learned with AR, need a profession level.
    recipes = [dict(skill=int(s['NameIndex']), level=int(s['Lv']), id=s.get('ID', ''),
                    demand_lv=int(s.get('DemandLv', 0)), demand_skill=list(s.get('DemandSkill', [])))
               for s in all_skills if s.get('Type') == 'm']
    # DictKairo:LoadMaking (9 sections): one crafting recipe each, sent as 2177/2496 by
    # JAppPageMakingKairo a client routine (kairo +0xAC BuyPrice is checked against AR first).
    making_kairo = [dict(
        id=k['ID'], target=k.get('TargetID', ''), proficiency_type=int(k['ProficiencyType']),
        req_skill=int(k.get('ReqSkillNameIdx', 0)), req_skill_lv=int(k.get('ReqSkillLv', 0)),
        req_proficiency=float(k.get('ReqProficiency', 0)), buy_price=int(k.get('BuyPrice', 0)),
        success_rate=float(k.get('SuccessRate', 1)),
        success_up=float(k.get('SuccessProficiencyUp', 0)), fail_up=float(k.get('FailProficiencyUp', 0)),
        req_items=[[code, int(count)] for code, count in k.get('ReqItem', [])],
        items=[[code, int(count), float(prob)] for code, count, prob in k.get('ItemIN', [])],
        fail_items=[[code, int(count), float(prob)] for code, count, prob in k.get('FailIN', [])],
    ) for k in lua_tables(making, 'DictKairo:LoadMaking')]
    fishing_items = lua_tables(fishing, 'DictItem:LoadItem')
    baits = {i['ItemID']: int(i.get('AdjValue', 0)) for i in fishing_items if i.get('Type') == BAIT_ITEM_TYPE}
    proficiency_items = {i['ItemID']: int(i.get('AdjValue', 0)) for i in fishing_items
                         if i.get('Type') == PROFICIENCY_ITEM_TYPE}
    permits = {i['ItemID']: str(i['AdjValue']) for i in fishing_items
               if i.get('Type') == PERMIT_ITEM_TYPE and i.get('AdjValue')}
    return dict(targets=targets, gathering=gathering_kairo, fishing=fishing_kairo, making=making_kairo,
                fish_groups=fish_groups, skills=skills, recipes=recipes, baits=baits,
                proficiency_items=proficiency_items, permits=permits, boost_groups=boost_groups)


def _dec2(text: str) -> List[List[object]]:
    if not text:
        return []
    out: List[List[object]] = []
    for entry in text.split(','):
        c, n = entry.split(':', 1)
        out.append([c, int(n)])
    return out


def _dec3(text: str) -> List[List[object]]:
    if not text:
        return []
    out: List[List[object]] = []
    for entry in text.split(','):
        c, n, p = entry.split(':', 2)
        out.append([c, int(n), float(p)])
    return out


@lru_cache(maxsize=None)
def life_data() -> dict:
    """The life-skill tables (see module docstring), from assets/game/life_skills/*.tsv or the dict files."""
    override = _env_override('fishing.lua') or _env_override('gathering.lua')
    targets_tsv = bundled_asset('game/life_skills/targets.tsv', override)
    if targets_tsv:
        base = targets_tsv.parent
        targets = [
            dict(
                kind=r[0], id=r[1], resource_num=int(r[2]), resource_idx=int(r[3]),
                always_show=(r[4] == '1'), demand_lv=int(r[5]),
                req_skill=int(r[6]), req_skill_lv=int(r[7]),
                req_proficiency=float(r[8]), req_item=r[9],
                enable_rate=float(r[10]), regen_second=int(r[11]), regen_prob=float(r[12]),
            )
            for r in tsv_rows(targets_tsv) if len(r) >= 13
        ]
        gathering_kairo = [
            dict(
                id=r[0], target=r[1], proficiency_type=int(r[2]),
                proficiency_up=float(r[3]), jackpot_prob=float(r[4]),
                req_items=(r[5].split(',') if r[5] else []),
                items=_dec3(r[6]), jackpot_items=_dec3(r[7]),
            )
            for r in tsv_rows(base / 'gathering.tsv') if len(r) >= 8
        ]
        fishing_kairo = [
            dict(
                id=r[0], target=r[1], proficiency_type=int(r[2]), max_time=int(r[3]),
                groups=[[gid, float(p)] for e in (r[4].split(',') if r[4] else []) for gid, p in (e.split(':', 1),)],
                add_groups=[
                    [bg, ig, float(p)]
                    for e in (r[5].split(',') if r[5] else [])
                    for bg, ig, p in (e.split(':', 2),)
                ],
            )
            for r in tsv_rows(base / 'fishing.tsv') if len(r) >= 6
        ]
        fish_groups: Dict[str, List[List[object]]] = {}
        for r in tsv_rows(base / 'fish_groups.tsv'):
            if len(r) >= 4:
                fish_groups.setdefault(r[0], []).append([r[1], int(r[2]), float(r[3])])
        making_kairo = [
            dict(
                id=r[0], target=r[1], proficiency_type=int(r[2]),
                req_skill=int(r[3]), req_skill_lv=int(r[4]), req_proficiency=float(r[5]),
                buy_price=int(r[6]), success_rate=float(r[7]),
                success_up=float(r[8]), fail_up=float(r[9]),
                req_items=_dec2(r[10]), items=_dec3(r[11]), fail_items=_dec3(r[12]),
            )
            for r in tsv_rows(base / 'making.tsv') if len(r) >= 13
        ]
        skills = [
            dict(
                skill=int(r[0]), level=int(r[1]), max_proficiency=float(r[2]),
                proficiency_type=int(r[3]), id=r[4], demand_lv=int(r[5]),
                demand_proficiency=float(r[6]),
            )
            for r in tsv_rows(base / 'life_skills.tsv') if len(r) >= 7
        ]
        recipes = [
            dict(
                skill=int(r[0]), level=int(r[1]), id=r[2], demand_lv=int(r[3]),
                demand_skill=(r[4].split(',') if r[4] else []),
            )
            for r in tsv_rows(base / 'life_recipes.tsv') if len(r) >= 5
        ]
        baits: Dict[str, int] = {}
        proficiency_items: Dict[str, int] = {}
        permits: Dict[str, str] = {}
        for r in tsv_rows(base / 'fishing_items.tsv'):
            if len(r) >= 3:
                if r[0] == 'bait':
                    baits[r[1]] = int(r[2])
                elif r[0] == 'proficiency':
                    proficiency_items[r[1]] = int(r[2])
                elif r[0] == 'permit':
                    permits[r[1]] = r[2]
        boost_groups = {
            r[0]: (r[1].split(',') if r[1] else [])
            for r in tsv_rows(base / 'fishing_boost_groups.tsv') if len(r) >= 2
        }
        return dict(
            targets=targets, gathering=gathering_kairo, fishing=fishing_kairo, making=making_kairo,
            fish_groups=fish_groups, skills=skills, recipes=recipes, baits=baits,
            proficiency_items=proficiency_items, permits=permits, boost_groups=boost_groups,
        )
    return _from_lua()


@lru_cache(maxsize=None)
def target_kinds() -> Dict[Tuple[int, int], TargetKind]:
    """(ResourceNum, ResourceIdx) -> DictTarget entry."""
    targets = cast(List[TargetKind], life_data()['targets'])
    return {(t['resource_num'], t['resource_idx']): t for t in targets}


@lru_cache(maxsize=None)
def gathering_kairo() -> dict:
    """Gathering Kairo id (ge000NN) -> yield entry."""
    return {k['id']: k for k in life_data()['gathering']}


@lru_cache(maxsize=None)
def making_kairo() -> Dict[str, MakingRecipe]:
    """Crafting Kairo id (e.g. Wmake33_Info) -> recipe entry (DictKairo:LoadMaking)."""
    return {k['id']: k for k in life_data().get('making', [])}


@lru_cache(maxsize=None)
def life_skill_levels() -> dict:
    """(profession skill NameIndex, level) -> profession level entry (cap and requirements)."""
    return {(s['skill'], s['level']): s for s in life_data()['skills']}


@lru_cache(maxsize=None)
def recipe_skills() -> dict:
    """(recipe skill NameIndex, level) -> recipe skill entry (DemandLv, DemandSkill ids)."""
    return {(r['skill'], r['level']): r for r in life_data().get('recipes', [])}


@lru_cache(maxsize=None)
def skill_level_by_id() -> dict:
    """Profession skill ID (e.g. spnw19301) -> (NameIndex, level), for DemandSkill."""
    return {s['id']: (s['skill'], s['level']) for s in life_data()['skills'] if s.get('id')}


@lru_cache(maxsize=None)
def fishing_kairo() -> Dict[str, FishingKairo]:
    """Fishing target id (Fish_ACT1_N0) -> catch entry."""
    return {k['target']: k for k in life_data()['fishing']}


def fish_group(group_id: str) -> List[Tuple[str, int, float]]:
    """[(ItemID, count, weight)] of one fishing catch group."""
    return [tuple(entry) for entry in life_data()['fish_groups'].get(group_id, [])]


def bait_time_reduction(code: str) -> Optional[int]:
    """Casting time reduction (seconds) of a fishing bait, or None if `code` is not a bait."""
    return life_data().get('baits', {}).get(code)


def fishing_proficiency_gain(code: str) -> Optional[int]:
    """Fishing proficiency an item adds when used (Type 46), or None."""
    return life_data().get('proficiency_items', {}).get(code)


def fishing_permit_hole(code: str) -> Optional[str]:
    """Special fishing hole TargetID unlocked by a Type 47 permit item (`ILicR5`..`7`), or None."""
    return life_data().get('permits', {}).get(code)


def fishing_boost_groups() -> Dict[str, List[str]]:
    """Boost_GroupID -> list of boost item codes (`DictKairo:LoadBoostItemGroup`)."""
    return life_data().get('boost_groups', {})


def fishing_boost_bonus(kairo: FishingKairo, boost_code: str) -> Optional[Tuple[str, float]]:
    """(bonus_item_group_id, probability) when `boost_code` boosts `kairo`, else None."""
    groups = fishing_boost_groups()
    for boost_group_id, bonus_item_group, prob in kairo.get('add_groups', []):
        if boost_code in groups.get(boost_group_id, ()):
            return bonus_item_group, float(prob)
    return None


def max_proficiency(skill_index: int, skill_level: int) -> float:
    """MaxProficiency of a life skill at the learned level (0 when not learned)."""
    best = 0.0
    for s in life_data()['skills']:
        if s['skill'] == skill_index and s['level'] <= skill_level:
            best = max(best, s['max_proficiency'])
    return best


@lru_cache(maxsize=None)
def town_gtargets() -> Dict[str, List[Tuple[int, TargetKind]]]:
    """Square name -> [(uid, DictTarget entry)] for the map objects that are life-skill targets."""
    path = bundled_asset('game/life_skills/gtargets.tsv')
    out: Dict[str, List[Tuple[int, TargetKind]]] = {}
    if path is None:
        return out
    kinds = target_kinds()
    for row in tsv_rows(path):
        if len(row) < 4:
            continue
        kind = kinds.get((int(row[2]), int(row[3])))
        if kind is not None:
            out.setdefault(row[0], []).append((int(row[1]), kind))
    return out
