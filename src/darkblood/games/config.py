"""Local offline world configuration: server list, channels, slots."""
from typing import Any, Dict, List, Tuple

# Experimental local server list (map key -> entry).
OFFLINE_SERVER_ID = 1
SERVERS: List[Tuple[int, Dict[str, Any]]] = [(OFFLINE_SERVER_ID, dict(name='Offline'))]


CHAR_SLOTS = 18  # first u8 of 2009: 3 full pages x 6 models in character select (0x006DC220)


SQUARES: List[Dict[str, Any]] = [dict(square_id=1, name='Channel 1')]
