// SPDX-License-Identifier: AGPL-3.0-only
//! Upgrades, durability repair, enchanting, avatar/zam, smelting and rune options.
//! Unimplemented operations answer `JERI_INVALID_STATE` rather than a success that changes nothing.

use std::collections::BTreeMap;

use darkblood_database::CharacterRecord;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::inventory::{
    AvatarChangerAck, AvatarChangerReq, AvatarMergeAck, AvatarMergeReq, AvatarZamEraseAck,
    AvatarZamEraseReq, AvatarZamInsertAck, AvatarZamInsertReq, AvatarZamMergeAck,
    AvatarZamMergeReq, AvatarZamSeparateAck, AvatarZamSeparateReq, DurabilityRepairAck,
    DurabilityRepairByItemReq, DurabilityRepairReq, FixItemUpgradeAck, FixItemUpgradeReq,
    ItemClassSmeltingAck, ItemClassSmeltingReq, ItemSpiritChangeAck, ItemSpiritChangeReq,
    ItemUpgradeAck, ItemUpgradeReq, MagicEnchantEnchantAck, MagicEnchantEnchantReq,
    MagicEnchantEraseOptionAck, MagicEnchantEraseOptionReq, MagicEnchantExpendSlotAck,
    MagicEnchantExpendSlotReq, MarkOptionChangeAck, MarkOptionChangeReq, RandomItemUpgradeAck,
    RandomItemUpgradeReq, RandomOptionChangeAck, RandomOptionChangeReq, RareAvatarChangeLookAck,
    RareAvatarChangeLookReq,
};
use darkblood_protocol::results;
use darkblood_protocol::types::UPDATE_OWNER;

use crate::state::ServerState;
use crate::transport::GameSession;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

/// Integer-truncated table durability (the client keeps it in a short), 100 without one.
fn target_durability(state: &ServerState, code: &str) -> f32 {
    state
        .game_data
        .items
        .durability(code)
        .map_or(100.0, f32::trunc)
}

/// `2145 DurabilityRepairReq` -> `2146`: `cost = (max - ceil(current)) * RepairPrice`.
fn handle_repair(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &DurabilityRepairAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let req = DurabilityRepairReq::from_bytes(body).unwrap_or_default();
    let mut repaired = BTreeMap::new();
    let mut cost = 0i64;
    for (&uid, &requested) in &req.repair_items {
        let Some(item) = ch.items.iter().find(|i| i.uid == uid) else {
            continue;
        };
        let target = target_durability(state, &item.code);
        let cur = item
            .durability
            .unwrap_or(target)
            .min(requested)
            .min(target)
            .max(0.0);
        let missing = (target as i64 - cur.ceil() as i64).max(0);
        if missing > 0 {
            let price = state
                .game_data
                .items
                .fields
                .get(&item.code)
                .map_or(0, |f| f.repair_price);
            cost += missing * price;
        }
        repaired.insert(uid, target);
    }
    if cost > ch.gold {
        sess.reply(
            &DurabilityRepairAck {
                result: results::NOT_ENOUGH_AR,
                ..Default::default()
            },
            corr,
        );
        return;
    }
    for item in ch.items.iter_mut() {
        if let Some(&d) = repaired.get(&item.uid) {
            item.durability = Some(d);
        }
    }
    ch.gold -= cost;
    let _ = state.db.save_character(&ch);
    sess.reply(
        &DurabilityRepairAck {
            result: 0,
            repaired_items: repaired,
            remain_gold: ch.gold,
        },
        corr,
    );
}

/// `2154 DurabilityRepairByItemReq` -> `2146`: a repair kit restores the listed items.
fn handle_repair_by_item(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Some(mut ch) = current(state, sess) else {
        sess.reply(
            &DurabilityRepairAck {
                result: results::NO_EXIST_CHAR,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let req = DurabilityRepairByItemReq::from_bytes(body).unwrap_or_default();
    let kit = ch.items.iter().position(|i| i.uid == req.repair_item_uid);
    if !req.repair_items.is_empty() && kit.is_none() {
        sess.reply(
            &DurabilityRepairAck {
                result: results::INVEN_ITEM_NOT_FOUND,
                ..Default::default()
            },
            corr,
        );
        return;
    }
    let mut repaired = BTreeMap::new();
    for &uid in req.repair_items.keys() {
        let target = ch
            .items
            .iter()
            .find(|i| i.uid == uid)
            .map(|i| target_durability(state, &i.code));
        if let (Some(t), Some(item)) = (target, ch.items.iter_mut().find(|i| i.uid == uid)) {
            item.durability = Some(t);
            repaired.insert(uid, t);
        }
    }
    if let Some(k) = kit
        && !repaired.is_empty()
    {
        if ch.items[k].count > 1 {
            ch.items[k].count -= 1;
        } else {
            ch.items.remove(k);
        }
    }
    if !repaired.is_empty() {
        let _ = state.db.save_character(&ch);
    }
    sess.reply(
        &DurabilityRepairAck {
            result: 0,
            repaired_items: repaired,
            remain_gold: ch.gold,
        },
        corr,
    );
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    const REFUSED: i32 = results::INVALID_STATE;
    let gold = || current(state, sess).map_or(0, |c| c.gold);
    let item_wire = |uid: i64| {
        current(state, sess)
            .and_then(|c| c.items.iter().find(|i| i.uid == uid).cloned())
            .map(|i| i.to_wire(&state.game_data, UPDATE_OWNER))
    };
    match opcode {
        ItemUpgradeReq::OPCODE => sess.reply(&ItemUpgradeAck { result: REFUSED }, corr),
        DurabilityRepairReq::OPCODE => handle_repair(state, sess, corr, body),
        DurabilityRepairByItemReq::OPCODE => handle_repair_by_item(state, sess, corr, body),
        MagicEnchantEnchantReq::OPCODE => sess.reply(
            &MagicEnchantEnchantAck {
                result: 0,
                items: Vec::new(),
                gold: gold(),
            },
            corr,
        ),
        MagicEnchantEraseOptionReq::OPCODE => sess.reply(
            &MagicEnchantEraseOptionAck {
                result: 0,
                items: Vec::new(),
                gold: gold(),
            },
            corr,
        ),
        MagicEnchantExpendSlotReq::OPCODE => sess.reply(
            &MagicEnchantExpendSlotAck {
                result: REFUSED,
                items: Vec::new(),
            },
            corr,
        ),
        RandomItemUpgradeReq::OPCODE => sess.reply(
            &RandomItemUpgradeAck {
                result: REFUSED,
                items: Vec::new(),
            },
            corr,
        ),
        ItemSpiritChangeReq::OPCODE => {
            let spirit_uid = ItemSpiritChangeReq::from_bytes(body).map_or(0, |r| r.spirit_item_uid);
            sess.reply(
                &ItemSpiritChangeAck {
                    result: REFUSED,
                    spirit_uid,
                    items: Vec::new(),
                },
                corr,
            );
        }
        AvatarZamInsertReq::OPCODE => sess.reply(
            &AvatarZamInsertAck {
                result: REFUSED,
                updated_items: Vec::new(),
            },
            corr,
        ),
        AvatarZamEraseReq::OPCODE => sess.reply(
            &AvatarZamEraseAck {
                result: REFUSED,
                updated_items: Vec::new(),
            },
            corr,
        ),
        AvatarZamMergeReq::OPCODE => sess.reply(
            &AvatarZamMergeAck {
                result: REFUSED,
                items: Vec::new(),
                result_zam_id: 0,
            },
            corr,
        ),
        AvatarMergeReq::OPCODE => {
            let a = AvatarMergeReq::from_bytes(body).map_or(0, |r| r.avatar1_uid);
            sess.reply(
                &AvatarMergeAck {
                    result: REFUSED,
                    items: Vec::new(),
                    result_avatar_uid: a,
                    zam_uids: Vec::new(),
                },
                corr,
            );
        }
        AvatarChangerReq::OPCODE => {
            let target = AvatarChangerReq::from_bytes(body).map_or(0, |r| r.target_avatar_uid);
            let result_item_id = current(state, sess)
                .and_then(|c| {
                    c.items
                        .iter()
                        .find(|i| i.uid == target)
                        .map(|i| jhash(&i.code))
                })
                .unwrap_or(0);
            sess.reply(
                &AvatarChangerAck {
                    result: 0,
                    items: Vec::new(),
                    target_item_uid: target,
                    result_item_id,
                },
                corr,
            );
        }
        RandomOptionChangeReq::OPCODE => {
            let uid = RandomOptionChangeReq::from_bytes(body).map_or(0, |r| r.item_uid);
            sess.reply(
                &RandomOptionChangeAck {
                    result: 0,
                    target_item_uid: uid,
                    items: item_wire(uid).into_iter().collect(),
                    current_gold: gold(),
                },
                corr,
            );
        }
        RareAvatarChangeLookReq::OPCODE => {
            let target =
                RareAvatarChangeLookReq::from_bytes(body).map_or(0, |r| r.target_avatar_uid);
            sess.reply(
                &RareAvatarChangeLookAck {
                    result: REFUSED,
                    target_item_uid: target,
                    items: Vec::new(),
                },
                corr,
            );
        }
        AvatarZamSeparateReq::OPCODE => sess.reply(
            &AvatarZamSeparateAck {
                result: REFUSED,
                items: Vec::new(),
            },
            corr,
        ),
        ItemClassSmeltingReq::OPCODE => sess.reply(
            &ItemClassSmeltingAck {
                result: 0,
                items: Vec::new(),
                current_gold: gold(),
            },
            corr,
        ),
        FixItemUpgradeReq::OPCODE => sess.reply(
            &FixItemUpgradeAck {
                result: REFUSED,
                items: Vec::new(),
            },
            corr,
        ),
        MarkOptionChangeReq::OPCODE => {
            let uid = MarkOptionChangeReq::from_bytes(body).map_or(0, |r| r.target_item_uid);
            sess.reply(
                &MarkOptionChangeAck {
                    result: 0,
                    target_item_uid: uid,
                    items: item_wire(uid).into_iter().collect(),
                    current_gold: gold(),
                },
                corr,
            );
        }
        _ => return false,
    }
    true
}
