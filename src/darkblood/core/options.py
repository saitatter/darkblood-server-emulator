"""Shared configuration in research/client/darkblood_options.ini (edited by tools/launcher/launcher.py).

Sections:
  [network]  - Server host, game port, and relay port used by patches/network_redirect.c.
  [launcher] - Default account name and client count for tools/launcher/launcher.py / steam_api.dll.
  [client]   - Per-file client patches/hooks loaded by steam_api.dll on SteamAPI_Init.
  [server]   - Server-side toggles read by the Python server when used.
"""
import configparser
import json
import os
from pathlib import Path
from typing import Any, Dict, Mapping, Optional, Tuple, TypedDict

from darkblood import REPO_ROOT

OPTIONS_PATH = Path(os.environ.get(
    'DARKBLOOD_OPTIONS', REPO_ROOT / 'research' / 'client' / 'darkblood_options.ini'))

class NetworkOptions(TypedDict):
    host: str
    port: int
    relay_port: int


class LauncherOptions(TypedDict):
    account: str
    clients: int


class Options(TypedDict):
    network: NetworkOptions
    launcher: LauncherOptions
    options: Dict[str, bool]
    numbers: Dict[str, float]


NETWORK_DEFAULTS: NetworkOptions = {
    'host': '127.0.0.1',
    'port': 9400,
    'relay_port': 9401,
}

LAUNCHER_DEFAULTS: LauncherOptions = {
    'account': 'OfflinePlayer',
    'clients': 1,
}

# The option schema lives in assets/launcher/options.json, shared with the Rust
# launcher (crates/launcher). Order in the file is the GUI order.
SCHEMA_PATH = REPO_ROOT / 'assets' / 'launcher' / 'options.json'


def _load_schema() -> Dict[str, Any]:
    with open(SCHEMA_PATH, encoding='utf-8') as stream:
        return json.load(stream)


_SCHEMA = _load_schema()

# key -> (section, default, label, description).
OPTIONS: Dict[str, Tuple[str, bool, str, str]] = {
    o['key']: (o['section'], bool(o['default']), o['label'], o['description'])
    for o in _SCHEMA['toggles']
}

# Numeric server settings: key -> (section, default, label, description, minimum, maximum).
# Read live by the server (no restart needed after the launcher saves them).
NUMERIC_OPTIONS: Dict[str, Tuple[Any, ...]] = {
    o['key']: (o['section'], float(o['default']), o['label'], o['description'],
               float(o['min']), float(o['max']))
    for o in _SCHEMA['numbers']
}

# Category and backing implementation file for each option (used by the launcher UI).
PATCH_META: Dict[str, Tuple[str, str]] = {
    o['key']: (o['category'], o['source'])
    for o in _SCHEMA['toggles'] + _SCHEMA['numbers']
}

CATEGORIES = tuple((c['id'], c['title']) for c in _SCHEMA['categories'])


def _load_parser() -> configparser.ConfigParser:
    parser = configparser.ConfigParser()
    parser.read(OPTIONS_PATH, encoding='utf-8')
    return parser


def _parse_port(raw: object, default: int) -> int:
    try:
        port = int(str(raw).strip())
    except (TypeError, ValueError):
        return default
    return port if 1 <= port <= 65535 else default


def validate_network(host: Optional[str], port: object, relay_port: object = None) -> NetworkOptions:
    """Validate and normalize network settings; raises ValueError on bad input."""
    host_str = (host or '').strip()
    if not host_str or any(ch.isspace() for ch in host_str):
        raise ValueError('Server IP/host must be a non-empty hostname or IPv4 address')
    try:
        port_int = int(str(port).strip())
    except (TypeError, ValueError):
        raise ValueError('Game port must be an integer between 1 and 65535')
    if not (1 <= port_int <= 65535):
        raise ValueError('Game port must be between 1 and 65535')
    if relay_port is None or str(relay_port).strip() == '':
        relay_int = NETWORK_DEFAULTS['relay_port']
    else:
        try:
            relay_int = int(str(relay_port).strip())
        except (TypeError, ValueError):
            raise ValueError('Relay port must be an integer between 1 and 65535')
        if not (1 <= relay_int <= 65535):
            raise ValueError('Relay port must be between 1 and 65535')
    return {'host': host_str, 'port': port_int, 'relay_port': relay_int}


def read() -> Dict[str, bool]:
    """Return boolean toggle values for all OPTIONS."""
    parser = _load_parser()
    values = {}
    for key, (section, default, _, _) in OPTIONS.items():
        try:
            values[key] = parser.getboolean(section, key, fallback=default)
        except ValueError:
            values[key] = default
    return values


def read_network() -> NetworkOptions:
    """Return [network] settings: host, port, relay_port."""
    parser = _load_parser()
    host = parser.get('network', 'host', fallback=NETWORK_DEFAULTS['host']).strip()
    if not host:
        host = NETWORK_DEFAULTS['host']
    port = _parse_port(parser.get('network', 'port', fallback=str(NETWORK_DEFAULTS['port'])),
                       NETWORK_DEFAULTS['port'])
    relay_port = _parse_port(
        parser.get('network', 'relay_port', fallback=str(NETWORK_DEFAULTS['relay_port'])),
        NETWORK_DEFAULTS['relay_port'])
    return {'host': host, 'port': port, 'relay_port': relay_port}


def read_launcher() -> LauncherOptions:
    """Return [launcher] settings: account, clients."""
    parser = _load_parser()
    account = parser.get('launcher', 'account', fallback=LAUNCHER_DEFAULTS['account']).strip()
    if not account:
        account = LAUNCHER_DEFAULTS['account']
    try:
        clients = int(parser.get('launcher', 'clients', fallback=str(LAUNCHER_DEFAULTS['clients'])))
    except (TypeError, ValueError):
        clients = LAUNCHER_DEFAULTS['clients']
    clients = max(1, min(4, clients))
    return {'account': account, 'clients': clients}


def clamp_number(key: str, raw: object) -> float:
    """Parse and clamp a NUMERIC_OPTIONS value; falls back to the default when invalid."""
    _, default, _, _, lo, hi = NUMERIC_OPTIONS[key]
    try:
        value = float(str(raw).strip())
    except (TypeError, ValueError):
        return default
    if value != value:  # NaN
        return default
    return max(lo, min(hi, value))


def read_numbers() -> Dict[str, float]:
    """Return NUMERIC_OPTIONS values (clamped)."""
    parser = _load_parser()
    return {key: clamp_number(key, parser.get(section, key, fallback=str(default)))
            for key, (section, default, _, _, _, _) in NUMERIC_OPTIONS.items()}


_number_cache: Dict[str, Any] = {'stamp': None, 'values': None}


def number(key: str) -> float:
    """A NUMERIC_OPTIONS value, re-read only when the options file changes (cheap for hot paths)."""
    try:
        st = OPTIONS_PATH.stat()
        stamp: Tuple[str, Optional[int], Optional[int]] = (str(OPTIONS_PATH), st.st_mtime_ns, st.st_size)
    except OSError:
        stamp = (str(OPTIONS_PATH), None, None)
    if _number_cache['stamp'] != stamp or _number_cache['values'] is None:
        _number_cache['values'] = read_numbers()
        _number_cache['stamp'] = stamp
    return _number_cache['values'][key]


def read_all() -> Options:
    """Return full configuration dictionary: network, launcher, options and numbers."""
    return {
        'network': read_network(),
        'launcher': read_launcher(),
        'options': read(),
        'numbers': read_numbers(),
    }


def write_all(values: Optional[Mapping[str, object]] = None, network: Optional[Mapping[str, Any]] = None,
              launcher: Optional[Mapping[str, Any]] = None, numbers: Optional[Mapping[str, object]] = None) -> None:
    """Write configuration to OPTIONS_PATH, preserving unspecified sections."""
    current = read_all()
    opts = dict(current['options'])
    if values is not None:
        for key, (_, default, _, _) in OPTIONS.items():
            if key in values:
                opts[key] = bool(values[key])
            elif key not in opts:
                opts[key] = default

    net = current['network'].copy()
    if network is not None:
        net = validate_network(
            network.get('host', net['host']),
            network.get('port', net['port']),
            network.get('relay_port', net['relay_port']),
        )

    lnch = current['launcher'].copy()
    if launcher is not None:
        acc = (launcher.get('account', lnch['account']) or '').strip()
        lnch['account'] = acc or LAUNCHER_DEFAULTS['account']
        try:
            cnt = int(launcher.get('clients', lnch['clients']))
        except (TypeError, ValueError):
            cnt = LAUNCHER_DEFAULTS['clients']
        lnch['clients'] = max(1, min(4, cnt))

    parser = _load_parser()
    if not parser.has_section('network'):
        parser.add_section('network')
    parser.set('network', 'host', net['host'])
    parser.set('network', 'port', str(net['port']))
    parser.set('network', 'relay_port', str(net['relay_port']))

    if not parser.has_section('launcher'):
        parser.add_section('launcher')
    parser.set('launcher', 'account', lnch['account'])
    parser.set('launcher', 'clients', str(lnch['clients']))

    for key, (section, default, _, _) in OPTIONS.items():
        if not parser.has_section(section):
            parser.add_section(section)
        parser.set(section, key, '1' if opts.get(key, default) else '0')

    nums = dict(current['numbers'])
    if numbers is not None:
        for key in NUMERIC_OPTIONS:
            if key in numbers:
                nums[key] = clamp_number(key, numbers[key])
    for key, (section, default, _, _, _, _) in NUMERIC_OPTIONS.items():
        if not parser.has_section(section):
            parser.add_section(section)
        parser.set(section, key, f'{nums.get(key, default):g}')

    OPTIONS_PATH.parent.mkdir(parents=True, exist_ok=True)
    with open(OPTIONS_PATH, 'w', encoding='utf-8') as stream:
        stream.write(
            '; Dark Blood custom launcher & emulator options (tools/launcher/launcher.py).\n'
            '; [network] and [client] keys are applied by steam_api.dll on client start.\n'
            '; [server] keys are read by the Python server.\n'
        )
        parser.write(stream)


def write(values: Mapping[str, object]) -> None:
    """Write boolean toggle values while preserving [network] and [launcher]."""
    write_all(values=values)


def get(key: str) -> bool:
    return read()[key]
