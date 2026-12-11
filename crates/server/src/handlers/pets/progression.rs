// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// `2484 PetEvolutionReq` -> `2485`: a random next form (`DemandPet` = current form), paying
/// `DemandAr` at `DemandLv`; the pet keeps its level and EXP and takes the form's skills.
pub(super) fn handle_pet_evolution(state: &ServerState, sess: &GameSession, corr: u64) {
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
