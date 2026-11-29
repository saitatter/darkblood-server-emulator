"""Regression tests for character targeting in the launcher GM tab."""
import unittest
from unittest.mock import patch

import tests.common  # noqa: F401 - adds the source and tool directories
from launcher_app import client_ops, gm_channel


class LauncherGmTargetingTest(unittest.TestCase):
    def test_stale_target_never_reaches_the_only_active_client(self):
        status = {'ok': True, 'players': [{'char_id': 1, 'client_port': 12345}]}
        offline = {'ok': False, 'message': 'Character is not online.'}
        with patch.object(client_ops, 'query_gm_bridge', side_effect=[status, status, offline]) as bridge:
            with patch.object(gm_channel, 'send_command') as send:
                self.assertFalse(client_ops.run_gm_command('freecamera', char_id=2)['ok'])
                self.assertEqual(client_ops.run_gm_command('lv 30', char_id=2), offline)
                send.assert_not_called()
                bridge.assert_called_with({'action': 'exec', 'command': 'lv 30', 'char_id': 2})

    def test_port_without_matching_hook_never_uses_another_clients_hook(self):
        with patch.object(gm_channel, 'list_channels', return_value={7: 77}):
            with patch.object(gm_channel, 'pid_for_local_port', return_value=8):
                self.assertTrue(gm_channel.send_command('freecamera', 12345)['no_channel'])
                self.assertEqual(gm_channel.pick_channel(), (7, 77))

    def test_auto_requires_a_choice_when_multiple_characters_are_online(self):
        status = {'ok': True, 'players': [{'char_id': 1}, {'char_id': 2}]}
        with patch.object(client_ops, 'query_gm_bridge', return_value=status):
            with patch.object(gm_channel, 'send_command') as send:
                self.assertFalse(client_ops.run_gm_command('freecamera')['ok'])
                send.assert_not_called()
