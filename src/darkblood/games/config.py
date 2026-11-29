"""Local offline world configuration: server list, channels, slots."""
from typing import Any, Dict, List, Tuple

# Experimental local server list (map key -> entry).
OFFLINE_SERVER_ID = 1
SERVERS: List[Tuple[int, Dict[str, Any]]] = [(OFFLINE_SERVER_ID, dict(name='Offline'))]


CHAR_SLOTS = 14  # first u8 of 2009: 14 subclasses (client natively paginates 6/page across 3 pages)


SQUARES: List[Dict[str, Any]] = [dict(square_id=1, name='Channel 1')]
