// SPDX-License-Identifier: AGPL-3.0-only
//! Citadel: round progression (`2599`) and the speed ranking (`5376`, `2695`, `5380`).
//!
//! The citadel maps (`dict/citadel.lua`) have ten rounds each. A run's clear time is measured by
//! the server from the game start to the final round; each character keeps its best time per map.
//! The ranking orders characters by the number of citadel maps cleared, then by the sum of their
//! best times, and shows one column per map. Seasons are ISO weeks: the first ranking request or
//! clear of a new week settles the finished one, mails its rank rewards and keeps it for the
//! history page.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::Mutex;

use chrono::{Datelike, Local, TimeZone, Timelike};
use darkblood_database::{CharacterRecord, ItemRecord};
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::commerce::DateTime6;
use darkblood_protocol::messages::dungeon::{
    CitadelMapClear, CitadelRankInfo, ClearCitadelRankAddCommentReq,
    ClearCitadelRankHistoryInfoAck, ClearCitadelRankHistoryInfoReq, ClearCitadelRankInfoAck,
    ClearCitadelRankInfoReq,
};
use darkblood_protocol::messages::guild::{CitadelRoundClearAck, CitadelRoundClearReq};

use crate::game::progression::{now, now_secs};
use crate::handlers::mail::send_system_mail;
use crate::state::ServerState;
use crate::transport::GameSession;

/// Ranking rows per page.
const RANK_PAGE_SIZE: usize = 10;

type BestTimes = BTreeMap<String, (u32, i64)>;

/// Serialises season settlement so a finished season is rewarded once.
static SETTLE: Mutex<()> = Mutex::new(());

fn is_citadel(state: &ServerState, map_code: &str) -> bool {
    state
        .game_data
        .world
        .dungeon_entry_rules
        .get(map_code)
        .is_some_and(|r| r.is_citadel)
}

/// Ranking season of a moment: its ISO week (`2026-W50`) and the unix time the week started.
fn season_of(at: chrono::DateTime<Local>) -> (String, i64) {
    let iso = at.iso_week();
    let monday =
        at.date_naive() - chrono::Duration::days(i64::from(at.weekday().num_days_from_monday()));
    let start = Local
        .from_local_datetime(&monday.and_hms_opt(0, 0, 0).unwrap_or_default())
        .earliest()
        .map_or(0, |t| t.timestamp());
    (format!("{}-W{:02}", iso.year(), iso.week()), start)
}

fn current_season() -> (String, i64) {
    season_of(Local::now())
}

fn previous_season() -> (String, i64) {
    season_of(Local::now() - chrono::Duration::days(7))
}

fn total_ms(best: &BestTimes) -> u64 {
    best.values().map(|&(ms, _)| u64::from(ms)).sum()
}

/// Ranking order: more maps cleared first, then the lower total time.
fn sort_ranked(chars: &mut [CharacterRecord]) {
    chars.sort_by_key(|c| {
        (
            Reverse(c.citadel_best.len()),
            total_ms(&c.citadel_best),
            c.id,
        )
    });
}

/// Close every finished season: rank its characters, mail the season rewards
/// (`dict/dungeonseason.lua`, ranks 1-32) and move their results to the last-season record.
pub fn settle_seasons(state: &ServerState) {
    let _guard = SETTLE.lock().unwrap_or_else(|e| e.into_inner());
    let (week, _) = current_season();
    let mut by_season: BTreeMap<String, Vec<CharacterRecord>> = BTreeMap::new();
    for ch in state.db.all_characters().unwrap_or_default() {
        if !ch.citadel_best.is_empty() && ch.citadel_season != week {
            by_season
                .entry(ch.citadel_season.clone())
                .or_default()
                .push(ch);
        }
    }
    for (season, mut chars) in by_season {
        sort_ranked(&mut chars);
        for (i, ch) in chars.iter_mut().enumerate() {
            let rank = i as i32 + 1;
            ch.citadel_last_season = season.clone();
            ch.citadel_last_rank = rank;
            ch.citadel_last_best = std::mem::take(&mut ch.citadel_best);
            ch.citadel_season = week.clone();
            if let Some(rewards) = state.game_data.world.citadel_rank_rewards.get(&rank) {
                let items = rewards
                    .iter()
                    .map(|(code, count)| {
                        let uid = ch.alloc_item_uid();
                        ItemRecord::new(uid, code, -1, 0, *count)
                    })
                    .collect();
                let title = format!("Citadel Ranking {season}: rank {rank}");
                send_system_mail(state, ch.id, &title, items);
            }
            let _ = state.db.save_character(ch);
        }
    }
}

/// Record the run's clear time once, keeping the character's best time for the map this season.
pub fn record_citadel_clear(state: &ServerState, char_id: i64) {
    let (map_code, started, done) = state.with_run(char_id, |r| {
        (r.map_code.clone(), r.started_at, r.citadel_recorded)
    });
    if done || started <= 0.0 || !is_citadel(state, &map_code) {
        return;
    }
    state.with_run(char_id, |r| r.citadel_recorded = true);
    settle_seasons(state);
    let ms = ((now() - started) * 1000.0).clamp(0.0, f64::from(u32::MAX)) as u32;
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let (week, _) = current_season();
    if ch.citadel_season != week {
        ch.citadel_best.clear();
        ch.citadel_season = week;
    }
    let better = ch
        .citadel_best
        .get(&map_code)
        .is_none_or(|&(best, _)| ms < best);
    if better {
        ch.citadel_best.insert(map_code, (ms, now_secs()));
    }
    let _ = state.db.save_character(&ch);
}

pub(super) fn date6(unix: i64) -> DateTime6 {
    let t = Local
        .timestamp_opt(unix, 0)
        .single()
        .unwrap_or_else(Local::now);
    DateTime6 {
        year: t.year() as u16,
        month: t.month() as u16,
        day: t.day() as u16,
        hour: t.hour() as u16,
        minute: t.minute() as u16,
        second: t.second() as u16,
    }
}

fn rank_row(
    rounds: u32,
    ch: &CharacterRecord,
    best: &BestTimes,
    rank: i32,
    prev_rank: i32,
) -> CitadelRankInfo {
    let clears: BTreeMap<u32, CitadelMapClear> = best
        .iter()
        .map(|(map, &(ms, at))| {
            (
                jhash(map),
                CitadelMapClear {
                    grade: 0,
                    clear_time_ms: ms,
                    round: rounds,
                    clear_date: date6(at),
                },
            )
        })
        .collect();
    CitadelRankInfo {
        rank,
        prev_rank,
        char_uid: ch.id,
        char_class: ch.char_class,
        level: ch.level.min(u16::from(u8::MAX)) as u8,
        name: ch.name.clone(),
        comment: ch.citadel_comment.clone(),
        clears,
        ..Default::default()
    }
}

/// Rank in the previous season, `0` ("New") when the character was not ranked in it.
fn last_rank(ch: &CharacterRecord, prev_week: &str) -> i32 {
    if ch.citadel_last_season == prev_week {
        ch.citadel_last_rank
    } else {
        0
    }
}

/// `(rows of page, the viewer's row)` of the current season, or of the previous one (`history`).
fn rank_page(
    state: &ServerState,
    viewer: Option<i64>,
    page: i32,
    history: bool,
) -> (Vec<CitadelRankInfo>, CitadelRankInfo) {
    settle_seasons(state);
    let (week, _) = current_season();
    let (prev_week, _) = previous_season();
    let mut all: Vec<CharacterRecord> = state
        .db
        .all_characters()
        .unwrap_or_default()
        .into_iter()
        .filter(|c| {
            if history {
                c.citadel_last_season == prev_week && !c.citadel_last_best.is_empty()
            } else {
                c.citadel_season == week && !c.citadel_best.is_empty()
            }
        })
        .collect();
    if history {
        all.sort_by_key(|c| (c.citadel_last_rank, c.id));
    } else {
        sort_ranked(&mut all);
    }
    let rounds = state.game_data.world.citadel_rounds.len() as u32;
    let row = |c: &CharacterRecord, i: usize| {
        if history {
            let r = c.citadel_last_rank;
            rank_row(rounds, c, &c.citadel_last_best, r, r)
        } else {
            rank_row(
                rounds,
                c,
                &c.citadel_best,
                i as i32 + 1,
                last_rank(c, &prev_week),
            )
        }
    };
    let start = (page.max(0) as usize).saturating_mul(RANK_PAGE_SIZE);
    let rows = all
        .iter()
        .enumerate()
        .skip(start)
        .take(RANK_PAGE_SIZE)
        .map(|(i, c)| row(c, i))
        .collect();
    let mine = viewer
        .and_then(|id| all.iter().position(|c| c.id == id).map(|i| row(&all[i], i)))
        .or_else(|| {
            let ch = state.db.get_character(viewer?).ok().flatten()?;
            Some(rank_row(
                rounds,
                &ch,
                &BTreeMap::new(),
                0,
                last_rank(&ch, &prev_week),
            ))
        })
        .unwrap_or_default();
    (rows, mine)
}

/// Award the difference between cumulative box counts. The item vector carries
/// the inventory update. The client-specific display map is still unknown.
fn grant_round(
    state: &ServerState,
    id: i64,
    round: i32,
) -> Result<Vec<darkblood_protocol::types::Item>, i32> {
    use crate::game::{
        inventory::{add_reward_items, has_room},
        loot::citadel_box,
    };
    use darkblood_protocol::{
        results::{INVALID_STATE, INVEN_FULL},
        types::UPDATE_OWNER,
    };
    let gd = &state.game_data;
    state.with_run(id, |run| {
        if !run.in_dungeon
            || run.started_at <= 0.0
            || run.dungeon_cleared
            || !is_citadel(state, &run.map_code)
        {
            return Ok(Vec::new());
        }
        if round <= run.citadel_reward_round {
            return Ok(Vec::new());
        }
        if round != run.citadel_reward_round + 1 {
            return Err(INVALID_STATE);
        }
        let rule = &gd.world.dungeon_entry_rules[&run.map_code];
        let index = (round - 1) as usize;
        let counts = gd.world.citadel_rounds[index];
        let prev = if index == 0 {
            (0, 0)
        } else {
            gd.world.citadel_rounds[index - 1]
        };
        let mut ch = state
            .db
            .get_character(id)
            .ok()
            .flatten()
            .ok_or(INVALID_STATE)?;
        let mut prizes = Vec::new();
        for (kind, delta) in [
            counts.0.saturating_sub(prev.0),
            counts.1.saturating_sub(prev.1),
        ]
        .into_iter()
        .enumerate()
        {
            for _ in 0..delta {
                prizes.push(
                    citadel_box(gd, &rule.dungeon_id, ch.level, ch.char_class, kind)
                        .ok_or(INVALID_STATE)?,
                );
            }
        }
        if !has_room(gd, &ch, &prizes) {
            return Err(INVEN_FULL);
        }
        let mut items = Vec::new();
        if !prizes.is_empty() {
            for idx in add_reward_items(gd, &mut ch, &prizes) {
                items.push(ch.items[idx].to_wire(gd, UPDATE_OWNER));
            }
            state.db.save_character(&ch).map_err(|_| INVALID_STATE)?;
        }
        run.citadel_reward_round = round;
        Ok(items)
    })
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        // The client sends this after each cleared round and only loads the next one on success.
        CitadelRoundClearReq::OPCODE => {
            let round = CitadelRoundClearReq::from_bytes(body).map_or(0, |r| r.cur_round);
            let last = state.game_data.world.citadel_rounds.len() as i32;
            if !(1..=last).contains(&round) {
                sess.reply(
                    &CitadelRoundClearAck {
                        result: darkblood_protocol::results::INVALID_STATE,
                        next_round: 0,
                    },
                    corr,
                );
                return true;
            }
            if let Some(id) = sess.char_id {
                match grant_round(state, id, round) {
                    Err(result) => {
                        sess.reply(
                            &CitadelRoundClearAck {
                                result,
                                next_round: 0,
                            },
                            corr,
                        );
                        return true;
                    }
                    Ok(items) if !items.is_empty() => {
                        sess.send(&darkblood_protocol::messages::events::CitadelRewardNot {
                            result: 0,
                            items,
                        })
                    }
                    Ok(_) => {}
                }
                if round == last {
                    record_citadel_clear(state, id);
                }
            }
            sess.reply(
                &CitadelRoundClearAck {
                    result: 0,
                    next_round: round + 1,
                },
                corr,
            );
        }
        ClearCitadelRankInfoReq::OPCODE => {
            let page = ClearCitadelRankInfoReq::from_bytes(body).map_or(0, |r| r.page);
            let (ranks, my_rank) = rank_page(state, sess.char_id, page, false);
            sess.reply(
                &ClearCitadelRankInfoAck {
                    result: 0,
                    cur_page: page.max(0),
                    ranks,
                    my_rank,
                },
                corr,
            );
        }
        // The previous (settled) week's ranking.
        ClearCitadelRankHistoryInfoReq::OPCODE => {
            let page = ClearCitadelRankHistoryInfoReq::from_bytes(body).map_or(0, |r| r.page);
            let (ranks, my_rank) = rank_page(state, sess.char_id, page, true);
            sess.reply(
                &ClearCitadelRankHistoryInfoAck {
                    result: 0,
                    start_time: previous_season().1,
                    cur_page: page.max(0),
                    ranks,
                    my_rank,
                },
                corr,
            );
        }
        ClearCitadelRankAddCommentReq::OPCODE => {
            if let Ok(req) = ClearCitadelRankAddCommentReq::from_bytes(body)
                && let Some(mut ch) = sess
                    .char_id
                    .and_then(|id| state.db.get_character(id).ok().flatten())
            {
                ch.citadel_comment = req.comment.chars().take(64).collect();
                let _ = state.db.save_character(&ch);
            }
        }
        _ => return false,
    }
    true
}
