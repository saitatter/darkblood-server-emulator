// SPDX-License-Identifier: AGPL-3.0-only
//! Pets (taming, hatching, summoning, feeding, evolution, depot), mounts and monster cards.

pub mod cards;
pub mod rules;

pub use rules::*;

mod mounts;
pub use mounts::{apply_pet_or_mount_item, mount_item_info};
use mounts::{handle_ride_object, handle_riding_expire_update, set_summoned};
mod lifecycle;
use lifecycle::{
    handle_pet_create, handle_pet_summon, handle_taming_delete, handle_taming_insert, new_pet,
};
mod feeding;
pub use feeding::restore_cash_food;
use feeding::{feed_pet, handle_cash_food_equip};
mod progression;
use progression::handle_pet_evolution;
mod storage;
use storage::{handle_extend_depot, handle_switch_storage};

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
