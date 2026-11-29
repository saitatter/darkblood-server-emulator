"""Shared asset path resolution, test override lookup and Lua dict section helpers."""
from typing import Any, Dict, Iterator, List, Match, Optional, Pattern, Tuple, Union
import os
import re
from pathlib import Path
from darkblood import REPO_ROOT


ROOT = REPO_ROOT


ASSETS_DIR = REPO_ROOT / 'assets'


ID_RE = re.compile(r'^ {4}ID = "([^"]+)",?$')


NAME_RE = re.compile(r'^ {6}"([^"]+)",?$')


ITEM_RE = re.compile(r'^ {6}\{"([^"]+)", (-?\d+)\},?$')


def data_root() -> Path:
    env = os.environ.get('DARKBLOOD_CLIENT_DATA')
    base = Path(env) if env else ROOT.parent / 'darkblood-client-data'
    return base / 'lua_src' / 'data' / 'dict'


def _env_override(filename: str) -> Optional[Path]:
    """Return Path to a test override file if explicitly placed in DARKBLOOD_CLIENT_DATA."""
    env = os.environ.get('DARKBLOOD_CLIENT_DATA')
    if env:
        p = Path(env) / 'lua_src' / 'data' / 'dict' / filename
        if p.is_file():
            return p
    return None


def _quest_override_files() -> List[Path]:
    """Return quest files if explicitly placed in DARKBLOOD_CLIENT_DATA."""
    env = os.environ.get('DARKBLOOD_CLIENT_DATA')
    if env:
        root = Path(env) / 'lua_src' / 'data' / 'dict'
        if root.is_dir():
            files = sorted(root.glob('quest_*.lua'))
            if files:
                return files
    return []


def _quest_files() -> List[Path]:
    q_override = _quest_override_files()
    if q_override:
        return q_override
    root = data_root()
    return sorted(root.glob('quest_act*.lua')) if root.exists() else []


def _entries(path: Path, item_re: Pattern[str]) -> Iterator[Tuple[str, List[Any]]]:
    """Yield (ID, [StoreList values]) for top-level entries of a dict file."""
    if not path.exists():
        return
    current: Optional[str] = None
    values: List[Any] = []
    inside = False
    for line in path.read_text(encoding='utf-8', errors='replace').splitlines():
        m = ID_RE.match(line)
        if m:
            current = m.group(1)
            continue
        if line.startswith('    StoreList = {') and current:
            if line.rstrip().endswith('{}') or line.rstrip().endswith('{},'):
                yield current, []
                continue
            inside, values = True, []
            continue
        if inside:
            if line.startswith('    }'):
                assert current is not None
                yield current, values
                inside = False
                continue
            m = item_re.match(line)
            if m:
                values.append(m.groups() if m.lastindex and m.lastindex > 1 else m.group(1))


def _section(text: str, loader: str) -> str:
    """Body of `assert(<loader>({ ... }), "<loader>")` (first occurrence)."""
    start = text.find(loader + '({')
    if start == -1:
        return ''
    end = text.find('}), "%s")' % loader, start)
    return text[start:end if end != -1 else len(text)]


def _top_entries(section: str) -> List[str]:
    """Split a dict section into its top-level `  {` ... `  },` entries."""
    return re.split(r'\n  \{\n', section)[1:]


def tsv_rows(path: Union[str, Path]) -> List[List[str]]:
    """Data rows (header skipped) of a TSV file as lists of tab-separated columns."""
    return [line.split('\t') for line in Path(path).read_text(encoding='utf-8', errors='replace').splitlines()[1:]]


_LUA_TOKEN = re.compile(r'\s*(?:(\{|\}|=|,)|"((?:[^"\\]|\\.)*)"|([-+]?[0-9][0-9.eE+-]*)|([A-Za-z_]\w*))')


def lua_tables(text: str, loader: str) -> List[Any]:
    """Entries of every `assert(<loader>({ ... }))` section, concatenated in file order.

    Dict files such as making.lua split one loader over several sections
    (9 x DictKairo:LoadMaking); lua_table reads only the first.
    """
    out: List[Any] = []
    start = 0
    while True:
        start = text.find(loader + '({', start)
        if start == -1:
            return out
        section = lua_table(text, loader, start)
        out.extend(section if isinstance(section, list) else [section])
        start += len(loader)


def lua_table(text: str, loader: str, start: Optional[int] = None) -> Union[List[Any], Dict[str, Any]]:
    """The table literal passed to `assert(<loader>({ ... }), ...)`, as Python lists/dicts.

    A table whose entries are all `key = value` becomes a dict, one with only
    positional entries a list (strings, numbers and nested tables). Returns []
    when the section is missing. `start` selects a later section (lua_tables).
    """
    start = text.find(loader + '({') if start is None else start
    if start == -1:
        return []
    pos = start + len(loader) + 1

    def token() -> Match[str]:
        nonlocal pos
        m = _LUA_TOKEN.match(text, pos)
        if not m:
            raise ValueError(f'{loader}: unexpected Lua at {text[pos:pos + 40]!r}')
        pos = m.end()
        return m

    def value(m: Match[str]) -> Union[str, int, float, List[Any], Dict[str, Any]]:
        if m.group(1) == '{':
            return table()
        if m.group(2) is not None:
            return m.group(2)
        if m.group(3) is not None:
            num = m.group(3)
            return float(num) if any(c in num for c in '.eE') else int(num)
        return m.group(4)

    def table() -> Union[List[Any], Dict[str, Any]]:
        nonlocal pos
        keyed: Dict[str, Any] = {}
        items: List[Any] = []
        while True:
            m = token()
            if m.group(1) == '}':
                return keyed if keyed and not items else items
            if m.group(1) == ',':
                continue
            if m.group(4) is not None:
                after = _LUA_TOKEN.match(text, pos)
                if after and after.group(1) == '=':
                    pos = after.end()
                    keyed[m.group(4)] = value(token())
                    continue
            items.append(value(m))

    first = token()
    if first.group(1) != '{':
        return []
    return table()


def bundled_asset(name: str, override: object = None) -> Optional[Path]:
    """assets/<name> when it should be used: it exists and no client-data override replaces it."""
    if override:
        return None
    path = ASSETS_DIR / name
    return path if path.is_file() else None
