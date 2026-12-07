// SPDX-License-Identifier: AGPL-3.0-only
//! Extended inventory, bag, depot, crafting, Avatar Zam, and consumable handlers.

use std::sync::Arc;

use darkblood_database::CharacterRecord;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::inventory::{
    AvatarChangerAck, AvatarChangerReq, AvatarMergeAck, AvatarMergeReq, AvatarZamEraseAck,
    AvatarZamEraseReq, AvatarZamInsertAck, AvatarZamInsertReq, AvatarZamMergeAck,
    AvatarZamMergeReq, AvatarZamSeparateAck, AvatarZamSeparateReq, ChangeBagPropertyAck,
    ChangeBagPropertyReq, DepotSlotExtendAck, DepotSlotExtendReq, DurabilityRepairAck,
    DurabilityRepairByItemReq, FixItemUpgradeAck, FixItemUpgradeReq, ItemClassSmeltingAck,
    ItemClassSmeltingReq, ItemDecomposeAck, ItemDecomposeReq, ItemSpiritChangeAck,
    ItemSpiritChangeReq, MagicEnchantExpendSlotAck, MagicEnchantExpendSlotReq, MarkOptionChangeAck,
    MarkOptionChangeReq, RandomItemUpgradeAck, RandomItemUpgradeReq, RandomOptionChangeAck,
    RandomOptionChangeReq, RareAvatarChangeLookAck, RareAvatarChangeLookReq, SealItemAck,
    SealItemReq, SwitchBagAck, SwitchBagReq, UseItemLeaguePointAddAck, UseItemLeaguePointAddReq,
    UseSelectedSkillChangeItemAck, UseSelectedSkillChangeItemReq,
};
use darkblood_protocol::messages::social::{AlarmUpdateAck, AlarmUpdateReq};
use darkblood_protocol::messages::system::{
    CharVerifyStatAck, UseArenaSpItemAck, UseArenaSpItemReq,
};
use darkblood_protocol::types::{Item, UPDATE_OWNER};

use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_DEPOT_SHARE_EXPIRE_REQ: u32 = 2242;

fn consume_one(ch: &mut CharacterRecord, item_uid: i64) -> Option<Item> {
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

pub fn handle_switch_bag(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, SwitchBagReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        for bag in &mut ch.bags {
            if bag.slot == req.from_index {
                bag.slot = req.to_index;
            } else if bag.slot == req.to_index {
                bag.slot = req.from_index;
            }
        }
        let _ = state.db.save_character(&ch);
    }
    let ack = SwitchBagAck {
        result: 0,
        from_index: req.from_index,
        to_index: req.to_index,
    };
    sess.handle
        .send_event(SwitchBagAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2592 BagChangeSellEnableReq` -> `2593 BagChangeSellEnableAck` (Allow for Bundle Sale toggle).
pub fn handle_bag_change_sell_enable(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::jser::REQUEST_HEADER_BYTES;
    use darkblood_protocol::messages::inventory::{BagChangeSellEnableAck, BagChangeSellEnableReq};

    let stripped = body.strip_prefix(&REQUEST_HEADER_BYTES).unwrap_or(body);
    let Ok(req) = BagChangeSellEnableReq::from_bytes(stripped) else {
        let ack = BagChangeSellEnableAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(BagChangeSellEnableAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let Some(char_id) = sess.char_id else {
        let ack = BagChangeSellEnableAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(BagChangeSellEnableAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        let ack = BagChangeSellEnableAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(BagChangeSellEnableAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    let Some(bag) = ch.bags.iter_mut().find(|b| b.bag_id == req.bag_id) else {
        let ack = BagChangeSellEnableAck {
            result: 51, // INVEN_ITEM_NOT_FOUND
            bag_uid: req.bag_id,
            enabled: req.enabled,
        };
        sess.handle
            .send_event(BagChangeSellEnableAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };
    bag.sell_enabled = req.enabled;
    let _ = state.db.save_character(&ch);

    let ack = BagChangeSellEnableAck {
        result: 0,
        bag_uid: req.bag_id,
        enabled: req.enabled,
    };
    sess.handle
        .send_event(BagChangeSellEnableAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_change_bag_property(sess: &mut GameSession, corr: u64, body: &[u8]) {
    let req = ChangeBagPropertyReq::from_bytes(body).unwrap_or_default();
    let ack = ChangeBagPropertyAck {
        result: 0,
        bag_uid: req.bag_uid,
        property: req.property,
    };
    sess.handle
        .send_event(ChangeBagPropertyAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_seal_item(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, SealItemReq::from_bytes(body)) else {
        return;
    };
    let mut items = Vec::new();
    if let Ok(Some(ch)) = state.db.get_character(char_id)
        && let Some(it) = ch.items.iter().find(|i| i.uid == req.item_uid)
    {
        items.push(it.to_wire(UPDATE_OWNER));
    }
    let ack = SealItemAck { result: 0, items };
    sess.handle
        .send_event(SealItemAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_use_selected_skill_change_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (
        sess.char_id,
        UseSelectedSkillChangeItemReq::from_bytes(body),
    ) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.item_uid) {
        items.push(c);
    }
    if req.skill_level == 0 {
        ch.skills.remove(&req.skill_index);
    } else {
        ch.skills
            .insert(req.skill_index, u16::from(req.skill_level));
    }
    let _ = state.db.save_character(&ch);
    let total_ap = state.game_data.character.total_ap(ch.level);
    let ack = UseSelectedSkillChangeItemAck {
        result: 0,
        margin_ap: (total_ap - ch.sp_spent).max(0),
        learned_skills: crate::handlers::build_learned_skills(&ch),
        items,
        quickslots: crate::handlers::build_quickslots(&ch),
    };
    sess.handle
        .send_event(UseSelectedSkillChangeItemAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_item_decompose(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, ItemDecomposeReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(removed) = consume_one(&mut ch, req.item_uid) {
        items.push(removed);
        let _ = state.db.save_character(&ch);
    }
    let ack = ItemDecomposeAck { result: 0, items };
    sess.handle
        .send_event(ItemDecomposeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_use_item_league_point_add(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, UseItemLeaguePointAddReq::from_bytes(body))
    else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.item_uid) {
        items.push(c);
    }
    ch.league_arena.league_points = ch.league_arena.league_points.saturating_add(100);
    let lp = ch.league_arena.league_points;
    let _ = state.db.save_character(&ch);
    let ack = UseItemLeaguePointAddAck {
        result: 0,
        items,
        league_point: lp,
    };
    sess.handle
        .send_event(UseItemLeaguePointAddAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_use_arena_sp_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, UseArenaSpItemReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut consumed_items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.item_uid) {
        consumed_items.push(c);
        let _ = state.db.save_character(&ch);
    }
    let ack = UseArenaSpItemAck {
        result: 0,
        consumed_items,
        arena_sp: 1,
    };
    sess.handle
        .send_event(UseArenaSpItemAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_durability_repair_by_item(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DurabilityRepairByItemReq::from_bytes(body))
    else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut repaired_items = std::collections::BTreeMap::new();
    let _ = consume_one(&mut ch, req.repair_item_uid);
    for &uid in req.repair_items.keys() {
        if let Some(it) = ch.items.iter_mut().find(|i| i.uid == uid) {
            it.durability = state.game_data.items.max_durability(&it.code);
            repaired_items.insert(uid, it.durability);
        }
    }
    let _ = state.db.save_character(&ch);
    let ack = DurabilityRepairAck {
        result: 0,
        repaired_items,
        remain_gold: ch.gold,
    };
    sess.handle
        .send_event(DurabilityRepairAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_magic_enchant_expend_slot(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, MagicEnchantExpendSlotReq::from_bytes(body))
    else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.stone_uid) {
        items.push(c);
    }
    if let Some(it) = ch.items.iter().find(|i| i.uid == req.item_uid) {
        items.push(it.to_wire(UPDATE_OWNER));
    }
    let _ = state.db.save_character(&ch);
    let ack = MagicEnchantExpendSlotAck { result: 0, items };
    sess.handle
        .send_event(MagicEnchantExpendSlotAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_random_item_upgrade(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, RandomItemUpgradeReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.stone_uid) {
        items.push(c);
    }
    if let Some(it) = ch.items.iter_mut().find(|i| i.uid == req.item_uid) {
        it.upgrade = if it.upgrade == 0xffff {
            1
        } else {
            it.upgrade.saturating_add(1).min(15)
        };
        items.push(it.to_wire(UPDATE_OWNER));
    }
    let _ = state.db.save_character(&ch);
    let ack = RandomItemUpgradeAck { result: 0, items };
    sess.handle
        .send_event(RandomItemUpgradeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_fix_item_upgrade(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, FixItemUpgradeReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.stone_uid) {
        items.push(c);
    }
    if let Some(it) = ch.items.iter_mut().find(|i| i.uid == req.item_uid) {
        it.upgrade = if it.upgrade == 0xffff {
            1
        } else {
            it.upgrade.saturating_add(1).min(15)
        };
        items.push(it.to_wire(UPDATE_OWNER));
    }
    let _ = state.db.save_character(&ch);
    let ack = FixItemUpgradeAck { result: 0, items };
    sess.handle
        .send_event(FixItemUpgradeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_item_spirit_change(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, ItemSpiritChangeReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.spirit_item_uid) {
        items.push(c);
    }
    if let Some(it) = ch.items.iter().find(|i| i.uid == req.item_uid) {
        items.push(it.to_wire(UPDATE_OWNER));
    }
    let _ = state.db.save_character(&ch);
    let ack = ItemSpiritChangeAck {
        result: 0,
        spirit_uid: req.item_uid,
        items,
    };
    sess.handle
        .send_event(ItemSpiritChangeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_avatar_zam_insert(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, AvatarZamInsertReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let zam_hash = ch
        .items
        .iter()
        .find(|i| i.uid == req.zam_item_uid)
        .map(|i| jhash(&i.code))
        .unwrap_or(0);
    let mut updated = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.zam_item_uid) {
        updated.push(c);
    }
    if let Some(av) = ch.items.iter_mut().find(|i| i.uid == req.avatar_item_uid) {
        if zam_hash != 0 {
            av.rand_attrs.push(zam_hash);
        }
        updated.push(av.to_wire(UPDATE_OWNER));
    }
    let _ = state.db.save_character(&ch);
    let ack = AvatarZamInsertAck {
        result: 0,
        updated_items: updated,
    };
    sess.handle
        .send_event(AvatarZamInsertAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_avatar_zam_erase(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, AvatarZamEraseReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut updated = Vec::new();
    if let Some(av) = ch.items.iter_mut().find(|i| i.uid == req.avatar_item_uid) {
        if let Some(pos) = av.rand_attrs.iter().position(|&z| z == req.zam_item_id) {
            av.rand_attrs.remove(pos);
        }
        updated.push(av.to_wire(UPDATE_OWNER));
    }
    let _ = state.db.save_character(&ch);
    let ack = AvatarZamEraseAck {
        result: 0,
        updated_items: updated,
    };
    sess.handle
        .send_event(AvatarZamEraseAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_avatar_zam_separate(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, AvatarZamSeparateReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(av) = ch.items.iter_mut().find(|i| i.uid == req.target_item_uid) {
        if let Some(pos) = av.rand_attrs.iter().position(|&z| z == req.zam_id) {
            av.rand_attrs.remove(pos);
        }
        items.push(av.to_wire(UPDATE_OWNER));
    }
    let _ = state.db.save_character(&ch);
    let ack = AvatarZamSeparateAck { result: 0, items };
    sess.handle
        .send_event(AvatarZamSeparateAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_avatar_zam_merge(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, AvatarZamMergeReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let result_zam_id = ch
        .items
        .iter()
        .find(|i| i.uid == req.zam1_uid)
        .map(|i| jhash(&i.code))
        .unwrap_or(0);
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.zam2_uid) {
        items.push(c);
    }
    if let Some(c) = consume_one(&mut ch, req.catalyst_uid) {
        items.push(c);
    }
    let _ = state.db.save_character(&ch);
    let ack = AvatarZamMergeAck {
        result: 0,
        items,
        result_zam_id,
    };
    sess.handle
        .send_event(AvatarZamMergeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_avatar_merge(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, AvatarMergeReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.merge_item_uid) {
        items.push(c);
    }
    if let Some(c) = consume_one(&mut ch, req.avatar2_uid) {
        items.push(c);
    }
    let _ = state.db.save_character(&ch);
    let ack = AvatarMergeAck {
        result: 0,
        items,
        result_avatar_uid: req.avatar1_uid,
        zam_uids: Vec::new(),
    };
    sess.handle
        .send_event(AvatarMergeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_avatar_changer(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, AvatarChangerReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let result_item_id = ch
        .items
        .iter()
        .find(|i| i.uid == req.target_avatar_uid)
        .map(|i| jhash(&i.code))
        .unwrap_or(0);
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.changer_item_uid) {
        items.push(c);
    }
    let _ = state.db.save_character(&ch);
    let ack = AvatarChangerAck {
        result: 0,
        items,
        target_item_uid: req.target_avatar_uid,
        result_item_id,
    };
    sess.handle
        .send_event(AvatarChangerAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_random_option_change(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, RandomOptionChangeReq::from_bytes(body)) else {
        return;
    };
    let Some(ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let items = ch
        .items
        .iter()
        .find(|i| i.uid == req.item_uid)
        .map(|i| vec![i.to_wire(UPDATE_OWNER)])
        .unwrap_or_default();
    let ack = RandomOptionChangeAck {
        result: 0,
        target_item_uid: req.item_uid,
        items,
        current_gold: ch.gold,
    };
    sess.handle
        .send_event(RandomOptionChangeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_rare_avatar_change_look(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, RareAvatarChangeLookReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.look_item_uid) {
        items.push(c);
    }
    let _ = state.db.save_character(&ch);
    let ack = RareAvatarChangeLookAck {
        result: 0,
        target_item_uid: req.target_avatar_uid,
        items,
    };
    sess.handle
        .send_event(RareAvatarChangeLookAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_item_class_smelting(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, ItemClassSmeltingReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.use_item_uid) {
        items.push(c);
    }
    let _ = state.db.save_character(&ch);
    let ack = ItemClassSmeltingAck {
        result: 0,
        items,
        current_gold: ch.gold,
    };
    sess.handle
        .send_event(ItemClassSmeltingAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_mark_option_change(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, MarkOptionChangeReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.catalyst_item_uid) {
        items.push(c);
    }
    let _ = state.db.save_character(&ch);
    let ack = MarkOptionChangeAck {
        result: 0,
        target_item_uid: req.target_item_uid,
        items,
        current_gold: ch.gold,
    };
    sess.handle
        .send_event(MarkOptionChangeAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_depot_slot_extend(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, DepotSlotExtendReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let mut items = Vec::new();
    if let Some(c) = consume_one(&mut ch, req.item_uid) {
        items.push(c);
        let _ = state.db.save_character(&ch);
    }
    let ack = DepotSlotExtendAck {
        result: 0,
        slot_index: req.slot_index,
        expire_time: 86_400 * 30,
        items,
    };
    sess.handle
        .send_event(DepotSlotExtendAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_alarm_update(sess: &mut GameSession, corr: u64, body: &[u8]) {
    let req = AlarmUpdateReq::from_bytes(body).unwrap_or_default();
    let ack = AlarmUpdateAck {
        result: 0,
        alarm_type: req.alarm_type,
        values: req.values,
    };
    sess.handle
        .send_event(AlarmUpdateAck::OPCODE, &ack.to_bytes(), corr);
}

pub fn handle_char_verify_stat(sess: &mut GameSession, corr: u64) {
    let ack = CharVerifyStatAck { result: 0 };
    sess.handle
        .send_event(CharVerifyStatAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2143 DurabilityChangeReq` -> `2144 DurabilityChangeAck`: update worn item durabilities.
pub fn handle_durability_change(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    use darkblood_protocol::messages::inventory::{DurabilityChangeAck, DurabilityChangeReq};
    let req = DurabilityChangeReq::from_bytes(body).unwrap_or_default();
    let mut broken_uids = Vec::new();
    if let Some(char_id) = sess.char_id
        && !req.durabilities.is_empty()
        && let Ok(Some(mut ch)) = state.db.get_character(char_id)
    {
        let mut changed = false;
        for (&item_uid, &new_dur) in &req.durabilities {
            if let Some(it) = ch.items.iter_mut().find(|i| i.uid == item_uid) {
                let max_dur = state.game_data.items.max_durability(&it.code);
                let clamped = new_dur.max(0.0).min(max_dur.max(0.0));
                it.durability = clamped;
                changed = true;
                if clamped <= 0.0 {
                    broken_uids.push(item_uid);
                }
            }
        }
        if changed {
            let _ = state.db.save_character(&ch);
        }
    }
    let ack = DurabilityChangeAck {
        result: 0,
        changed_item_uids: broken_uids,
    };
    sess.handle
        .send_event(DurabilityChangeAck::OPCODE, &ack.to_bytes(), corr);
}
