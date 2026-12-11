// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// `2480`/`2482`: eat one feed (normal clears `bCashFood`, special sets it); refused at Max.
pub(super) fn feed_pet(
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

/// `2492 PetCashFoodEquipReq` -> `2493`: select the auto-feed stack (and feed now when summoned).
pub(super) fn handle_cash_food_equip(
    state: &ServerState,
    sess: &GameSession,
    corr: u64,
    body: &[u8],
) {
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
