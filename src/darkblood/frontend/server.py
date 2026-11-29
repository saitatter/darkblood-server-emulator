"""Loopback ProudNet server for the Dark Blood client.

Handshake recovered from the client (see docs/PROTOCOL.md):
  C->S 0x30 report      S->C 0x05 settings + RSA public key (handler 0xB5C8D0)
  C->S 0x06 keys        S->C 0x07 session-key accepted       (handler 0xB5CF80)
  C->S 0x08 request     S->C 0x0B connection success         (handler 0xB5ED30)
Application messages from the client arrive AES-wrapped as type 0x26.
"""
import asyncio
import json
import logging
import queue
import struct
import threading
import time
import uuid
from itertools import count
from pathlib import Path
from typing import Dict, Optional, TextIO, Tuple, Union

from darkblood import REPO_ROOT
from darkblood.core import options as server_options
from darkblood.core.network.crypto import AES, CryptoError, RSAKey, envelope_decrypt
from darkblood.core.network.proudnet import (
    FAST_KEY_BITS, ProtocolError, connection_success, frame, pop_frame, read_scalar, scalar,
)
from darkblood.core.serialization.wire import WireMessage
from darkblood.frontend.relay import RELAY_RMI, RELIABLE_RELAY1, UNRELIABLE_RELAY1, RelayGroups
from darkblood.games.handlers.arena import ArenaState
from darkblood.games.handlers.dungeon.rooms import DungeonRoom
from darkblood.games.life_targets import LifeTargetState
from darkblood.games.services import GameServices, current as current_services, install as install_services
from darkblood.games.session import GameSession
from darkblood.games.world import GameWorldManager


ROOT = REPO_ROOT

logger = logging.getLogger('ProudNet')

AES_KEY_BITS = 128


def server_settings() -> bytes:
    # Reader 0xB70DE0 (fixed-width little-endian fields); defaults 0xB82850.
    return (struct.pack('<B', 0)                     # +00 fallback method
            + struct.pack('<iii', 0x10000, 0x10000, 60000)  # +04 +08 +0C
            + struct.pack('<B', 2)                   # +10 direct-P2P start condition
            + struct.pack('<i', 0x7fffffff)          # +14 over-send threshold
            + struct.pack('<B', 1)                   # +18 Nagle
            + struct.pack('<ii', AES_KEY_BITS, FAST_KEY_BITS)  # +1C +20 key lengths (bits)
            + bytes([0, 1, 0, 0])                    # +24..+27
            + bytes([1, 0, 0])                       # +2C..+2E
            + struct.pack('<i', 0))                  # +28


def read_blob(data: bytes, offset: int) -> Tuple[bytes, int]:
    result = read_scalar(data, offset)
    if result is None:
        raise ProtocolError('Truncated blob length')
    size, start = result
    if size < 0 or start + size > len(data):
        raise ProtocolError('Truncated blob')
    return data[start:start + size], start + size


class Session:
    char_id: int  # Set by the relay before the session enters a group.

    def __init__(self, server: 'BootstrapServer', reader: asyncio.StreamReader,
                 writer: asyncio.StreamWriter, host_id: int) -> None:
        self.server, self.reader, self.writer = server, reader, writer
        self.peer = writer.get_extra_info('peername')
        self.host_id = host_id
        self.state = 'new'
        self.aes: Optional[AES] = None
        self.fast_key: Optional[bytes] = None
        self.app = GameSession(self) if server.role == 'game' else None

    def record(self, event: str, data: Union[bytes, bytearray, WireMessage] = b'', **extra: object) -> None:
        """Log an event; `data` is bytes or a decoded WireMessage (logged re-encoded)."""
        if not self.server.wire_log_enabled and not logger.isEnabledFor(logging.INFO):
            return
        if isinstance(data, WireMessage):
            data = data.encode()
        self.server.record(self.peer, event, data, **extra)

    async def send_payload(self, payload: bytes, note: Optional[str] = None) -> None:
        if self.writer.is_closing():
            raise ConnectionError('Cannot send to a closing connection')
        wire = frame(payload)
        self.record('send', wire, note=note)
        self.writer.write(wire)
        await self.writer.drain()

    async def send_event(self, event_bytes: bytes, note: Optional[str] = None) -> None:
        await self.send_payload(b'\x02' + event_bytes, note=note)

    async def run(self) -> None:
        buffer = bytearray()
        self.record('connect')
        try:
            while True:
                data = await self.reader.read(65536)
                if not data:
                    break
                self.record('recv', data)
                buffer.extend(data)
                while True:
                    payload = pop_frame(buffer)
                    if payload is None:
                        break
                    await self.handle(payload)
        except (ConnectionError, OSError, ProtocolError, CryptoError) as exc:
            logger.info('%s closed: %r', self.peer, exc)
        finally:
            self.record('disconnect')
            if self.server.relay_groups is not None:
                await self.server.relay_groups.disconnect(self)
            elif self.app is not None:
                try:
                    await self.app.on_disconnect()
                except Exception:
                    # Cleanup must not stop the socket from closing, but a failure here is a bug.
                    logger.exception('Error in session on_disconnect')
            self.writer.close()
            try:
                await self.writer.wait_closed()
            except (ConnectionError, OSError):
                pass

    async def handle(self, payload: bytes) -> None:
        kind = payload[0]
        if kind not in (RELIABLE_RELAY1, UNRELIABLE_RELAY1):
            self.record('message', payload)
        if kind == 0x30 and self.state == 'new':
            if len(payload) != 5 or struct.unpack('<I', payload[1:])[0] != 0x4000000f:
                raise ProtocolError('Unsupported transport report')
            key = self.server.rsa.public_der()
            await self.send_payload(b'\x05\x00' + server_settings() + scalar(len(key)) + key,
                                    note='server connection hint')
            self.state = 'keys'
        elif kind == 0x06 and self.state == 'keys':
            session_cipher, offset = read_blob(payload, 1)
            fast_cipher, offset = read_blob(payload, offset)
            if offset != len(payload):
                raise ProtocolError('Trailing bytes in session-key message')
            session_key = self.server.rsa.oaep_decrypt(session_cipher)
            self.aes = AES(session_key)
            self.fast_key = envelope_decrypt(self.aes, fast_cipher)
            self.record('session-key', session_key, fast_key=self.fast_key.hex())
            await self.send_payload(b'\x07', note='session key accepted')
            self.state = 'request'
        elif kind == 0x08 and self.state == 'request':
            await self.send_payload(connection_success(self.host_id, self.server.guid, self.peer),
                                    note='connection success')
            self.state = 'connected'
            if self.app is not None:
                await self.app.on_connected()
        elif self.state != 'connected':
            raise ProtocolError('Unexpected message 0x%02x in state %s' % (kind, self.state))
        elif kind == 0x1c and len(payload) == 13:
            # Client timer at 0xB4A225; pong reader 0xB5F220.
            await self.send_payload(b'\x1e' + payload[1:9] + struct.pack('<Q', int(time.monotonic() * 1000)))
        elif payload == b'\x1d':
            await self.send_payload(b'\x1f')
        elif kind in (0x26, 0x27):
            await self.handle_encrypted(payload)
        elif kind in (RELIABLE_RELAY1, UNRELIABLE_RELAY1) and self.server.relay_groups is not None:
            await self.server.relay_groups.forward(self, payload)
        elif kind in (0x02, 0x03):
            if self.app is not None:
                await self.app.on_user_message(payload[1:])
            else:
                self.record('relay-user-message', payload[1:])
        elif kind == 0x01:
            await self.handle_rmi(payload)
        else:
            self.record('unhandled', payload)

    async def handle_rmi(self, payload: bytes) -> None:
        if len(payload) >= 3:
            rmi_id = struct.unpack_from('<H', payload, 1)[0]
            if rmi_id == 0xfa01:
                # ProudNet Rmi_ReliablePing -> reply with Rmi_ReliablePong (0xfa02)
                pong = b'\x01' + struct.pack('<H', 0xfa02) + payload[3:]
                await self.send_payload(pong, note='RMI pong 0xfa02')
                return
            elif rmi_id == 0xfa06:
                # ProudNet Relay / P2P notify (ProudC2S::Proxy method 15/16)
                self.record('rmi-fa06', payload)
                return
            elif rmi_id == 0xfa13:
                self.record('rmi-fa13', payload)
                return
            elif self.server.relay_groups is not None and rmi_id in RELAY_RMI:
                await self.server.relay_groups.handle_rmi(self, rmi_id, payload[3:])
                return
        self.record('unhandled-rmi', payload)

    async def handle_encrypted(self, payload: bytes) -> None:
        # Writer 0xB762C0: type, encryption mode (u8), scalar length, ciphertext.
        if payload[0] != 0x26:
            self.record('unhandled-fast', payload)
            return
        mode = payload[1]
        cipher, offset = read_blob(payload, 2)
        if self.aes is None:
            raise ProtocolError('Received encrypted message before key exchange')
        plain = envelope_decrypt(self.aes, cipher)
        # Reliable sends prefix a u16 encryption counter (writer 0x955E30).
        counter = struct.unpack_from('<H', plain)[0]
        self.record('decrypted', plain, mode=mode, counter=counter)
        await self.handle(plain[2:])


class BootstrapServer:
    def __init__(self, host: str = '127.0.0.1', port: int = 9400, log_path: Optional[Union[str, Path]] = None,
                 key_path: Optional[Union[str, Path]] = None, role: str = 'game') -> None:
        if host != '127.0.0.1':
            raise ValueError('The research server must bind to IPv4 loopback')
        self.host, self.port = host, port
        # 'game': login/lobby server (welcome 5020 and game events).
        # 'relay': square relay endpoint announced by 5134; reached through
        # JP2PClient::Connect (0x956C80).
        self.role = role
        self.relay_groups = (
            RelayGroups(square_resolver=self._resolve_player_square)
            if role == 'relay' else None
        )
        # A game server owns the world, parties, shops and broker (the relay of the
        # same process reads the game server's world).
        self.services = install_services(GameServices()) if role == 'game' else current_services()
        self.dungeon_rooms: Dict[int, DungeonRoom] = {}
        self.room_ids = count(1)
        self.arena = ArenaState()
        self.life_targets = LifeTargetState()
        self.log_path = Path(log_path) if log_path else ROOT / 'logs' / 'wire.jsonl'
        self.wire_log_enabled = server_options.get('wire_log')
        self._log_stream: Optional[TextIO] = None
        self._log_queue: Optional['queue.Queue[Optional[Dict[str, object]]]'] = None
        self._log_thread: Optional[threading.Thread] = None
        self.record_drops = 0
        self.guid = uuid.UUID('a1d7e8c2-5a20-44af-94e1-52424c4f4f44').bytes_le
        key_file = str(key_path) if key_path else str(ROOT / 'logs' / 'server_rsa.key')
        self.rsa = RSAKey.load_or_create(key_file)
        self.server: Optional[asyncio.AbstractServer] = None
        self.next_host_id = 2

    @staticmethod
    def _resolve_player_square(char_id: int) -> int:
        player = GameWorldManager.get().get_player(char_id)
        return player.square_id if player else 1

    def _log_worker(self, log_queue: 'queue.Queue[Optional[Dict[str, object]]]', stream: TextIO) -> None:
        try:
            while True:
                item = log_queue.get()
                if item is None:
                    break
                try:
                    stream.write(json.dumps(item) + '\n')
                except OSError:
                    pass
        finally:
            try:
                stream.flush()
                stream.close()
            except OSError:
                pass

    async def start(self) -> None:
        if self.wire_log_enabled:
            self.log_path.parent.mkdir(parents=True, exist_ok=True)
            self._log_stream = self.log_path.open('a', encoding='utf-8', buffering=1)
            self._log_queue = queue.Queue(maxsize=4096)
            self._log_thread = threading.Thread(
                target=self._log_worker,
                args=(self._log_queue, self._log_stream),
                name=f'wire-log-{self.role}',
                daemon=True,
            )
            self._log_thread.start()
        self.server = await asyncio.start_server(self.handle_client, self.host, self.port)
        logger.info('Listening on %s:%s (%s)', self.host, self.port, self.role)

    def close_log(self) -> None:
        if self._log_queue is not None:
            try:
                self._log_queue.put(None, timeout=1.0)
            except queue.Full:
                pass
            if self._log_thread is not None:
                self._log_thread.join(timeout=2.0)
            self._log_queue = None
            self._log_thread = None
            self._log_stream = None
        elif self._log_stream is not None:
            try:
                self._log_stream.close()
            except OSError:
                pass
            self._log_stream = None

    def record(self, peer: object, event: str, data: Union[bytes, bytearray] = b'', **extra: object) -> None:
        log_info = logger.isEnabledFor(logging.INFO)
        if not self.wire_log_enabled and not log_info:
            return
        if self.wire_log_enabled:
            entry: Dict[str, object] = dict(time=time.time(), peer=peer, event=event, hex=data.hex())
            if self.role != 'game':
                entry['role'] = self.role
            for k, v in extra.items():
                if v is not None:
                    entry[k] = v
            if self._log_queue is not None:
                try:
                    self._log_queue.put_nowait(entry)
                except queue.Full:
                    self.record_drops += 1
            elif self._log_stream is not None and not self._log_stream.closed:
                self._log_stream.write(json.dumps(entry) + '\n')
            else:
                with self.log_path.open('a', encoding='utf-8') as stream:
                    stream.write(json.dumps(entry) + '\n')
        if log_info:
            logger.info('%s %s %s %s', peer, event, data.hex(' ')[:600],
                        ' '.join('%s=%s' % kv for kv in extra.items() if kv[1] is not None))

    async def handle_client(self, reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
        host_id = self.next_host_id
        self.next_host_id += 1
        await Session(self, reader, writer, host_id).run()
