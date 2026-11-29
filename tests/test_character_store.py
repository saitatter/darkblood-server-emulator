"""Unit tests for the SQLite character store and inventory initialization."""
import tempfile
import unittest
from pathlib import Path

import tests.common  # noqa: F401  (puts src/ on sys.path for single-file runs)
from darkblood.player_management.characters import ensure_inventory
from darkblood.player_management.store import SqliteCharacterStore


class InventoryTest(unittest.TestCase):
    def test_rewards_fill_every_bag_within_capacity(self):
        from darkblood.player_management.characters import add_reward_items, free_bag_slots
        char = dict(bags=[dict(bag_id=1, b28=255, w2a=0xFFFF),
                          dict(bag_id=38, code='Ibaga0004', b29=5, w2a=1),
                          dict(bag_id=3, code='Ibaga0003', b29=2, w2a=0)],
                    items=[dict(code='X', uid=1, container=3, slot=0)])
        self.assertEqual(free_bag_slots(char), 6)
        stored = add_reward_items(char, [('A', 1), ('B', 1), ('C', 1)])
        # UI slot 0 (bag 3) first, within its capacity, then bag 38.
        self.assertEqual([(r['container'], r['slot']) for r in stored], [(3, 1), (38, 0), (38, 1)])
        self.assertEqual(free_bag_slots(char), 3)

    def test_rewards_top_up_stacks_up_to_the_overlap_count(self):
        from darkblood.games.game_data.client_dict import item_stack_limit
        from darkblood.player_management.characters import add_reward_items, free_cells, slots_needed
        # item_overlap.lua: CodeID "I" + SubID "Mnr" stacks to 1000, "Rid" to 10, bags to 1.
        self.assertEqual(item_stack_limit('IMnr20N'), 1000)
        self.assertEqual(item_stack_limit('IRid1Cash46'), 10)
        self.assertEqual(item_stack_limit('IbagU160'), 1)
        self.assertIsNone(item_stack_limit('Zunknown'))

        char = dict(bags=[dict(bag_id=3, code='Ibaga0004', b29=5, w2a=0)],
                    items=[dict(code='IMnr20N', uid=1, container=3, slot=0),
                           dict(code='IMnr20N', uid=2, container=3, slot=1, count=999),
                           dict(code='IRid1Cash46', uid=3, container=3, slot=2, count=9),
                           dict(code='IMnr20N', uid=4, container=1, slot=0)],  # not in a bag
                    next_item_uid=10)
        # A full-looking bag still accepts ore that fits in existing stacks.
        self.assertEqual(slots_needed([('IMnr20N', 1)], char), 0)
        self.assertEqual(slots_needed([('IMnr20N', 1)]), 1)       # without char: conservative
        self.assertEqual(slots_needed([('IRid1Cash46', 25)], char), 3)  # 1 tops up, then 10+10+4

        stored = add_reward_items(char, [('IMnr20N', 3), ('IMnr20N', 1)])
        self.assertEqual([(r['uid'], r.get('count', 1)) for r in stored], [(1, 5)])
        stored = add_reward_items(char, [('IMnr20N', 997)])
        self.assertEqual([(r['uid'], r.get('count', 1)) for r in stored], [(1, 1000), (2, 1000), (10, 1)])
        char['items'].pop()
        self.assertEqual(len(free_cells(char)), 2)
        self.assertEqual(char['items'][3].get('count', 1), 1)  # equipped/other containers untouched

        stored = add_reward_items(char, [('IRid1Cash46', 12)])
        self.assertEqual([(r['uid'], r.get('count', 1)) for r in stored], [(3, 10), (11, 10), (12, 1)])
        self.assertEqual(len(free_cells(char)), 0)

    def test_ensure_inventory_adds_default_equipment_and_bag(self):
        char = {'id': 1, 'name': 'Thief', 'char_class': 4}
        changed = ensure_inventory(char)
        self.assertTrue(changed)
        self.assertIn('bags', char)
        self.assertIn('items', char)
        # Inventory bag uses container 3 (2 is ignored by 0x008354D0), capacity 5
        bag2 = next((b for b in char['bags'] if b.get('bag_id') == 3), None)
        self.assertIsNotNone(bag2)
        self.assertEqual(bag2['b29'], 5)
        self.assertEqual(bag2['code'], 'Ibaga0004')
        # Items list initialized
        self.assertIsInstance(char['items'], list)

        # Calling again on already populated char does not re-add
        self.assertFalse(ensure_inventory(char))


class SqliteCharacterStoreTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.db_path = Path(self.tmp.name) / 'darkblood.db'
        self.store = SqliteCharacterStore(db_path=self.db_path)

    def tearDown(self):
        self.store.close()
        self.tmp.cleanup()

    def test_scratch_character_registers_chosen_crafting_profession(self):
        from test_data import create_character

        created = create_character(self.tmp.name, 'ScratchCrafter', skills={9000: 1, 9007: 0, 9009: 1})
        char = self.store.get('OfflinePlayer', created['id'])
        self.assertEqual(char['skills']['9000'], 1)
        self.assertEqual(char['learned_proficiencies'], [2])

    def test_sqlite_create_and_get_character(self):
        req = {'name': '  SqlHero  ', 'char_class': 2}
        char = self.store.create('PlayerAccount', req)
        self.assertIsNotNone(char)
        self.assertEqual(char['name'], 'SqlHero')
        self.assertEqual(char['id'], 1)
        self.assertEqual(char['level'], 1)

        found = self.store.get('PlayerAccount', 1)
        self.assertEqual(found['name'], 'SqlHero')
        chars = self.store.characters('PlayerAccount')
        self.assertEqual(len(chars), 1)
        self.store.save_char('PlayerAccount', char['id'])
        with SqliteCharacterStore(db_path=self.db_path) as reopened:
            self.assertEqual(reopened.get_by_name('SqlHero')[1]['id'], char['id'])

    def test_sqlite_duplicate_name_case_insensitive_rejected(self):
        self.store.create('Account1', {'name': 'Paladin', 'char_class': 1})
        dup = self.store.create('Account2', {'name': 'paladin', 'char_class': 2})
        self.assertIsNone(dup)

    def test_sqlite_delete_character(self):
        char = self.store.create('Acc', {'name': 'SqlToDel', 'char_class': 1})
        self.assertTrue(self.store.delete('Acc', char['id']))
        self.assertIsNone(self.store.get('Acc', char['id']))
        self.assertEqual(len(self.store.characters('Acc')), 0)
        self.assertFalse(self.store.delete('Acc', 999))


if __name__ == '__main__':
    unittest.main()


class DefaultEquipmentSlotTest(unittest.TestCase):
    def test_slots_follow_item_part_not_list_order(self):
        from darkblood.player_management.characters import equip_slot_for
        taken = set()
        warrior = ['Abelw0002', 'Abodw0002', 'Aglow0001', 'Ashow0001', 'Ahelw0000',
                   'Wlsww0001', 'AderW1N', 'Waxew0000']
        slots = {}
        for code in warrior:
            slot = equip_slot_for(code, taken)
            taken.add(slot)
            slots[code] = slot
        self.assertEqual(slots, {'Abelw0002': 5, 'Abodw0002': 2, 'Aglow0001': 3, 'Ashow0001': 4,
                                 'Ahelw0000': 13, 'Wlsww0001': 0, 'AderW1N': 6, 'Waxew0000': None})

    def test_knight_third_weapon_goes_to_bag(self):
        from darkblood.player_management.characters import equip_slot_for
        taken = {0}
        self.assertEqual(equip_slot_for('Ashik0001', taken), 1)
        taken.add(1)
        self.assertIsNone(equip_slot_for('Wmack0000', taken))
