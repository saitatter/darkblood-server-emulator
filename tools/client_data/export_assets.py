#!/usr/bin/env python3
"""Export normalized server assets from extracted client Lua data.

Reads decompiled Lua dictionaries from $DARKBLOOD_CLIENT_DATA (or
../darkblood-client-data/lua_src/data/dict) and outputs clean, self-contained,
domain-organized TSV assets into assets/game/ so the server can run without
external client data.
"""
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / 'src'))

from darkblood.games.game_data import client_dict  # noqa: E402 (after sys.path)
from darkblood.games.game_data import life_skills  # noqa: E402
from darkblood.games.game_data import progression  # noqa: E402
from darkblood.games.game_data.items import lua_item_int_fields  # noqa: E402

ASSETS_DIR = REPO_ROOT / 'assets' / 'game'


def _write_tsv(rel_path: str, header, rows) -> Path:
    out = ASSETS_DIR / rel_path
    out.parent.mkdir(parents=True, exist_ok=True)
    lines = ['\t'.join(header)] + ['\t'.join(str(c) for c in row) for row in rows]
    out.write_text('\n'.join(lines) + '\n', encoding='utf-8')
    return out


def export_starter_equipment():
    rows = [
        (cls_id, item)
        for cls_id, items in sorted(client_dict.default_equipment().items())
        for item in items
    ]
    out = _write_tsv('character/starter_equipment.tsv', ['class_id', 'item_code'], rows)
    print(f"Exported {len(rows)} starter equipment rows to {out.relative_to(REPO_ROOT)}")


def export_char_stats():
    rows = [
        (cls_id, lv, stats['hp'], stats['mp'], stats['upexp'])
        for (cls_id, lv), stats in sorted(client_dict.char_level_stats().items())
    ]
    out = _write_tsv('character/char_stats.tsv', ['class_id', 'level', 'hp', 'mp', 'upexp'], rows)
    print(f"Exported {len(rows)} char stats rows to {out.relative_to(REPO_ROOT)}")


def export_levelup_ap():
    rows = sorted(client_dict.level_up_ap().items())
    out = _write_tsv('character/levelup_ap.tsv', ['level', 'gain_ap'], rows)
    print(f"Exported {len(rows)} levelup AP rows to {out.relative_to(REPO_ROOT)}")


def export_life_water():
    rows = [(lv, *steps[:5]) for lv, steps in sorted(client_dict.life_water_prices().items())]
    out = _write_tsv('economy/life_water.tsv', ['level', 'step0', 'step1', 'step2', 'step3', 'step4'], rows)
    print(f"Exported {len(rows)} life water price rows to {out.relative_to(REPO_ROOT)}")


def export_item_durabilities():
    rows = sorted(client_dict.item_durabilities().items())
    out = _write_tsv('items/item_durabilities.tsv', ['item_code', 'max_durability'], rows)
    print(f"Exported {len(rows)} item durability rows to {out.relative_to(REPO_ROOT)}")


def export_item_overlap():
    rules = client_dict.item_overlap_rules()
    out = _write_tsv('items/item_overlap.tsv', ['code_prefix', 'max_stack'], rules)
    print(f"Exported {len(rules)} item overlap rows to {out.relative_to(REPO_ROOT)}")


def export_equip_index():
    bclass = client_dict.equip_base_class_masks()
    rows = [
        (item_id, grade, lv, cls, bclass.get(item_id, ''))
        for item_id, grade, lv, cls in client_dict.equip_index()
    ]
    out = _write_tsv('items/equip_index.tsv', ['item_id', 'grade', 'demand_lv', 'demand_class', 'demand_bclass'], rows)
    print(f"Exported {len(rows)} equip index rows to {out.relative_to(REPO_ROOT)}")


def export_random_attributes():
    data = client_dict.random_attributes()
    item_rows = sorted(data['items'].items())
    _write_tsv('items/random_attribute_items.tsv', ['item_id', 'group_id'], item_rows)
    grp_rows = [
        (gid, slot_idx, ','.join(effs))
        for gid, slots in sorted(data['groups'].items())
        for slot_idx, effs in enumerate(slots)
    ]
    _write_tsv('items/random_attribute_groups.tsv', ['group_id', 'slot', 'effects'], grp_rows)
    print(f"Exported {len(item_rows)} random-attribute items and {len(grp_rows)} group slots")


def export_item_fields():
    rows = []
    for iid, fields in sorted(client_dict.item_int_fields().items()):
        buy = fields.get('BuyPrice', 0)
        sell = fields.get('SellPrice', 0)
        bag = fields.get('BagSize', 0)
        repair = fields.get('RepairPrice', 0)
        if buy != 0 or sell != 0 or bag != 0 or repair != 0:
            rows.append((iid, buy, sell, bag, repair))
    out = _write_tsv('items/item_fields.tsv', ['item_id', 'buy_price', 'sell_price', 'bag_size', 'repair_price'], rows)
    print(f"Exported {len(rows)} item fields rows to {out.relative_to(REPO_ROOT)}")


def export_untradeable_items():
    codes = sorted(code for code, fields in lua_item_int_fields().items() if fields.get('ReTraded') == 0)
    if codes:
        out = _write_tsv('items/untradeable_items.tsv', ['item_code'], [(c,) for c in codes])
        print(f"Exported {len(codes)} untradeable item codes to {out.relative_to(REPO_ROOT)}")


def export_mark_items():
    rows = [(iid, kind, adv) for iid, (kind, adv) in sorted(client_dict.mark_items().items())]
    out = _write_tsv('items/mark_items.tsv', ['item_id', 'type', 'adj_value'], rows)
    print(f"Exported {len(rows)} rune item rows to {out.relative_to(REPO_ROOT)}")
    penalties = [(p,) for p in client_dict.mark_penalty_ids()]
    _write_tsv('items/mark_penalties.tsv', ['penalty_id'], penalties)
    print(f"Exported {len(penalties)} rune penalty ids")


def export_npcs_and_stores():
    npc_rows = [
        (npc_id, ','.join(stores))
        for _, (npc_id, stores) in sorted(client_dict.npc_stores().items(), key=lambda x: x[1][0])
    ]
    _write_tsv('economy/npcs.tsv', ['npc_id', 'stores'], npc_rows)
    print(f"Exported {len(npc_rows)} NPC entries")

    store_rows = [
        (sid, it, cnt)
        for sid, items in sorted(client_dict.store_items().items())
        for it, cnt in items
    ]
    _write_tsv('economy/stores.tsv', ['store_id', 'item_code', 'count'], store_rows)
    print(f"Exported {len(store_rows)} store item rows")


def export_monsters():
    rows = [
        (mon['id'], mon['hp'], mon['lv'], mon['exp'], mon['drop_cnt'])
        for _, mon in sorted(client_dict.monsters().items(), key=lambda x: x[1]['id'])
    ]
    out = _write_tsv('world/monsters.tsv', ['monster_id', 'hp', 'lv', 'exp', 'drop_cnt'], rows)
    print(f"Exported {len(rows)} monster rows to {out.relative_to(REPO_ROOT)}")


def export_money_drops():
    rows = [(iid, lo, hi) for iid, (lo, hi) in sorted(client_dict.money_drops().items())]
    out = _write_tsv('world/money_drops.tsv', ['item_code', 'gold_min', 'gold_max'], rows)
    print(f"Exported {len(rows)} money drop rows to {out.relative_to(REPO_ROOT)}")


def export_skills():
    rows = [(idx, lv, sp, ar) for (idx, lv), (sp, ar) in sorted(client_dict.skill_costs().items())]
    out = _write_tsv('skills/skills.tsv', ['skill_index', 'level', 'demand_sp', 'demand_ar'], rows)
    print(f"Exported {len(rows)} skill cost rows to {out.relative_to(REPO_ROOT)}")


def export_skill_formulas():
    progression.skill_formulas.cache_clear()
    rows = [
        (
            idx, lv, f['skill_id'], f['skill_type'], f['demand_lv'],
            f"{f['cooldown']:g}", f['mp_cost'], f"{f['mp_rate']:g}", f['hp_cost'],
            f"{f['atk_rate']:g}", f"{f['atk_add']:.4f}", f"{f['atk_rate_per_hit']:g}",
        )
        for (idx, lv), f in sorted(progression.skill_formulas().items())
    ]
    out = _write_tsv(
        'skills/skill_formulas.tsv',
        ['skill_index', 'level', 'skill_id', 'skill_type', 'demand_lv', 'cooldown',
         'mp_cost', 'mp_rate', 'hp_cost', 'atk_rate', 'atk_add', 'atk_rate_per_hit'],
        rows,
    )
    print(f"Exported {len(rows)} skill formula rows to {out.relative_to(REPO_ROOT)}")


def export_map_gates():
    rows = [(gid, ','.join(dlist)) for gid, dlist in sorted(client_dict.gate_dungeons().items())]
    out = _write_tsv('world/map_gates.tsv', ['gate_id', 'dungeon_ids'], rows)
    print(f"Exported {len(rows)} map gate rows to {out.relative_to(REPO_ROOT)}")


def export_dungeon_maps():
    copies = client_dict.dungeon_map_copies()
    rows = [
        (map_id, dungeon, diff, link, copies.get(map_id, ''))
        for map_id, (dungeon, diff, link) in sorted(client_dict.dungeon_maps().items())
    ]
    out = _write_tsv('world/dungeon_maps.tsv', ['map_id', 'dungeon_id', 'difficult', 'quest_link', 'same_as'], rows)
    print(f"Exported {len(rows)} dungeon maps to {out.relative_to(REPO_ROOT)}")


def export_achievements():
    rows = client_dict.achievement_table()
    out = _write_tsv('character/achievements.tsv', ['achieve_id', 'type', 'division', 'goal', 'accumulate'], rows)
    print(f"Exported {len(rows)} achievements to {out.relative_to(REPO_ROOT)}")


def export_quests(root):
    quest_rows, mission_rows, chain_rows, group_rows = [], [], [], []

    for p in sorted(root.glob('quest_*.lua')):
        txt = p.read_text(encoding='utf-8', errors='replace')
        for block in re.split(r'assert\(DictQuest:', txt):
            if block.startswith('LoadQuest'):
                for q_block in re.split(r'\n  \{', block):
                    qid = re.search(r'\bID\s*=\s*"([^"]+)"', q_block)
                    if not qid:
                        continue
                    exp = re.search(r'RewardExp = ([0-9.]+)', q_block)
                    gold = re.search(r'RewardGold = ([0-9.]+)', q_block)
                    gp = re.search(r'RewardGP = ([0-9.]+)', q_block)
                    offer = re.search(r'OfferItemG = "([^"]+)"', q_block)
                    reward_g = re.search(r'RewardItemG = "([^"]+)"', q_block)
                    select_g = re.search(r'RewardSelectG = "([^"]+)"', q_block)
                    quest_rows.append((
                        qid.group(1),
                        int(float(exp.group(1))) if exp else 0,
                        int(float(gold.group(1))) if gold else 0,
                        int(float(gp.group(1))) if gp else 0,
                        offer.group(1) if offer else '',
                        reward_g.group(1) if reward_g else '',
                        select_g.group(1) if select_g else '',
                    ))
                    m_match = re.search(r'MissionID\s*=\s*\{([^}]*)\}', q_block, re.S)
                    mids = re.findall(r'"([^"]+)"', m_match.group(1)) if m_match else []
                    for idx, mid in enumerate(mids):
                        chain_rows.append((qid.group(1), idx, mid))
            elif block.startswith('LoadMission'):
                for m_block in re.split(r'\n  \{', block):
                    mid = re.search(r'MissionID\s*=\s*"([^"]+)"', m_block)
                    if not mid:
                        continue
                    mtype = re.search(r'MissionType\s*=\s*"([^"]+)"', m_block)
                    tid = re.search(r'TargetID\s*=\s*"([^"]+)"', m_block)
                    tval = re.search(r'TargetValue\s*=\s*(\d+)', m_block)
                    mission_rows.append((
                        mid.group(1),
                        mtype.group(1) if mtype else '',
                        tid.group(1) if tid else '',
                        tval.group(1) if tval else '1',
                    ))
            elif block.startswith('LoadItemGroup'):
                current_group, unit = None, []
                for line in block.splitlines():
                    if line.startswith('    GroupID = '):
                        current_group = line.split('"')[1]
                        continue
                    if line.startswith('      {'):
                        unit = []
                        continue
                    m = re.match(r'^\s*("[^"]+"|-?\d+),?$', line)
                    if m and current_group is not None:
                        unit.append(m.group(1).strip('"'))
                        continue
                    if line.startswith('      }') and current_group is not None and len(unit) == 3:
                        group_rows.append((current_group, unit[0], unit[1], unit[2]))
                        unit = []

    _write_tsv('quests/quests.tsv', ['quest_id', 'exp', 'gold', 'gp', 'offer_group', 'reward_group', 'select_group'], quest_rows)
    _write_tsv('quests/quest_missions.tsv', ['mission_id', 'mission_type', 'target_id', 'target_value'], mission_rows)
    _write_tsv('quests/quest_chains.tsv', ['quest_id', 'objective_index', 'mission_id'], chain_rows)
    _write_tsv('quests/quest_item_groups.tsv', ['group_id', 'item_code', 'field2', 'count'], group_rows)

    from darkblood.games.game_data.quests import _promotion_target_class
    all_q = {}
    for p in sorted(root.glob('quest_*.lua')):
        txt = p.read_text(encoding='utf-8', errors='replace')
        for block in re.split(r'assert\(DictQuest:', txt):
            if not block.startswith('LoadQuest'):
                continue
            for q_block in re.split(r'\n  \{', block)[1:]:
                qid = re.search(r'\bID\s*=\s*"([^"]+)"', q_block)
                if not qid:
                    continue
                plv = re.search(r'PromotionLv\s*=\s*(\d+)', q_block)
                ptype = re.search(r'PromotionType\s*=\s*(\d+)', q_block)
                bcls = re.search(r'DemandBClass\s*=\s*"([^"]+)"', q_block)
                lim = re.search(r'LimitQuest\s*=\s*\{([^}]*)\}', q_block)
                all_q[qid.group(1)] = {
                    'plv': int(plv.group(1)) if plv else None,
                    'ptype': int(ptype.group(1)) if ptype else None,
                    'bcls': bcls.group(1) if bcls else '',
                    'limits': re.findall(r'"([^"]+)"', lim.group(1)) if lim else [],
                }
    promo_rows = []
    for qid, q in sorted(all_q.items()):
        if q['plv'] != 0 or '1' not in q['bcls']:
            continue
        base_cls = q['bcls'].index('1')
        cur = q
        visited = {qid}
        found_ptype = None
        while cur and cur['limits']:
            prev_id = cur['limits'][0]
            if prev_id in visited or prev_id not in all_q:
                break
            visited.add(prev_id)
            prev = all_q[prev_id]
            if prev['ptype'] is not None:
                found_ptype = prev['ptype']
                break
            cur = prev
        if found_ptype is not None:
            promo_rows.append((qid, f"0x{_promotion_target_class(base_cls, found_ptype):02x}"))
    _write_tsv('quests/quest_promotions.tsv', ['quest_id', 'target_class'], promo_rows)
    print(f"Exported {len(quest_rows)} quests, {len(mission_rows)} missions, {len(chain_rows)} chains, "
          f"{len(group_rows)} item groups, {len(promo_rows)} promotions")


def export_tutorial_rewards():
    rows = [
        (mode, item, cnt)
        for mode, items in sorted(client_dict.tutorial_rewards().items())
        for item, cnt in items
    ]
    out = _write_tsv('character/tutorial_rewards.tsv', ['mode', 'item_code', 'count'], rows)
    print(f"Exported {len(rows)} tutorial reward rows to {out.relative_to(REPO_ROOT)}")


def export_life_targets():
    life = life_skills._from_lua()
    _write_tsv(
        'life_skills/targets.tsv',
        ['kind', 'id', 'resource_num', 'resource_idx', 'always_show', 'demand_lv', 'req_skill',
         'req_skill_lv', 'req_proficiency', 'req_item', 'enable_rate', 'regen_second', 'regen_prob'],
        [
            (t['kind'], t['id'], t['resource_num'], t['resource_idx'], int(bool(t['always_show'])),
             t['demand_lv'], t['req_skill'], t['req_skill_lv'], f"{float(t['req_proficiency']):g}",
             t['req_item'], f"{float(t['enable_rate']):g}", t['regen_second'], f"{float(t['regen_prob']):g}")
            for t in life['targets']
        ],
    )

    def enc3(lst):
        return ','.join(f'{c}:{int(n)}:{float(p):g}' for c, n, p in lst)

    def enc2(lst):
        return ','.join(f'{c}:{int(n)}' for c, n in lst)

    _write_tsv(
        'life_skills/gathering.tsv',
        ['id', 'target', 'proficiency_type', 'proficiency_up', 'jackpot_prob', 'req_items', 'items', 'jackpot_items'],
        [
            (g['id'], g['target'], g['proficiency_type'], f"{float(g['proficiency_up']):g}",
             f"{float(g['jackpot_prob']):g}", ','.join(g['req_items']), enc3(g['items']), enc3(g['jackpot_items']))
            for g in life['gathering']
        ],
    )
    _write_tsv(
        'life_skills/fishing.tsv',
        ['id', 'target', 'proficiency_type', 'max_time', 'groups', 'add_groups'],
        [
            (f['id'], f['target'], f['proficiency_type'], f['max_time'],
             ','.join(f'{gid}:{float(p):g}' for gid, p in f['groups']),
             ','.join(f'{bg}:{ig}:{float(p):g}' for bg, ig, p in f.get('add_groups', [])))
            for f in life['fishing']
        ],
    )
    fg_rows = [
        (gid, code, int(cnt), f'{float(prob):g}')
        for gid, entries in sorted(life['fish_groups'].items())
        for code, cnt, prob in entries
    ]
    _write_tsv('life_skills/fish_groups.tsv', ['group_id', 'item_code', 'count', 'prob'], fg_rows)
    _write_tsv(
        'life_skills/making.tsv',
        ['id', 'target', 'proficiency_type', 'req_skill', 'req_skill_lv', 'req_proficiency', 'buy_price',
         'success_rate', 'success_up', 'fail_up', 'req_items', 'items', 'fail_items'],
        [
            (m['id'], m['target'], m['proficiency_type'], m['req_skill'], m['req_skill_lv'],
             f"{float(m['req_proficiency']):g}", m['buy_price'], f"{float(m['success_rate']):g}",
             f"{float(m['success_up']):g}", f"{float(m['fail_up']):g}",
             enc2(m['req_items']), enc3(m['items']), enc3(m['fail_items']))
            for m in life['making']
        ],
    )
    _write_tsv(
        'life_skills/life_skills.tsv',
        ['skill', 'level', 'max_proficiency', 'proficiency_type', 'id', 'demand_lv', 'demand_proficiency'],
        [
            (s['skill'], s['level'], f"{float(s['max_proficiency']):g}", s['proficiency_type'],
             s['id'], s['demand_lv'], f"{float(s['demand_proficiency']):g}")
            for s in life['skills']
        ],
    )
    _write_tsv(
        'life_skills/life_recipes.tsv',
        ['skill', 'level', 'id', 'demand_lv', 'demand_skill'],
        [(r['skill'], r['level'], r['id'], r['demand_lv'], ','.join(r['demand_skill'])) for r in life['recipes']],
    )
    fi_rows = (
        [('bait', k, v) for k, v in sorted(life.get('baits', {}).items())]
        + [('proficiency', k, v) for k, v in sorted(life.get('proficiency_items', {}).items())]
        + [('permit', k, v) for k, v in sorted(life.get('permits', {}).items())]
    )
    _write_tsv('life_skills/fishing_items.tsv', ['kind', 'item_code', 'value'], fi_rows)
    _write_tsv(
        'life_skills/fishing_boost_groups.tsv',
        ['group_id', 'items'],
        [(gid, ','.join(items)) for gid, items in sorted(life.get('boost_groups', {}).items())],
    )
    print(f"Exported {len(life['targets'])} life-skill targets, {len(life['gathering'])} gathering, "
          f"{len(life['fishing'])} fishing and {len(life['making'])} making entries")


def export_cash_and_random_boxes():
    items = [(iid, val['type'], val['adj']) for iid, val in sorted(client_dict.cash_items().items())]
    _write_tsv('economy/cash_items.tsv', ['item_id', 'type', 'adj'], items)
    print(f"Exported {len(items)} cash items")

    dyes = [(k, v['kind'], v['pattern']) for k, v in sorted(client_dict.dye_items().items())]
    _write_tsv('items/dye_items.tsv', ['item_code', 'kind', 'pattern'], dyes)
    print(f"Exported {len(dyes)} dye items")

    pkgs = [
        (gid, item, count)
        for gid, itms in sorted(client_dict.cash_packages().items())
        for item, count in itms
    ]
    _write_tsv('economy/cash_packages.tsv', ['group_id', 'item_code', 'count'], pkgs)
    print(f"Exported {len(pkgs)} cash package rows")

    states, groups = client_dict.random_boxes()
    criteria = client_dict.random_box_criteria()
    st_rows = [
        (rid, f'{float(prob):g}', ','.join(grps))
        for rid, grades in sorted(states.items())
        for prob, grps in grades
    ]
    _write_tsv('items/random_box_states.tsv', ['random_id', 'prob', 'groups'], st_rows)
    bg_rows = [
        (gid, item, int(cnt))
        for gid, itms in sorted(groups.items())
        for item, cnt in itms
    ]
    _write_tsv('items/random_box_groups.tsv', ['group_id', 'item_code', 'count'], bg_rows)
    cr_rows = [
        (rid, c['base_class'], c['item_type'], c['lv_min'], c['lv_max'],
         ','.join(f'{float(p):g}:{int(g)}' for p, g in c['grades']))
        for rid, c in sorted(criteria.items())
    ]
    _write_tsv('items/random_box_criteria.tsv', ['random_id', 'base_class', 'item_type', 'lv_min', 'lv_max', 'grades'], cr_rows)
    print(f"Exported {len(states)} random box states, {len(groups)} groups and {len(criteria)} criteria")


def export_pet_energy():
    data = client_dict.pet_energy()
    _write_tsv('pets/pet_satiety.tsv', ['key', 'value'], sorted(data['satiety'].items()))
    _write_tsv('pets/pet_feeds.tsv', ['item_code', 'energy', 'kind'],
               [(k, v['energy'], v['kind']) for k, v in sorted(data['feeds'].items())])
    forms = client_dict.pet_forms()
    _write_tsv(
        'pets/pet_forms.tsv',
        ['pet_id', 'demand_pet', 'demand_lv', 'demand_ar', 'type', 'skills'],
        [(k, v['demand_pet'], v['demand_lv'], v['demand_ar'], v['type'], ','.join(str(s) for s in v['skills']))
         for k, v in sorted(forms.items())],
    )
    levels = client_dict.pet_level_exp()
    _write_tsv('pets/pet_level_exp.tsv', ['level', 'upexp'],
               [(k, f'{float(v):g}') for k, v in sorted(levels.items())])
    print(f"Exported pet tables ({len(forms)} forms, {len(levels)} levels)")


def export_looting():
    mon, items, groups = client_dict.looting()
    lm_rows = [
        (did, r.get('mon_id', ''), r['looting_id'], f"{float(r['prob']):g}",
         f"{float(r.get('ave_hp', 0.0)):g}", int(bool(r.get('adjust_hp', False))), int(r.get('rotate', 1)))
        for did, rules in sorted(mon.items())
        for r in rules
    ]
    _write_tsv('world/looting_monsters.tsv', ['dungeon_id', 'mon_id', 'looting_id', 'prob', 'ave_hp', 'adjust_hp', 'rotate'], lm_rows)
    li_rows = [(lid, one, ','.join(grps)) for lid, (one, grps) in sorted(items.items())]
    _write_tsv('world/looting_items.tsv', ['looting_id', 'one_item', 'groups'], li_rows)
    lg_rows = [(gid, ','.join(itms)) for gid, itms in sorted(groups.items())]
    _write_tsv('world/looting_groups.tsv', ['group_id', 'items'], lg_rows)
    print(f"Exported looting tables for {len(mon)} dungeons")


def export_dungeon_rewards():
    prizes, dungeons = client_dict.dungeon_rewards()
    pr_rows = [
        (pcode, p.get('kind', ''), p.get('level', 1), p.get('grade', 0),
         ','.join(f'{code}:{int(cnt)}' for code, cnt in p.get('items', [])))
        for pcode, p in sorted(prizes.items())
    ]
    _write_tsv('world/dungeon_reward_prizes.tsv', ['prize_code', 'kind', 'level', 'grade', 'items'], pr_rows)
    dn_rows = [
        (did, pcode, *(f'{float(x):g}' for x in probs[:4]))
        for did, entries in sorted(dungeons.items())
        for pcode, probs in entries
    ]
    _write_tsv('world/dungeon_reward_dungeons.tsv', ['dungeon_id', 'prize_code', 'n_prob', 's_prob', 'r_prob', 'u_prob'], dn_rows)
    print(f"Exported {len(prizes)} prize groups for {len(dungeons)} dungeons")


def main():
    root = client_dict.data_root()
    print(f"Reading from {root}...")
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    export_starter_equipment()
    export_char_stats()
    export_levelup_ap()
    export_life_water()
    export_item_durabilities()
    export_item_overlap()
    export_equip_index()
    export_random_attributes()
    export_item_fields()
    export_untradeable_items()
    export_mark_items()
    export_npcs_and_stores()
    export_monsters()
    export_money_drops()
    export_skills()
    export_skill_formulas()
    export_map_gates()
    export_quests(root)
    export_dungeon_maps()
    export_achievements()
    export_tutorial_rewards()
    export_cash_and_random_boxes()
    export_pet_energy()
    export_looting()
    export_dungeon_rewards()
    export_life_targets()
    print("\nAll assets exported successfully!")


if __name__ == '__main__':
    main()
