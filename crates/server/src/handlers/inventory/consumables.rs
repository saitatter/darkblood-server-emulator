// SPDX-License-Identifier: AGPL-3.0-only
//! Item use: consumables, cash boxes and packages, card boosters, dyes, Life Water, seals,
//! decomposition and point items.

use darkblood_database::{CharacterRecord, MonsterCardRecord};
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::commerce::{BuyLifeWaterAck, BuyLifeWaterReq};
use darkblood_protocol::messages::inventory::{
    DragItemAck, DyeBlock, DyeInfo, ItemDecomposeAck, ItemDecomposeReq, RandomboxResultItemNot,
    SealItemAck, SealItemReq, UseDyeingItemAck, UseDyeingItemReq, UseItemAck,
    UseItemLeaguePointAddAck, UseItemLeaguePointAddReq, UseItemReq, UseSelectedSkillChangeItemAck,
    UseSelectedSkillChangeItemReq,
};
use darkblood_protocol::messages::pets::{
    MonsterCardChangeListNot, MonsterCardInfo, MonsterCardInsertAlbumNot, RidingChangeListNot,
};
use darkblood_protocol::messages::skills::{DualSkillActiveNot, InsertApNot};
use darkblood_protocol::messages::system::{
    ChangeMainSpiritNot, UseArenaSpItemAck, UseArenaSpItemReq,
};
use darkblood_protocol::results;
use darkblood_protocol::types::{Item, UPDATE_OWNER};
use rand::Rng;
use rand::seq::SliceRandom;

use crate::game::inventory::{add_reward_items, free_bag_slots, slots_needed};
use crate::game::loot;
use crate::game::progression::{
    add_ap, clear_dungeon_penalty, life_water_cost, mark_base_count, now, now_secs,
    rune_slate_notices,
};
use crate::handlers::lobby::select::ridings_map;
use crate::state::ServerState;
use crate::transport::GameSession;

/// Dual skill items and the days they add.
fn dual_skill_days(code: &str) -> Option<i64> {
    match code {
        "IDSk1Cash269" | "IDSk20R434" => Some(30),
        "IDSk20S159" => Some(10),
        _ => None,
    }
}

/// Spirit stones (Cold, Chaos, Blaze and their event versions).
const SPIRIT_STONES: [&str; 6] = [
    "ISPR30R161",
    "ISPR30R162",
    "ISPR30R163",
    "ISPR30R173",
    "ISPR30R174",
    "ISPR30R175",
];
const BOOK_OF_AP: &str = "Ispaa0001";
const RUNE_AGREEMENT: &str = "IAMk1R190";
/// Dye items with this `ColorPattern` remove a dye.
const DYE_REMOVAL_PATTERN: i32 = 4;
/// Cash item type of monster card boosters.
const CARD_BOOSTER_TYPE: i32 = 58;

#[derive(PartialEq, Eq, Clone, Copy)]
enum BoxKind {
    None,
    Package,
    RandomBox,
    MonsterCard,
}

/// Remove `amount` of a stack; at zero the record leaves the items (zero-count update).
pub fn take_from_stack(
    state: &ServerState,
    ch: &mut CharacterRecord,
    uid: i64,
    amount: u16,
) -> Option<Item> {
    let pos = ch.items.iter().position(|i| i.uid == uid)?;
    let left = ch.items[pos].count.saturating_sub(amount);
    if left == 0 {
        let gone = ch.items.remove(pos);
        return Some(Item::vacated_slot(gone.container, gone.slot, UPDATE_OWNER));
    }
    ch.items[pos].count = left;
    Some(ch.items[pos].to_wire(&state.game_data, UPDATE_OWNER))
}

/// Contents of a cash box: a package, a random box (grade roll then group item, criteria
/// equipment otherwise) or a monster card booster (one roll per unit).
fn cash_box_contents(
    state: &ServerState,
    code: &str,
    use_count: u16,
    char_class: u8,
) -> (Vec<(String, u32)>, BoxKind) {
    let gd = &state.game_data;
    let Some(info) = gd
        .economy
        .cash_items
        .get(code)
        .filter(|i| !i.adj.is_empty())
    else {
        return (Vec::new(), BoxKind::None);
    };
    let adj = &info.adj;
    if adj.starts_with("PACKAGE") {
        let items = gd
            .economy
            .cash_packages
            .get(adj)
            .map(|p| {
                p.iter()
                    .map(|e| (e.item_code.clone(), u32::from(e.count)))
                    .collect()
            })
            .unwrap_or_default();
        return (items, BoxKind::Package);
    }
    let Some(grades) = gd
        .items
        .random_box_states
        .get(adj)
        .filter(|g| !g.is_empty())
    else {
        return match gd.items.random_box_criteria.get(adj) {
            Some(c) => (
                loot::roll_random_box_equipment(gd, c, char_class)
                    .into_iter()
                    .collect(),
                BoxKind::RandomBox,
            ),
            None => (Vec::new(), BoxKind::None),
        };
    };
    let kind = if info.item_type == CARD_BOOSTER_TYPE {
        BoxKind::MonsterCard
    } else {
        BoxKind::RandomBox
    };
    let rolls = if kind == BoxKind::MonsterCard {
        use_count
    } else {
        1
    };
    let mut rng = rand::thread_rng();
    let total: f64 = grades.iter().map(|g| g.prob.max(0.0)).sum();
    let mut out = Vec::new();
    for _ in 0..rolls {
        let mut pick = rng.r#gen::<f64>() * total;
        let grade = grades
            .iter()
            .find(|g| {
                pick -= g.prob.max(0.0);
                pick < 0.0
            })
            .unwrap_or(&grades[grades.len() - 1]);
        let pool: Vec<_> = grade
            .groups
            .iter()
            .filter_map(|n| gd.items.random_box_groups.get(n))
            .flatten()
            .collect();
        let Some(entry) = pool.choose(&mut rng) else {
            return (Vec::new(), kind);
        };
        out.push((entry.item_code.clone(), u32::from(entry.count)));
    }
    (out, kind)
}

/// Side effects of special consumables (Book of AP, dual skill, spirit stones, rune agreement,
/// pets and mounts, fishing proficiency and permits).
fn apply_special(
    state: &ServerState,
    sess: &GameSession,
    ch: &mut CharacterRecord,
    code: &str,
    item_id: u32,
    use_count: u16,
) {
    let n = i64::from(use_count.max(1));
    if code == BOOK_OF_AP {
        add_ap(&state.game_data, ch, n as i32);
        sess.send(&InsertApNot {
            current_ap: ch.sp,
            total_ap: ch.total_ap,
        });
    } else if let Some(days) = dual_skill_days(code) {
        let add = days * n;
        let now = now_secs();
        let expire = now.max(ch.dual_skill_expire) + add * 86_400;
        ch.dual_skill_expire = expire;
        sess.send(&DualSkillActiveNot {
            extend_time: expire - now,
            add_day: add as u16,
            cur_dual_skill_index: ch.dual_skill_index,
            item_id,
        });
    } else if SPIRIT_STONES.contains(&code) {
        ch.main_spirit_stone_item_id = item_id;
        sess.send(&ChangeMainSpiritNot {
            main_spirit_stone_item_id: item_id as i32,
        });
    } else if code == RUNE_AGREEMENT {
        ch.mark_active = true;
        let base = ch.mark_base_count.max(mark_base_count(ch.level)).max(3);
        ch.mark_base_count = base;
        ch.mark_bonus_count = (ch.mark_bonus_count + use_count.max(1)).min(3);
        let (tab, item) = rune_slate_notices(ch, base);
        sess.send(&tab);
        sess.send(&item);
    }
    crate::handlers::pets::apply_pet_or_mount_item(state, ch, code);
    crate::handlers::life::use_fishing_proficiency_item(state, sess, ch, code, use_count);
    crate::handlers::life::use_fishing_permit_item(state, sess, ch, code, use_count);
}

/// `2038 UseItemReq` -> `2039`, then the item's effect or the box contents.
pub fn handle_use_item(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let refuse = |result| UseItemAck {
        result,
        ..Default::default()
    };
    let Some(mut ch) = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
    else {
        sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
        return;
    };
    let req = UseItemReq::from_bytes(body).unwrap_or_default();
    let Some(used) = ch.items.iter().find(|i| i.uid == req.item_uid).cloned() else {
        sess.reply(&refuse(results::INVEN_ITEM_NOT_FOUND), corr);
        return;
    };
    let code = used.code.clone();
    let use_count = req.use_count.clamp(0, i32::from(used.count)) as u16;
    if crate::handlers::life::fishing_proficiency_item_at_cap(state, &ch, &code)
        || (code == RUNE_AGREEMENT && ch.mark_bonus_count >= 3)
        || use_count == 0
    {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    }
    let (contents, kind) = cash_box_contents(state, &code, use_count, ch.char_class);
    if contents.is_empty() && matches!(kind, BoxKind::MonsterCard | BoxKind::RandomBox) {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    }
    let mut account = None;
    if kind == BoxKind::MonsterCard {
        let acct = state.db.ensure_account(sess.account_name()).ok();
        let cards: u32 = contents.iter().map(|(_, q)| (*q).max(1)).sum();
        let free = acct.as_ref().map_or(0, |a| {
            usize::from(a.monster_card_max_slots).saturating_sub(a.monster_cards.len())
        });
        if cards as usize > free {
            sess.reply(&refuse(results::INVEN_FULL), corr);
            return;
        }
        account = acct;
    } else if !contents.is_empty() {
        // The box's own cell frees up when the whole stack is used.
        let mut probe = ch.clone();
        if used.count <= use_count {
            probe.items.retain(|i| i.uid != used.uid);
        }
        if let Some(free) = free_bag_slots(&probe)
            && slots_needed(&state.game_data, Some(&probe), &contents) > free
        {
            sess.reply(&refuse(results::INVEN_FULL), corr);
            return;
        }
    }
    let item_id = jhash(&code);
    let update = take_from_stack(state, &mut ch, used.uid, use_count);
    sess.reply(
        &UseItemAck {
            result: 0,
            items: update.into_iter().collect(),
            item_id,
            use_count: i32::from(use_count),
        },
        corr,
    );
    apply_special(state, sess, &mut ch, &code, item_id, use_count);
    if let Some(mut acct) = account {
        let mut next = acct.monster_cards.iter().map(|c| c.uid).max().unwrap_or(0) + 1;
        let mut new_cards = Vec::new();
        let mut new_album = Vec::new();
        for (item, qty) in &contents {
            let card = if item.starts_with("MCard") {
                item[1..].to_owned()
            } else {
                item.clone()
            };
            if !acct.monster_card_album.contains(&card) {
                acct.monster_card_album.push(card.clone());
                new_album.push(card.clone());
            }
            for _ in 0..(*qty).max(1) {
                acct.monster_cards.push(MonsterCardRecord {
                    uid: next,
                    code: card.clone(),
                    level: 1,
                    owner_uid: 0,
                });
                new_cards.push(MonsterCardInfo {
                    card_uid: next,
                    card_id: jhash(&card),
                    level: 1,
                    ..Default::default()
                });
                next += 1;
            }
        }
        let _ = state.db.save_account(&acct);
        sess.send(&MonsterCardChangeListNot {
            new_cards,
            del_cards: Vec::new(),
            from_random_card: true,
        });
        for card in new_album {
            sess.send(&MonsterCardInsertAlbumNot {
                album_card_id: jhash(&card),
            });
        }
    } else if !contents.is_empty() {
        let stored = add_reward_items(&state.game_data, &mut ch, &contents);
        sess.send(&DragItemAck {
            result: 0,
            items: stored
                .iter()
                .map(|&i| ch.items[i].to_wire(&state.game_data, UPDATE_OWNER))
                .collect(),
        });
        if kind == BoxKind::RandomBox {
            let (reward, count) = &contents[0];
            sess.send(&RandomboxResultItemNot {
                result: 0,
                item_code: jhash(reward) as i32,
                count: *count as i16,
                is_jackpot: true,
            });
        }
    }
    let _ = state.db.save_character(&ch);
}

/// 2210 `DyeInfo` (part, effect, colour) -> stored block order (part, colour, effect).
fn dye_block(d: &DyeInfo) -> (u16, u32, u32) {
    (d.part, d.color, d.effect as u32)
}

/// The mount a mount dye targets. The coloring page sends the riding id (the ride code's
/// hash, sign-extended) as the target; with no match and a single owned mount, that mount.
fn dyed_riding_code(c: &CharacterRecord, target_uid: i64) -> Option<String> {
    let by_id = c.ridings.keys().find(|code| {
        i64::from(jhash(code) as i32) == target_uid || i64::from(jhash(code)) == target_uid
    });
    by_id
        .or_else(|| {
            (c.ridings.len() == 1)
                .then(|| c.ridings.keys().next())
                .flatten()
        })
        .cloned()
}

/// Store (or, for a removal dye, clear) a mount's dye block for its part. `RidingInfo`
/// carries at most two 10-byte blocks (part, colour, effect), kept in part order.
fn set_riding_dye(dyes: &mut Vec<String>, block: (u16, u32, u32), removal: bool) {
    let part_of = |hex: &String| -> Option<u16> {
        let byte = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
        Some(u16::from_le_bytes([byte(0)?, byte(2)?]))
    };
    dyes.retain(|h| part_of(h) != Some(block.0));
    if !removal {
        let mut raw = Vec::with_capacity(10);
        raw.extend_from_slice(&block.0.to_le_bytes());
        raw.extend_from_slice(&block.1.to_le_bytes());
        raw.extend_from_slice(&block.2.to_le_bytes());
        dyes.push(raw.iter().map(|b| format!("{b:02x}")).collect());
        dyes.sort_by_key(|h| part_of(h));
        dyes.truncate(2);
    }
}

/// `2210 UseDyeingItemReq` -> `2211`: hair/skin dye (target `-1`), a mount (`2436` follows)
/// or an item's dye position.
pub fn handle_use_dyeing_item(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let Ok(req) = UseDyeingItemReq::from_bytes(body) else {
        sess.reply(
            &UseDyeingItemAck {
                result: results::INVALID_STATE,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    let block = dye_block(&req.dye);
    let wire_block = DyeBlock {
        part: block.0,
        color: block.1,
        effect: block.2,
    };
    let mut ch = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten());
    let Some(c) = ch
        .as_mut()
        .filter(|c| c.items.iter().any(|i| i.uid == req.dye_uid))
    else {
        sess.reply(
            &UseDyeingItemAck {
                result: results::INVEN_ITEM_NOT_FOUND,
                dye: wire_block,
                items: Vec::new(),
            },
            corr,
        );
        return;
    };
    let code = c
        .items
        .iter()
        .find(|i| i.uid == req.dye_uid)
        .map(|i| i.code.clone())
        .unwrap_or_default();
    let mut items: Vec<Item> = take_from_stack(state, c, req.dye_uid, 1)
        .into_iter()
        .collect();
    let info = state.game_data.items.dye_items.get(&code);
    let removal = info.is_some_and(|d| d.pattern == DYE_REMOVAL_PATTERN);
    let body_part = info.map(|d| d.kind.as_str());
    if req.target_uid == -1 && matches!(body_part, Some("hair" | "skin")) {
        let value = if removal { (0, 0, 0) } else { block };
        if body_part == Some("hair") {
            c.hair_dye = value;
        } else {
            c.skin_dye = value;
        }
    } else if body_part == Some("mount") {
        if let Some(code) = dyed_riding_code(c, req.target_uid) {
            let r = c
                .ridings
                .get_mut(&code)
                .expect("riding code from the same map");
            set_riding_dye(&mut r.dye_colors, block, removal);
            let ridings = ridings_map(c);
            state.send_msg_to(c.id, &RidingChangeListNot { ridings });
        }
    } else if req.target_uid != -1
        && let Some(t) = c.items.iter_mut().find(|i| i.uid == req.target_uid)
    {
        if removal {
            t.dyes
                .get_or_insert_with(Default::default)
                .remove(&(req.dye.part as u8));
            items.push(t.to_wire(&state.game_data, UPDATE_OWNER));
        } else if req.dye.part < 2 {
            t.dyes
                .get_or_insert_with(Default::default)
                .insert(req.dye.part as u8, block);
            items.push(t.to_wire(&state.game_data, UPDATE_OWNER));
        }
    }
    let _ = state.db.save_character(c);
    sess.reply(
        &UseDyeingItemAck {
            result: 0,
            dye: wire_block,
            items,
        },
        corr,
    );
}

/// `2086 BuyLifeWaterReq` -> `2087`: clear the leave (flag 0) or wipeout (flag 1) penalty for AR.
pub fn handle_buy_life_water(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let flag = BuyLifeWaterReq::from_bytes(body).is_ok_and(|r| r.flag);
    let Some(mut ch) = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
    else {
        sess.reply(
            &BuyLifeWaterAck {
                result: results::NO_EXIST_CHAR,
                flag,
                remain_currency: 0,
            },
            corr,
        );
        return;
    };
    let kind = usize::from(flag);
    let cost = life_water_cost(&state.game_data, &mut ch, kind, now());
    if cost > ch.gold {
        sess.reply(
            &BuyLifeWaterAck {
                result: results::NOT_ENOUGH_AR,
                flag,
                remain_currency: ch.gold,
            },
            corr,
        );
        return;
    }
    ch.gold -= cost;
    let clear = clear_dungeon_penalty(&mut ch, kind);
    let _ = state.db.save_character(&ch);
    sess.reply(
        &BuyLifeWaterAck {
            result: 0,
            flag,
            remain_currency: ch.gold,
        },
        corr,
    );
    if cost > 0 {
        sess.send(&clear);
    }
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    let current = || {
        sess.char_id
            .and_then(|id| state.db.get_character(id).ok().flatten())
    };
    match opcode {
        UseItemReq::OPCODE => handle_use_item(state, sess, corr, body),
        UseDyeingItemReq::OPCODE => handle_use_dyeing_item(state, sess, corr, body),
        BuyLifeWaterReq::OPCODE => handle_buy_life_water(state, sess, corr, body),
        SealItemReq::OPCODE => {
            let uid = SealItemReq::from_bytes(body).map_or(0, |r| r.item_uid);
            let item = current().and_then(|c| c.items.iter().find(|i| i.uid == uid).cloned());
            let ack = match item {
                Some(i) => SealItemAck {
                    result: 0,
                    items: vec![i.to_wire(&state.game_data, UPDATE_OWNER)],
                },
                None => SealItemAck {
                    result: results::INVEN_ITEM_NOT_FOUND,
                    items: Vec::new(),
                },
            };
            sess.reply(&ack, corr);
        }
        UseSelectedSkillChangeItemReq::OPCODE => {
            let margin_ap = current().map_or(0, |c| c.sp);
            sess.reply(
                &UseSelectedSkillChangeItemAck {
                    result: 0,
                    margin_ap,
                    ..Default::default()
                },
                corr,
            );
        }
        ItemDecomposeReq::OPCODE => {
            let uid = ItemDecomposeReq::from_bytes(body).map_or(0, |r| r.item_uid);
            let ack = match current() {
                Some(mut c) if c.items.iter().any(|i| i.uid == uid) => {
                    let pos = c.items.iter().position(|i| i.uid == uid).expect("checked");
                    let gone = c.items.remove(pos);
                    let _ = state.db.save_character(&c);
                    ItemDecomposeAck {
                        result: 0,
                        items: vec![Item::vacated_slot(gone.container, gone.slot, UPDATE_OWNER)],
                    }
                }
                _ => ItemDecomposeAck {
                    result: results::INVEN_ITEM_NOT_FOUND,
                    items: Vec::new(),
                },
            };
            sess.reply(&ack, corr);
        }
        UseItemLeaguePointAddReq::OPCODE => {
            let uid = UseItemLeaguePointAddReq::from_bytes(body).map_or(0, |r| r.item_uid);
            let ack = match current() {
                Some(mut c) if c.items.iter().any(|i| i.uid == uid) => {
                    let update = take_from_stack(state, &mut c, uid, 1);
                    c.league_points += 100;
                    let _ = state.db.save_character(&c);
                    UseItemLeaguePointAddAck {
                        result: 0,
                        items: update.into_iter().collect(),
                        league_point: c.league_points as i32,
                    }
                }
                _ => UseItemLeaguePointAddAck {
                    result: results::INVEN_ITEM_NOT_FOUND,
                    ..Default::default()
                },
            };
            sess.reply(&ack, corr);
        }
        // Not implemented: refused rather than a success that changes nothing.
        UseArenaSpItemReq::OPCODE => sess.reply(
            &UseArenaSpItemAck {
                result: results::INVALID_STATE,
                consumed_items: Vec::new(),
                arena_sp: 100,
            },
            corr,
        ),
        _ => return false,
    }
    true
}
