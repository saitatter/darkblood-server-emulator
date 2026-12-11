// SPDX-License-Identifier: AGPL-3.0-only
use super::*;
use crate::game::progression::{day_string, refresh_stress};

pub(super) fn select(
    gd: &darkblood_assets::GameData,
    ch: &mut CharacterRecord,
    index: i32,
    choice: i32,
    at: i64,
) -> Result<(String, u32), i32> {
    refresh_stress(ch, at as f64);
    let today = day_string(at as f64);
    let period = *gd
        .world
        .cronos_periods
        .get(index as usize)
        .ok_or(INVALID_STATE)?;
    let prize = gd
        .world
        .cronos_choices
        .get(&(period, ch.level))
        .and_then(|pool| pool.get(choice as usize))
        .ok_or(INVALID_STATE)?;
    let a = &mut ch.attendance;
    if period == 1 {
        if ch.today_cronos_stress < 170 || a.daily_claim == today {
            return Err(INVALID_STATE);
        }
        a.daily_claim = today;
    } else {
        if a.day != today || a.streak < period || a.milestones.contains(&period) {
            return Err(INVALID_STATE);
        }
        a.milestones.push(period);
    }
    Ok(prize.clone())
}
