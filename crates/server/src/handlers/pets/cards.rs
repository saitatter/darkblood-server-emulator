// SPDX-License-Identifier: AGPL-3.0-only
//! Monster cards: the account-shared book and album, character decks, card items, slot
//! extension and Card Lotto (`2601`-`2639`).

use std::collections::HashSet;
use std::sync::OnceLock;

use darkblood_database::{AccountRecord, MonsterCardRecord};
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::pets::{
    MonsterCardAlbumAck, MonsterCardChangeListNot, MonsterCardDeckAck, MonsterCardExtendSlotAck,
    MonsterCardExtendSlotReq, MonsterCardGetRewardLottoAck, MonsterCardGetRewardLottoReq,
    MonsterCardGetRewardPointArrivalAck, MonsterCardGetRewardPointArrivalReq, MonsterCardInfo,
    MonsterCardInsertAck, MonsterCardInsertAlbumNot, MonsterCardInsertReq, MonsterCardListAck,
    MonsterCardLottoEntry, MonsterCardLottoRegAck, MonsterCardLottoRegReq, MonsterCardMergeAck,
    MonsterCardMergeReq, MonsterCardReleaseAllCharAck, MonsterCardReleaseAllCharReq,
    MonsterCardSetCharDeckAck, MonsterCardSetCharDeckReq,
};
use darkblood_protocol::results;
use darkblood_protocol::types::{Item, UPDATE_OWNER};

use crate::game::inventory::spend_gold;
use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_MONSTER_CARD_LIST_REQ: u32 = 2601;
pub const OPCODE_MONSTER_CARD_DECK_REQ: u32 = 2608;
pub const OPCODE_MONSTER_CARD_ALBUM_REQ: u32 = 2617;
pub const BASE_SLOTS: u16 = 60;
pub const EXTEND_STEP: u16 = 10;
pub const MAX_SLOTS: u16 = 200;
pub const EXTEND_PRICE: i64 = 500_000;

fn account(state: &ServerState, sess: &GameSession) -> Option<AccountRecord> {
    state.db.ensure_account(sess.account_name()).ok()
}

fn card_info(rec: &MonsterCardRecord) -> MonsterCardInfo {
    MonsterCardInfo {
        card_uid: rec.uid,
        card_id: jhash(&rec.code),
        level: i16::from(rec.level),
        owner_uid: rec.owner_uid,
        ..Default::default()
    }
}

fn free_slots(acct: &AccountRecord) -> usize {
    usize::from(acct.monster_card_max_slots).saturating_sub(acct.monster_cards.len())
}

/// Card codes (`Card001`) of every `MCard*` item named by the drop and random box tables.
fn card_codes(state: &ServerState) -> &'static Vec<String> {
    static CODES: OnceLock<Vec<String>> = OnceLock::new();
    CODES.get_or_init(|| {
        let w = &state.game_data.world;
        let i = &state.game_data.items;
        let mut set: HashSet<String> = HashSet::new();
        let mut add = |code: &str| {
            if let Some(rest) = code.strip_prefix('M').filter(|r| r.starts_with("Card")) {
                set.insert(rest.to_owned());
            }
        };
        for item in w.looting_items.values() {
            add(&item.one_item);
        }
        for list in w.looting_groups.values() {
            list.iter().for_each(|c| add(c));
        }
        for list in i.random_box_groups.values() {
            list.iter().for_each(|e| add(&e.item_code));
        }
        let mut v: Vec<String> = set.into_iter().collect();
        v.sort();
        v
    })
}

/// Card code whose hash is `card_id` (the `moncard` cheat sends the hash of the typed id).
pub fn monster_card_code(state: &ServerState, card_id: u32) -> Option<String> {
    card_codes(state)
        .iter()
        .find(|c| jhash(c) == card_id)
        .cloned()
}

/// Add a card to the account book (`2603`, plus `2619` for a new album entry); `false` when full.
pub fn grant_monster_card(state: &ServerState, sess: &GameSession, code: &str) -> bool {
    let Some(mut acct) = account(state, sess) else {
        return false;
    };
    if free_slots(&acct) == 0 {
        return false;
    }
    let uid = acct.monster_cards.iter().map(|c| c.uid).max().unwrap_or(0) + 1;
    let rec = MonsterCardRecord {
        uid,
        code: code.to_owned(),
        level: 1,
        owner_uid: 0,
    };
    acct.monster_cards.push(rec.clone());
    let new_album = !acct.monster_card_album.iter().any(|c| c == code);
    if new_album {
        acct.monster_card_album.push(code.to_owned());
    }
    let _ = state.db.save_account(&acct);
    sess.send(&MonsterCardChangeListNot {
        new_cards: vec![card_info(&rec)],
        del_cards: Vec::new(),
        from_random_card: false,
    });
    if new_album {
        sess.send(&MonsterCardInsertAlbumNot {
            album_card_id: jhash(code),
        });
    }
    true
}

/// `2604 MonsterCardInsertReq`: a card item goes into the account book.
fn handle_insert(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let uid = MonsterCardInsertReq::from_bytes(body).map_or(0, |r| r.item_uid);
    let ch = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten());
    let Some(mut ch) = ch.filter(|c| c.items.iter().any(|i| i.uid == uid)) else {
        sess.reply(&MonsterCardInsertAck { result: 0 }, corr);
        return;
    };
    if account(state, sess).is_some_and(|a| free_slots(&a) == 0) {
        sess.reply(
            &MonsterCardInsertAck {
                result: results::INVEN_FULL as _,
            },
            corr,
        );
        return;
    }
    let pos = ch.items.iter().position(|i| i.uid == uid).expect("checked");
    let code = ch.items[pos].code.clone();
    // `MCard001` items hold card `Card001`.
    let card = if code.starts_with("MCard") {
        code[1..].to_owned()
    } else {
        code.clone()
    };
    let update = if ch.items[pos].count <= 1 {
        let gone = ch.items.remove(pos);
        Item::vacated_slot(gone.container, gone.slot, UPDATE_OWNER)
    } else {
        ch.items[pos].count -= 1;
        ch.items[pos].to_wire(&state.game_data, UPDATE_OWNER)
    };
    let _ = state.db.save_character(&ch);
    sess.reply(&MonsterCardInsertAck { result: 0 }, corr);
    super::send_item_updates(sess, vec![update]);
    grant_monster_card(state, sess, &card);
}

/// `2610 MonsterCardSetCharDeckReq` -> `2611`: cards in the deck get this character as owner.
fn handle_set_deck(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let req = MonsterCardSetCharDeckReq::from_bytes(body).unwrap_or_default();
    let mut updated = Vec::new();
    if let Some(mut ch) = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
    {
        let owner = ch.id;
        let wanted: HashSet<i64> = req.deck_uids.iter().copied().collect();
        if let Some(mut acct) = account(state, sess) {
            let mut dirty = false;
            for rec in &mut acct.monster_cards {
                if wanted.contains(&rec.uid) && rec.owner_uid != owner {
                    rec.owner_uid = owner;
                    updated.push(card_info(rec));
                    dirty = true;
                } else if !wanted.contains(&rec.uid) && rec.owner_uid == owner {
                    rec.owner_uid = 0;
                    updated.push(card_info(rec));
                    dirty = true;
                }
            }
            if dirty {
                let _ = state.db.save_account(&acct);
            }
        }
        ch.monster_card_deck = req.deck_uids.clone();
        let _ = state.db.save_character(&ch);
    }
    sess.reply(
        &MonsterCardSetCharDeckAck {
            result: 0,
            deck_uids: req.deck_uids,
            updated_cards: updated,
        },
        corr,
    );
}

/// `2613 MonsterCardReleaseAllCharReq` -> `2614`: take a card out of its owner's deck.
fn handle_release_all(state: &ServerState, sess: &GameSession, corr: u64, body: &[u8]) {
    let card_uid = MonsterCardReleaseAllCharReq::from_bytes(body).map_or(0, |r| r.card_uid);
    let mut card = MonsterCardInfo {
        card_uid,
        ..Default::default()
    };
    if let Some(mut acct) = account(state, sess)
        && let Some(rec) = acct.monster_cards.iter_mut().find(|c| c.uid == card_uid)
    {
        if rec.owner_uid != 0
            && let Ok(Some(mut owner)) = state.db.get_character(rec.owner_uid)
            && owner.account == sess.account_name()
        {
            owner.monster_card_deck.retain(|&u| u != card_uid);
            let _ = state.db.save_character(&owner);
        }
        rec.owner_uid = 0;
        card = card_info(rec);
        let _ = state.db.save_account(&acct);
    }
    let deck_uids = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
        .map(|c| c.monster_card_deck)
        .unwrap_or_default();
    sess.reply(
        &MonsterCardReleaseAllCharAck {
            result: 0,
            deck_uids,
            card,
        },
        corr,
    );
}

/// `2615 MonsterCardExtendSlotReq` -> `2616`: 10 more book slots for 500,000 AR (max 200).
fn handle_extend_slot(state: &ServerState, sess: &GameSession, corr: u64) {
    let mut ch = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten());
    let mut cur_ar = ch.as_ref().map_or(0, |c| c.gold);
    let Some(mut acct) = account(state, sess) else {
        return;
    };
    let cur_max = acct.monster_card_max_slots;
    if cur_max >= MAX_SLOTS {
        sess.reply(
            &MonsterCardExtendSlotAck {
                result: results::INVALID_STATE as _,
                max_inven_cnt: cur_max as i16,
                cur_ar,
            },
            corr,
        );
        return;
    }
    let max = (cur_max + EXTEND_STEP).min(MAX_SLOTS);
    if let Some(c) = ch.as_mut() {
        if !spend_gold(c, EXTEND_PRICE) {
            sess.reply(
                &MonsterCardExtendSlotAck {
                    result: results::NOT_ENOUGH_AR as _,
                    max_inven_cnt: cur_max as i16,
                    cur_ar,
                },
                corr,
            );
            return;
        }
        cur_ar = c.gold;
        let _ = state.db.save_character(c);
        acct.monster_card_max_slots = max;
        let _ = state.db.save_account(&acct);
    }
    sess.reply(
        &MonsterCardExtendSlotAck {
            result: 0,
            max_inven_cnt: max as i16,
            cur_ar,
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
    match opcode {
        OPCODE_MONSTER_CARD_LIST_REQ => {
            let deck_uids = sess
                .char_id
                .and_then(|id| state.db.get_character(id).ok().flatten())
                .map(|c| c.monster_card_deck)
                .unwrap_or_default();
            let cards = account(state, sess)
                .map(|a| {
                    a.monster_cards
                        .iter()
                        .map(|c| (c.uid, card_info(c)))
                        .collect()
                })
                .unwrap_or_default();
            sess.reply(
                &MonsterCardListAck {
                    result: 0,
                    deck_uids,
                    cards,
                },
                corr,
            );
        }
        OPCODE_MONSTER_CARD_DECK_REQ => {
            let card_uids = sess
                .char_id
                .and_then(|id| state.db.get_character(id).ok().flatten())
                .map(|c| c.monster_card_deck)
                .unwrap_or_default();
            sess.reply(
                &MonsterCardDeckAck {
                    result: 0,
                    card_uids,
                },
                corr,
            );
        }
        OPCODE_MONSTER_CARD_ALBUM_REQ => {
            let mut seen: Vec<String> = Vec::new();
            if let Some(a) = account(state, sess) {
                for code in a
                    .monster_card_album
                    .iter()
                    .chain(a.monster_cards.iter().map(|c| &c.code))
                {
                    if !code.is_empty() && !seen.contains(code) {
                        seen.push(code.clone());
                    }
                }
            }
            sess.reply(
                &MonsterCardAlbumAck {
                    result: 0,
                    album_ids: seen.iter().map(|c| jhash(c)).collect(),
                },
                corr,
            );
        }
        MonsterCardInsertReq::OPCODE => handle_insert(state, sess, corr, body),
        MonsterCardMergeReq::OPCODE => {
            let del_cards = MonsterCardMergeReq::from_bytes(body)
                .map(|r| r.card_uids)
                .unwrap_or_default();
            let cur_ar = sess
                .char_id
                .and_then(|id| state.db.get_character(id).ok().flatten())
                .map_or(0, |c| c.gold);
            sess.reply(
                &MonsterCardMergeAck {
                    result: 0,
                    new_cards: Vec::new(),
                    del_cards,
                    cur_ar,
                },
                corr,
            );
        }
        MonsterCardSetCharDeckReq::OPCODE => handle_set_deck(state, sess, corr, body),
        MonsterCardReleaseAllCharReq::OPCODE => handle_release_all(state, sess, corr, body),
        MonsterCardExtendSlotReq::OPCODE => handle_extend_slot(state, sess, corr),
        MonsterCardLottoRegReq::OPCODE => {
            let numbers = MonsterCardLottoRegReq::from_bytes(body)
                .map(|r| r.numbers)
                .unwrap_or_default();
            let cur_ar = sess
                .char_id
                .and_then(|id| state.db.get_character(id).ok().flatten())
                .map_or(0, |c| c.gold);
            sess.reply(
                &MonsterCardLottoRegAck {
                    result: 0,
                    entry: MonsterCardLottoEntry {
                        reg_uid: 1,
                        char_uid: sess.char_id.unwrap_or(0),
                        lotto_key: 1,
                        numbers,
                        rewarded: false,
                    },
                    event_cards_out: Default::default(),
                    cur_ar,
                },
                corr,
            );
        }
        // Not implemented: refused rather than a success that changes nothing.
        MonsterCardGetRewardLottoReq::OPCODE => {
            let uid = MonsterCardGetRewardLottoReq::from_bytes(body).map_or(0, |r| r.lotto_reg_uid);
            sess.reply(
                &MonsterCardGetRewardLottoAck {
                    result: results::INVALID_STATE as _,
                    lotto_reg_uid: uid,
                    rank: 1,
                    items: Vec::new(),
                },
                corr,
            );
        }
        MonsterCardGetRewardPointArrivalReq::OPCODE => {
            let pt =
                MonsterCardGetRewardPointArrivalReq::from_bytes(body).map_or(0, |r| r.choice_point);
            sess.reply(
                &MonsterCardGetRewardPointArrivalAck {
                    result: results::INVALID_STATE as _,
                    choice_point: pt,
                    items: Vec::new(),
                },
                corr,
            );
        }
        _ => return false,
    }
    true
}
