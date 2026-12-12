// SPDX-License-Identifier: AGPL-3.0-only
//! Counter achievements (`DictAchieve` Type 0) driven by `2446` division reports, and the
//! completions the client reports itself (`2444`).

use darkblood_assets::GameData;
use darkblood_database::CharacterRecord;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::system::{AchieveCompleteNot, AchieveCompletion, AchieveEntry};

/// Merge a `2446` report (sum and best per division); returns the newly completed ids.
pub fn apply_division_report(
    gd: &GameData,
    ch: &mut CharacterRecord,
    amounts: &[(i32, i64)],
    at: i64,
) -> Vec<String> {
    for &(division, amount) in amounts {
        *ch.achieve_divisions.entry(division).or_default() += amount;
        let best = ch.achieve_best.entry(division).or_default();
        *best = (*best).max(amount);
    }
    let mut completed = Vec::new();
    for a in &gd.character.achievements {
        if a.kind != 0
            || !a.requires.is_empty()
            || a.goal <= 0
            || ch.achievements.contains_key(&a.achieve_id)
        {
            continue;
        }
        let source = if a.accumulate {
            &ch.achieve_divisions
        } else {
            &ch.achieve_best
        };
        if source.get(&a.division).copied().unwrap_or(0) >= a.goal {
            ch.achievements.insert(a.achieve_id.clone(), at);
            completed.push(a.achieve_id.clone());
        }
    }
    resolve_groups(gd, ch, at, &mut completed);
    completed
}

/// Record achievements the client reports as completed (`2444`); only table ids are accepted.
pub fn apply_client_completions(
    gd: &GameData,
    ch: &mut CharacterRecord,
    hashes: &[u32],
    at: i64,
) -> Vec<String> {
    let mut completed = Vec::new();
    for &h in hashes {
        if let Some(a) = gd
            .character
            .achievements
            .iter()
            .find(|a| a.achieve_hash == h)
            && a.requires.is_empty()
            && !ch.achievements.contains_key(&a.achieve_id)
        {
            ch.achievements.insert(a.achieve_id.clone(), at);
            completed.push(a.achieve_id.clone());
        }
    }
    resolve_groups(gd, ch, at, &mut completed);
    completed
}

/// `2445 AchieveCompleteNot` for newly completed ids.
pub fn complete_not(gd: &GameData, ch: &CharacterRecord, ids: &[String]) -> AchieveCompleteNot {
    let entries: Vec<AchieveEntry> = ids
        .iter()
        .map(|id| AchieveEntry {
            achieve_hash: jhash(id),
            completed_at: ch.achievements.get(id).copied().unwrap_or(0),
        })
        .collect();
    let completions = titles(gd, ids.iter());
    AchieveCompleteNot {
        entries,
        completions,
    }
}

fn resolve_groups(gd: &GameData, ch: &mut CharacterRecord, at: i64, completed: &mut Vec<String>) {
    loop {
        let before = completed.len();
        for a in &gd.character.achievements {
            if !a.requires.is_empty()
                && !ch.achievements.contains_key(&a.achieve_id)
                && a.requires.iter().all(|id| ch.achievements.contains_key(id))
            {
                ch.achievements.insert(a.achieve_id.clone(), at);
                completed.push(a.achieve_id.clone());
            }
        }
        if completed.len() == before {
            return;
        }
    }
}

/// The completion vector carries titles, while the entry map carries achievements.
pub fn titles<'a>(gd: &GameData, ids: impl Iterator<Item = &'a String>) -> Vec<AchieveCompletion> {
    let ids: std::collections::HashSet<_> = ids.collect();
    gd.character
        .achievements
        .iter()
        .filter(|a| ids.contains(&a.achieve_id))
        .filter_map(|a| a.title)
        .map(|title| AchieveCompletion {
            achieve_hash: title,
        })
        .collect()
}
