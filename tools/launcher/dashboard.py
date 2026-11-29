#!/usr/bin/env python3
"""Dark Blood Server Emulator - Web Dashboard & Administration Tool.

Provides real-time server telemetry, character management, opcode exploration,
and GM diagnostics through a modern, standalone web UI.
"""
import argparse
import json
import socket
import sys
import time
from http.server import HTTPServer, BaseHTTPRequestHandler
from pathlib import Path
from urllib.parse import urlparse, parse_qs

# Ensure darkblood package and sibling dashboard_ui are importable
LAUNCHER_DIR = Path(__file__).resolve().parent
REPO_ROOT = LAUNCHER_DIR.parents[1]
for _p in (str(LAUNCHER_DIR), str(REPO_ROOT), str(REPO_ROOT / 'src')):
    if _p not in sys.path:
        sys.path.insert(0, _p)

from darkblood.player_management.store import SqliteCharacterStore  # noqa: E402 (after sys.path)
from dashboard_ui import DASHBOARD_HTML  # noqa: E402 (after sys.path)

DEFAULT_ACCOUNT = 'OfflinePlayer'  # single local account (Steam shim persona)


CLASS_NAMES = {
    1: 'Warrior (Slayer)',
    2: 'Knight (Paladin)',
    3: 'Hunter (Shooter)',
    4: 'Thief (Assassin)',
    5: 'Breaker',
    6: 'Mage'
}


def probe_socket(host: str, port: int, timeout: float = 0.5) -> dict:
    """Check if a TCP port is open and measure response latency."""
    start = time.perf_counter()
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    sock.settimeout(timeout)
    try:
        sock.connect((host, port))
        elapsed_ms = (time.perf_counter() - start) * 1000.0
        sock.close()
        return {'open': True, 'latency_ms': round(elapsed_ms, 2)}
    except (socket.timeout, ConnectionRefusedError, OSError):
        return {'open': False, 'latency_ms': None}


def load_opcodes_tsv() -> list:
    """Load opcode definitions from assets/opcodes.tsv."""
    tsv_path = REPO_ROOT / 'assets' / 'opcodes.tsv'
    opcodes = []
    if not tsv_path.exists():
        return opcodes

    # Known implemented opcodes in the emulator
    implemented = {
        2006, 2007, 2012, 2013, 2018, 2019, 2021, 2022, 2023, 2024, 2028, 2030,
        2031, 2036, 2037, 2038, 2039, 2040, 2041, 2042, 2043, 2044, 2045, 2046,
        2047, 2048, 2049, 2065, 2066, 2073, 2074, 2075, 2076, 2080, 2082, 2085,
        2092, 2102, 2109, 2111, 2112, 2118, 2119, 2120, 2130, 2131, 2132, 2133,
        2137, 2138, 2139, 2140, 2141, 2142, 2148, 2149, 2150, 2151, 2152, 2153,
        2154, 2155, 2157, 2158, 2164, 2165, 2170, 2171, 2179, 2180, 2181, 2182,
        2183, 2184, 2185, 2186, 2187, 2188, 2189, 2190, 2196, 2200, 2201, 2202,
        2203, 2205, 2216, 2217, 2220, 2221, 2222, 2223, 2224, 2225, 2227, 2228,
        2229, 2230, 2231, 2234, 2235, 2245, 2246, 2247, 2248, 2249, 2250, 2251,
        2252, 2253, 2254, 2255, 2256, 2257, 2280, 2283, 2286, 2304, 2305, 2321,
        2322, 2327, 2328, 2335, 2336, 2348, 2349, 2350, 2351, 2362, 2363, 2364,
        2365, 2369, 2370, 2390, 2391, 2400, 2401, 2402, 2403, 2406, 2407, 2437,
        2438, 2442, 2443, 2451, 2452, 2457, 2458, 2470, 2471, 2475, 2476, 2477,
        2478, 2479, 2480, 2484, 2485, 2488, 2489, 2490, 2491, 2492, 2493, 2494,
        2495, 2500, 2501, 2516, 2517, 2518, 2519, 2523, 2524, 2536, 2537, 2538,
        2539, 2571, 2572, 2573, 2574, 2576, 2577, 2578, 2579, 2580, 2581, 2582,
        2630, 2631, 2676, 2677, 2697, 2698, 2709, 2710, 5096, 5114, 5117, 5118,
        5119, 5122, 5123, 5165, 5166, 5256, 5257, 5258, 5259, 5260, 5261, 5344,
        5345, 5346, 5351, 5352, 5353, 5354, 5355, 5362, 5363, 5364, 5365, 5366,
        5367, 6011, 6012, 6028, 6029
    }

    try:
        with open(tsv_path, 'r', encoding='utf-8') as f:
            for line in f:
                line = line.strip()
                if not line or line.startswith('#') or '\t' not in line:
                    continue
                parts = line.split('\t', 1)
                try:
                    opcode_id = int(parts[0])
                except ValueError:
                    continue
                name = parts[1]
                domain = name.split('_')[0] if '_' in name else 'OTHER'
                opcodes.append({
                    'id': opcode_id,
                    'hex': f'0x{opcode_id:04X}',
                    'name': name,
                    'domain': domain,
                    'implemented': opcode_id in implemented
                })
    except (OSError, ValueError) as e:
        print(f"Error loading opcodes: {e}", file=sys.stderr)
    return opcodes


class DashboardHandler(BaseHTTPRequestHandler):
    """HTTP Request Handler for Dashboard API and Frontend."""

    store = SqliteCharacterStore()
    opcodes_cache = load_opcodes_tsv()

    def do_GET(self):
        url = urlparse(self.path)
        path = url.path

        if path == '/' or path == '/index.html':
            self.serve_html()
        elif path == '/api/status':
            self.serve_api_status()
        elif path == '/api/characters':
            self.serve_api_characters()
        elif path.startswith('/api/character/'):
            char_id_str = path.split('/')[-1]
            try:
                char_id = int(char_id_str)
                self.serve_api_character_detail(char_id)
            except ValueError:
                self.send_error(400, 'Invalid character ID')
        elif path == '/api/opcodes':
            self.serve_api_opcodes(parse_qs(url.query))
        elif path == '/api/account/cash':
            self.serve_account_cash(parse_qs(url.query).get('account', [DEFAULT_ACCOUNT])[0])
        else:
            self.send_error(404, 'Not Found')

    def do_POST(self):
        url = urlparse(self.path)
        path = url.path
        length = int(self.headers.get('Content-Length', 0))
        body = self.rfile.read(length) if length > 0 else b'{}'
        try:
            data = json.loads(body.decode('utf-8'))
        except (UnicodeDecodeError, json.JSONDecodeError, ValueError):
            data = {}

        if path.startswith('/api/character/') and path.endswith('/modify'):
            parts = path.split('/')
            try:
                char_id = int(parts[3])
                self.handle_character_modify(char_id, data)
            except (IndexError, ValueError):
                self.send_error(400, 'Invalid character ID')
        elif path == '/api/test_probe':
            self.handle_test_probe(data)
        elif path == '/api/account/cash':
            self.handle_account_cash(data)
        else:
            self.send_error(404, 'Endpoint Not Found')

    def do_DELETE(self):
        url = urlparse(self.path)
        path = url.path
        if path.startswith('/api/character/'):
            try:
                char_id = int(path.split('/')[-1])
                self.handle_character_delete(char_id)
            except ValueError:
                self.send_error(400, 'Invalid character ID')
        else:
            self.send_error(404, 'Endpoint Not Found')

    def send_json(self, data, code=200):
        payload = json.dumps(data, indent=2).encode('utf-8')
        self.send_response(code)
        self.send_header('Content-Type', 'application/json; charset=utf-8')
        self.send_header('Content-Length', str(len(payload)))
        self.send_header('Access-Control-Allow-Origin', '*')
        self.end_headers()
        self.wfile.write(payload)

    def serve_api_status(self):
        game_probe = probe_socket('127.0.0.1', 9400)
        relay_probe = probe_socket('127.0.0.1', 9401)
        
        all_chars = self.store.all_characters()
        accounts = set(acc for acc, _ in all_chars)

        status = {
            'servers': {
                'game': {
                    'name': 'Dark Blood Game Server',
                    'endpoint': '127.0.0.1:9400',
                    'status': 'ONLINE' if game_probe['open'] else 'OFFLINE',
                    'latency_ms': game_probe['latency_ms']
                },
                'relay': {
                    'name': 'Dark Blood Relay Server',
                    'endpoint': '127.0.0.1:9401',
                    'status': 'ONLINE' if relay_probe['open'] else 'OFFLINE',
                    'latency_ms': relay_probe['latency_ms']
                }
            },
            'database': {
                'type': 'SQLite Primary Backend',
                'path': str(self.store.path),
                'total_accounts': len(accounts),
                'total_characters': len(all_chars),
                'next_id': getattr(self.store, 'next_id', 1)
            },
            'opcodes': {
                'total_discovered': len(self.opcodes_cache),
                'implemented': sum(1 for op in self.opcodes_cache if op['implemented'])
            },
            'system': {
                'python_version': sys.version.split()[0],
                'platform': sys.platform,
                'repo_root': str(REPO_ROOT)
            }
        }
        self.send_json(status)

    def serve_api_characters(self):
        result = []
        for acc, c in self.store.all_characters():
            result.append({
                'id': c.get('id'),
                'account': acc,
                'name': c.get('name', 'Unknown'),
                'class_id': c.get('char_class', 1),
                'class_name': CLASS_NAMES.get(c.get('char_class', 1), f"Class {c.get('char_class')}"),
                'level': c.get('level', 1),
                'tutorial_cleared': c.get('tutorial_cleared', False),
                'item_count': len(c.get('items', [])),
                'quests_active': len(c.get('quests_active', {})),
                'quests_done': len(c.get('quests_done', []))
            })
        self.send_json(result)

    def serve_api_character_detail(self, char_id: int):
        for acc, c in self.store.all_characters():
            if c.get('id') == char_id:
                detail = dict(c)
                detail['account'] = acc
                detail['class_name'] = CLASS_NAMES.get(c.get('char_class', 1), f"Class {c.get('char_class')}")
                self.send_json(detail)
                return
        self.send_json({'error': 'Character not found'}, code=404)

    def handle_character_modify(self, char_id: int, updates: dict):
        found = False
        for acc, c in self.store.all_characters():
            if c.get('id') == char_id:
                if 'level' in updates:
                    c['level'] = max(1, min(60, int(updates['level'])))
                if 'name' in updates and updates['name'].strip():
                    c['name'] = updates['name'].strip()
                if 'tutorial_cleared' in updates:
                    c['tutorial_cleared'] = bool(updates['tutorial_cleared'])
                if 'gold' in updates:
                    c['gold'] = max(0, int(updates['gold']))
                if hasattr(self.store, 'update'):
                    self.store.update(acc, c)
                else:
                    self.store.save()
                found = True
                break
        if found:
            self.send_json({'success': True, 'char_id': char_id})
        else:
            self.send_json({'error': 'Character not found'}, code=404)

    def serve_account_cash(self, account: str):
        self.send_json({'account': account, 'cash': self.store.account_cash(account)})

    def handle_account_cash(self, data: dict):
        """Cheat: change the cash shop balance (2370 u64 cash) of an account.

        {"add": n} adds (negative subtracts), {"set": n} replaces. The game
        server reads the value on every 2369, e.g. when the cash shop opens.
        """
        account = str(data.get('account') or DEFAULT_ACCOUNT)
        try:
            if 'set' in data:
                cash = self.store.set_account_cash(account, int(data['set']))
            else:
                cash = self.store.add_account_cash(account, int(data.get('add', 0)))
        except (TypeError, ValueError):
            self.send_json({'error': 'amount must be an integer'}, code=400)
            return
        self.send_json({'success': True, 'account': account, 'cash': cash})

    def handle_character_delete(self, char_id: int):
        for acc, c in self.store.all_characters():
            if c.get('id') == char_id:
                self.store.delete(acc, char_id)
                self.send_json({'success': True, 'deleted_id': char_id})
                return
        self.send_json({'error': 'Character not found'}, code=404)

    def serve_api_opcodes(self, query_params: dict):
        search = query_params.get('q', [''])[0].lower()
        domain = query_params.get('domain', [''])[0].upper()
        only_impl = query_params.get('implemented', [''])[0].lower() == 'true'

        filtered = []
        for op in self.opcodes_cache:
            if domain and op['domain'] != domain:
                continue
            if only_impl and not op['implemented']:
                continue
            if search:
                if (search not in op['name'].lower() and
                    search not in str(op['id']) and
                    search not in op['hex'].lower()):
                    continue
            filtered.append(op)
        self.send_json(filtered[:500])

    def handle_test_probe(self, data: dict):
        target = data.get('target', 'game')
        port = 9400 if target == 'game' else 9401
        res = probe_socket('127.0.0.1', port, timeout=1.0)
        self.send_json({
            'target': target,
            'port': port,
            'reachable': res['open'],
            'latency_ms': res['latency_ms']
        })

    def serve_html(self):
        html_content = DASHBOARD_HTML
        payload = html_content.encode('utf-8')
        self.send_response(200)
        self.send_header('Content-Type', 'text/html; charset=utf-8')
        self.send_header('Content-Length', str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def log_message(self, format, *args):
        # Silent dashboard logging to keep console clean
        pass


def main():
    parser = argparse.ArgumentParser(description='Dark Blood Emulator GM Dashboard')
    parser.add_argument('--port', type=int, default=9494, help='Dashboard HTTP port (default: 9494)')
    parser.add_argument('--host', type=str, default='127.0.0.1', help='Host to bind (default: 127.0.0.1)')
    args = parser.parse_args()

    server = HTTPServer((args.host, args.port), DashboardHandler)
    print("=======================================================")
    print(" Dark Blood Server Emulator - GM Dashboard Online")
    print(f" URL: http://{args.host}:{args.port}/")
    print("=======================================================")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopping Dashboard...")
        server.server_close()


if __name__ == '__main__':
    main()
