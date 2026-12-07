// SPDX-License-Identifier: AGPL-3.0-only
//! Pets, mounts, monster cards, and life skills.

use std::sync::Arc;

use darkblood_protocol::messages::pets::PetSummonAck;

use crate::state::ServerState;
use crate::transport::GameSession;

/// `PetSummonReq` -> `PetSummonAck`.
pub fn handle_pet_summon(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let satiety = state
        .db
        .get_character(char_id)
        .ok()
        .flatten()
        .and_then(|c| c.pets.first().map(|p| p.satiety.max(0) as u16))
        .unwrap_or(100);
    let ack = PetSummonAck { result: 0, satiety };
    sess.handle
        .send_event(PetSummonAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2510 PetNickChangeReq` -> persist pet name in DB, reply `2511 PetNickChangeAck`.
pub fn handle_pet_nick_change(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::pets::{PetNickChangeAck, PetNickChangeReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, PetNickChangeReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(pet) = ch.pets.iter_mut().find(|p| p.uid == req.pet_uid)
    {
        pet.name = req.new_name.clone();
        let _ = state.db.save_character(&ch);
    }
    let ack = PetNickChangeAck {
        result: 0,
        items_out: Vec::new(),
        pet_uid: req.pet_uid,
        new_name: req.new_name,
    };
    sess.handle
        .send_event(PetNickChangeAck::OPCODE, &ack.to_bytes(), corr);
}

fn consume_item(
    ch: &mut darkblood_database::CharacterRecord,
    item_uid: i64,
) -> Option<darkblood_protocol::types::Item> {
    use darkblood_protocol::types::UPDATE_OWNER;
    let pos = ch.items.iter().position(|i| i.uid == item_uid)?;
    if ch.items[pos].count > 1 {
        ch.items[pos].count -= 1;
        Some(ch.items[pos].to_wire(UPDATE_OWNER))
    } else {
        let mut removed = ch.items.remove(pos);
        removed.count = 0;
        Some(removed.to_wire(UPDATE_OWNER))
    }
}

pub fn handle_pet_create(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_database::PetRecord;
    use darkblood_protocol::hashing::jhash;
    use darkblood_protocol::messages::pets::{PetCreateAck, PetCreateReq, PetInfo};
    let (Some(char_id), Ok(req)) = (sess.char_id, PetCreateReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let code = ch
        .items
        .iter()
        .find(|i| i.uid == req.pet_uid)
        .map(|i| i.code.clone())
        .unwrap_or_else(|| "PET_01".to_owned());
    let mut items = Vec::new();
    if let Some(c) = consume_item(&mut ch, req.pet_uid) {
        items.push(c);
    }
    let pet_uid = state.alloc_uid();
    let rec = PetRecord {
        uid: pet_uid,
        pet_code: code.clone(),
        name: "Pet".to_owned(),
        level: 1,
        exp: 0,
        satiety: 100,
        active: true,
        slot: -1,
        skills: Vec::new(),
    };
    ch.pets.push(rec);
    let _ = state.db.save_character(&ch);
    let ack = PetCreateAck {
        result: 0,
        items,
        item_id: jhash(&code),
        pet: PetInfo {
            pet_uid,
            pet_id: jhash(&code),
            name: "Pet".to_owned(),
            level: 1,
            satiety: 100,
            ..Default::default()
        },
    };
    sess.handle
        .send_event(PetCreateAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_delete(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::pets::{PetDeleteAck, PetDeleteReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, PetDeleteReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        ch.pets.retain(|p| p.uid != req.pet_uid);
        let _ = state.db.save_character(&ch);
    }
    let ack = PetDeleteAck {
        result: 0,
        pet_uid: req.pet_uid,
    };
    sess.handle
        .send_event(PetDeleteAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_release_summon(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::pets::PetReleaseSummonAck;
    if let Some(char_id) = sess.char_id
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        for p in &mut ch.pets {
            p.active = false;
        }
        let _ = state.db.save_character(&ch);
    }
    let ack = PetReleaseSummonAck { result: 0 };
    sess.handle
        .send_event(PetReleaseSummonAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_eat_normal(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::pets::{PetEatNormalAck, PetEatNormalReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, PetEatNormalReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_item(&mut ch, req.item_uid) {
        items.push(c);
    }
    let mut satiety = 100u16;
    if let Some(p) = ch.pets.first_mut() {
        p.satiety = (p.satiety + 30).min(100);
        satiety = p.satiety as u16;
    }
    let _ = state.db.save_character(&ch);
    let ack = PetEatNormalAck {
        result: 0,
        items,
        satiety,
        cash_food: false,
    };
    sess.handle
        .send_event(PetEatNormalAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_eat_cash(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::pets::{PetEatCashAck, PetEatCashReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, PetEatCashReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_item(&mut ch, req.item_uid) {
        items.push(c);
    }
    if let Some(p) = ch.pets.first_mut() {
        p.satiety = 100;
    }
    let _ = state.db.save_character(&ch);
    let ack = PetEatCashAck {
        result: 0,
        items,
        satiety: 100,
        is_cash_food: true,
    };
    sess.handle
        .send_event(PetEatCashAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_cash_food_equip(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::pets::{PetCashFoodEquipAck, PetCashFoodEquipReq};
    let req = PetCashFoodEquipReq::from_bytes(body).unwrap_or_default();
    let ack = PetCashFoodEquipAck {
        result: 0,
        cash_food_item_uid: req.cash_food_item_uid,
    };
    sess.handle
        .send_event(PetCashFoodEquipAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_cash_food_unequip(sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::pets::PetCashFoodUnequipAck;
    let ack = PetCashFoodUnequipAck { result: 0 };
    sess.handle
        .send_event(PetCashFoodUnequipAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_save(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::pets::{PetSaveAck, PetSaveReq};
    let req = PetSaveReq::from_bytes(body).unwrap_or_default();
    let ack = PetSaveAck {
        result: 0,
        slot_index: req.slot_index,
    };
    sess.handle
        .send_event(PetSaveAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_load(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::pets::{PetLoadAck, PetLoadReq};
    let req = PetLoadReq::from_bytes(body).unwrap_or_default();
    let ack = PetLoadAck {
        result: 0,
        pet_uid: req.pet_uid,
    };
    sess.handle
        .send_event(PetLoadAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_replace(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::pets::{PetReplaceAck, PetReplaceReq};
    let req = PetReplaceReq::from_bytes(body).unwrap_or_default();
    let ack = PetReplaceAck {
        result: 0,
        pet_uid: req.pet_uid,
    };
    sess.handle
        .send_event(PetReplaceAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_evolution(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::pets::PetEvolutionAck;
    let gold = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
        .map(|c| c.gold)
        .unwrap_or(0);
    let ack = PetEvolutionAck {
        result: 0,
        old_pet_uid: 0,
        new_pet_id: 0,
        skills: Vec::new(),
        cur_ar: gold,
    };
    sess.handle
        .send_event(PetEvolutionAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_extend_depot(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::pets::{PetExtendDepotAck, PetExtendDepotReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, PetExtendDepotReq::from_bytes(body)) else {
        return;
    };
    let mut items = Vec::new();
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(c) = consume_item(&mut ch, req.item_uid)
    {
        items.push(c);
        let _ = state.db.save_character(&ch);
    }
    let ack = PetExtendDepotAck {
        result: 0,
        depot_slot_index: req.depot_slot_index,
        extend_time: 86_400 * 30,
        items,
    };
    sess.handle
        .send_event(PetExtendDepotAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_pet_switch_storage(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::pets::{PetSwitchStorageAck, PetSwitchStorageReq};
    let req = PetSwitchStorageReq::from_bytes(body).unwrap_or_default();
    let ack = PetSwitchStorageAck {
        result: 0,
        move_slot_index: req.move_slot_index,
        target_slot_index: req.target_slot_index,
    };
    sess.handle
        .send_event(PetSwitchStorageAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_riding_get_list(sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::pets::RidingGetListAck;
    let ack = RidingGetListAck {
        result: 0,
        ridings: std::collections::BTreeMap::new(),
    };
    sess.handle
        .send_event(RidingGetListAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_riding_ride_object(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::pets::{RidingRideObjectAck, RidingRideObjectReq};
    let req = RidingRideObjectReq::from_bytes(body).unwrap_or_default();
    let ack = RidingRideObjectAck {
        result: 0,
        ride_object_id: req.ride_object_id,
    };
    sess.handle
        .send_event(RidingRideObjectAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_riding_expire_update(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::pets::{RidingExpireUpdateAck, RidingExpireUpdateReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, RidingExpireUpdateReq::from_bytes(body)) else {
        return;
    };
    let mut items = Vec::new();
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(c) = consume_item(&mut ch, req.item_uid)
    {
        items.push(c);
        let _ = state.db.save_character(&ch);
    }
    let ack = RidingExpireUpdateAck {
        result: 0,
        ridings: std::collections::BTreeMap::new(),
        items,
    };
    sess.handle
        .send_event(RidingExpireUpdateAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_monster_card_insert(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::pets::{MonsterCardInsertAck, MonsterCardInsertReq};
    let (Some(char_id), Ok(req)) = (sess.char_id, MonsterCardInsertReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && consume_item(&mut ch, req.item_uid).is_some()
    {
        let _ = state.db.save_character(&ch);
    }
    let ack = MonsterCardInsertAck { result: 0 };
    sess.handle
        .send_event(MonsterCardInsertAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_monster_card_merge(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::pets::{MonsterCardMergeAck, MonsterCardMergeReq};
    let req = MonsterCardMergeReq::from_bytes(body).unwrap_or_default();
    let gold = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
        .map(|c| c.gold)
        .unwrap_or(0);
    let ack = MonsterCardMergeAck {
        result: 0,
        new_cards: Vec::new(),
        del_cards: req.card_uids,
        cur_ar: gold,
    };
    sess.handle
        .send_event(MonsterCardMergeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_monster_card_set_deck(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::pets::{
        MonsterCardSetCharDeckAck, MonsterCardSetCharDeckReq,
    };
    let req = MonsterCardSetCharDeckReq::from_bytes(body).unwrap_or_default();
    let ack = MonsterCardSetCharDeckAck {
        result: 0,
        deck_uids: req.deck_uids,
        updated_cards: Vec::new(),
    };
    sess.handle
        .send_event(MonsterCardSetCharDeckAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_monster_card_release_all(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::pets::{
        MonsterCardReleaseAllCharAck, MonsterCardReleaseAllCharReq,
    };
    let _ = MonsterCardReleaseAllCharReq::from_bytes(body);
    let ack = MonsterCardReleaseAllCharAck {
        result: 0,
        ..Default::default()
    };
    sess.handle
        .send_event(MonsterCardReleaseAllCharAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_monster_card_extend_slot(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
) {
    use darkblood_protocol::messages::pets::MonsterCardExtendSlotAck;
    let gold = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
        .map(|c| c.gold)
        .unwrap_or(0);
    let ack = MonsterCardExtendSlotAck {
        result: 0,
        max_inven_cnt: 80,
        cur_ar: gold,
    };
    sess.handle
        .send_event(MonsterCardExtendSlotAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_monster_card_lotto_reg(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    use darkblood_protocol::messages::pets::MonsterCardLottoRegAck;
    let gold = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
        .map(|c| c.gold)
        .unwrap_or(0);
    let ack = MonsterCardLottoRegAck {
        result: 0,
        cur_ar: gold,
        ..Default::default()
    };
    sess.handle
        .send_event(MonsterCardLottoRegAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_monster_card_lotto_reward(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::pets::{
        MonsterCardGetRewardLottoAck, MonsterCardGetRewardLottoReq,
    };
    let req = MonsterCardGetRewardLottoReq::from_bytes(body).unwrap_or_default();
    let ack = MonsterCardGetRewardLottoAck {
        result: 0,
        lotto_reg_uid: req.lotto_reg_uid,
        rank: 1,
        items: Vec::new(),
    };
    sess.handle
        .send_event(MonsterCardGetRewardLottoAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_monster_card_point_reward(sess: &mut GameSession, corr: u64, body: &[u8]) {
    use darkblood_protocol::messages::pets::{
        MonsterCardGetRewardPointArrivalAck, MonsterCardGetRewardPointArrivalReq,
    };
    let req = MonsterCardGetRewardPointArrivalReq::from_bytes(body).unwrap_or_default();
    let ack = MonsterCardGetRewardPointArrivalAck {
        result: 0,
        choice_point: req.choice_point,
        items: Vec::new(),
    };
    sess.handle.send_event(
        MonsterCardGetRewardPointArrivalAck::OPCODE,
        &ack.to_bytes(),
        corr,
    );
}

/// `2348 TameingMonsterInsertReq` -> `2349 TamingMonsterInsertAck`.
pub fn handle_taming_monster_insert(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::pets::{
        TamedMonster, TameingMonsterInsertReq, TamingMonsterInsertAck,
    };
    let (Some(char_id), Ok(req)) = (sess.char_id, TameingMonsterInsertReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        let ack = TamingMonsterInsertAck {
            result: 1,
            tamed: Vec::new(),
        };
        sess.handle
            .send_event(TamingMonsterInsertAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    ch.tamed_monsters
        .push((req.monster_id as u32, req.slot as u8));
    let _ = state.db.save_character(&ch);
    let tamed = ch
        .tamed_monsters
        .iter()
        .map(|&(monster_id, slot)| TamedMonster {
            monster_id: monster_id as i32,
            slot: i32::from(slot),
        })
        .collect();
    let ack = TamingMonsterInsertAck { result: 0, tamed };
    sess.handle
        .send_event(TamingMonsterInsertAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2350 TameingMonsterDeleteReq` -> `2351 TamingMonsterDeleteAck`.
pub fn handle_taming_monster_delete(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::pets::{
        TamedMonster, TameingMonsterDeleteReq, TamingMonsterDeleteAck,
    };
    let (Some(char_id), Ok(req)) = (sess.char_id, TameingMonsterDeleteReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        let ack = TamingMonsterDeleteAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(TamingMonsterDeleteAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let slot = req.slot as u8;
    let mid = req.monster_id as u32;
    if let Some(pos) = ch
        .tamed_monsters
        .iter()
        .position(|&(m, s)| s == slot && (mid == 0 || m == mid))
    {
        ch.tamed_monsters.remove(pos);
        let _ = state.db.save_character(&ch);
    }
    let tamed = ch
        .tamed_monsters
        .iter()
        .map(|&(monster_id, slot)| TamedMonster {
            monster_id: monster_id as i32,
            slot: i32::from(slot),
        })
        .collect();
    let ack = TamingMonsterDeleteAck {
        result: 0,
        tamed,
        monster_id: mid,
    };
    sess.handle
        .send_event(TamingMonsterDeleteAck::OPCODE, &ack.to_bytes(), corr);
}
