"""Build-specific client addresses for the reverse-engineering tools.

The addresses point into the proprietary client and stay out of the public
repository. Keep them in the gitignored `research/client_addresses.local.json`
(see docs/CLIENT_HOOK.md), shaped as `{"tool name": {"key": "0x...", ...}}`.
"""
import json
import sys
from pathlib import Path

PATH = Path(__file__).resolve().parents[1] / 'research' / 'client_addresses.local.json'


def _value(raw):
    if isinstance(raw, str):
        return int(raw, 0)
    if isinstance(raw, list):
        return [_value(item) for item in raw]
    if isinstance(raw, dict):
        return {int(key, 0): value for key, value in raw.items()}
    return raw


def load_addresses(tool: str) -> dict:
    """The address table of `tool`, with hex strings converted to integers."""
    try:
        data = json.loads(PATH.read_text(encoding='utf-8'))
    except FileNotFoundError:
        sys.exit(f'{PATH} is missing: this tool needs the local client address table '
                 '(see docs/CLIENT_HOOK.md).')
    if tool not in data:
        sys.exit(f'{PATH} has no "{tool}" section.')
    return {key: _value(value) for key, value in data[tool].items()}
