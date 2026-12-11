// SPDX-License-Identifier: AGPL-3.0-only
use super::*;
use crate::game::{
    inventory::{bag_item_count, clear_item_quickslots, take_bag_items},
    loot::equip_for_prize,
    progression::{MAX_STRESS, consume_stress, refresh_stress},
};
use darkblood_database::Expedition;
use darkblood_protocol::messages::{
    dungeon::{ExploreCompleteNot, ExploreInfo},
    inventory::AddedItemNotice,
};
use rand::seq::SliceRandom;
use std::collections::BTreeMap;

fn notices(e: &Expedition) -> BTreeMap<i64, AddedItemNotice> {
    e.rewards
        .iter()
        .map(|(&uid, (code, n))| {
            (
                uid,
                AddedItemNotice {
                    item_id: darkblood_protocol::jhash(code),
                    count: *n as u16,
                    ..Default::default()
                },
            )
        })
        .collect()
}

pub fn complete(sess: &GameSession, ch: &mut CharacterRecord, at: i64) -> bool {
    let Some(e) = ch
        .expedition
        .as_mut()
        .filter(|e| !e.notified && at >= e.due)
    else {
        return false;
    };
    sess.send(&ExploreCompleteNot {
        complete_char_uid: ch.id,
        explore: ExploreInfo {
            state: 2,
            explore_time: e.hours,
            complete_date: date(e.due),
            ..Default::default()
        },
        rewards: notices(e),
    });
    e.notified = true;
    true
}

fn start(
    state: &ServerState,
    mut ch: CharacterRecord,
    r: ExploreStartReq,
) -> Result<ExploreStartAck, i32> {
    let gd = &state.game_data;
    let rule = gd
        .world
        .explore_durations
        .get(&(r.explore_time as u16))
        .ok_or(INVALID_STATE)?;
    let at = now_secs();
    refresh_stress(&mut ch, at as f64);
    if ch.id != r.char_uid
        || ch.expedition.is_some()
        || i32::from(ch.stress) + i32::from(rule.stress) > MAX_STRESS
        || bag_item_count(&ch, &rule.ticket) < rule.tickets.into()
    {
        return Err(INVALID_STATE);
    }
    let mut rng = rand::thread_rng();
    let pool = &gd.world.explore_prizes;
    let mut rewards = BTreeMap::new();
    for _ in 0..rule.boxes {
        let (_, p) = pool
            .choose_weighted(&mut rng, |e| e.0)
            .map_err(|_| INVALID_STATE)?;
        let prize = p
            .items
            .choose(&mut rng)
            .cloned()
            .or_else(|| {
                equip_for_prize(gd, &p.kind, p.level, p.grade, ch.char_class).map(|code| (code, 1))
            })
            .or_else(|| {
                pool.choose_weighted(&mut rng, |e| if e.1.items.is_empty() { 0.0 } else { e.0 })
                    .ok()?
                    .1
                    .items
                    .choose(&mut rng)
                    .cloned()
            })
            .ok_or(INVALID_STATE)?;
        loop {
            let uid = rand::random::<i64>() & i64::MAX;
            if uid != 0 && !rewards.contains_key(&uid) {
                rewards.insert(uid, prize);
                break;
            }
        }
    }
    let due = at + i64::from(r.explore_time) * 3600;
    ch.expedition = Some(Expedition {
        hours: r.explore_time,
        due,
        notified: false,
        rewards,
    });
    let spent = take_bag_items(&mut ch, &rule.ticket, rule.tickets.into());
    for item in &spent {
        if item.count == 0 {
            clear_item_quickslots(&mut ch, item.uid);
        }
    }
    consume_stress(&mut ch, rule.stress.into(), at as f64);
    state.db.save_character(&ch).map_err(|_| INVALID_STATE)?;
    Ok(ExploreStartAck {
        result: 0,
        explore_char_uid: ch.id,
        complete_date: date(due),
        explore_time: r.explore_time,
        items: spent
            .iter()
            .map(|item| item.to_wire(gd, UPDATE_OWNER))
            .collect(),
        stress: ch.stress,
    })
}

pub(super) fn route(state: &ServerState, sess: &GameSession, opcode: u32, corr: u64, body: &[u8]) {
    match opcode {
        ExploreJoinReq::OPCODE => {
            let mut ack = ExploreJoinAck {
                total_max_stress: MAX_STRESS as _,
                ..Default::default()
            };
            if let Ok(ch) = character(state, sess) {
                ack.send_stress.insert(ch.id, ch.stress as _);
                if let Some(e) = ch.expedition.filter(|e| e.due <= now_secs()) {
                    ack.explore_rewards.insert(ch.id, notices(&e));
                }
            } else {
                ack.result = INVALID_STATE as _
            }
            sess.reply(&ack, corr);
        }
        ExploreStartReq::OPCODE => {
            let ack = ExploreStartReq::from_bytes(body)
                .ok()
                .ok_or(INVALID_STATE)
                .and_then(|r| start(state, character(state, sess)?, r))
                .unwrap_or_else(|e| ExploreStartAck {
                    result: e as _,
                    ..Default::default()
                });
            sess.reply(&ack, corr);
        }
        ExploreGetRewardReq::OPCODE => {
            let uid = ExploreGetRewardReq::from_bytes(body)
                .unwrap_or_default()
                .reward_uid;
            let mut ack = ExploreGetRewardAck {
                reward_uid: uid,
                ..Default::default()
            };
            match character(state, sess).and_then(|mut ch| {
                let e = ch
                    .expedition
                    .as_mut()
                    .filter(|e| e.due <= now_secs())
                    .ok_or(INVALID_STATE)?;
                let prize = e.rewards.remove(&uid).ok_or(INVALID_STATE)?;
                if e.rewards.is_empty() {
                    ch.expedition = None
                }
                grant(state, ch, prize)
            }) {
                Ok(items) => ack.items = items,
                Err(e) => ack.result = e as _,
            }
            sess.reply(&ack, corr);
        }
        _ => {
            let by_user = opcode == ExploreCancelByUserUidReq::OPCODE;
            let uid = if by_user {
                ExploreCancelByUserUidReq::from_bytes(body)
                    .unwrap_or_default()
                    .explore_char_uid
            } else {
                ExploreCancelReq::from_bytes(body)
                    .unwrap_or_default()
                    .explore_char_uid
            };
            let result = character(state, sess)
                .and_then(|mut ch| {
                    if uid != ch.id || !ch.expedition.is_some_and(|e| e.due > now_secs()) {
                        return Err(INVALID_STATE);
                    }
                    ch.expedition = None;
                    state.db.save_character(&ch).map_err(|_| INVALID_STATE)
                })
                .err()
                .unwrap_or_default() as u32;
            if by_user {
                sess.reply(
                    &ExploreCancelByUserUidAck {
                        result,
                        explore_char_uid: uid,
                        ..Default::default()
                    },
                    corr,
                )
            } else {
                sess.reply(
                    &ExploreCancelAck {
                        result,
                        explore_char_uid: uid,
                        ..Default::default()
                    },
                    corr,
                )
            }
        }
    }
}
