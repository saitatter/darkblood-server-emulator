// SPDX-License-Identifier: AGPL-3.0-only
//! Item sockets: costume gems (Avatar Zam, `2362`/`2364`) and equipment magic enchants
//! (`2254`/`2256`/`2258`).
//!
//! Both use the item's `MagicSlotNum` (wire `+0x20`): a costume's gem sockets or an equipment
//! piece's enchant slots. Inserted gems travel as item hashes in `AvatarZamID` (`+0x53`), enchant
//! options as `(enchant id hash, value)` in `MagicEnchantOpt` (`+0x22`).

use darkblood_database::{CharacterRecord, MAX_MAGIC_SLOTS};
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::inventory::{
    AvatarZamEraseAck, AvatarZamEraseReq, AvatarZamInsertAck, AvatarZamInsertReq,
    MagicEnchantEnchantAck, MagicEnchantEnchantReq, MagicEnchantEraseOptionAck,
    MagicEnchantEraseOptionReq, MagicEnchantExpendSlotAck, MagicEnchantExpendSlotReq,
};
use darkblood_protocol::results;
use darkblood_protocol::types::{Item, UPDATE_OWNER};
use rand::Rng;

use super::consumables::take_from_stack;
use crate::game::inventory::avatar_slot;
use crate::state::ServerState;
use crate::transport::GameSession;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

/// Costume part code (`bod`, `hel`, ...) of a costume item, as gem part lists name it.
fn costume_part(code: &str) -> Option<&str> {
    avatar_slot(code)?;
    code.get(1..4)
}

/// Equipment part flag of a magic stone's enchant record for an equipment item.
fn equipment_part(code: &str) -> Option<&'static str> {
    Some(match code.get(..4)? {
        "Ashi" | "Abok" => "SubWeapon",
        "Abod" => "Body_A",
        "Abel" => "Body_B",
        "Asho" => "Boots",
        "Aglo" => "Glove",
        "Ahel" => "Helmet",
        "Ader" => "Shoulder",
        "Aclo" => "Cloak",
        "Anec" => "Necklace",
        "Aear" => "Earring",
        "Arin" => "Ring",
        p if p.starts_with('W') => "Weapon",
        _ => return None,
    })
}

fn wire(state: &ServerState, ch: &CharacterRecord, uid: i64) -> Option<Item> {
    ch.items
        .iter()
        .find(|i| i.uid == uid)
        .map(|i| i.to_wire(&state.game_data, UPDATE_OWNER))
}

/// `2362 AvatarZamInsertReq` -> `2363`: insert a gem into a free socket of a costume.
fn zam_insert(
    state: &ServerState,
    ch: &mut CharacterRecord,
    req: &AvatarZamInsertReq,
) -> Result<Vec<Item>, i32> {
    let gd = &state.game_data;
    let gem_code = ch
        .items
        .iter()
        .find(|i| i.uid == req.zam_item_uid)
        .map(|i| i.code.clone())
        .ok_or(results::INVEN_ITEM_NOT_FOUND)?;
    let gem = gd
        .items
        .zam_gems
        .get(&gem_code)
        .ok_or(results::INVALID_STATE)?;
    let costume = ch
        .items
        .iter()
        .find(|i| i.uid == req.avatar_item_uid)
        .ok_or(results::INVEN_ITEM_NOT_FOUND)?;
    let part = costume_part(&costume.code).ok_or(results::INVALID_STATE)?;
    if !gem.parts.iter().any(|p| p == part)
        || costume.zams.len() >= usize::from(costume.magic_slot_count(gd))
    {
        return Err(results::INVALID_STATE);
    }
    let mut items: Vec<Item> = take_from_stack(state, ch, req.zam_item_uid, 1)
        .into_iter()
        .collect();
    let costume = ch
        .items
        .iter_mut()
        .find(|i| i.uid == req.avatar_item_uid)
        .expect("costume checked above");
    costume.zams.push(jhash(&gem_code));
    items.extend(wire(state, ch, req.avatar_item_uid));
    Ok(items)
}

/// `2364 AvatarZamEraseReq` -> `2365`: remove (destroy) an inserted gem.
fn zam_erase(
    state: &ServerState,
    ch: &mut CharacterRecord,
    req: &AvatarZamEraseReq,
) -> Result<Vec<Item>, i32> {
    let costume = ch
        .items
        .iter_mut()
        .find(|i| i.uid == req.avatar_item_uid)
        .ok_or(results::INVEN_ITEM_NOT_FOUND)?;
    let pos = costume
        .zams
        .iter()
        .position(|&z| z == req.zam_item_id)
        .ok_or(results::INVALID_STATE)?;
    costume.zams.remove(pos);
    Ok(wire(state, ch, req.avatar_item_uid).into_iter().collect())
}

/// `2254 MagicEnchantEnchantReq` -> `2255`: a magic stone fills a free enchant slot with its
/// option (value rolled in the stone's range) for its insertion price. The stone is used up
/// even when the success roll fails.
fn enchant(
    state: &ServerState,
    ch: &mut CharacterRecord,
    req: &MagicEnchantEnchantReq,
) -> Result<Vec<Item>, i32> {
    let gd = &state.game_data;
    let stone_code = ch
        .items
        .iter()
        .find(|i| i.uid == req.catalyst_uid)
        .map(|i| i.code.clone())
        .ok_or(results::INVEN_ITEM_NOT_FOUND)?;
    let stone = gd
        .items
        .magic_stones
        .get(&stone_code)
        .ok_or(results::INVALID_STATE)?;
    let target = ch
        .items
        .iter()
        .find(|i| i.uid == req.item_uid)
        .ok_or(results::INVEN_ITEM_NOT_FOUND)?;
    let part = equipment_part(&target.code).ok_or(results::INVALID_STATE)?;
    let enchant_id = jhash(&stone.enchant_id);
    if !stone.parts.iter().any(|p| p == part)
        || target.enchants.len() >= usize::from(target.magic_slot_count(gd))
        || target.enchants.iter().any(|&(id, _)| id == enchant_id)
    {
        return Err(results::INVALID_STATE);
    }
    if ch.gold < stone.insert_price {
        return Err(results::NOT_ENOUGH_AR);
    }
    ch.gold -= stone.insert_price;
    let mut rng = rand::thread_rng();
    let success = rng.r#gen::<f32>() < stone.success_prob;
    let value = if stone.value_max > stone.value_min {
        rng.gen_range(stone.value_min..=stone.value_max)
    } else {
        stone.value_min
    };
    let mut items: Vec<Item> = take_from_stack(state, ch, req.catalyst_uid, 1)
        .into_iter()
        .collect();
    if success {
        let target = ch
            .items
            .iter_mut()
            .find(|i| i.uid == req.item_uid)
            .expect("target checked above");
        target.enchants.push((enchant_id, value));
    }
    items.extend(wire(state, ch, req.item_uid));
    Ok(items)
}

/// `2256 MagicEnchantEraseOptionReq` -> `2257`: remove one enchant option for its removal price.
fn erase_option(
    state: &ServerState,
    ch: &mut CharacterRecord,
    req: &MagicEnchantEraseOptionReq,
) -> Result<Vec<Item>, i32> {
    let id = req.enchant_id as u32;
    let price = state
        .game_data
        .items
        .magic_enchants
        .get(&id)
        .map_or(0, |&(_, p)| p);
    let target = ch
        .items
        .iter()
        .find(|i| i.uid == req.item_uid)
        .ok_or(results::INVEN_ITEM_NOT_FOUND)?;
    let pos = target
        .enchants
        .iter()
        .position(|&(e, _)| e == id)
        .ok_or(results::INVALID_STATE)?;
    if ch.gold < price {
        return Err(results::NOT_ENOUGH_AR);
    }
    ch.gold -= price;
    let target = ch
        .items
        .iter_mut()
        .find(|i| i.uid == req.item_uid)
        .expect("target checked above");
    target.enchants.remove(pos);
    Ok(wire(state, ch, req.item_uid).into_iter().collect())
}

/// `2258 MagicEnchantExpendSlotReq` -> `2259`: an expansion item opens one more enchant slot,
/// up to the client's limit of four.
fn expand_slot(
    state: &ServerState,
    ch: &mut CharacterRecord,
    req: &MagicEnchantExpendSlotReq,
) -> Result<Vec<Item>, i32> {
    let gd = &state.game_data;
    if !ch.items.iter().any(|i| i.uid == req.stone_uid) {
        return Err(results::INVEN_ITEM_NOT_FOUND);
    }
    let target = ch
        .items
        .iter()
        .find(|i| i.uid == req.item_uid)
        .ok_or(results::INVEN_ITEM_NOT_FOUND)?;
    let slots = target.magic_slot_count(gd);
    if equipment_part(&target.code).is_none() || slots >= MAX_MAGIC_SLOTS {
        return Err(results::INVALID_STATE);
    }
    let mut items: Vec<Item> = take_from_stack(state, ch, req.stone_uid, 1)
        .into_iter()
        .collect();
    let target = ch
        .items
        .iter_mut()
        .find(|i| i.uid == req.item_uid)
        .expect("target checked above");
    target.magic_slots = Some(slots + 1);
    items.extend(wire(state, ch, req.item_uid));
    Ok(items)
}

/// Run `op` on the session's character and save it on success.
fn apply<T>(
    state: &ServerState,
    sess: &GameSession,
    req: &T,
    op: fn(&ServerState, &mut CharacterRecord, &T) -> Result<Vec<Item>, i32>,
) -> (i32, Vec<Item>, i64) {
    let Some(mut ch) = current(state, sess) else {
        return (results::NO_EXIST_CHAR, Vec::new(), 0);
    };
    match op(state, &mut ch, req) {
        Ok(items) => {
            let _ = state.db.save_character(&ch);
            (0, items, ch.gold)
        }
        Err(code) => (code, Vec::new(), ch.gold),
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
        AvatarZamInsertReq::OPCODE => {
            let req = AvatarZamInsertReq::from_bytes(body).unwrap_or_default();
            let (result, updated_items, _) = apply(state, sess, &req, zam_insert);
            sess.reply(
                &AvatarZamInsertAck {
                    result,
                    updated_items,
                },
                corr,
            );
        }
        AvatarZamEraseReq::OPCODE => {
            let req = AvatarZamEraseReq::from_bytes(body).unwrap_or_default();
            let (result, updated_items, _) = apply(state, sess, &req, zam_erase);
            sess.reply(
                &AvatarZamEraseAck {
                    result,
                    updated_items,
                },
                corr,
            );
        }
        MagicEnchantEnchantReq::OPCODE => {
            let req = MagicEnchantEnchantReq::from_bytes(body).unwrap_or_default();
            let (result, items, gold) = apply(state, sess, &req, enchant);
            sess.reply(
                &MagicEnchantEnchantAck {
                    result,
                    items,
                    gold,
                },
                corr,
            );
        }
        MagicEnchantEraseOptionReq::OPCODE => {
            let req = MagicEnchantEraseOptionReq::from_bytes(body).unwrap_or_default();
            let (result, items, gold) = apply(state, sess, &req, erase_option);
            sess.reply(
                &MagicEnchantEraseOptionAck {
                    result,
                    items,
                    gold,
                },
                corr,
            );
        }
        MagicEnchantExpendSlotReq::OPCODE => {
            let req = MagicEnchantExpendSlotReq::from_bytes(body).unwrap_or_default();
            let (result, items, _) = apply(state, sess, &req, expand_slot);
            sess.reply(&MagicEnchantExpendSlotAck { result, items }, corr);
        }
        _ => return false,
    }
    true
}
