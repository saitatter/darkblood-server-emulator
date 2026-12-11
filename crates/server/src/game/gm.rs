// SPDX-License-Identifier: AGPL-3.0-only
//! GM mutations shared by the in-game cheat handlers and the launcher GM bridge.

use darkblood_assets::GameData;
use darkblood_database::{CharacterRecord, ItemRecord};
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::skills::DualSkillActiveNot;
use darkblood_protocol::messages::system::StressChangedNot;
use darkblood_protocol::types::{EQUIPPED_CONTAINER, Item, UPDATE_OWNER};

use super::inventory::add_reward_items;
use super::progression::{
    MAX_LEVEL, add_ap, advance_level, extend_depot_rental, mark_base_count, now, now_secs,
    set_stress, stress_changed_not, total_ap,
};

/// Highest enhancement a GM can set.
pub const MAX_UPGRADE: u16 = 20;
/// Stress ceiling of the HUD bars.
const MAX_STRESS: i32 = 330;

/// Set the level (`1..=MAX_LEVEL`); at Lv 30+ the Type 1 Rune Slate opens.
/// Returns `(level, Some(open slot count))` when the slate changed.
pub fn apply_level_up(gd: &GameData, ch: &mut CharacterRecord, target: i64) -> (u16, Option<u16>) {
    let level = target.clamp(1, i64::from(MAX_LEVEL)) as u16;
    advance_level(gd, ch, level, 0);
    let mut mark = None;
    if level >= 30 {
        let base = ch.mark_base_count.max(mark_base_count(level));
        ch.mark_active = true;
        ch.mark_base_count = base;
        mark = Some(base);
    }
    (level, mark)
}

/// Adjust AR by `delta`, never below 0; returns the new balance.
pub fn apply_ar_delta(ch: &mut CharacterRecord, delta: i64) -> i64 {
    ch.gold = (ch.gold + delta).max(0);
    ch.gold
}

/// Add AP; returns `(current SP, total AP)`.
pub fn apply_ap_delta(gd: &GameData, ch: &mut CharacterRecord, delta: i32) -> (i32, i32) {
    add_ap(gd, ch, delta);
    (ch.sp, ch.total_ap)
}

/// Adjust rebirth coins by `delta`, never below 0; returns the new count.
pub fn apply_rebirth_coins_delta(ch: &mut CharacterRecord, delta: i64) -> i64 {
    let total = (i64::from(ch.rebirth_coins) + delta).clamp(0, i64::from(u16::MAX));
    ch.rebirth_coins = total as u16;
    total
}

/// Set stress values (`0..=330`); returns the `2023` notice.
pub fn apply_stress(
    ch: &mut CharacterRecord,
    daily: i32,
    pcbang: Option<i32>,
    weekly: Option<i32>,
) -> StressChangedNot {
    let clamp = |v: i32| v.clamp(0, MAX_STRESS);
    set_stress(
        ch,
        clamp(daily),
        pcbang.map(clamp),
        weekly.map(clamp),
        now(),
    );
    stress_changed_not(ch)
}

/// Resolve an item hash to its code (item tables, store lists, rune slates).
pub fn resolve_item_code_by_hash(gd: &GameData, item_id: u32) -> Option<String> {
    gd.items
        .resolve_hash(item_id)
        .map(str::to_owned)
        .or_else(|| {
            gd.economy
                .stores
                .values()
                .flatten()
                .find(|e| jhash(&e.item_code) == item_id)
                .map(|e| e.item_code.clone())
        })
        .or_else(|| {
            (0..181)
                .map(|i| format!("MMrk{i:03}"))
                .chain(
                    [
                        "IAMk1R190",
                        "IRor1R278",
                        "IRor1R325",
                        "IRpr1R277",
                        "IRpr1R324",
                    ]
                    .map(str::to_owned),
                )
                .find(|c| jhash(c) == item_id)
        })
}

/// Grant `code x count`; returns the wire items (owner `owner`).
pub fn apply_item_call(
    gd: &GameData,
    ch: &mut CharacterRecord,
    code: &str,
    count: u32,
    owner: i64,
) -> Vec<Item> {
    let stored = add_reward_items(gd, ch, &[(code.to_owned(), count.max(1))]);
    stored
        .iter()
        .map(|&i| ch.items[i].to_wire(gd, owner))
        .collect()
}

/// Delete every item that is not equipped; returns the emptied slots.
pub fn apply_clear_bag(ch: &mut CharacterRecord) -> Vec<Item> {
    let (kept, deleted): (Vec<ItemRecord>, Vec<ItemRecord>) = std::mem::take(&mut ch.items)
        .into_iter()
        .partition(|i| i.container == EQUIPPED_CONTAINER);
    ch.items = kept;
    deleted
        .iter()
        .map(|i| Item {
            code: i.code.clone(),
            uid: i.uid,
            ..Item::vacated_slot(i.container, i.slot, UPDATE_OWNER)
        })
        .collect()
}

/// Set the enhancement (`0..=20`) of matching items; returns the wire updates.
pub fn apply_equip_upgrade(
    gd: &GameData,
    ch: &mut CharacterRecord,
    level: i64,
    filter: impl Fn(&ItemRecord) -> bool,
) -> Vec<Item> {
    let lv = level.clamp(0, i64::from(MAX_UPGRADE)) as u16;
    let mut out = Vec::new();
    for item in ch.items.iter_mut().filter(|i| filter(i)) {
        item.upgrade = lv;
        out.push(item.to_wire(gd, UPDATE_OWNER));
    }
    out
}

/// Set the durability of every equipped item; returns the wire updates.
pub fn apply_equip_durability(gd: &GameData, ch: &mut CharacterRecord, value: i64) -> Vec<Item> {
    let v = value.max(0) as f32;
    let mut out = Vec::new();
    for item in ch
        .items
        .iter_mut()
        .filter(|i| i.container == EQUIPPED_CONTAINER)
    {
        item.durability = Some(v);
        out.push(item.to_wire(gd, UPDATE_OWNER));
    }
    out
}

/// Extend the personal depot rental to at least `days`.
pub fn apply_depot_expand(ch: &mut CharacterRecord, days: i64) {
    extend_depot_rental(ch, 0, days * 86_400, true);
}

/// Set a skill's level (at least 1); returns `(skill, level)`.
pub fn apply_learn_skill(ch: &mut CharacterRecord, skill: i64, level: i64) -> (u16, u16) {
    let idx = skill.clamp(0, i64::from(u16::MAX)) as u16;
    let lv = level.clamp(1, i64::from(u16::MAX)) as u16;
    ch.skills.insert(idx, lv);
    (idx, lv)
}

/// Clear learned skills and refund all AP; returns the refunded SP.
pub fn apply_skill_reset(gd: &GameData, ch: &mut CharacterRecord) -> i32 {
    ch.skills.clear();
    let sp = total_ap(gd, ch);
    ch.sp = sp;
    sp
}

/// Clear every active quest.
pub fn apply_quest_reset(ch: &mut CharacterRecord) {
    ch.active_quests.clear();
}

/// Extend Dual Skill by `days` (at least 1); returns the `DualSkillActiveNot`.
pub fn apply_dual_skill(ch: &mut CharacterRecord, days: i64) -> DualSkillActiveNot {
    let days = days.max(1);
    let at = now_secs();
    ch.dual_skill_expire = ch.dual_skill_expire.max(at) + days * 86_400;
    DualSkillActiveNot {
        extend_time: ch.dual_skill_expire - at,
        add_day: days.min(i64::from(u16::MAX)) as u16,
        cur_dual_skill_index: ch.dual_skill_index,
        item_id: jhash("IDSk1Cash269"),
    }
}
