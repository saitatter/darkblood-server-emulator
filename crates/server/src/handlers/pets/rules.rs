// SPDX-License-Identifier: AGPL-3.0-only
//! Pet state rules: nurture slot, energy (satiety), auto-feed, EXP and Premium Burst Mode.

use darkblood_database::{CharacterRecord, PetRecord};
use darkblood_protocol::messages::pets::PetEatCashAck;
use darkblood_protocol::types::{DEPOT_CONTAINER, Item, UPDATE_OWNER};

use crate::state::ServerState;

/// `DictPet:LoadPetSatiety` Max (150).
pub fn pet_max_energy(state: &ServerState) -> i32 {
    state.game_data.pets.satiety_value("Max", 150)
}

/// The pet fed and evolved: the summoned one, else the one in the nurture slot.
pub fn pet_for_feeding(ch: &mut CharacterRecord) -> Option<&mut PetRecord> {
    let summoned = ch.summoned_pet;
    let idx = ch
        .pets
        .iter()
        .position(|p| Some(p.uid) == summoned)
        .or_else(|| ch.pets.iter().position(|p| p.slot == -1))?;
    ch.pets.get_mut(idx)
}

/// Remove one feed from its stack; a used-up selected auto-feed stack clears the selection.
/// Returns the `2481`/`2483` item update (zero-count record when used up).
pub fn take_one_feed(state: &ServerState, ch: &mut CharacterRecord, food_uid: i64) -> Option<Item> {
    let pos = ch.items.iter().position(|i| i.uid == food_uid)?;
    if ch.items[pos].count <= 1 {
        if ch.pet_cash_food_uid == Some(food_uid) {
            ch.pet_cash_food_uid = None;
        }
        let gone = ch.items.remove(pos);
        return Some(Item::vacated_slot(gone.container, gone.slot, UPDATE_OWNER));
    }
    ch.items[pos].count -= 1;
    Some(ch.items[pos].to_wire(&state.game_data, UPDATE_OWNER))
}

/// The special feed stack selected for auto-feeding (`2492`); an unusable selection is dropped.
/// A stack in the depot is temporarily unavailable.
pub fn auto_feed_item(state: &ServerState, ch: &mut CharacterRecord) -> Option<i64> {
    let uid = ch.pet_cash_food_uid?;
    let food = ch.items.iter().find(|i| i.uid == uid);
    let special = food
        .and_then(|f| state.game_data.pets.feeds.get(&f.code))
        .is_some_and(|f| f.kind == "special");
    let Some(food) = food.filter(|_| special) else {
        ch.pet_cash_food_uid = None;
        return None;
    };
    (food.container != DEPOT_CONTAINER).then_some(uid)
}

/// Eat one selected special feed when energy is below `BurstCash` (unsolicited `2483`).
pub fn auto_feed_pet(state: &ServerState, ch: &mut CharacterRecord, pet_uid: i64) -> bool {
    let burst_cash = state.game_data.pets.satiety_value("BurstCash", 110);
    let Some(satiety) = ch.pets.iter().find(|p| p.uid == pet_uid).map(|p| p.satiety) else {
        return false;
    };
    if satiety >= burst_cash {
        return false;
    }
    let Some(food_uid) = auto_feed_item(state, ch) else {
        return false;
    };
    let code = ch
        .items
        .iter()
        .find(|i| i.uid == food_uid)
        .map(|i| i.code.clone())
        .unwrap_or_default();
    let energy = state
        .game_data
        .pets
        .feeds
        .get(&code)
        .map_or(0, |f| f.energy);
    let max = pet_max_energy(state);
    let new_satiety = (satiety + energy).min(max);
    if let Some(pet) = ch.pets.iter_mut().find(|p| p.uid == pet_uid) {
        pet.satiety = new_satiety;
        pet.is_cash_food = true;
    }
    let update = take_one_feed(state, ch, food_uid);
    state.send_msg_to(
        ch.id,
        &PetEatCashAck {
            result: 0,
            items: update.into_iter().collect(),
            satiety: new_satiety as i16,
            is_cash_food: true,
        },
    );
    true
}

/// Keep one pet per uid and one in the nurture slot (`-1`), and cap levels; `true` if changed.
///
/// Extra nurture-slot pets move to free storage slots (`0..`); levels past
/// `DictPet:LoadPetStat` come back to the last level with 0 EXP.
pub fn normalize_pet_slots(state: &ServerState, ch: &mut CharacterRecord) -> bool {
    let before = ch.pets.len();
    let mut kept: Vec<PetRecord> = Vec::new();
    for pet in std::mem::take(&mut ch.pets) {
        match kept.iter().position(|p| p.uid == pet.uid) {
            Some(i) => {
                if pet.slot == -1 && kept[i].slot != -1 {
                    kept[i] = pet;
                }
            }
            None => kept.push(pet),
        }
    }
    let nurture = kept
        .iter()
        .find(|p| Some(p.uid) == ch.summoned_pet)
        .or_else(|| kept.iter().find(|p| p.slot == -1))
        .map(|p| p.uid);
    let mut used: std::collections::HashSet<i16> = kept
        .iter()
        .filter(|p| p.slot >= 0)
        .map(|p| p.slot)
        .collect();
    let mut moved = false;
    for pet in kept.iter_mut() {
        if pet.slot == -1 && Some(pet.uid) != nurture {
            let free = (0..).find(|s| !used.contains(s)).unwrap_or(0);
            pet.slot = free;
            used.insert(free);
            moved = true;
        }
    }
    let max_level = state.game_data.pets.max_level();
    for pet in kept.iter_mut() {
        if pet.level > max_level {
            pet.level = max_level;
            pet.exp = 0;
            moved = true;
        }
    }
    let changed = moved || kept.len() != before;
    ch.pets = kept;
    changed
}

/// Energy drained every 30 s from a pet summoned in a dungeon.
pub const PET_DUNGEON_ENERGY_INTERVAL: f64 = 30.0;

/// Consume summoned-pet energy (satiety) and send `2479`; at 0 the pet is unsummoned.
pub fn consume_pet_energy(state: &ServerState, ch: &mut CharacterRecord, amount: i32) -> bool {
    use darkblood_protocol::messages::pets::PetConsumeSatietyNot;
    if amount <= 0 {
        return false;
    }
    let Some(uid) = ch.summoned_pet else {
        return false;
    };
    let Some(pet) = ch.pets.iter_mut().find(|p| p.uid == uid) else {
        return false;
    };
    let satiety = (pet.satiety.max(0) - amount).max(0);
    pet.satiety = satiety;
    if satiety <= 0 {
        ch.summoned_pet = None;
        state.with_run(ch.id, |r| r.pet_energy_last_tick = None);
    }
    state.send_msg_to(
        ch.id,
        &PetConsumeSatietyNot {
            pet_uid: uid,
            consume_satiety: satiety as _,
        },
    );
    if satiety > 0 {
        auto_feed_pet(state, ch, uid);
    }
    true
}

/// Drain 1 energy every 30 s while a pet is summoned in a dungeon.
pub fn tick_dungeon_energy(state: &ServerState, ch: &mut CharacterRecord, at: f64) -> bool {
    if ch.summoned_pet.is_none() {
        state.with_run(ch.id, |r| r.pet_energy_last_tick = None);
        return false;
    }
    let Some(mut last) = state.with_run(ch.id, |r| r.pet_energy_last_tick) else {
        state.with_run(ch.id, |r| r.pet_energy_last_tick = Some(at));
        return false;
    };
    let mut changed = false;
    while at - last >= PET_DUNGEON_ENERGY_INTERVAL {
        last += PET_DUNGEON_ENERGY_INTERVAL;
        state.with_run(ch.id, |r| r.pet_energy_last_tick = Some(last));
        changed |= consume_pet_energy(state, ch, 1);
        if ch.summoned_pet.is_none() {
            state.with_run(ch.id, |r| r.pet_energy_last_tick = None);
            break;
        }
    }
    changed
}

/// Premium Burst Mode: special feed eaten and energy at least `BurstCash`.
pub fn pet_in_premium_burst(state: &ServerState, pet: &PetRecord) -> bool {
    let burst = state.game_data.pets.satiety_value("BurstCash", i32::MAX);
    pet.is_cash_food && pet.satiety >= burst
}

/// EXP for the summoned pet (`DictPet:LoadPetStat` curve, doubled in Premium Burst Mode);
/// `5323 PetLevelUpNot` on a level, else `5324 PetChangeExpNot`.
pub fn grant_pet_exp(state: &ServerState, ch: &mut CharacterRecord, exp: i64) -> bool {
    use darkblood_protocol::messages::pets::{PetChangeExpNot, PetLevelUpInfo, PetLevelUpNot};
    if exp <= 0 {
        return false;
    }
    let Some(uid) = ch.summoned_pet else {
        return false;
    };
    let char_id = ch.id;
    let gd = &state.game_data;
    let max_level = gd.pets.level_exp.keys().copied().max().unwrap_or(80);
    let burst = ch
        .pets
        .iter()
        .find(|p| p.uid == uid)
        .is_some_and(|p| pet_in_premium_burst(state, p));
    let Some(pet) = ch.pets.iter_mut().find(|p| p.uid == uid) else {
        return false;
    };
    let mut level = pet.level.max(1);
    if level >= max_level {
        return false;
    }
    let gain = exp.max(1) * if burst { 2 } else { 1 };
    let mut cur = pet.exp.max(0) + gain;
    let mut leveled = false;
    while level < max_level {
        let up = gd
            .pets
            .level_exp
            .get(&level)
            .copied()
            .filter(|&v| v > 0)
            .unwrap_or_else(|| gd.character.level_stat(0, level).0)
            .max(1);
        if cur < up {
            break;
        }
        cur -= up;
        level += 1;
        leveled = true;
    }
    if level >= max_level {
        cur = 0;
    }
    pet.level = level;
    pet.exp = cur;
    if leveled {
        state.send_msg_to(
            char_id,
            &PetLevelUpNot {
                level_up_info: PetLevelUpInfo {
                    char_uid: char_id,
                    pet_uid: uid,
                    level: level.min(255) as u8,
                    exp: cur as _,
                },
            },
        );
    } else {
        state.send_msg_to(
            char_id,
            &PetChangeExpNot {
                pet_uid: uid,
                change_exp: cur as _,
                gain_2: gain as _,
                ..Default::default()
            },
        );
    }
    true
}
