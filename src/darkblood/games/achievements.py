"""Counter achievements (DictAchieve Type 0) driven by 2446 division reports.

The client reports per-run division amounts after a dungeon (2446). Each
character keeps the summed total and the best single report per division;
an achievement completes when the relevant value reaches its GoalAmount
(summed when Accumulate is 1, best single report otherwise).
"""
from typing import Dict, Iterable, List, Mapping, Optional, Tuple
import time

from darkblood.core.hashing import jhash
from darkblood.games.game_data.client_dict import achievement_table, achievements
from darkblood.games.network import messages as proto
from darkblood.player_management.character_record import StoredCharacter


def apply_division_report(char: StoredCharacter, amounts: Mapping[int, int], now: Optional[float] = None) -> List[str]:
    """Merge a 2446 report into the character; return newly completed ids."""
    totals = char.setdefault('achieve_divisions', {})
    best = char.setdefault('achieve_best', {})
    for division, amount in amounts.items():
        key = str(division)
        totals[key] = totals.get(key, 0) + amount
        best[key] = max(best.get(key, 0), amount)
    done = char.setdefault('achievements', {})
    stamp = int(now if now is not None else time.time())
    completed = []
    for achieve_id, division, goal, accumulate in achievements():
        if achieve_id in done:
            continue
        source = totals if accumulate else best
        if source.get(str(division), 0) >= goal:
            done[achieve_id] = stamp
            completed.append(achieve_id)
    return completed


def apply_client_completions(char: StoredCharacter, hashes: Iterable[int], now: Optional[float] = None) -> List[str]:
    """Record achievements the client reports as completed (2444).

    Only ids from the achievement table are accepted; returns the new ones.
    """
    by_hash = {jhash(row[0]) & 0xFFFFFFFF: row[0] for row in achievement_table()}
    done = char.setdefault('achievements', {})
    stamp = int(now if now is not None else time.time())
    completed = []
    for value in hashes:
        achieve_id = by_hash.get(value & 0xFFFFFFFF)
        if achieve_id and achieve_id not in done:
            done[achieve_id] = stamp
            completed.append(achieve_id)
    return completed


def division_totals(char: StoredCharacter) -> Dict[int, int]:
    return {int(k): v for k, v in char.get('achieve_divisions', {}).items()}


def completed_entries(char: StoredCharacter, ids: Optional[Iterable[str]] = None) -> List[Tuple[int, int]]:
    """(hash, completed_at) for the character's completed achievements."""
    done = char.get('achievements', {})
    return [(jhash(achieve_id), done[achieve_id]) for achieve_id in (ids if ids is not None else done)]


def total_info(char: StoredCharacter) -> Tuple[Dict[int, int], Dict[int, proto.AchieveEntry]]:
    """(divisions, completed) of jAchieveTotalInfo, shared by 2007 and 2328 (reader 0x00A3E760)."""
    entries = [proto.AchieveEntry(h, t) for h, t in completed_entries(char)]
    return division_totals(char), {e.achieve_hash: e for e in entries}
