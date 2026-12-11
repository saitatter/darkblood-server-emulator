// SPDX-License-Identifier: AGPL-3.0-only
//! Monster drops (`itemlooting.lua`), equipment pools and dungeon chest rewards (`dungeonreward.lua`).
//!
//! Simplified model of the client tables (the server-side rules are not in the client): each
//! `LoadMonLooting` entry of the current dungeon rolls `RotateCount` times with probability
//! `UsuallyProb`, scaled by monster HP / `AveMonHP` when `AdjustProbByMonHP` is set. A hit picks
//! the entry's `OneItemID`, a random item of its groups, or (criteria entries) equipment of the
//! requested kind, grade and level range usable by the player's class. Upgrade probabilities,
//! rare weights and `DropEventRevise` are ignored.

use darkblood_assets::world::{LootRule, MonsterDef};
use darkblood_assets::{GameData, items::RandomBoxCriteria};
use rand::Rng;
use rand::seq::SliceRandom;

/// Global multiplier for the table probabilities.
pub const DROP_RATE: f64 = 1.0;
const EQUIP_KINDS: [&str; 3] = ["Weapon", "Armor", "Accessory"];
/// Fallback chest reward.
const DEFAULT_REWARD: &str = "Ihppa0001";

/// Strip a trailing `_A<digits>` to `_A1` (the dungeon's first map).
fn first_map(map_code: &str) -> String {
    if let Some(pos) = map_code.rfind("_A") {
        let tail = &map_code[pos + 2..];
        if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) {
            return format!("{}_A1", &map_code[..pos]);
        }
    }
    map_code.to_owned()
}

/// Loot entries for a map: exact key, its `DungeonID`, else the `_A1` fallback.
pub fn dungeon_tables<'a>(gd: &'a GameData, map_code: &str) -> &'a [LootRule] {
    let mon = &gd.world.looting_monsters;
    if let Some(t) = mon.get(map_code) {
        return t;
    }
    if let Some(t) = gd
        .world
        .dungeon_maps
        .get(map_code)
        .and_then(|m| mon.get(&m.dungeon_id))
    {
        return t;
    }
    mon.get(&first_map(map_code)).map_or(&[], Vec::as_slice)
}

/// Equipment for a `<lv><grade>_<Kind>` criteria looting id.
fn criteria_item(gd: &GameData, looting_id: &str, char_class: u8) -> Option<String> {
    let (head, kind) = looting_id.split_once('_')?;
    if !EQUIP_KINDS.contains(&kind) || head.len() < 2 {
        return None;
    }
    let (lv, grade) = head.split_at(head.len() - 1);
    let lo: u16 = lv.parse().ok()?;
    let grade = "NSRUM".find(grade)? as i32;
    let pool = gd
        .items
        .equip_pool(kind, lo, lo + 4, grade, char_class & 0x0f);
    pool.choose(&mut rand::thread_rng())
        .map(|s| (*s).to_owned())
}

/// The item one looting entry drops.
pub fn pick_item(gd: &GameData, looting_id: &str, char_class: u8) -> Option<String> {
    let w = &gd.world;
    if let Some(item) = w.looting_items.get(looting_id) {
        if !item.one_item.is_empty() {
            return Some(item.one_item.clone());
        }
        let pool: Vec<&String> = item
            .groups
            .iter()
            .filter_map(|g| w.looting_groups.get(g))
            .flatten()
            .collect();
        if let Some(code) = pool.choose(&mut rand::thread_rng()) {
            return Some((*code).clone());
        }
    }
    criteria_item(gd, looting_id, char_class)
}

/// Items dropped by one kill. `all_drop` (GM `alldrop`) drops exactly one item per entry.
pub fn roll_drops(
    gd: &GameData,
    map_code: &str,
    monster: &MonsterDef,
    char_class: u8,
    all_drop: bool,
) -> Vec<String> {
    let mut rng = rand::thread_rng();
    let mut drops = Vec::new();
    for entry in dungeon_tables(gd, map_code) {
        if !entry.mon_id.is_empty() && entry.mon_id != monster.monster_id {
            continue; // per-monster entry (bosses, named monsters)
        }
        if all_drop {
            drops.extend(pick_item(gd, &entry.looting_id, char_class));
            continue;
        }
        let mut prob = entry.prob * DROP_RATE;
        if entry.adjust_hp && entry.ave_hp > 0.0 && monster.hp > 0.0 {
            prob *= f64::from(monster.hp) / entry.ave_hp;
        }
        for _ in 0..entry.rotate.max(1) {
            if rng.r#gen::<f64>() < prob {
                drops.extend(pick_item(gd, &entry.looting_id, char_class));
            }
        }
    }
    drops
}

/// `(ItemID, 1)` for a criteria random box: the grade is rolled by weight, falling back to the
/// remaining grades when none exists in the level range. `BaseClass -2` = the opener's class.
pub fn roll_random_box_equipment(
    gd: &GameData,
    c: &RandomBoxCriteria,
    char_class: u8,
) -> Option<(String, u32)> {
    let kind = EQUIP_KINDS.get(usize::from(c.item_type))?;
    let base = if c.base_class >= 0 {
        c.base_class as u8
    } else {
        char_class & 0x0f
    };
    let mut grades = c.grades.clone();
    let mut rng = rand::thread_rng();
    while !grades.is_empty() {
        let idx = weighted_index(&mut rng, &grades.iter().map(|g| g.0).collect::<Vec<_>>());
        let (_, grade) = grades[idx];
        let pool = gd.items.equip_pool(kind, c.lv_min, c.lv_max, grade, base);
        if let Some(code) = pool.choose(&mut rng) {
            return Some(((*code).to_owned(), 1));
        }
        grades.remove(idx);
    }
    None
}

fn weighted_index(rng: &mut impl Rng, weights: &[f64]) -> usize {
    let total: f64 = weights.iter().filter(|w| **w > 0.0).sum();
    if total <= 0.0 {
        return rng.gen_range(0..weights.len());
    }
    let mut pick = rng.r#gen::<f64>() * total;
    for (i, &w) in weights.iter().enumerate() {
        if w <= 0.0 {
            continue;
        }
        if pick < w {
            return i;
        }
        pick -= w;
    }
    weights.len() - 1
}

pub(crate) fn equip_for_prize(
    gd: &GameData,
    kind: &str,
    level: u16,
    grade: i32,
    char_class: u8,
) -> Option<String> {
    if !EQUIP_KINDS.contains(&kind) {
        return None;
    }
    for (lo, hi) in [
        (level, level + 4),
        (level.saturating_sub(5).max(1), level + 5),
    ] {
        let pool = gd.items.equip_pool(kind, lo, hi, grade, char_class & 0x0f);
        if let Some(code) = pool.choose(&mut rand::thread_rng()) {
            return Some((*code).to_owned());
        }
    }
    None
}

/// Choose a level band at or below the character, clamping to the lowest band.
/// Prefer a concrete prize when the selected equipment pool has no class match.
pub fn citadel_box(
    gd: &GameData,
    dungeon: &str,
    level: u16,
    class: u8,
    kind: usize,
) -> Option<(String, u32)> {
    let levels = gd.world.citadel_prizes.get(dungeon)?;
    let (_, pool) = levels
        .range(..=level)
        .next_back()
        .or_else(|| levels.first_key_value())?;
    let entries = pool.boxes.get(kind)?;
    let mut rng = rand::thread_rng();
    let (key, _) = entries.choose_weighted(&mut rng, |e| e.1).ok()?;
    let prize = gd.world.dungeon_prizes.get(key)?;
    if let Some(item) = prize.items.choose(&mut rng) {
        return Some(item.clone());
    }
    if let Some(code) = equip_for_prize(gd, &prize.kind, prize.level, prize.grade, class) {
        return Some((code, 1));
    }
    let (fallback, _) = entries
        .choose_weighted(&mut rng, |(key, p)| {
            if gd.world.dungeon_prizes[key].items.is_empty() {
                0.0
            } else {
                *p
            }
        })
        .ok()?;
    gd.world.dungeon_prizes[fallback]
        .items
        .choose(&mut rng)
        .cloned()
}

/// Strip trailing digits after an `<Letter><digit>` group (`Act1_G1_A16` -> `Act1_G1_A1`).
fn reward_base(map_code: &str) -> String {
    let b = map_code.as_bytes();
    let mut end = b.len();
    while end > 0 && b[end - 1].is_ascii_digit() {
        end -= 1;
    }
    let digits = b.len() - end;
    if digits >= 2 && end >= 1 && b[end - 1].is_ascii_uppercase() {
        return map_code[..end + 1].to_owned();
    }
    map_code.to_owned()
}

/// `(item, count)` of a dungeon clear chest (`5090` -> `5091`).
pub fn roll_dungeon_reward(gd: &GameData, map_code: &str, char_class: u8) -> (String, u32) {
    let w = &gd.world;
    let info = w.dungeon_maps.get(map_code);
    let dungeon_id = info.map_or("", |m| m.dungeon_id.as_str());
    let diff = info.map_or(0, |m| usize::from(m.difficulty.min(3)));
    let mut entries = w.dungeon_reward_tables.get(dungeon_id);
    if entries.is_none_or(Vec::is_empty) && !map_code.is_empty() {
        let base = reward_base(map_code);
        entries = w
            .dungeon_reward_tables
            .get(&base)
            .or_else(|| w.dungeon_reward_tables.get(map_code));
    }
    let Some(entries) = entries.filter(|e| !e.is_empty()) else {
        return (DEFAULT_REWARD.to_owned(), 1);
    };
    let mut weighted: Vec<(&str, f64)> = entries
        .iter()
        .filter(|(code, _)| w.dungeon_prizes.contains_key(code))
        .map(|(code, probs)| (code.as_str(), probs[diff]))
        .filter(|(_, p)| *p > 0.0)
        .collect();
    if weighted.is_empty() {
        weighted = entries
            .iter()
            .filter(|(code, _)| w.dungeon_prizes.contains_key(code))
            .map(|(code, _)| (code.as_str(), 1.0))
            .collect();
    }
    let mut rng = rand::thread_rng();
    for _ in 0..6 {
        let total: f64 = weighted.iter().map(|(_, p)| p).sum();
        if total <= 0.0 {
            break;
        }
        let pick = rng.r#gen::<f64>() * total;
        let mut acc = 0.0;
        let mut chosen = weighted[weighted.len() - 1].0;
        for &(code, p) in &weighted {
            acc += p;
            if pick <= acc {
                chosen = code;
                break;
            }
        }
        let prize = &w.dungeon_prizes[chosen];
        if let Some((code, cnt)) = prize.items.choose(&mut rng) {
            return (code.clone(), (*cnt).max(1));
        }
        if let Some(item) = equip_for_prize(gd, &prize.kind, prize.level, prize.grade, char_class) {
            return (item, 1);
        }
    }
    for (code, _) in &weighted {
        if let Some((item, cnt)) = w.dungeon_prizes[*code].items.choose(&mut rng) {
            return (item.clone(), (*cnt).max(1));
        }
    }
    (DEFAULT_REWARD.to_owned(), 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_fallbacks() {
        assert_eq!(first_map("Act1_G1_A16"), "Act1_G1_A1");
        assert_eq!(first_map("Act1_G1"), "Act1_G1");
        assert_eq!(reward_base("Act1_G1_A16"), "Act1_G1_A1");
        assert_eq!(reward_base("Act1_G1_A1"), "Act1_G1_A1");
    }
}
