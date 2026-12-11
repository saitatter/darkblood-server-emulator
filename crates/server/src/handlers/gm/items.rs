// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

pub(super) fn handle_items(
    state: &ServerState,
    sess: &GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    let gd = &state.game_data;
    match opcode {
        CheatItemDropReq::OPCODE => sess.reply(
            &CheatItemDropAck {
                result: 0,
                drop_char_uid: sess.char_id.unwrap_or(0),
                drops: Vec::new(),
            },
            corr,
        ),
        CheatDeleteAllInvenItemReq::OPCODE => {
            let items = with_char(state, sess, apply_clear_bag).unwrap_or_default();
            sess.reply(&CheatDeleteAllInvenItemAck { result: 0, items }, corr);
        }
        CheatItemUpgradeReq::OPCODE => {
            let uid = CheatItemUpgradeReq::from_bytes(body).map_or(0, |r| r.upg_item_uid);
            with_char(state, sess, |ch| {
                if let Some(i) = ch.items.iter_mut().find(|i| i.uid == uid) {
                    i.upgrade = if i.upgrade == 0xffff {
                        1
                    } else {
                        i.upgrade + 1
                    };
                }
            });
            sess.reply(&ItemUpgradeAck::default(), corr);
        }
        CheatItemCallReq::OPCODE => {
            let r = CheatItemCallReq::from_bytes(body).unwrap_or_default();
            let Some(mut ch) = current(state, sess) else {
                sess.reply(
                    &CheatItemCallAck {
                        result: results::NO_EXIST_CHAR as _,
                        ..Default::default()
                    },
                    corr,
                );
                return true;
            };
            let code = resolve_item_code_by_hash(gd, r.item_id);
            let mut items = Vec::new();
            if let Some(c) = &code {
                let owner = ch.id;
                items = apply_item_call(gd, &mut ch, c, r.count.max(1) as u32, owner);
                save(state, &ch);
            }
            sess.reply(
                &CheatItemCallAck {
                    result: if code.is_some() {
                        results::OK
                    } else {
                        results::INVALID_STATE
                    } as _,
                    char_uid: ch.id,
                    items,
                },
                corr,
            );
        }
        CheatChangeItemQualityReq::OPCODE => {
            let r = CheatChangeItemQualityReq::from_bytes(body).unwrap_or_default();
            let items = with_char(state, sess, |ch| {
                let owner = ch.id;
                ch.items
                    .iter_mut()
                    .find(|i| i.uid == r.item_uid)
                    .map(|i| {
                        i.quality = r.quality.max(0) as u16;
                        vec![i.to_wire(gd, owner)]
                    })
                    .unwrap_or_default()
            })
            .unwrap_or_default();
            sess.reply(&CheatChangeItemQualityAck { result: 0, items }, corr);
        }
        CheatDepotSizeIncreaseReq::OPCODE => {
            with_char(state, sess, |ch| apply_depot_expand(ch, 30));
            sess.reply(&CheatDepotSizeIncreaseAck { result: 0 }, corr);
        }
        CheatDepotShareExpireTimeAddReq::OPCODE => {
            let days = CheatDepotShareExpireTimeAddReq::from_bytes(body).map_or(0, |r| r.days);
            if let Some(expire) = with_char(state, sess, |ch| {
                ch.share_depot_expire =
                    ch.share_depot_expire.max(now_secs()) + i64::from(days.max(0)) * 86_400;
                ch.share_depot_expire
            }) {
                sess.send(&DepotShareExpireTimeAddNot {
                    cur_expire_time: expire,
                    add_day: days,
                    share_expire_times: [(sess.char_id.unwrap_or(0), expire)].into(),
                });
            }
        }
        CheatPersonalShopExpireTimeUpdateReq::OPCODE => {
            let value =
                CheatPersonalShopExpireTimeUpdateReq::from_bytes(body).map_or(0, |r| r.value);
            with_char(state, sess, |ch| {
                let base = ch.personal_store_expire_at.unwrap_or(0).max(now_secs());
                ch.personal_store_expire_at = Some(base + i64::from(value.max(0)) * 86_400);
            });
        }
        CheatPersonalShopExpireTimeClearReq::OPCODE => {
            with_char(state, sess, |ch| ch.personal_store_expire_at = None);
        }
        CheatForceItemUpgradeReq::OPCODE => {
            let r = CheatForceItemUpgradeReq::from_bytes(body).unwrap_or_default();
            let items = with_char(state, sess, |ch| {
                ch.items.iter_mut().find(|i| i.uid == r.item_uid).map(|i| {
                    i.upgrade = r.level.clamp(0, MAX_UPGRADE as i16) as u16;
                    vec![i.to_wire(gd, UPDATE_OWNER)]
                })
            })
            .flatten();
            let ack = match items {
                Some(items) => CheatForceItemUpgradeAck { result: 0, items },
                None => CheatForceItemUpgradeAck {
                    result: results::INVEN_ITEM_NOT_FOUND as _,
                    items: Vec::new(),
                },
            };
            sess.reply(&ack, corr);
        }
        CheatMonsterCardClearReq::OPCODE => {
            with_char(state, sess, |ch| ch.monster_card_deck.clear());
            sess.reply(&CheatMonsterCardClearAck { result: 0 }, corr);
        }
        CheatMonsterCardInsertReq::OPCODE => {
            let card = CheatMonsterCardInsertReq::from_bytes(body).map_or(0, |r| r.card_id);
            if let Some(code) = monster_card_code(state, card) {
                grant_monster_card(state, sess, &code);
            }
        }
        // Drop-table viewers and the force-drop switch only steer the client.
        CheatForceItemDropNot::OPCODE
        | CheatFullItemDropNot::OPCODE
        | CheatViewItemDropNot::OPCODE => {}
        _ => return false,
    }
    true
}
