// SPDX-License-Identifier: AGPL-3.0-only
//! Character level, ability point (AP), stress, dungeon penalty and daily timer accounting.

use chrono::{Datelike, Local, NaiveDate, TimeZone};
use darkblood_assets::GameData;
use darkblood_database::CharacterRecord;
use darkblood_protocol::messages::dungeon::ChangeDungeonPenaltyNot;
use darkblood_protocol::messages::inventory::{MarkItemActiveNot, MarkTabActiveNot};
use darkblood_protocol::messages::system::{LevelUpNot, StressChangedNot};

pub const MAX_LEVEL: u16 = 60;
pub const MAX_AP: i64 = 0x7fff_ffff;
pub const MAX_STRESS: i32 = 330;
pub const STRESS_PER_DUNGEON_ROOM: i32 = 2;
pub const STRESS_RECOVERY_INTERVAL_SEC: f64 = 60.0;

// DungeonPenalty.lua: count 1..3 (60/70/80% HP/MP), five recovery steps over 600 s.
pub const PENALTY_TOTAL_SEC: f64 = 600.0;
pub const PENALTY_STEP_THRESHOLDS: [f64; 5] = [40.0, 90.0, 210.0, 450.0, 600.0];
pub const MAX_PENALTY_COUNT: i32 = 3;

pub const CITADEL_WEEKLY_INIT: u16 = 3;
pub const CITADEL_MAX_PLAY_COUNT: u16 = 7;

/// Unix time in (fractional) seconds.
pub fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// Unix time in whole seconds.
pub fn now_secs() -> i64 {
    now() as i64
}

fn local_date(at: f64) -> NaiveDate {
    Local
        .timestamp_opt(at as i64, 0)
        .single()
        .map(|d| d.date_naive())
        .unwrap_or_default()
}

/// Local calendar day `YYYY-MM-DD` of `at`.
pub fn day_string(at: f64) -> String {
    local_date(at).format("%Y-%m-%d").to_string()
}

fn clamp_stress(v: i32) -> i16 {
    v.clamp(0, MAX_STRESS) as i16
}

/// Recompute `total_ap` from level and learned skills when it was never stored.
pub fn total_ap(gd: &GameData, ch: &CharacterRecord) -> i32 {
    if ch.total_ap > 0 {
        return ch.total_ap;
    }
    let spent: i64 = ch
        .skills
        .iter()
        .map(|(&idx, &lv)| i64::from(gd.skills.learn_cost(idx, 0, lv).0))
        .sum();
    let earned = i64::from(gd.character.total_ap(ch.level));
    earned.max(i64::from(ch.sp) + spent).min(MAX_AP) as i32
}

/// Add (or remove) AP; returns `false` (unchanged) when the balance leaves `0..=MAX_AP`.
pub fn add_ap(gd: &GameData, ch: &mut CharacterRecord, amount: i32) -> bool {
    let total = i64::from(total_ap(gd, ch));
    let remaining = i64::from(ch.sp) + i64::from(amount);
    let new_total = total + i64::from(amount);
    if !(0 <= remaining && remaining <= new_total && new_total <= MAX_AP) {
        return false;
    }
    ch.sp = remaining as i32;
    ch.total_ap = new_total as i32;
    true
}

/// Move to `level` with `exp`, granting the AP of every level gained.
pub fn advance_level(gd: &GameData, ch: &mut CharacterRecord, level: u16, exp: i64) {
    let total = i64::from(total_ap(gd, ch));
    let gain: i64 = (ch.level + 1..=level)
        .map(|lv| i64::from(gd.character.ap_at_level(lv)))
        .sum();
    let (_, hp, mp) = gd.character.level_stat(ch.char_class, level);
    ch.level = level;
    ch.exp = exp;
    ch.max_hp = hp;
    ch.max_mp = mp;
    ch.sp = (i64::from(ch.sp) + gain).min(MAX_AP) as i32;
    ch.total_ap = (total + gain).min(MAX_AP) as i32;
}

/// Open Type 1 Rune Slate slots by level (`DictMark:LoadSlot`: 3 at Lv 30, 4 at 40, 5 at 50).
pub fn mark_base_count(level: u16) -> u16 {
    match level {
        50.. => 5,
        40..=49 => 4,
        30..=39 => 3,
        _ => 0,
    }
}

/// `sBaseCnt` on the wire (`2007`, `2620`): the slate opens `sBaseCnt + 2` slots.
pub fn mark_base_wire(open_count: u16) -> u16 {
    open_count.saturating_sub(2)
}

/// `2621 MarkTabActiveNot` + `2620 MarkItemActiveNot` for `base_count` open base slots.
pub fn rune_slate_notices(
    ch: &CharacterRecord,
    base_count: u16,
) -> (MarkTabActiveNot, MarkItemActiveNot) {
    (
        MarkTabActiveNot { active_mark: true },
        MarkItemActiveNot {
            base_count: mark_base_wire(base_count),
            bonus_count: ch.mark_bonus_count,
        },
    )
}

/// `5087 LevelUpNot`; both AP array entries hold the remaining AP, as in `2007`.
pub fn level_up_not(ch: &CharacterRecord) -> LevelUpNot {
    let ap = ch.sp.max(0) as u32;
    LevelUpNot {
        ap_slots: vec![ap, ap],
        char_uid: ch.id,
        new_level: ch.level.min(255) as u8,
        exp: ch.exp.max(0) as u32,
        total_ap: ch.total_ap.max(0) as u32,
        ..Default::default()
    }
}

/// Daily midnight reset and passive recovery (1 per minute). Returns whether stress changed.
pub fn refresh_stress(ch: &mut CharacterRecord, at: f64) -> bool {
    let today = day_string(at);
    let mut changed = false;
    if !ch.stress_date.is_empty() && ch.stress_date != today {
        if ch.stress != 0 || ch.today_cronos_stress != 0 {
            changed = true;
        }
        ch.stress = 0;
        ch.today_cronos_stress = 0;
        ch.stress_date = today;
        ch.stress_updated_at = Some(at);
        return changed;
    }
    if ch.stress_date.is_empty() {
        ch.stress_date = today;
    }
    let stress = i32::from(ch.stress).clamp(0, MAX_STRESS);
    let Some(last) = ch.stress_updated_at else {
        ch.stress_updated_at = Some(at);
        return changed;
    };
    if stress > 0 && at > last {
        let ticks = ((at - last) / STRESS_RECOVERY_INTERVAL_SEC).floor() as i64;
        if ticks > 0 {
            let recovered = i64::from(stress).min(ticks) as i32;
            ch.stress = (stress - recovered) as i16;
            ch.stress_updated_at = Some(last + ticks as f64 * STRESS_RECOVERY_INTERVAL_SEC);
            changed = true;
        }
    } else if stress == 0 {
        ch.stress_updated_at = Some(at);
    }
    changed
}

/// Add dungeon fatigue (entry or room transition). Returns whether stress changed.
pub fn consume_stress(ch: &mut CharacterRecord, amount: i32, at: f64) -> bool {
    refresh_stress(ch, at);
    let old = i32::from(ch.stress).clamp(0, MAX_STRESS);
    let new = (old + amount).clamp(0, MAX_STRESS);
    ch.stress = new as i16;
    ch.stress_date = day_string(at);
    ch.stress_updated_at = Some(at);
    if new > old {
        ch.today_cronos_stress += new - old;
        let a = &mut ch.attendance;
        if ch.today_cronos_stress >= 20 && a.day != ch.stress_date {
            if local_date(at)
                .pred_opt()
                .is_some_and(|date| date.to_string() == a.day)
                && a.streak < 100
            {
                a.streak += 1;
            } else {
                a.streak = 1;
                a.milestones.clear();
            }
            a.day.clone_from(&ch.stress_date);
        }
    }
    new != old
}

/// Set stress fields directly (GM `2130`, recovery items).
pub fn set_stress(
    ch: &mut CharacterRecord,
    stress: i32,
    stress_pcb: Option<i32>,
    stress_week: Option<i32>,
    at: f64,
) {
    ch.stress = clamp_stress(stress);
    if let Some(v) = stress_pcb {
        ch.stress_pcb = clamp_stress(v);
    }
    if let Some(v) = stress_week {
        ch.stress_week = clamp_stress(v);
    }
    ch.stress_date = day_string(at);
    ch.stress_updated_at = Some(at);
}

/// `2023 StressChangedNot`.
pub fn stress_changed_not(ch: &CharacterRecord) -> StressChangedNot {
    StressChangedNot {
        stress: clamp_stress(i32::from(ch.stress)),
        stress_pcb: clamp_stress(i32::from(ch.stress_pcb)),
        stress_week: clamp_stress(i32::from(ch.stress_week)),
        today_cronos_stress: ch.today_cronos_stress,
    }
}

/// Recovery step (`0..=4`) for the seconds since a penalty started, or `-1` once expired.
pub fn penalty_step_for_elapsed(elapsed: f64) -> i32 {
    if elapsed < 0.0 {
        return 0;
    }
    PENALTY_STEP_THRESHOLDS
        .iter()
        .position(|&t| elapsed < t)
        .map_or(-1, |i| i as i32)
}

fn penalty_not(
    kind: usize,
    in_dungeon: bool,
    level: i32,
    id: i32,
    duration: i32,
) -> ChangeDungeonPenaltyNot {
    ChangeDungeonPenaltyNot {
        in_dungeon,
        is_penalty: kind != 0,
        penalty_level: level as i16,
        penalty_id: id,
        duration,
    }
}

/// Apply or escalate a leave (`0`) / wipeout (`1`) penalty; `2085` duration is elapsed seconds.
pub fn apply_dungeon_penalty(
    ch: &mut CharacterRecord,
    kind: usize,
    at: f64,
) -> ChangeDungeonPenaltyNot {
    let p = &mut ch.penalties[kind.min(1)];
    let cnt = if p.count > 0 && p.started_at > 0.0 && (at - p.started_at) < PENALTY_TOTAL_SEC {
        (p.count + 1).min(MAX_PENALTY_COUNT)
    } else {
        1
    };
    p.count = cnt;
    p.started_at = at;
    p.step = 0;
    penalty_not(kind, true, cnt, 0, 0)
}

/// Advance or expire a penalty by wall-clock time. Returns `(changed, notice)`.
pub fn refresh_dungeon_penalty(
    ch: &mut CharacterRecord,
    kind: usize,
    at: f64,
) -> (bool, Option<ChangeDungeonPenaltyNot>) {
    let p = &mut ch.penalties[kind.min(1)];
    if p.count <= 0 || p.started_at <= 0.0 {
        return (false, None);
    }
    let elapsed = (at - p.started_at).max(0.0);
    let step = penalty_step_for_elapsed(elapsed);
    if step < 0 {
        p.count = 0;
        p.started_at = 0.0;
        p.step = -1;
        return (true, Some(penalty_not(kind, false, 0, -1, -1)));
    }
    if step != p.step {
        p.step = step;
        return (
            true,
            Some(penalty_not(kind, false, p.count, step, elapsed as i32)),
        );
    }
    (false, None)
}

/// Silent `2085` that restores an active penalty at character select, or `None`.
pub fn active_penalty_notice(
    ch: &mut CharacterRecord,
    kind: usize,
    at: f64,
) -> Option<ChangeDungeonPenaltyNot> {
    refresh_dungeon_penalty(ch, kind, at);
    let p = &mut ch.penalties[kind.min(1)];
    if p.count <= 0 || p.started_at <= 0.0 {
        return None;
    }
    let elapsed = (at - p.started_at).max(0.0);
    let step = penalty_step_for_elapsed(elapsed);
    if step < 0 {
        return None;
    }
    p.step = step;
    Some(penalty_not(kind, false, p.count, step, elapsed as i32))
}

/// Clear a penalty at once (`2086 BuyLifeWater`).
pub fn clear_dungeon_penalty(ch: &mut CharacterRecord, kind: usize) -> ChangeDungeonPenaltyNot {
    let p = &mut ch.penalties[kind.min(1)];
    p.count = 0;
    p.started_at = 0.0;
    p.step = -1;
    penalty_not(kind, false, 0, -1, -1)
}

/// AR cost of clearing an active penalty (`DictDunPenalty:LoadLifeWater`).
pub fn life_water_cost(gd: &GameData, ch: &mut CharacterRecord, kind: usize, at: f64) -> i64 {
    refresh_dungeon_penalty(ch, kind, at);
    let p = ch.penalties[kind.min(1)];
    if p.count <= 0 || p.started_at <= 0.0 {
        return 0;
    }
    let step = penalty_step_for_elapsed((at - p.started_at).max(0.0));
    if step < 0 {
        return 0;
    }
    let lv = ch.level.clamp(1, MAX_LEVEL);
    if let Some(steps) = gd.economy.life_water.get(&lv) {
        return i64::from(steps[step as usize]);
    }
    let lv = i64::from(lv);
    (lv * 500 * (5 - i64::from(step)) / 5).max(100)
}

/// Update `depot_extend_remain` from the stored deadlines.
pub fn refresh_depot_timers(ch: &mut CharacterRecord, at: f64) -> bool {
    if ch.depot_extend_expires.is_empty() {
        return false;
    }
    let mut remain = ch.depot_extend_remain.clone();
    if remain.len() < ch.depot_extend_expires.len() {
        remain.resize(ch.depot_extend_expires.len(), 0);
    }
    let mut changed = false;
    for (i, &deadline) in ch.depot_extend_expires.iter().enumerate() {
        let left = if deadline > 0 {
            ((deadline as f64 - at) as i64).max(0)
        } else {
            0
        };
        if remain[i] != left {
            remain[i] = left;
            changed = true;
        }
    }
    if changed {
        ch.depot_extend_remain = remain;
    }
    changed
}

/// Store a depot rental deadline for `slot` and return the remaining seconds.
pub fn extend_depot_rental(
    ch: &mut CharacterRecord,
    slot: usize,
    seconds: i64,
    minimum: bool,
) -> i64 {
    let at = now_secs();
    let mut deadlines = ch.depot_extend_expires.clone();
    for index in deadlines.len()..2 {
        let remaining = ch.depot_extend_remain.get(index).copied().unwrap_or(0);
        deadlines.push(if remaining > 0 { at + remaining } else { 0 });
    }
    if slot >= deadlines.len() {
        deadlines.resize(slot + 1, 0);
    }
    let deadline = at.max(deadlines[slot]);
    let seconds = seconds.max(0);
    deadlines[slot] = if minimum {
        deadline.max(at + seconds)
    } else {
        deadline + seconds
    };
    let left = deadlines[slot] - at;
    ch.depot_extend_expires = deadlines;
    refresh_depot_timers(ch, at as f64);
    left
}

/// Daily dungeon enter/clear counts and the weekly Fortress (Citadel) challenge count.
pub fn refresh_dungeon_entry_limits(ch: &mut CharacterRecord, at: f64) -> bool {
    let today = local_date(at);
    let today_str = today.format("%Y-%m-%d").to_string();
    let iso = today.iso_week();
    let week_str = format!("{}-W{:02}", iso.year(), iso.week());
    let mut changed = false;
    if ch.dun_enter_day != today_str {
        ch.dun_enter_day = today_str.clone();
        ch.daily_dun_enter_counts.clear();
        ch.daily_dun_clear_counts.clear();
        changed = true;
    }
    if ch.citadel_week != week_str {
        let missed_days = if ch.citadel_week.is_empty() {
            0
        } else {
            today.weekday().num_days_from_monday() as u16
        };
        ch.citadel_week = week_str;
        ch.citadel_last_day = today_str;
        ch.citadel_play_count = (CITADEL_WEEKLY_INIT + missed_days).min(CITADEL_MAX_PLAY_COUNT);
        changed = true;
    } else if ch.citadel_last_day != today_str {
        let last = NaiveDate::parse_from_str(&ch.citadel_last_day, "%Y-%m-%d")
            .unwrap_or_else(|_| today.pred_opt().unwrap_or(today));
        let elapsed = (today - last).num_days();
        if elapsed > 0 {
            ch.citadel_last_day = today_str;
            ch.citadel_play_count = (i64::from(ch.citadel_play_count) + elapsed)
                .min(i64::from(CITADEL_MAX_PLAY_COUNT)) as u16;
            changed = true;
        }
    }
    changed
}

/// Clear yesterday's rebirth coin claims.
pub fn refresh_daily_rebirth(ch: &mut CharacterRecord, at: f64) -> bool {
    let today = day_string(at);
    if ch.daily_rebirth_day == today {
        return false;
    }
    ch.daily_rebirth_day = today;
    ch.daily_rebirth_recv = 0;
    true
}

/// Refresh every wall-clock timer (stress, penalties, depot, dungeon limits, rebirth coins).
pub fn refresh_character_timers(ch: &mut CharacterRecord, at: f64) -> bool {
    let mut changed = refresh_stress(ch, at);
    for kind in 0..2 {
        changed |= refresh_dungeon_penalty(ch, kind, at).0;
    }
    changed |= refresh_depot_timers(ch, at);
    changed |= refresh_dungeon_entry_limits(ch, at);
    changed |= refresh_daily_rebirth(ch, at);
    changed
}

/// `DictRoulette:LoadRoulettePoint`: points per monster kill (0), dungeon clear (1),
/// quest completion (2) and other sources (3).
pub fn roulette_point_value(point_type: u8) -> f32 {
    match point_type {
        0 => 0.7,
        1 => 10.0,
        2 => 6.0,
        3 => 1.0,
        _ => 0.0,
    }
}

/// Roulette point cap (one spin).
pub const ROULETTE_POINTS_CAP: f32 = 100.0;

/// Add roulette points (rounded to 2 decimals, capped at 100); returns the new total.
pub fn add_roulette_points(ch: &mut CharacterRecord, point_type: u8) -> f32 {
    let raw = f64::from(ch.roulette_points) + f64::from(roulette_point_value(point_type));
    let rounded = ((raw * 100.0).round() / 100.0) as f32;
    ch.roulette_points = rounded.min(ROULETTE_POINTS_CAP);
    ch.roulette_points
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ch() -> CharacterRecord {
        CharacterRecord::new(1, "acc".into(), "Hero".into(), 0)
    }

    #[test]
    fn stress_recovers_one_per_minute_and_resets_daily() {
        let mut c = ch();
        let t0 = 1_700_000_000.0;
        assert!(consume_stress(&mut c, 10, t0));
        assert_eq!(c.stress, 10);
        assert_eq!(c.today_cronos_stress, 10);
        assert!(!refresh_stress(&mut c, t0 + 59.0));
        assert!(refresh_stress(&mut c, t0 + 185.0));
        assert_eq!(c.stress, 7);
        assert!(refresh_stress(&mut c, t0 + 2.0 * 86_400.0));
        assert_eq!(c.stress, 0);
        assert_eq!(c.today_cronos_stress, 0);
    }

    #[test]
    fn penalty_escalates_steps_and_expires() {
        let mut c = ch();
        let t0 = 1_700_000_000.0;
        let n = apply_dungeon_penalty(&mut c, 0, t0);
        assert_eq!((n.penalty_level, n.duration), (1, 0));
        let n = apply_dungeon_penalty(&mut c, 0, t0 + 10.0);
        assert_eq!(n.penalty_level, 2);
        let (changed, n) = refresh_dungeon_penalty(&mut c, 0, t0 + 10.0 + 45.0);
        assert!(changed);
        assert_eq!(n.unwrap().penalty_id, 1);
        let (changed, n) = refresh_dungeon_penalty(&mut c, 0, t0 + 10.0 + 601.0);
        assert!(changed);
        assert_eq!(n.unwrap().penalty_id, -1);
        assert_eq!(c.penalties[0].count, 0);
    }

    #[test]
    fn penalty_steps_match_thresholds() {
        assert_eq!(penalty_step_for_elapsed(0.0), 0);
        assert_eq!(penalty_step_for_elapsed(40.0), 1);
        assert_eq!(penalty_step_for_elapsed(449.0), 3);
        assert_eq!(penalty_step_for_elapsed(600.0), -1);
    }

    #[test]
    fn citadel_count_initialises_weekly() {
        let mut c = ch();
        assert!(refresh_dungeon_entry_limits(&mut c, 1_700_000_000.0));
        assert_eq!(c.citadel_play_count, CITADEL_WEEKLY_INIT);
        assert!(!refresh_dungeon_entry_limits(&mut c, 1_700_000_000.0));
    }
}
