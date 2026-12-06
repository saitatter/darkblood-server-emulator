// SPDX-License-Identifier: AGPL-3.0-only
//! Quests: NPC first meet (`2094`), accept (`2073`), complete (`2076`), abandon (`2078`).

use std::sync::Arc;

use darkblood_database::ActiveQuestRecord;
use darkblood_protocol::messages::events::NpcFirstMeetAck;
use darkblood_protocol::messages::quests::{
    NpcFirstMeetReq, QuestCompleteAck, QuestCompleteReq, QuestGiveupAck, QuestGiveupReq,
    QuestStartAck, QuestStartReq,
};
use darkblood_protocol::messages::system::ChangeExpNot;

use crate::state::ServerState;
use crate::transport::GameSession;

/// `2094 NpcFirstMeetReq` -> `2095 NpcFirstMeetAck`.
pub fn handle_npc_first_meet(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, NpcFirstMeetReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && !ch.met_npcs.contains(&req.npc_id)
    {
        ch.met_npcs.push(req.npc_id);
        let _ = state.db.save_character(&ch);
    }
    let ack = NpcFirstMeetAck {
        result: 0,
        npc_id: req.npc_id,
    };
    sess.handle
        .send_event(NpcFirstMeetAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2073 QuestStartReq` -> `2074 QuestStartAck`.
pub fn handle_quest_start(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, QuestStartReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    let uid = state.alloc_uid();
    let mission_count = state
        .game_data
        .quests
        .chains
        .get(&req.quest_id)
        .map(|c| c.len())
        .unwrap_or(0);
    ch.active_quests.insert(
        req.quest_id,
        ActiveQuestRecord {
            quest_id: req.quest_id,
            uid,
            tracked: true,
            counters: vec![0; mission_count],
            start_time: 0,
        },
    );
    let _ = state.db.save_character(&ch);

    let ack = QuestStartAck {
        result: 0,
        quest_uid: uid,
        quest_id: req.quest_id,
        ..Default::default()
    };
    sess.handle
        .send_event(QuestStartAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2076 QuestCompleteReq` -> `2077 QuestCompleteAck` + `5086 ChangeExpNot`.
pub fn handle_quest_complete(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, QuestCompleteReq::from_bytes(body)) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };
    ch.active_quests.remove(&req.quest_id);
    if !ch.completed_quests.contains(&req.quest_id) {
        ch.completed_quests.push(req.quest_id);
    }

    let opts = state.options.read().clone();
    let (gain_exp, gain_gold, gain_gp) = state
        .game_data
        .quests
        .quests
        .get(&req.quest_id)
        .map(|q| {
            (
                (q.exp as f64 * opts.exp_multiplier) as i64,
                (q.gold as f64 * opts.gold_multiplier) as i64,
                (q.gp as f64 * opts.gp_multiplier) as i32,
            )
        })
        .unwrap_or((0, 0, 0));

    ch.exp += gain_exp;
    ch.gold += gain_gold;
    ch.gp += gain_gp;
    let (new_lv, _, _, _) = state
        .game_data
        .character
        .level_for_exp(ch.char_class, ch.exp);
    ch.level = new_lv;

    if let Some(&promo_class) = state.game_data.quests.promotions.get(&req.quest_id) {
        ch.char_class = promo_class;
    }
    let _ = state.db.save_character(&ch);

    let ack = QuestCompleteAck {
        result: 0,
        quest_id: req.quest_id,
        select_index: req.select_index,
        total: ch.gold,
        exp: gain_exp as i32,
        gp: gain_gp,
        ..Default::default()
    };
    sess.handle
        .send_event(QuestCompleteAck::OPCODE, &ack.to_bytes(), corr);

    if gain_exp > 0 {
        let exp_not = ChangeExpNot {
            exp_total: ch.exp as i32,
            basic_exp: gain_exp as i32,
            total_gain_exp: gain_exp as i32,
            ..Default::default()
        };
        sess.handle
            .send_event(ChangeExpNot::OPCODE, &exp_not.to_bytes(), 0);
    }
}

/// `2078 QuestGiveupReq` -> `2079 QuestGiveupAck`.
pub fn handle_quest_giveup(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let (Some(char_id), Ok(req)) = (sess.char_id, QuestGiveupReq::from_bytes(body)) else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id) {
        ch.active_quests.remove(&req.quest_id);
        let _ = state.db.save_character(&ch);
    }
    let ack = QuestGiveupAck {
        result: 0,
        quest_ids: vec![req.quest_id],
        ..Default::default()
    };
    sess.handle
        .send_event(QuestGiveupAck::OPCODE, &ack.to_bytes(), corr);
}
