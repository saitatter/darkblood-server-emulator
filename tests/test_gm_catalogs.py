"""Unit tests for launcher GM ID catalogs and command parameter parsing."""
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT / 'tools' / 'launcher') not in sys.path:
    sys.path.insert(0, str(ROOT / 'tools' / 'launcher'))

from launcher_app.gm_catalogs import (  # noqa: E402
    PARAM_HINTS,
    catalog_categories,
    clamp_param_value,
    load_catalog,
    load_gm_pins,
    lookup_entry,
    move_item,
    parse_command_params,
    save_gm_pins,
    search_catalog,
    suggest_pin_label,
)


class GmCatalogsTest(unittest.TestCase):
    def test_all_catalogs_load_with_ids_and_names(self):
        for name, minimum in (
            ('item', 5000),
            ('monster', 1000),
            ('skill', 400),
            ('quest', 1000),
            ('buff', 1000),
            ('npc', 300),
            ('mount', 20),
        ):
            entries = load_catalog(name)
            self.assertGreaterEqual(len(entries), minimum, f'{name} catalog unexpectedly small')
            self.assertTrue(any(e.name for e in entries), f'{name} catalog missing names')

    def test_search_and_lookup_item_by_name_and_id(self):
        bag = lookup_entry('item', 'IbagU160')
        self.assertIsNotNone(bag)
        self.assertIn('Santa', bag.name)

        matches, total = search_catalog('item', 'santa starlight bag')
        self.assertGreaterEqual(total, 1)
        self.assertTrue(any(m.id == 'IbagU160' for m in matches))

        # Equipment items from items_equipment.md are merged into the 'item' catalog
        eq = lookup_entry('item', 'AbelF10N')
        self.assertIsNotNone(eq)
        self.assertTrue(eq.name)

    def test_crafting_materials_and_fishing_items_are_listed(self):
        # making.lua / fishing.lua define gathered ore and caught fish (DictItem:LoadItem).
        ore = lookup_entry('item', 'IMnr20N')
        self.assertIsNotNone(ore)
        self.assertEqual(ore.category, 'Crafting Materials')
        self.assertIsNotNone(lookup_entry('item', 'ILurN1'))

    def test_item_category_menu_filters_sections_and_equipment_kinds(self):
        tree = dict(catalog_categories('item'))
        self.assertEqual(tree['Crafting Materials'], 'section:Crafting Materials')
        equipment = [label for label, _ in tree['Equipment']]
        self.assertIn('Weapons', equipment)
        self.assertIn('Lv 1–15', equipment)

        materials, total = search_catalog('item', '', limit=500, category='section:Crafting Materials')
        self.assertEqual(total, len(materials))
        self.assertTrue(all(m.category == 'Crafting Materials' for m in materials))
        weapons, _ = search_catalog('item', '', limit=50, category='kind:Weapons')
        self.assertTrue(weapons and all(m.id.startswith('W') for m in weapons))
        _, all_equipment = search_catalog('item', '', category='group:Equipment')
        _, low_level = search_catalog('item', '', category='section:Equipment (Lv 1–15)')
        self.assertGreater(all_equipment, low_level)
        self.assertEqual(catalog_categories('monster'), [])

    def test_parse_command_params_identifies_catalogs_and_choices(self):
        specs = parse_command_params('<item_id> [count=1] [expire_min]')
        self.assertEqual([s.name for s in specs], ['item_id', 'count', 'expire_min'])
        self.assertEqual(specs[0].catalog, 'item')
        self.assertTrue(specs[0].required)
        self.assertFalse(specs[1].required)
        self.assertEqual(specs[1].default, '1')

        buff_specs = parse_command_params('<buff_id> [monster_id]')
        self.assertEqual([(s.name, s.catalog) for s in buff_specs], [('buff_id', 'buff'), ('monster_id', 'monster')])

        mount_specs = parse_command_params('<mount_id | off>')
        self.assertEqual(len(mount_specs), 1)
        self.assertEqual(mount_specs[0].catalog, 'mount')
        self.assertEqual(mount_specs[0].choices, ['off'])

        enum_specs = parse_command_params('<weapon | cloth> <level>')
        self.assertEqual(enum_specs[0].choices, ['weapon', 'cloth'])
        self.assertIsNone(enum_specs[0].catalog)
        self.assertEqual(enum_specs[1].name, 'level')

        self.assertEqual(parse_command_params('—'), [])

    def test_param_hints_bound_and_clamp_known_arguments(self):
        satiety, cash = parse_command_params('<satiety> [cash_flag]', 'petsatiety')
        self.assertEqual((satiety.hint.kind, satiety.hint.min, satiety.hint.max), ('int', 0, 150))
        self.assertEqual(cash.hint.kind, 'bool')
        self.assertTrue(satiety.hint.desc and cash.hint.desc)
        self.assertEqual([clamp_param_value(satiety.hint, v) for v in ('500', '-3', '42', '7.9')],
                         ['150', '0', '42', '7'])
        self.assertEqual([clamp_param_value(cash.hint, v) for v in ('0', '1', '5', 'off')], ['0', '1', '1', '0'])
        self.assertEqual(clamp_param_value(satiety.hint, 'abc'), 'abc')  # left as typed
        self.assertEqual(clamp_param_value(satiety.hint, ''), '')

        (critical,) = parse_command_params('<0..100>', 'critical')
        self.assertEqual((critical.hint.min, critical.hint.max, critical.hint.range_label()), (0, 100, '0–100'))
        (level,) = parse_command_params('<level>', 'lv')
        self.assertEqual(clamp_param_value(level.hint, '99'), '60')
        # The same argument name has no range on a command without a known one.
        (gold,) = parse_command_params('<amount>', 'ar')
        self.assertEqual(clamp_param_value(gold.hint, '-500'), '-500')
        (speed,) = parse_command_params('<rate>', 'speed')
        self.assertEqual(clamp_param_value(speed.hint, '1.5'), '1.5')
        _, count, _ = parse_command_params('<item_id>,<count=1>,[minutes]', 'itemcall')
        self.assertEqual(clamp_param_value(count.hint, '0'), '1')

    def test_gm_numeric_hints_keep_full_integer_precision_and_handle_non_finite_text(self):
        from launcher_app.gm_catalogs import clamp_param_value, param_hint

        ar = param_hint('ar', 'amount')
        self.assertEqual(clamp_param_value(ar, '9007199254740993'), '9007199254740993')
        self.assertEqual(clamp_param_value(ar, '-9223372036854775808'), '-9223372036854775808')
        for invalid in ('nan', 'inf', '-inf', '1e9999'):
            self.assertEqual(clamp_param_value(ar, invalid), invalid)
        speed = param_hint('speed', 'rate')
        self.assertEqual(clamp_param_value(speed, '1.5'), '1.5')

    def test_param_hints_match_documented_arguments(self):
        from launcher_app.gm_catalogs import ROOT as LAUNCHER_ROOT
        doc = (LAUNCHER_ROOT / 'docs' / 'GM_COMMANDS.md').read_text(encoding='utf-8')
        rows = {}
        for line in doc.splitlines():
            cells = [c.strip() for c in line.split(' | ')]
            if line.startswith('| `') and len(cells) >= 3:
                rows[cells[0].strip('| `')] = cells[2].replace('`', '').replace('\|', '|')
        for command, name in PARAM_HINTS:
            if command == 'dualskill':
                continue  # launcher-only entry (client_ops.parse_gm_commands_doc), not in the doc table
            self.assertIn(command, rows, command)
            names = [s.name.lower() for s in parse_command_params(rows[command], command)]
            self.assertIn(name, names, f'{command}: {name} not in {names}')

    def test_gm_pins_roundtrip_and_suggested_label(self):
        self.assertEqual(suggest_pin_label('itemcall IbagU160 1'), "Santa's Starlight Bag")
        self.assertEqual(suggest_pin_label('itemcall IbagU160 3'), "Santa's Starlight Bag x3")
        self.assertEqual(suggest_pin_label('%ar 500000'), 'ar 500000')
        self.assertEqual(suggest_pin_label('%itemcall IbagU160,3,5'), "Santa's Starlight Bag x3")
        self.assertEqual(suggest_pin_label('itemdrop IbagU160, 1'), "Santa's Starlight Bag")

        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'gm_pins.json'
            self.assertEqual(load_gm_pins(path), [])
            pins = [
                {'label': '25-Slot Bag', 'commands': ['%itemcall IbagU160 1']},
                {'label': 'Starter kit', 'commands': ['itemcall IRanCashEtc260 10', ' ', '%ar 500000']},
                {'label': 'Empty', 'commands': []},
                {'label': 'Old format', 'command': 'ar 1'},
            ]
            save_gm_pins(pins, path)
            loaded = load_gm_pins(path)
            self.assertEqual(loaded, [
                {'label': '25-Slot Bag', 'commands': ['itemcall IbagU160 1']},
                {'label': 'Starter kit', 'commands': ['itemcall IRanCashEtc260 10', 'ar 500000']},
            ])

    def test_failed_gm_pin_save_preserves_existing_macros(self):
        from unittest.mock import patch

        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'gm_pins.json'
            existing = [{'label': 'Existing', 'commands': ['ar 50']}]
            save_gm_pins(existing, path)
            with patch.object(Path, 'replace', side_effect=OSError('file locked')):
                with self.assertRaises(OSError):
                    save_gm_pins([{'label': 'New', 'commands': ['ar 20']}], path)
            self.assertEqual(load_gm_pins(path), existing)
            self.assertEqual(list(Path(tmp).iterdir()), [path])

    def test_move_item_reorders_and_clamps(self):
        items = ['a', 'b', 'c']
        self.assertEqual(move_item(items, 0, 1), 1)
        self.assertEqual(items, ['b', 'a', 'c'])
        self.assertEqual(move_item(items, 2, -5), 0)
        self.assertEqual(items, ['c', 'b', 'a'])
        self.assertEqual(move_item(items, 2, 1), 2)
        self.assertEqual(items, ['c', 'b', 'a'])

if __name__ == '__main__':
    unittest.main()
