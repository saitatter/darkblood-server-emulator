// SPDX-License-Identifier: AGPL-3.0-only
//! Arena League: the ladder built from the stored characters and Elo match results.

use darkblood_database::CharacterRecord;
use darkblood_protocol::messages::arena::LeagueRankEntry;
use darkblood_protocol::messages::social::LeagueArenaCharInfo;

/// Games before a character appears on the ladder.
pub const PLACEMENT_GAMES: i32 = 10;
/// `2553`: a negative rank shows "Not ranked".
pub const UNRANKED: i32 = -1;
/// The single offline server id.
pub const OFFLINE_SERVER_ID: u32 = 1;
const K_FACTOR: f64 = 32.0;

/// The stored league record as the client struct.
pub fn league_arena_info(ch: &CharacterRecord) -> LeagueArenaCharInfo {
    let la = &ch.league_arena;
    LeagueArenaCharInfo {
        rating: la.rating,
        rating_float: la.rating_float as f32,
        season_stat_exp: la.season_stat_exp,
        used_league_point: la.used_league_point,
        daily_league_point: la.daily_league_point,
        daily_league_point_bonus: la.daily_league_point_bonus,
        total_league_point: la.total_league_point,
        stat_reset_count: la.stat_reset_count,
        rank: la.rank,
        win_count: la.win_count,
        lose_count: la.lose_count,
        draw_count: la.draw_count,
        win_streak: la.win_streak,
        season_stats: la
            .season_stats
            .iter()
            .map(|(&k, &v)| (k as _, v as _))
            .collect(),
    }
}

/// Characters past placement by rating, then wins, then id.
pub fn league_ladder(chars: &[CharacterRecord]) -> Vec<LeagueRankEntry> {
    let mut ranked: Vec<&CharacterRecord> = chars
        .iter()
        .filter(|c| {
            let la = &c.league_arena;
            la.win_count + la.lose_count + la.draw_count >= PLACEMENT_GAMES
        })
        .collect();
    ranked.sort_by_key(|c| (-c.league_arena.rating, -c.league_arena.win_count, c.id));
    ranked
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let la = &c.league_arena;
            LeagueRankEntry {
                rank: i as u32 + 1,
                char_uid: c.id as u64,
                char_name: c.name.clone(),
                server_id: OFFLINE_SERVER_ID,
                char_class: c.char_class,
                char_level: c.level as u8,
                wins: la.win_count.max(0) as u32,
                losses: la.lose_count.max(0) as u32,
                draws: la.draw_count.max(0) as u32,
                rating: la.rating.max(0) as u32,
                win_streak: la.win_streak.max(0) as u32,
            }
        })
        .collect()
}

/// Place of `char_id` on the ladder, or [`UNRANKED`].
pub fn league_rank(ladder: &[LeagueRankEntry], char_id: i64) -> i32 {
    ladder
        .iter()
        .find(|e| e.char_uid == char_id as u64)
        .map_or(UNRANKED, |e| e.rank as i32)
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round_ties_even() / 100.0
}

/// Elo (`K = 32`) over the team averages, results, streaks and league points
/// (win 10, draw 5, loss 3). Callers persist the characters.
pub fn record_league_match_result(
    winners: &mut [CharacterRecord],
    losers: &mut [CharacterRecord],
    is_draw: bool,
) {
    if winners.is_empty() && losers.is_empty() {
        return;
    }
    let avg = |cs: &[CharacterRecord]| {
        if cs.is_empty() {
            1300.0
        } else {
            cs.iter().map(|c| c.league_arena.rating_float).sum::<f64>() / cs.len() as f64
        }
    };
    let (avg_win, avg_lose) = (avg(winners), avg(losers));
    let expected = 1.0 / (1.0 + 10f64.powf((avg_lose - avg_win) / 400.0));
    let (score_w, score_l) = if is_draw { (0.5, 0.5) } else { (1.0, 0.0) };
    let delta_w = K_FACTOR * (score_w - expected);
    let delta_l = K_FACTOR * (score_l - (1.0 - expected));
    for c in winners.iter_mut() {
        let la = &mut c.league_arena;
        let r = (la.rating_float + delta_w).max(0.0);
        la.rating_float = round2(r);
        la.rating = r.round_ties_even() as i32;
        let pts = if is_draw {
            la.draw_count += 1;
            la.win_streak = 0;
            5
        } else {
            la.win_count += 1;
            la.win_streak += 1;
            10
        };
        la.daily_league_point += pts;
        la.total_league_point += pts;
    }
    for c in losers.iter_mut() {
        let la = &mut c.league_arena;
        let r = (la.rating_float + delta_l).max(0.0);
        la.rating_float = round2(r);
        la.rating = r.round_ties_even() as i32;
        let pts = if is_draw {
            la.draw_count += 1;
            5
        } else {
            la.lose_count += 1;
            3
        };
        la.win_streak = 0;
        la.daily_league_point += pts;
        la.total_league_point += pts;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elo_moves_ratings_symmetrically() {
        let mut w = vec![CharacterRecord::new(1, "a".into(), "W".into(), 0)];
        let mut l = vec![CharacterRecord::new(2, "a".into(), "L".into(), 0)];
        record_league_match_result(&mut w, &mut l, false);
        assert_eq!(w[0].league_arena.rating, 1316);
        assert_eq!(l[0].league_arena.rating, 1284);
        assert_eq!(
            (
                w[0].league_arena.win_streak,
                w[0].league_arena.total_league_point
            ),
            (1, 10)
        );
        assert_eq!(l[0].league_arena.total_league_point, 3);
        assert!(
            league_ladder(&[w[0].clone()]).is_empty(),
            "placement games first"
        );
    }
}
