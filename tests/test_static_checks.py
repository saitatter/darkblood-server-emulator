"""ruff and mypy over the code base (skipped when the dev tools are not installed:
pip install -r requirements-dev.txt)."""
import importlib.util
import subprocess
import sys
import unittest

from tests.common import ROOT


def _run(module, *args):
    return subprocess.run([sys.executable, '-m', module, *args], cwd=str(ROOT),
                          capture_output=True, text=True)


class StaticChecksTest(unittest.TestCase):
    @unittest.skipUnless(importlib.util.find_spec('ruff'), 'ruff not installed')
    def test_ruff(self):
        proc = _run('ruff', 'check', 'src', 'tests', 'tools')
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    @unittest.skipUnless(importlib.util.find_spec('mypy'), 'mypy not installed')
    def test_mypy(self):
        proc = _run('mypy', 'src/darkblood')
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)


if __name__ == '__main__':
    unittest.main()
