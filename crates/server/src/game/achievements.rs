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
        if a.kind != 0 || a.goal <= 0 || ch.achievements.contains_key(&a.achieve_id) {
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
            && !ch.achievements.contains_key(&a.achieve_id)
        {
            ch.achievements.insert(a.achieve_id.clone(), at);
            completed.push(a.achieve_id.clone());
        }
    }
    completed
}

/// `2445 AchieveCompleteNot` for newly completed ids.
pub fn complete_not(ch: &CharacterRecord, ids: &[String]) -> AchieveCompleteNot {
    let entries: Vec<AchieveEntry> = ids
        .iter()
        .map(|id| AchieveEntry {
            achieve_hash: jhash(id),
            completed_at: ch.achievements.get(id).copied().unwrap_or(0),
        })
        .collect();
    let completions = entries
        .iter()
        .map(|e| AchieveCompletion {
            achieve_hash: e.achieve_hash,
        })
        .collect();
    AchieveCompleteNot {
        entries,
        completions,
    }
}
