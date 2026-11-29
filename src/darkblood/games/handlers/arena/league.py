"""Arena: League season arena rankings (2550-2553), built from the stored characters."""
from __future__ import annotations

from typing import Any, Iterable, List, Mapping

from darkblood.games.config import OFFLINE_SERVER_ID
from darkblood.games.dispatcher import packet_handler
from darkblood.games.handlers.arena.service_base import ArenaServiceBase
from darkblood.games.network import messages as proto
from darkblood.player_management.character_record import StoredCharacter

# LeagueArenaCharInfo: win + lose + draw < 10 is the placement phase, and 2553
# (0x00492A10) shows a rank only above 9 games.
PLACEMENT_GAMES = 10
UNRANKED = -1  # 2553: a negative rank shows UI_2933 "Not ranked"


def league_arena_info(char: Mapping[str, Any]) -> proto.LeagueArenaCharInfo:
    """The character's stored league record (`char['league_arena']`) with the client's defaults."""
    la = char.get('league_arena', {}) or {}
    return proto.LeagueArenaCharInfo(
        rating=int(la.get('rating', 1300)),
        rating_float=float(la.get('rating_float', 1300.0)),
        season_stat_exp=int(la.get('season_stat_exp', 0)),
        used_league_point=int(la.get('used_league_point', 0)),
        daily_league_point=int(la.get('daily_league_point', 0)),
        daily_league_point_bonus=int(la.get('daily_league_point_bonus', 0)),
        total_league_point=int(la.get('total_league_point', 0)),
        stat_reset_count=int(la.get('stat_reset_count', 0)),
        rank=int(la.get('rank', UNRANKED)),
        win_count=int(la.get('win_count', 0)),
        lose_count=int(la.get('lose_count', 0)),
        draw_count=int(la.get('draw_count', 0)),
        win_streak=int(la.get('win_streak', 0)),
        season_stats={int(k): int(v) for k, v in (la.get('season_stats') or {}).items()},
    )


def league_ladder(characters: Iterable[StoredCharacter]) -> List[proto.LeagueRankEntry]:
    """Ranked ladder of the characters past placement, by rating, then wins, then id."""
    ranked = []
    for char in characters:
        info = league_arena_info(char)
        if info.win_count + info.lose_count + info.draw_count < PLACEMENT_GAMES:
            continue
        ranked.append((char, info))
    ranked.sort(key=lambda ci: (-ci[1].rating, -ci[1].win_count, int(ci[0].get('id', 0))))
    return [
        proto.LeagueRankEntry(
            rank=place,
            char_uid=int(char.get('id', 0)),
            char_name=char.get('name', ''),
            server_id=OFFLINE_SERVER_ID,
            char_class=int(char['char_class']) & 0xFF,
            char_level=int(char['level']) & 0xFF,
            wins=info.win_count,
            losses=info.lose_count,
            draws=info.draw_count,
            rating=max(0, info.rating),
            win_streak=info.win_streak,
        )
        for place, (char, info) in enumerate(ranked, start=1)
    ]


def league_rank(ladder: Iterable[proto.LeagueRankEntry], char_id: int) -> int:
    return next((entry.rank for entry in ladder if entry.char_uid == char_id), UNRANKED)


def record_league_match_result(
    winners: Iterable[StoredCharacter],
    losers: Iterable[StoredCharacter],
    *,
    is_draw: bool = False,
) -> None:
    """Update `char['league_arena']` Elo rating, win/lose/draw, streak and league points.

    Modifies character dicts in place; callers must persist via `store().save_chars(...)`.
    """
    win_list = list(winners)
    lose_list = list(losers)
    if not win_list and not lose_list:
        return

    def _ensure_la(char: StoredCharacter) -> dict[str, Any]:
        la = char.get('league_arena')
        if not isinstance(la, dict):
            la = {}
            char['league_arena'] = la
        la.setdefault('rating', 1300)
        la.setdefault('rating_float', float(la['rating']))
        la.setdefault('win_count', 0)
        la.setdefault('lose_count', 0)
        la.setdefault('draw_count', 0)
        la.setdefault('win_streak', 0)
        la.setdefault('daily_league_point', 0)
        la.setdefault('total_league_point', 0)
        return la

    avg_win = (
        sum(float(_ensure_la(c)['rating_float']) for c in win_list) / len(win_list)
        if win_list else 1300.0
    )
    avg_lose = (
        sum(float(_ensure_la(c)['rating_float']) for c in lose_list) / len(lose_list)
        if lose_list else 1300.0
    )
    expected_win = 1.0 / (1.0 + 10.0 ** ((avg_lose - avg_win) / 400.0))
    k_factor = 32.0
    score_w = 0.5 if is_draw else 1.0
    score_l = 0.5 if is_draw else 0.0
    delta_w = k_factor * (score_w - expected_win)
    delta_l = k_factor * (score_l - (1.0 - expected_win))

    for char in win_list:
        la = _ensure_la(char)
        new_rating = max(0.0, float(la['rating_float']) + delta_w)
        la['rating_float'] = round(new_rating, 2)
        la['rating'] = int(round(new_rating))
        if is_draw:
            la['draw_count'] = int(la['draw_count']) + 1
            la['win_streak'] = 0
            pts = 5
        else:
            la['win_count'] = int(la['win_count']) + 1
            la['win_streak'] = int(la['win_streak']) + 1
            pts = 10
        la['daily_league_point'] = int(la['daily_league_point']) + pts
        la['total_league_point'] = int(la['total_league_point']) + pts

    for char in lose_list:
        la = _ensure_la(char)
        new_rating = max(0.0, float(la['rating_float']) + delta_l)
        la['rating_float'] = round(new_rating, 2)
        la['rating'] = int(round(new_rating))
        if is_draw:
            la['draw_count'] = int(la['draw_count']) + 1
            pts = 5
        else:
            la['lose_count'] = int(la['lose_count']) + 1
            pts = 3
        la['win_streak'] = 0
        la['daily_league_point'] = int(la['daily_league_point']) + pts
        la['total_league_point'] = int(la['total_league_point']) + pts


class LeagueHandlers(ArenaServiceBase):
    # League Season Arena Rankings (Opcodes 2550 - 2553)

    def _league_ladder(self) -> List[proto.LeagueRankEntry]:
        return league_ladder(char for _, char in self.store().all_characters())

    @packet_handler(proto.LeagueSeasonArenaGetRankReq)
    async def handle_league_season_arena_get_rank(self, correlation: int, req: proto.LeagueSeasonArenaGetRankReq) -> None:
        """Opcode 2550 / 2475 -> 2551 / 2476.

        Client handler: 0x0049B230 -> 0x00499DC0 (nPageIdx >> m_vecSeasonRank >>
        jSeasonBeginTime); the page index is echoed and the whole ladder is sent,
        since the page size is not recovered.
        """
        ranks = self._league_ladder()
        ack = proto.LeagueSeasonArenaGetRankAck(result=0, season_id=req.season_id, ranks=ranks)
        await self.reply(ack, correlation, note=f'league season arena get rank ack (page={req.season_id}, {len(ranks)} ranked)')

    @packet_handler(proto.LeagueSeasonArenaGetMyRankReq)
    async def handle_league_season_arena_get_my_rank(self, correlation: int, req: proto.LeagueSeasonArenaGetMyRankReq) -> None:
        """Opcode 2552 / 2477 -> 2553 / 2478.

        Client handler: 0x0049D180 -> 0x00492A10. The player's place on the
        ladder, or -1 ("Not ranked") during placement.
        """
        char_uid = self._get_active_char_info()[0]
        my_rank = league_rank(self._league_ladder(), char_uid)
        ack = proto.LeagueSeasonArenaGetMyRankAck(result=0, my_rank=my_rank)
        await self.reply(ack, correlation, note=f'league season arena get my rank ack (season={req.season_id}, rank={my_rank})')
