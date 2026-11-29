"""Stored characters carry every canonical field (CHARACTER_DEFAULTS)."""
import json
import tempfile
import unittest
from pathlib import Path

import tests.common  # noqa: F401  (puts src/ on sys.path for single-file runs)
from darkblood.player_management.characters import CHARACTER_DEFAULTS, normalize_character
from darkblood.player_management.store import SqliteCharacterStore


class CharacterDefaultsTest(unittest.TestCase):
    def test_normalize_fills_defaults_and_keeps_starter_gear(self):
        char = {'id': 1, 'name': 'Norm', 'char_class': 2}
        self.assertTrue(normalize_character(char))
        for key in CHARACTER_DEFAULTS:
            self.assertIn(key, char)
        self.assertTrue(char['items'], 'starter gear comes before the empty default')
        self.assertEqual(char['char_class'], 2)
        self.assertFalse(normalize_character(char))

    def test_defaults_are_not_shared_between_records(self):
        a, b = {'id': 1}, {'id': 2}
        normalize_character(a)
        normalize_character(b)
        a['quests_done'].append(5)
        self.assertEqual(b['quests_done'], [])
        self.assertEqual(CHARACTER_DEFAULTS['quests_done'], [])

    def test_store_normalizes_records_written_before_a_field_existed(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / 'chars.db'
            with SqliteCharacterStore(db) as store:
                char = store.create('Acc', {'name': 'Old', 'char_class': 1})
                old = {k: v for k, v in char.items() if k not in ('quests_done', 'mark_bonus_cnt')}
                with store.lock:
                    store._get_connection().execute(
                        'UPDATE characters SET data_json = ? WHERE id = ?', (json.dumps(old), char['id']))
                    store._get_connection().commit()
            with SqliteCharacterStore(db) as reloaded:
                loaded = reloaded.get('Acc', char['id'])
                self.assertEqual(loaded['quests_done'], [])
                self.assertEqual(loaded['mark_bonus_cnt'], 0)


    def test_new_character_roulette_points_start_at_one_spin_and_grow(self):
        # Display and spin assumed 100.0 for a missing value; earning started from 0.0,
        # so the first kill dropped the shown points.
        from darkblood.games.handlers.commerce.stores import add_roulette_points
        char = {'id': 3}
        normalize_character(char)
        self.assertEqual(char['roulette_points'], 100.0)
        self.assertGreaterEqual(add_roulette_points(char, 0), 100.0)


if __name__ == '__main__':
    unittest.main()
