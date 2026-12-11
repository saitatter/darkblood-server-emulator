// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

pub(super) fn new_pet(uid: i64, code: &str, slot: i16) -> PetRecord {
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
pub(super) fn handle_taming_insert(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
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
pub(super) fn handle_taming_delete(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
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
pub(super) fn handle_pet_create(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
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
pub(super) fn handle_pet_summon(state: &ServerState, sess: &GameSession, corr: u64) {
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
