// SPDX-License-Identifier: AGPL-3.0-only
//! `2007 SelectCharacterAck` built from a stored character.

use std::collections::BTreeMap;

use darkblood_database::CharacterRecord;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::lobby::{
    DepotInfo, DepotSlotInfo, PetDepotSlotInfo, SelectCharacterAck,
};
use darkblood_protocol::messages::pets::{PetInfo, RidingInfo};
use darkblood_protocol::messages::quests::QuestSpecialInfo;
use darkblood_protocol::messages::skills::{LearnedSkill, QuickSlot};
use darkblood_protocol::messages::system::AchieveEntry;
use darkblood_protocol::types::{ActiveQuest, DEPOT_CONTAINER};

use crate::game::character::world_details;
use crate::game::progression::now_secs;
use crate::state::ServerState;
use crate::transport::GameSession;

/// Monster card book slots every account starts with.
pub const BASE_MONSTER_CARD_SLOTS: i64 = 60;

/// `{index: LearnedSkill}` with speeches, locks and cooldown display (2007, 2280, 2385, 2580, 2698).
pub fn learned_skill_map(ch: &CharacterRecord) -> BTreeMap<u16, LearnedSkill> {
    ch.skills
        .iter()
        .map(|(&idx, &lv)| {
            (
                idx,
                LearnedSkill {
                    skill_index: idx,
                    level: lv.min(255) as u8,
                    speech: ch.skill_speeches.get(&idx).cloned().unwrap_or_default(),
                    locked: ch.locked_skills.contains(&idx),
                    show_cooltime: ch.skill_show_cooltime.contains(&idx),
                },
            )
        })
        .collect()
}

/// Quickslots sorted by `(type, slot, ref_id, ref_uid)`.
pub fn quickslots(ch: &CharacterRecord) -> Vec<QuickSlot> {
    let mut rows: Vec<_> = ch
        .quickslots
        .iter()
        .map(|q| (q.kind, q.slot, q.ref_id, q.ref_uid))
        .collect();
    rows.sort();
    rows.into_iter()
        .map(|(kind, slot, ref_id, ref_uid)| QuickSlot {
            r#type: kind,
            slot,
            ref_id,
            ref_uid,
        })
        .collect()
}

/// Rental slots from `depot_extend_remain` (an active slot carries its index).
fn depot_info(state: &ServerState, ch: &CharacterRecord) -> DepotInfo {
    let mut remain = ch.depot_extend_remain.clone();
    remain.resize(2, 0);
    DepotInfo {
        char_uid: ch.id,
        gold: ch.depot_gold,
        char_name: ch.name.clone(),
        items: ch
            .items
            .iter()
            .filter(|i| i.container == DEPOT_CONTAINER)
            .map(|i| i.to_wire(&state.game_data, ch.id))
            .collect(),
        slots: remain
            .iter()
            .take(2)
            .enumerate()
            .map(|(idx, &r)| DepotSlotInfo {
                active: r > 0,
                slot_index: if r > 0 { idx as u16 } else { 0xffff },
                expire_date: 0,
                remain_sec: r.max(0),
            })
            .collect(),
        share_expire_time: 0,
    }
}

/// Four pet depot slots (`0x1B` bytes each); stored deadlines override the remaining seconds.
pub fn pet_depot_slots(ch: &CharacterRecord) -> Vec<PetDepotSlotInfo> {
    let now = now_secs();
    let mut remain = ch.pet_depot_extend.clone();
    remain.resize(4, 0);
    for (&idx, &expires) in &ch.pet_depot_extend_expires {
        if let Some(r) = remain.get_mut(usize::from(idx)) {
            *r = (expires - now).max(0);
        }
    }
    remain
        .iter()
        .enumerate()
        .map(|(idx, &r)| PetDepotSlotInfo {
            active: r > 0,
            slot_index: if r > 0 { idx as u16 } else { 0xffff },
            expire_date: 0,
            remain_sec: r,
        })
        .collect()
}

/// The pet being trained: the summoned one, else the one in the nurture slot (`-1`).
pub fn nurture_pet_uid(ch: &CharacterRecord) -> i64 {
    ch.pets
        .iter()
        .find(|p| Some(p.uid) == ch.summoned_pet)
        .or_else(|| ch.pets.iter().find(|p| p.slot == -1))
        .map_or(0, |p| p.uid)
}

/// `{pet_uid: PetInfo}` (2007).
pub fn pets_map(ch: &CharacterRecord) -> BTreeMap<i64, PetInfo> {
    ch.pets
        .iter()
        .map(|p| {
            let code = if p.pet_code.is_empty() {
                "PetCall001"
            } else {
                &p.pet_code
            };
            (
                p.uid,
                PetInfo {
                    pet_uid: p.uid,
                    pet_id: jhash(code),
                    level: p.level.min(255) as u8,
                    exp: p.exp as i32,
                    satiety: p.satiety.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16,
                    name: if p.name.is_empty() {
                        "Pet".to_owned()
                    } else {
                        p.name.clone()
                    },
                    is_cash_food: p.is_cash_food,
                    slot: p.slot,
                    skills: p.skills.clone(),
                    ..Default::default()
                },
            )
        })
        .collect()
}

/// `{jhash(ride code): RidingInfo}` (2007, 2435, 2436, 2647); expired mounts are left out.
pub fn ridings_map(ch: &CharacterRecord) -> BTreeMap<u32, RidingInfo> {
    let now = now_secs();
    ch.ridings
        .iter()
        .filter_map(|(code, r)| {
            let (remain, expire) = if r.expire_ts <= 0 {
                (30 * 86_400, now + 30 * 86_400)
            } else {
                (r.expire_ts - now, r.expire_ts)
            };
            if remain <= 0 {
                return None;
            }
            let id = jhash(code);
            let dye_colors = r
                .dye_colors
                .iter()
                .filter_map(|h| decode_hex10(h))
                .take(2)
                .collect();
            Some((
                id,
                RidingInfo {
                    dye_colors,
                    riding_id: id,
                    remain_sec: remain,
                    expire_date: expire as u64,
                },
            ))
        })
        .collect()
}

fn decode_hex10(hex: &str) -> Option<[u8; 10]> {
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok())
        .collect::<Option<_>>()?;
    bytes.try_into().ok()
}

/// `jAchieveTotalInfo` (2007, 2328): division totals and completed achievements by hash.
pub fn achieve_total_info(
    ch: &CharacterRecord,
) -> (BTreeMap<u32, i64>, BTreeMap<u32, AchieveEntry>) {
    let divisions = ch
        .achieve_divisions
        .iter()
        .map(|(&d, &v)| (d as u32, v))
        .collect();
    let completed = ch
        .achievements
        .iter()
        .map(|(id, &at)| {
            let h = jhash(id);
            (
                h,
                AchieveEntry {
                    achieve_hash: h,
                    completed_at: at,
                },
            )
        })
        .collect();
    (divisions, completed)
}

/// Promotion-trial temporary skills restored on relog (`JQuestMgr::Init`).
pub fn quest_special_info(ch: &CharacterRecord) -> QuestSpecialInfo {
    ch.temp_skills
        .as_ref()
        .filter(|ts| !ts.skills.is_empty() && ch.active_quests.contains_key(&ts.quest_id))
        .map(|ts| QuestSpecialInfo {
            action_type: 1,
            skill_1_index: ts.target_class,
            skill_1_value: i32::from(ts.skills[0]),
            skill_2_index: ts.skills.get(1).map_or(-1, |&v| i32::from(v)),
            skill_2_value: ts.quest_id as i32,
        })
        .unwrap_or_default()
}

/// `2007 SelectCharacterAck`.
pub fn build_select_char_ack(
    state: &ServerState,
    sess: &GameSession,
    ch: &CharacterRecord,
) -> SelectCharacterAck {
    let gd = &state.game_data;
    let account = state.db.ensure_account(sess.account_name()).ok();
    let depots = state
        .db
        .list_characters(sess.account_name())
        .unwrap_or_default()
        .iter()
        .map(|c| (c.id, depot_info(state, c)))
        .collect();
    let mut active_quests: Vec<ActiveQuest> =
        ch.active_quests.values().map(|q| q.to_wire()).collect();
    active_quests.sort_by_key(|q| q.uid);
    let (achieve_divisions, achieve_completed) = achieve_total_info(ch);
    let card_slots = account.as_ref().map_or(BASE_MONSTER_CARD_SLOTS, |a| {
        i64::from(a.monster_card_max_slots)
    });
    SelectCharacterAck {
        result: 0,
        proficiencies: crate::handlers::skills::proficiency_values_for_char(ch),
        character: world_details(state, ch, ch.join_layer_net_id),
        depots,
        active_quests,
        quest_special_info: quest_special_info(ch),
        bags: ch.bags.iter().map(|b| b.to_wire()).collect(),
        items: ch
            .items
            .iter()
            .filter(|i| i.container != DEPOT_CONTAINER)
            .map(|i| i.to_wire(gd, ch.id))
            .collect(),
        skills: learned_skill_map(ch),
        quickslots: quickslots(ch),
        daily_dun_enter_counts: ch
            .daily_dun_enter_counts
            .iter()
            .map(|(k, &v)| (jhash(k), v as i16))
            .collect(),
        daily_dun_clear_counts: ch
            .daily_dun_clear_counts
            .iter()
            .map(|(k, &v)| (jhash(k), v as i16))
            .collect(),
        custom_keys: ch.custom_keys.clone(),
        achieve_divisions,
        achieve_completed,
        waypoints: ch
            .waypoints
            .iter()
            .map(|&lid| (lid, super::square::waypoint_data(state, lid)))
            .collect(),
        learned_proficiencies: crate::handlers::skills::learned_proficiencies_for_char(ch),
        cash_items: account
            .as_ref()
            .map(|a| a.cash_items.clone())
            .unwrap_or_default(),
        ridings: ridings_map(ch),
        pets: pets_map(ch),
        summoned_pet_uid: nurture_pet_uid(ch),
        pet_summoned: ch.summoned_pet.is_some(),
        pet_depot_slots: pet_depot_slots(ch),
        bulk_sell_equipment: ch
            .bulk_sell_options
            .iter()
            .map(|(&k, &v)| (k as i16, v))
            .collect(),
        bulk_sell_items: ch.bulk_sell_custom.iter().map(|&v| v as i32).collect(),
        monster_card_add_slots: (card_slots - BASE_MONSTER_CARD_SLOTS).max(0) as _,
        citadel_play_count: ch.citadel_play_count as i16,
        personal_store_expire_sec: ch
            .personal_store_expire_at
            .map_or(0, |t| (t - now_secs()).max(0)),
        ..Default::default()
    }
}
