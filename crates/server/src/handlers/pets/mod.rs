// SPDX-License-Identifier: AGPL-3.0-only
//! Pets (taming, hatching, summoning, feeding, evolution, depot), mounts and monster cards.

pub mod cards;
pub mod rules;

pub use rules::*;

use darkblood_database::{CharacterRecord, PetRecord, RidingRecord};
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::inventory::DragItemAck;
use darkblood_protocol::messages::pets::{
    PetCashFoodEquipAck, PetCashFoodEquipReq, PetCashFoodUnequipAck, PetCashFoodUnequipReq,
    PetCreateAck, PetCreateReq, PetDeleteAck, PetDeleteReq, PetEatCashAck, PetEatCashReq,
    PetEatNormalAck, PetEatNormalReq, PetEvolutionAck, PetEvolutionReq, PetExtendDepotAck,
    PetExtendDepotReq, PetInfo, PetLoadAck, PetLoadReq, PetNickChangeAck, PetNickChangeReq,
    PetReleaseSummonAck, PetReleaseSummonReq, PetReplaceAck, PetReplaceReq, PetSaveAck, PetSaveReq,
    PetSummonAck, PetSummonReq, PetSwitchStorageAck, PetSwitchStorageReq, RidingChangeListNot,
    RidingExpireUpdateAck, RidingExpireUpdateReq, RidingGetListAck, RidingGetListReq,
    RidingRideObjectAck, RidingRideObjectReq, TamedMonster, TameingMonsterDeleteReq,
    TameingMonsterInsertReq, TamingMonsterDeleteAck, TamingMonsterInsertAck,
};
use darkblood_protocol::results;
use darkblood_protocol::types::{DEPOT_CONTAINER, EQUIPPED_CONTAINER, Item, UPDATE_OWNER};
use rand::seq::SliceRandom;

use crate::game::progression::{now, now_secs};
use crate::handlers::lobby::select::ridings_map;
use crate::state::ServerState;
use crate::transport::GameSession;

/// Pet created from an egg or a pet item.
const DEFAULT_PET: &str = "PetCall001";
/// Pet depot slot rental per extension item.
const PET_DEPOT_EXTEND_SECS: i64 = 30 * 86_400;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

fn save(state: &ServerState, ch: &CharacterRecord) {
    let _ = state.db.save_character(ch);
}

fn tamed_list(ch: &CharacterRecord) -> Vec<TamedMonster> {
    ch.tamed_monsters
        .iter()
        .map(|&(monster_id, slot)| TamedMonster { monster_id, slot })
        .collect()
}

/// Consume one unit of an item stack; returns the client update (zero-count when used up).
fn take_one(state: &ServerState, ch: &mut CharacterRecord, uid: i64) -> Option<Item> {
    let pos = ch.items.iter().position(|i| i.uid == uid)?;
    if ch.items[pos].count <= 1 {
        let gone = ch.items.remove(pos);
        return Some(Item::vacated_slot(gone.container, gone.slot, UPDATE_OWNER));
    }
    ch.items[pos].count -= 1;
    Some(ch.items[pos].to_wire(&state.game_data, UPDATE_OWNER))
}

/// `(ride code, valid hours)` of a mount item.
pub fn mount_item_info(state: &ServerState, code: &str) -> Option<(String, i32)> {
    state
        .game_data
        .items
        .mount_items
        .get(code)
        .map(|m| (m.ride_code.clone(), m.valid_hours))
}

/// Extend a mount by `hours` from now or its current expiry.
fn extend_riding(ch: &mut CharacterRecord, ride_code: &str, hours: i32) {
    let now = now_secs();
    let entry = ch.ridings.entry(ride_code.to_owned()).or_default();
    let base = now.max(entry.expire_ts);
    *entry = RidingRecord {
        expire_ts: base + i64::from(hours.max(1)) * 3600,
        dye_colors: entry.dye_colors.clone(),
    };
}

/// A consumed pet (`PetCall*`) or mount (`ridecall*`) item: add the pet or extend the mount.
pub fn apply_pet_or_mount_item(state: &ServerState, ch: &mut CharacterRecord, code: &str) {
    if code.is_empty() {
        return;
    }
    if code.starts_with("PetCall") {
        let uid = ch.pets.iter().map(|p| p.uid).max().unwrap_or(0) + 1;
        let used: std::collections::HashSet<i16> = ch.pets.iter().map(|p| p.slot).collect();
        let slot = (0..).find(|s| !used.contains(s)).unwrap_or(0);
        ch.pets.push(new_pet(uid, code, slot));
        return;
    }
    if let Some((ride, hours)) = mount_item_info(state, code) {
        extend_riding(ch, &ride, hours);
        state.send_msg_to(
            ch.id,
            &RidingChangeListNot {
                ridings: ridings_map(ch),
            },
        );
    }
}

fn new_pet(uid: i64, code: &str, slot: i16) -> PetRecord {
    PetRecord {
        uid,
        pet_code: code.to_owned(),
        name: "Pet".to_owned(),
        level: 1,
        exp: 0,
        satiety: 100,
        active: false,
        slot,
        skills: Vec::new(),
        is_cash_food: false,
    }
}

/// `2348 TameingMonsterInsertReq` -> `2349`.
fn handle_taming_insert(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &TamingMonsterInsertAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let req = TameingMonsterInsertReq::from_bytes(body).unwrap_or_default();
    ch.tamed_monsters.push((req.monster_id, req.slot));
    save(state, &ch);
    sess.reply(
        &TamingMonsterInsertAck {
            result: 0,
            tamed: tamed_list(&ch),
        },
        corr,
    );
}

/// `2350 TameingMonsterDeleteReq` -> `2351`.
fn handle_taming_delete(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &TamingMonsterDeleteAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let req = TameingMonsterDeleteReq::from_bytes(body).unwrap_or_default();
    if let Some(pos) = ch
        .tamed_monsters
        .iter()
        .position(|&(m, s)| s == req.slot && (req.monster_id == 0 || m == req.monster_id))
    {
        ch.tamed_monsters.remove(pos);
    }
    save(state, &ch);
    sess.reply(
        &TamingMonsterDeleteAck {
            result: 0,
            tamed: tamed_list(&ch),
            monster_id: req.monster_id as u32,
        },
        corr,
    );
}

/// `2464 PetCreateReq` (hatch a carried `Pegg*`) -> `2465`.
fn handle_pet_create(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &PetCreateAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let req = PetCreateReq::from_bytes(body).unwrap_or_default();
    let egg = ch.items.iter().find(|i| i.uid == req.pet_uid).cloned();
    let Some(egg) = egg.filter(|e| {
        e.code.starts_with("Pegg")
            && e.count > 0
            && e.container != DEPOT_CONTAINER
            && e.container != EQUIPPED_CONTAINER
    }) else {
        sess.reply(
            &PetCreateAck {
                result: results::INVEN_ITEM_NOT_FOUND as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let update = take_one(state, &mut ch, egg.uid).unwrap_or_default();
    let existing: std::collections::HashSet<i64> = ch.pets.iter().map(|p| p.uid).collect();
    let mut uid = req.pet_uid;
    if uid == 0 || existing.contains(&uid) {
        uid = existing.iter().copied().max().unwrap_or(0) + 1;
    }
    let occupied: std::collections::HashSet<i16> = ch.pets.iter().map(|p| p.slot).collect();
    let slot = (-1..=ch.pets.len() as i16)
        .find(|s| !occupied.contains(s))
        .unwrap_or(0);
    let pet = new_pet(uid, DEFAULT_PET, slot);
    ch.pets.push(pet.clone());
    save(state, &ch);
    sess.reply(
        &PetCreateAck {
            result: 0,
            items: vec![update],
            item_id: jhash(&egg.code),
            pet: PetInfo {
                pet_uid: uid,
                pet_id: jhash(DEFAULT_PET),
                level: 1,
                exp: 0,
                satiety: pet.satiety as i16,
                name: pet.name.clone(),
                is_cash_food: false,
                slot,
                ..Default::default()
            },
        },
        corr,
    );
}

/// `2468 PetSummonReq` -> `2469`: summoning in a dungeon costs 1 energy and arms the drain.
fn handle_pet_summon(state: &ServerState, sess: &GameSession, corr: u64) {
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &PetSummonAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let idx = ch
        .pets
        .iter()
        .position(|p| p.slot == -1)
        .or_else(|| (!ch.pets.is_empty()).then_some(0));
    let mut satiety = idx.map_or(100, |i| ch.pets[i].satiety);
    if idx.is_some() && satiety <= 0 {
        sess.reply(
            &PetSummonAck {
                result: results::INVALID_STATE as _,
                ..Default::default()
            },
            corr,
        );
        return;
    }
    if let Some(i) = idx {
        if state.in_dungeon(ch.id) {
            satiety = (satiety - 1).max(0);
            let armed = (satiety > 0).then(now);
            state.with_run(ch.id, |r| r.pet_energy_last_tick = armed);
        }
        ch.pets[i].satiety = satiety;
        ch.summoned_pet = (satiety > 0).then(|| ch.pets[i].uid);
    } else {
        ch.summoned_pet = None;
    }
    save(state, &ch);
    sess.reply(
        &PetSummonAck {
            result: 0,
            satiety: satiety.max(0) as u16,
        },
        corr,
    );
}

/// `2480`/`2482`: eat one feed (normal clears `bCashFood`, special sets it); refused at Max.
fn feed_pet(
    state: &ServerState,
    sess: &GameSession,
    item_uid: i64,
    special: bool,
) -> Result<(Vec<Item>, i32), i32> {
    let mut ch = current(state, sess).ok_or(results::INVALID_STATE)?;
    let kind = if special { "special" } else { "normal" };
    if pet_for_feeding(&mut ch).is_none() {
        return Err(results::INVALID_STATE);
    }
    let feed = ch
        .items
        .iter()
        .find(|i| i.uid == item_uid)
        .and_then(|f| state.game_data.pets.feeds.get(&f.code))
        .filter(|f| f.kind == kind)
        .cloned()
        .ok_or(results::INVEN_ITEM_NOT_FOUND)?;
    let max = pet_max_energy(state);
    let pet = pet_for_feeding(&mut ch).expect("checked");
    let cur = pet.satiety.max(0);
    if cur >= max {
        return Err(results::INVALID_STATE);
    }
    pet.satiety = (cur + feed.energy).min(max);
    pet.is_cash_food = special;
    let satiety = pet.satiety;
    let update = take_one_feed(state, &mut ch, item_uid);
    save(state, &ch);
    Ok((update.into_iter().collect(), satiety))
}

/// `2484 PetEvolutionReq` -> `2485`: a random next form (`DemandPet` = current form), paying
/// `DemandAr` at `DemandLv`; the pet keeps its level and EXP and takes the form's skills.
fn handle_pet_evolution(state: &ServerState, sess: &GameSession, corr: u64) {
    let refuse = |result: i32| PetEvolutionAck {
        result: result as _,
        ..Default::default()
    };
    let Some(mut ch) = current(state, sess) else {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    };
    let forms = &state.game_data.pets.forms;
    let Some(pet) = pet_for_feeding(&mut ch) else {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    };
    let code = if pet.pet_code.is_empty() {
        DEFAULT_PET.to_owned()
    } else {
        pet.pet_code.clone()
    };
    let mut candidates: Vec<&String> = forms
        .iter()
        .filter(|(_, f)| f.demand_pet == code)
        .map(|(id, _)| id)
        .collect();
    candidates.sort();
    let Some(new_code) = candidates
        .choose(&mut rand::thread_rng())
        .map(|s| (*s).clone())
    else {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    };
    let form = &forms[&new_code];
    if pet.level < form.demand_lv {
        sess.reply(&refuse(results::LEVEL_NOT_MET), corr);
        return;
    }
    let skills: Vec<u16> = form.skills.iter().filter_map(|s| s.parse().ok()).collect();
    let old_uid = pet.uid;
    if ch.gold < form.demand_ar {
        sess.reply(&refuse(results::NOT_ENOUGH_AR), corr);
        return;
    }
    ch.gold -= form.demand_ar;
    let pet = pet_for_feeding(&mut ch).expect("checked");
    pet.pet_code = new_code.clone();
    pet.skills = skills.clone();
    save(state, &ch);
    sess.reply(
        &PetEvolutionAck {
            result: 0,
            old_pet_uid: old_uid,
            new_pet_id: jhash(&new_code),
            skills,
            cur_ar: ch.gold,
        },
        corr,
    );
}

/// `2492 PetCashFoodEquipReq` -> `2493`: select the auto-feed stack (and feed now when summoned).
fn handle_cash_food_equip(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let uid = PetCashFoodEquipReq::from_bytes(body).map_or(0, |r| r.cash_food_item_uid);
    let ch = current(state, sess);
    let special = ch.as_ref().is_some_and(|c| {
        c.items
            .iter()
            .find(|i| i.uid == uid)
            .and_then(|f| state.game_data.pets.feeds.get(&f.code))
            .is_some_and(|f| f.kind == "special")
    });
    let (Some(mut ch), true) = (ch, special) else {
        sess.reply(
            &PetCashFoodEquipAck {
                result: results::INVEN_ITEM_NOT_FOUND as _,
                cash_food_item_uid: uid,
            },
            corr,
        );
        return;
    };
    ch.pet_cash_food_uid = Some(uid);
    save(state, &ch);
    sess.reply(
        &PetCashFoodEquipAck {
            result: 0,
            cash_food_item_uid: uid,
        },
        corr,
    );
    let summoned = pet_for_feeding(&mut ch)
        .map(|p| p.uid)
        .filter(|&p| ch.summoned_pet == Some(p));
    if let Some(pet_uid) = summoned
        && auto_feed_pet(state, &mut ch, pet_uid)
    {
        save(state, &ch);
    }
}

/// Re-send the auto-feed selection after a town load (`5124`): no login packet carries it.
pub fn restore_cash_food(state: &ServerState, sess: &GameSession) {
    if let Some(mut ch) = current(state, sess)
        && let Some(uid) = auto_feed_item(state, &mut ch)
    {
        sess.send(&PetCashFoodEquipAck {
            result: 0,
            cash_food_item_uid: uid,
        });
    }
}

/// `2498 PetExtendDepotReq` -> `2499`: 30 more days for a pet depot slot.
fn handle_extend_depot(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = PetExtendDepotReq::from_bytes(body).unwrap_or_default();
    let mut items = Vec::new();
    if let Some(mut ch) = current(state, sess) {
        let slot = req.depot_slot_index.max(0) as usize;
        if ch.pet_depot_extend.len() <= slot {
            ch.pet_depot_extend.resize(slot + 1, 0);
        }
        let now = now_secs();
        let previous = ch
            .pet_depot_extend_expires
            .get(&(slot as u8))
            .copied()
            .unwrap_or(now + ch.pet_depot_extend[slot]);
        let deadline = now.max(previous) + PET_DEPOT_EXTEND_SECS;
        ch.pet_depot_extend_expires.insert(slot as u8, deadline);
        ch.pet_depot_extend[slot] = deadline - now;
        items.extend(take_one(state, &mut ch, req.item_uid));
        save(state, &ch);
    }
    sess.reply(
        &PetExtendDepotAck {
            result: 0,
            depot_slot_index: req.depot_slot_index,
            extend_time: PET_DEPOT_EXTEND_SECS,
            items,
        },
        corr,
    );
}

/// `2500 PetSwitchStorageReq` -> `2501`: swap the pets in two storage slots.
fn handle_switch_storage(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = PetSwitchStorageReq::from_bytes(body).unwrap_or_default();
    let (src, dst) = (req.move_slot_index, req.target_slot_index);
    if let Some(mut ch) = current(state, sess)
        && src.min(dst) >= 0
        && src != dst
    {
        let mut changed = false;
        for pet in &mut ch.pets {
            if pet.slot == src {
                pet.slot = dst;
                changed = true;
            } else if pet.slot == dst {
                pet.slot = src;
                changed = true;
            }
        }
        if changed {
            save(state, &ch);
        }
    }
    sess.reply(
        &PetSwitchStorageAck {
            result: 0,
            move_slot_index: src,
            target_slot_index: dst,
        },
        corr,
    );
}

/// `2437 RidingRideObjectReq` -> `2438`: mount, or dismount when riding the same object.
fn handle_ride_object(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &RidingRideObjectAck {
                result: results::NO_EXIST_CHAR as _,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let id = RidingRideObjectReq::from_bytes(body).map_or(0, |r| r.ride_object_id);
    let new_state = if ch.mounted_ride_id == id { 0 } else { id };
    ch.mounted_ride_id = new_state;
    save(state, &ch);
    sess.reply(
        &RidingRideObjectAck {
            result: 0,
            ride_object_id: new_state,
        },
        corr,
    );
}

/// `2646 RidingExpireUpdateReq` -> `2647`: a mount item extends its mount.
fn handle_riding_expire_update(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = RidingExpireUpdateReq::from_bytes(body).unwrap_or_default();
    let mut ch = current(state, sess);
    let mut items = Vec::new();
    if let Some(c) = ch.as_mut()
        && req.item_uid != 0
        && let Some(code) = c
            .items
            .iter()
            .find(|i| i.uid == req.item_uid)
            .map(|i| i.code.clone())
        && let Some((ride, hours)) = mount_item_info(state, &code)
    {
        extend_riding(c, &ride, hours);
        items.extend(take_one(state, c, req.item_uid));
        save(state, c);
    }
    sess.reply(
        &RidingExpireUpdateAck {
            result: 0,
            ridings: ch.as_ref().map(ridings_map).unwrap_or_default(),
            items,
        },
        corr,
    );
}

fn set_summoned(state: &ServerState, sess: &GameSession, uid: i64) {
    if uid != 0
        && let Some(mut ch) = current(state, sess)
    {
        ch.summoned_pet = Some(uid);
        save(state, &ch);
    }
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    match opcode {
        TameingMonsterInsertReq::OPCODE => handle_taming_insert(state, sess, corr, body),
        TameingMonsterDeleteReq::OPCODE => handle_taming_delete(state, sess, corr, body),
        PetCreateReq::OPCODE => handle_pet_create(state, sess, corr, body),
        PetDeleteReq::OPCODE => {
            let Some(mut ch) = current(state, sess) else {
                sess.reply(
                    &PetDeleteAck {
                        result: results::NO_EXIST_CHAR as _,
                        ..Default::default()
                    },
                    corr,
                );
                return true;
            };
            let uid = PetDeleteReq::from_bytes(body).map_or(0, |r| r.pet_uid);
            ch.pets.retain(|p| p.uid != uid);
            if ch.summoned_pet == Some(uid) {
                ch.summoned_pet = None;
            }
            save(state, &ch);
            sess.reply(
                &PetDeleteAck {
                    result: 0,
                    pet_uid: uid,
                },
                corr,
            );
        }
        PetSummonReq::OPCODE => handle_pet_summon(state, sess, corr),
        PetReleaseSummonReq::OPCODE => {
            if let Some(mut ch) = current(state, sess) {
                state.with_run(ch.id, |r| r.pet_energy_last_tick = None);
                ch.summoned_pet = None;
                save(state, &ch);
            }
            sess.reply(&PetReleaseSummonAck { result: 0 }, corr);
        }
        PetSaveReq::OPCODE => {
            let slot_index = PetSaveReq::from_bytes(body).map_or(0, |r| r.slot_index);
            sess.reply(
                &PetSaveAck {
                    result: 0,
                    slot_index,
                },
                corr,
            );
        }
        PetLoadReq::OPCODE => {
            let uid = PetLoadReq::from_bytes(body).map_or(0, |r| r.pet_uid);
            set_summoned(state, sess, uid);
            sess.reply(
                &PetLoadAck {
                    result: 0,
                    pet_uid: uid,
                },
                corr,
            );
        }
        PetReplaceReq::OPCODE => {
            let uid = PetReplaceReq::from_bytes(body).map_or(0, |r| r.pet_uid);
            set_summoned(state, sess, uid);
            sess.reply(
                &PetReplaceAck {
                    result: 0,
                    pet_uid: uid,
                },
                corr,
            );
        }
        PetEatNormalReq::OPCODE => {
            let uid = PetEatNormalReq::from_bytes(body).map_or(0, |r| r.item_uid);
            let ack = match feed_pet(state, sess, uid, false) {
                Ok((items, satiety)) => PetEatNormalAck {
                    result: 0,
                    items,
                    satiety: satiety as u16,
                    cash_food: false,
                },
                Err(code) => PetEatNormalAck {
                    result: code as _,
                    ..Default::default()
                },
            };
            sess.reply(&ack, corr);
        }
        PetEatCashReq::OPCODE => {
            let uid = PetEatCashReq::from_bytes(body).map_or(0, |r| r.item_uid);
            let ack = match feed_pet(state, sess, uid, true) {
                Ok((items, satiety)) => PetEatCashAck {
                    result: 0,
                    items,
                    satiety: satiety as i16,
                    is_cash_food: true,
                },
                Err(code) => PetEatCashAck {
                    result: code as _,
                    ..Default::default()
                },
            };
            sess.reply(&ack, corr);
        }
        PetEvolutionReq::OPCODE => handle_pet_evolution(state, sess, corr),
        PetCashFoodEquipReq::OPCODE => handle_cash_food_equip(state, sess, corr, body),
        PetCashFoodUnequipReq::OPCODE => {
            if let Some(mut ch) = current(state, sess) {
                ch.pet_cash_food_uid = None;
                save(state, &ch);
            }
            sess.reply(&PetCashFoodUnequipAck { result: 0 }, corr);
        }
        PetExtendDepotReq::OPCODE => handle_extend_depot(state, sess, corr, body),
        PetSwitchStorageReq::OPCODE => handle_switch_storage(state, sess, corr, body),
        PetNickChangeReq::OPCODE => {
            let req = PetNickChangeReq::from_bytes(body).unwrap_or_default();
            if let Some(mut ch) = current(state, sess) {
                if let Some(p) = ch.pets.iter_mut().find(|p| p.uid == req.pet_uid) {
                    p.name = req.new_name.clone();
                }
                save(state, &ch);
            }
            sess.reply(
                &PetNickChangeAck {
                    result: 0,
                    pet_uid: req.pet_uid,
                    new_name: req.new_name,
                    ..Default::default()
                },
                corr,
            );
        }
        RidingGetListReq::OPCODE => {
            let ridings = current(state, sess)
                .map(|c| ridings_map(&c))
                .unwrap_or_default();
            sess.reply(&RidingGetListAck { result: 0, ridings }, corr);
        }
        RidingRideObjectReq::OPCODE => handle_ride_object(state, sess, corr, body),
        RidingExpireUpdateReq::OPCODE => handle_riding_expire_update(state, sess, corr, body),
        _ => return cards::route(state, sess, opcode, corr, body),
    }
    true
}

/// `DragItemAck` with item updates (used by card insertion).
pub fn send_item_updates(sess: &GameSession, items: Vec<Item>) {
    sess.send(&DragItemAck { result: 0, items });
}
