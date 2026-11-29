"""Mount / Riding handlers and riding catalog helpers."""
from typing import Any, Mapping, Optional, Tuple
import time

from darkblood import REPO_ROOT
from darkblood.core.hashing import jhash
from darkblood.games.dispatcher import packet_handler
from darkblood.games.game_data.loader import tsv_rows
from darkblood.games.handlers.pets.service_base import PetServiceBase
from darkblood.games.entities.items import Item, UPDATE_OWNER
from darkblood.games.network import messages as proto
from darkblood.player_management.characters import find_by_uid


_MOUNT_ITEMS_CACHE = None


def _load_mount_items() -> dict:
    """Load Type=38 mount item -> {ride_code, valid_hours} from assets/game/items/mount_items.tsv."""
    global _MOUNT_ITEMS_CACHE
    if _MOUNT_ITEMS_CACHE is None:
        path = REPO_ROOT / 'assets' / 'game' / 'items' / 'mount_items.tsv'
        if path.is_file():
            _MOUNT_ITEMS_CACHE = {
                r[0]: {'ride_code': r[1], 'valid_hours': int(r[2])}
                for r in tsv_rows(path) if len(r) >= 3
            }
        else:
            _MOUNT_ITEMS_CACHE = {}
    return _MOUNT_ITEMS_CACHE


def mount_item_info(code: str) -> Optional[Tuple[str, int]]:
    """Return (ride_code, valid_hours) for a mount item code, or None."""
    if not code:
        return None
    entry = _load_mount_items().get(code)
    if entry:
        return entry['ride_code'], int(entry.get('valid_hours', 720))
    if code.startswith('ridecall'):
        return code, 720
    return None


def build_ridings_map(char: Optional[Mapping[str, Any]]) -> dict:
    """Build {jhash(ride_code): RidingInfo} for 2007, 2435, 2436, 2647."""
    if not char:
        return {}
    now = int(time.time())
    ridings = char['ridings']
    out = {}
    if isinstance(ridings, dict):
        for ride_code, info in ridings.items():
            if not isinstance(info, dict):
                continue
            expire_ts = int(info.get('expire_ts', 0))
            if expire_ts <= 0:
                remain_sec = 30 * 86400
                expire_ts = now + remain_sec
            else:
                remain_sec = expire_ts - now
                if remain_sec <= 0:
                    continue
            rid = jhash(str(ride_code))
            dyes = [bytes.fromhex(h) for h in info.get('dye_colors', []) if isinstance(h, str)]
            out[rid] = proto.RidingInfo(
                dye_colors=dyes[:2],
                riding_id=rid,
                remain_sec=remain_sec,
                expire_date=expire_ts,
            )
    return out


class MountHandlersMixin(PetServiceBase):
    """Mounts / Riding (2434, 2437, 2646)."""

    @packet_handler(proto.RidingGetListReq)
    async def handle_riding_get_list(self, correlation: int, req: proto.RidingGetListReq) -> None:
        # eEGS_RIDING_GET_LIST_REQ -> 2435 eEGS_RIDING_GET_LIST_ACK (0x0076C5A0)
        ridings = build_ridings_map(self.current_char())
        await self.reply(
            proto.RidingGetListAck(result=0, ridings=ridings),
            correlation,
            note=f'riding get list ack (count={len(ridings)})',
        )

    @packet_handler(proto.RidingRideObjectReq)
    async def handle_riding_ride_object(self, correlation: int, req: proto.RidingRideObjectReq) -> None:
        # eEGS_RIDING_RIDE_OBJECT_REQ (0x0079CE00) -> 2438 eEGS_RIDING_RIDE_OBJECT_ACK (0x00753A90)
        char = await self.require_char(correlation, proto.RidingRideObjectAck)
        if char is None:
            return
        current_mount = char['mounted_ride_id']
        new_state = 0 if current_mount == req.ride_object_id else req.ride_object_id
        char['mounted_ride_id'] = new_state
        self.save_char()
        await self.reply(
            proto.RidingRideObjectAck(result=0, ride_object_id=new_state),
            correlation,
            note=f'riding ride object ack (ride_id={new_state})',
        )

    @packet_handler(proto.RidingExpireUpdateReq)
    async def handle_riding_expire_update(self, correlation: int, req: proto.RidingExpireUpdateReq) -> None:
        # eEGS_RIDING_EXPIRE_UPDATE_REQ (0x007A6530) -> 2647 eEGS_RIDING_EXPIRE_UPDATE_ACK (0x007839F0)
        char = self.current_char()
        updated = []
        if char is not None and req.item_uid:
            items = char['items']
            used = find_by_uid(items, req.item_uid)
            if used is not None:
                minfo = mount_item_info(used.get('code', ''))
                if minfo is not None:
                    ride_code, valid_hours = minfo
                    now = int(time.time())
                    ridings = char.setdefault('ridings', {})
                    existing = ridings.get(ride_code, {})
                    base_expire = max(now, int(existing.get('expire_ts', 0)))
                    ridings[ride_code] = {
                        'expire_ts': base_expire + max(1, valid_hours) * 3600,
                        'dye_colors': existing.get('dye_colors', []),
                    }
                    count = int(used.get('count', 1)) - 1
                    if count <= 0:
                        items.remove(used)
                        updated.append(Item(
                            owner=UPDATE_OWNER,
                            uid=0,
                            code='',
                            container=used.get('container', 1),
                            slot=used.get('slot', 0),
                            count=0,
                        ))
                    else:
                        used['count'] = count
                        updated.append(Item(owner=UPDATE_OWNER, **used))
                    self.save_char()
        ridings_map = build_ridings_map(char)
        await self.reply(
            proto.RidingExpireUpdateAck(result=0, ridings=ridings_map, items=updated),
            correlation,
            note=f'riding expire update ack (ride={req.riding_id}, count={len(ridings_map)})',
        )
