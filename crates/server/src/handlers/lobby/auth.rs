// SPDX-License-Identifier: AGPL-3.0-only
//! Frontend auth, server/channel selection, character list/create/delete/select, and tutorial exit.

use std::collections::BTreeMap;
use std::net::Ipv4Addr;
use std::sync::Arc;

use darkblood_database::{CharacterAppearance, DbError};
use darkblood_protocol::messages::lobby::{
    AuthenticateGameUserAck, ChannelSquare, CharListAck, CharSlotExtendAck,
    CheatSystemDeleteCharacterAck, CheatSystemDeleteCharacterReq, CreateCharacterAck,
    CreateCharacterReq, DbListAck, DeleteCharacterAck, DeleteCharacterReq, DepotInfo,
    DepotSlotInfo, GameServer, ImpliedJoinLayerReq, JoinSquareAck, JoinSquareReq,
    KnockSquareListAck, RelayAddressNot, SelectCharacterAck, SelectCharacterReq, SquareListAck,
    UndeleteCharacterAck,
};
use darkblood_protocol::messages::pets::{PetInfo, RidingInfo};
use darkblood_protocol::messages::quests::{
    ClearTutorialAck, ClearTutorialReq, QuestHistoryNot, WaypointData,
};
use darkblood_protocol::messages::system::AchieveEntry;
use darkblood_protocol::proudnet::square_uid;
use darkblood_protocol::types::{ActiveQuest, DEPOT_CONTAINER, UPDATE_OWNER};

use crate::handlers::{
    CHAR_SLOTS, build_learned_skills, build_lobby_entry, build_quickslots, build_world_details,
    collect_worn_items, delete_seconds_left,
};
use crate::state::{OnlinePlayer, ServerState};
use crate::transport::GameSession;

const CHAR_DELETE_DELAY_SECS: i64 = 2 * 24 * 3600;

pub const OPCODE_AUTH_REQ: u32 = 5386;
pub const OPCODE_DB_LIST_REQ: u32 = 2402;
pub const OPCODE_SERVER_LIST_REQ: u32 = 2001;
pub const OPCODE_CHANNEL_LIST_REQ: u32 = 2021;
pub const OPCODE_CHAR_LIST_REQ: u32 = 2008;
pub const OPCODE_UNDELETE_CHAR_REQ: u32 = 2246;

/// `5386` Steam/account authentication -> `5020 AuthenticateGameUserAck` + `2004 DbListAck`.
pub fn handle_auth(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let account = extract_account_from_ticket(body).unwrap_or_else(|| "OfflinePlayer".to_owned());
    let acc = state
        .db
        .ensure_account(&account)
        .unwrap_or_else(|_| darkblood_database::AccountRecord::new(1, account.clone()));

    sess.account = Some(acc.name.clone());
    sess.account_uid = acc.uid;

    let opts = state.options.read().clone();
    let ack = AuthenticateGameUserAck {
        result: 0,
        account_uid: acc.uid as u64,
        account: acc.name.clone(),
        account_id: 0,
        auth_level: if opts.gm_mode { 1 } else { 0 },
        adult_user: opts.adult_content,
        year: 2026,
        month: 12,
        day: 7,
        hour: 12,
        minute: 0,
        second: 0,
    };
    sess.handle
        .send_event(AuthenticateGameUserAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2402` (`eEGS_DB_LIST_GET_REQ`) -> `2403` (`DbListAck`).
pub fn handle_db_list(state: &Arc<ServerState>, sess: &GameSession, corr: u64) {
    let account = sess.account.as_deref().unwrap_or("OfflinePlayer");
    let char_count = state
        .db
        .list_characters(account)
        .map(|c| c.len())
        .unwrap_or(0) as u16;
    let mut servers = BTreeMap::new();
    servers.insert(
        1,
        GameServer {
            name: "Offline".to_owned(),
            u16: char_count,
            u64: 0,
            flag_a: false,
            flag_b: false,
            flag_c: true,
        },
    );
    let list = DbListAck { result: 0, servers };
    sess.handle
        .send_event(DbListAck::OPCODE, &list.to_bytes(), corr);
}

/// `2001` Knock server -> `2002 KnockSquareListAck`.
pub fn handle_knock_server(sess: &mut GameSession, corr: u64) {
    let ack = KnockSquareListAck { result: 0 };
    sess.handle
        .send_event(KnockSquareListAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2021` Channel/square list -> `2022 SquareListAck`.
pub fn handle_channel_list(sess: &mut GameSession, corr: u64) {
    let ack = SquareListAck {
        result: 0,
        squares: vec![ChannelSquare {
            square_id: 1,
            name: "Channel 1".to_owned(),
            a: 0,
            load: 100,
            c: 0,
        }],
    };
    sess.handle
        .send_event(SquareListAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5028 JoinSquareReq` -> `5029 JoinSquareAck` + `5134 RelayAddressNot`.
pub fn handle_join_square(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let sq = JoinSquareReq::from_bytes(body)
        .map(|r| r.square_id)
        .unwrap_or_else(|_| square_uid(1));
    sess.channel_id = (sq & 0xffff_ffff) as u32;
    let ack = JoinSquareAck {
        result: 0,
        square_id: sq,
    };
    sess.handle
        .send_event(JoinSquareAck::OPCODE, &ack.to_bytes(), corr);
    let relay = RelayAddressNot {
        ip: Ipv4Addr::LOCALHOST,
        port: state.relay_port,
    };
    sess.handle
        .send_event(RelayAddressNot::OPCODE, &relay.to_bytes(), 0);
}

/// `2008` Character list -> `2009 CharListAck`.
pub fn handle_char_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let account = sess.account.as_deref().unwrap_or("OfflinePlayer");
    let now = unix_now();
    for ch in state.db.list_characters(account).unwrap_or_default() {
        if let Some(dt) = ch.delete_time
            && dt <= now
        {
            let _ = state.db.delete_character(ch.id);
        }
    }
    send_char_list(state, sess, corr);
}

pub fn send_char_list(state: &Arc<ServerState>, sess: &GameSession, corr: u64) {
    let account = sess.account.as_deref().unwrap_or("OfflinePlayer");
    let chars = state.db.list_characters(account).unwrap_or_default();
    let entries = chars.iter().map(build_lobby_entry).collect();
    let worn = collect_worn_items(&chars);
    let ack = CharListAck {
        result: 0,
        characters: entries,
        worn_items: worn,
        slots: CHAR_SLOTS,
    };
    sess.handle
        .send_event(CharListAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2012 CreateCharacterReq` -> `2013 CreateCharacterAck` + `2009 CharListAck`.
pub fn handle_create_character(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Ok(req) = CreateCharacterReq::from_bytes(body) else {
        return;
    };
    let account = sess.account.as_deref().unwrap_or("OfflinePlayer");
    let appearance = CharacterAppearance {
        body_sliders: req.body_sliders,
        face: req.face,
        hair: req.hair,
        extra: req.extra,
    };

    match state.db.create_character(
        account,
        &req.name,
        req.char_class,
        appearance,
        Some(&state.game_data),
    ) {
        Ok(ch) => {
            let ack = CreateCharacterAck {
                result: 0,
                character: build_lobby_entry(&ch),
            };
            sess.handle
                .send_event(CreateCharacterAck::OPCODE, &ack.to_bytes(), corr);
            // 2013 adds the new model; 2009 applies its worn-item previews (matching Python).
            send_char_list(state, sess, corr);
        }
        Err(DbError::DuplicateName(_)) => {
            let ack = CreateCharacterAck {
                result: 16, // JERI_NICK_02
                ..Default::default()
            };
            sess.handle
                .send_event(CreateCharacterAck::OPCODE, &ack.to_bytes(), corr);
        }
        Err(err) => {
            tracing::warn!(%err, account, name = %req.name, "create_character failed");
            let ack = CreateCharacterAck {
                result: 1,
                ..Default::default()
            };
            sess.handle
                .send_event(CreateCharacterAck::OPCODE, &ack.to_bytes(), corr);
        }
    }
}

/// `2014 DeleteCharacterReq` -> `2015 DeleteCharacterAck` (48h pending deletion).
pub fn handle_delete_character(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Ok(req) = DeleteCharacterReq::from_bytes(body) else {
        return;
    };
    let mut complete_time = 0u32;
    let result = if let Ok(Some(mut ch)) = state.db.get_character(req.char_uid) {
        if ch.delete_time.is_none() {
            ch.delete_time = Some(unix_now() + CHAR_DELETE_DELAY_SECS);
            let _ = state.db.save_character(&ch);
        }
        if let Some(dt) = ch.delete_time {
            complete_time = delete_seconds_left(dt);
        }
        0
    } else {
        1
    };
    let ack = DeleteCharacterAck {
        result,
        char_uid: req.char_uid,
        complete_time: complete_time as i32,
    };
    sess.handle
        .send_event(DeleteCharacterAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2006 SelectCharacterReq` -> `2007 SelectCharacterAck` + `5134 RelayAddressNot`.
pub fn handle_select_character(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let Ok(req) = SelectCharacterReq::from_bytes(body) else {
        return;
    };
    let Some(mut ch) = state.db.get_character(req.char_id as i64).ok().flatten() else {
        let ack = SelectCharacterAck {
            result: 1,
            ..Default::default()
        };
        sess.handle
            .send_event(SelectCharacterAck::OPCODE, &ack.to_bytes(), corr);
        return;
    };

    // Refresh daily free rebirth coin counter and ensure BaseSupply=1 life skills (9005/9006/9009).
    let mut dirty = false;
    let today = current_utc_day_string();
    if ch.daily_rebirth_day != today {
        ch.daily_rebirth_day = today;
        ch.daily_rebirth_recv = 0;
        dirty = true;
    }
    if crate::handlers::skills::ensure_base_life_skills(&mut ch) {
        dirty = true;
    }
    if dirty {
        let _ = state.db.save_character(&ch);
    }

    // Release previous character if switching on the same connection.
    if let Some(prev_id) = sess.char_id
        && prev_id != ch.id
    {
        crate::handlers::on_disconnect(state, prev_id, sess.handle.host_id);
    }

    sess.char_id = Some(ch.id);
    let account = sess.account.clone().unwrap_or_else(|| ch.account.clone());

    state.online.write().insert(
        ch.id,
        OnlinePlayer {
            char_id: ch.id,
            account: account.clone(),
            name: ch.name.clone(),
            char_class: ch.char_class,
            level: ch.level,
            square: ch.square.clone(),
            layer: ch.layer,
            channel_id: sess.channel_id,
            client_port: sess.client_port,
            handle: sess.handle.clone(),
        },
    );

    let account_chars = state.db.list_characters(&account).unwrap_or_default();
    let acc_record = state.db.ensure_account(&account).ok();
    let depot_gold = acc_record.as_ref().map(|a| a.depot_ar).unwrap_or(0);
    let mut depots = BTreeMap::new();
    for entry in &account_chars {
        let depot_items = entry
            .items
            .iter()
            .filter(|i| i.container == DEPOT_CONTAINER)
            .map(|i| i.to_wire(entry.id))
            .collect();
        depots.insert(
            entry.id,
            DepotInfo {
                char_uid: entry.id,
                gold: if entry.id == ch.id { depot_gold } else { 0 },
                char_name: entry.name.clone(),
                items: depot_items,
                slots: vec![DepotSlotInfo::default(), DepotSlotInfo::default()],
                share_expire_time: 0,
            },
        );
    }
    let achieve_divisions: BTreeMap<u32, i64> = ch
        .achievements
        .iter()
        .map(|(&div, &val)| (div as u32, val))
        .collect();
    let achieve_completed: BTreeMap<u32, AchieveEntry> = ch
        .completed_achievements
        .iter()
        .map(|&hash| (hash, AchieveEntry::default()))
        .collect();
    let active_quests: Vec<ActiveQuest> = ch.active_quests.values().map(|q| q.to_wire()).collect();
    let cash_items = acc_record
        .as_ref()
        .map(|a| a.cash_items.clone())
        .unwrap_or_default();
    let pet_depot_slots = vec![darkblood_protocol::messages::lobby::PetDepotSlotInfo::default(); 4];
    let proficiencies = if ch.proficiencies.len() == 10 {
        ch.proficiencies.clone()
    } else {
        vec![0.0; 10]
    };
    let waypoints: BTreeMap<u64, WaypointData> = ch
        .waypoints
        .iter()
        .map(|&lid| {
            (
                lid,
                WaypointData {
                    layer_net_id: lid,
                    ..Default::default()
                },
            )
        })
        .collect();
    let pets: BTreeMap<i64, PetInfo> = ch
        .pets
        .iter()
        .map(|p| {
            let code = if p.pet_code.is_empty() {
                "PetCall001"
            } else {
                &p.pet_code
            };
            (
                p.uid,
                PetInfo {
                    pet_uid: p.uid,
                    pet_id: darkblood_protocol::hashing::jhash(code),
                    level: p.level.min(255) as u8,
                    exp: p.exp as i32,
                    satiety: p.satiety.clamp(i16::MIN as i32, i16::MAX as i32) as i16,
                    name: if p.name.is_empty() {
                        "Pet".to_owned()
                    } else {
                        p.name.clone()
                    },
                    is_cash_food: false,
                    slot: p.slot,
                    skills: p.skills.clone(),
                    ..Default::default()
                },
            )
        })
        .collect();
    let summoned_pet_uid = ch
        .summoned_pet
        .or_else(|| ch.pets.iter().find(|p| p.slot == -1).map(|p| p.uid))
        .unwrap_or(0);
    let pet_summoned = ch.summoned_pet.is_some();
    let ridings: BTreeMap<u32, RidingInfo> = ch
        .ridings
        .iter()
        .map(|(code, &remain)| {
            let id = darkblood_protocol::hashing::jhash(code);
            (
                id,
                RidingInfo {
                    riding_id: id,
                    remain_sec: remain.max(0),
                    ..Default::default()
                },
            )
        })
        .collect();
    let bulk_sell_equipment: BTreeMap<i16, bool> = ch
        .bulk_sell_options
        .iter()
        .map(|(&k, &v)| (k as i16, v))
        .collect();
    let bulk_sell_items: Vec<i32> = ch.bulk_sell_custom.iter().map(|&v| v as i32).collect();
    let quest_special_info = ch
        .temp_skills
        .as_ref()
        .filter(|ts| !ts.skills.is_empty() && ch.active_quests.contains_key(&ts.quest_id))
        .map(
            |ts| darkblood_protocol::messages::quests::QuestSpecialInfo {
                action_type: 1,
                skill_1_index: ts.target_class,
                skill_1_value: i32::from(ts.skills[0]),
                skill_2_index: ts.skills.get(1).map(|&v| i32::from(v)).unwrap_or(-1),
                skill_2_value: ts.quest_id as i32,
            },
        )
        .unwrap_or_default();
    let ack = SelectCharacterAck {
        result: 0,
        proficiencies,
        character: build_world_details(state, &ch),
        depots,
        bags: ch.bags.iter().map(|b| b.to_wire()).collect(),
        items: ch
            .items
            .iter()
            .filter(|i| i.container != DEPOT_CONTAINER)
            .map(|i| i.to_wire(ch.id))
            .collect(),
        quickslots: build_quickslots(&ch),
        skills: build_learned_skills(&ch),
        active_quests,
        quest_special_info,
        custom_keys: ch.custom_keys.clone(),
        achieve_divisions,
        achieve_completed,
        waypoints,
        learned_proficiencies: crate::handlers::skills::learned_proficiencies_for_char(&ch),
        cash_items,
        ridings,
        pets,
        summoned_pet_uid,
        pet_summoned,
        pet_depot_slots,
        bulk_sell_equipment,
        bulk_sell_items,
        citadel_play_count: ch.citadel_play_count as i16,
        ..Default::default()
    };
    sess.handle
        .send_event(SelectCharacterAck::OPCODE, &ack.to_bytes(), corr);

    // 2410 QuestHistoryNot initializes the client's quest manager so town NPCs show questlines.
    let history = QuestHistoryNot {
        quest_ids: ch.completed_quests.clone(),
        weekly: false,
    };
    sess.handle
        .send_event(QuestHistoryNot::OPCODE, &history.to_bytes(), 0);

    let relay = RelayAddressNot {
        ip: Ipv4Addr::LOCALHOST,
        port: state.relay_port,
    };
    sess.handle
        .send_event(RelayAddressNot::OPCODE, &relay.to_bytes(), 0);
}

/// `2082 ClearTutorialReq` -> `2083 ClearTutorialAck`.
pub fn handle_clear_tutorial(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let completed = ClearTutorialReq::from_bytes(body)
        .map(|r| r.completed)
        .unwrap_or(false);
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(mut ch) = state.db.get_character(char_id).ok().flatten() else {
        return;
    };

    if !ch.tutorial_cleared {
        ch.tutorial_cleared = true;
        let mode = if completed { "complete" } else { "skip" };
        if let Some(rewards) = state.game_data.character.tutorial_rewards.get(mode) {
            let mut next_slot = ch
                .items
                .iter()
                .filter(|i| i.container == 3)
                .map(|i| i.slot)
                .max()
                .map(|s| s.saturating_add(1))
                .unwrap_or(0);
            for r in rewards {
                let uid = ch.alloc_item_uid();
                let rec = darkblood_database::ItemRecord {
                    uid,
                    code: r.item_code.clone(),
                    container: 3,
                    slot: next_slot,
                    count: r.count,
                    durability: state.game_data.items.max_durability(&r.item_code),
                    upgrade: 0xffff,
                    quality: 0,
                    rand_attrs: Vec::new(),
                    dyes: Vec::new(),
                };
                next_slot = next_slot.saturating_add(1);
                ch.items.push(rec);
            }
        }
        let _ = state.db.save_character(&ch);
    }

    // Resend the full inventory (including worn gear) so starter armor renders
    // immediately on town transition without relogging.
    let elements = ch.items.iter().map(|i| i.to_wire(UPDATE_OWNER)).collect();
    let ack = ClearTutorialAck {
        result: 0,
        elements,
    };
    sess.handle
        .send_event(ClearTutorialAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2246` Undelete character -> `2247 UndeleteCharacterAck`.
pub fn handle_undelete_character(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let mut r = darkblood_protocol::jser::JSerReader::new(body);
    if r.peek(4) == darkblood_protocol::jser::REQUEST_HEADER_BYTES {
        let _ = r.read_u32();
    }
    let char_uid = r.read_i64().unwrap_or(0);
    let result = if let Ok(Some(mut ch)) = state.db.get_character(char_uid) {
        ch.delete_time = None;
        let _ = state.db.save_character(&ch);
        0
    } else {
        1
    };
    let ack = UndeleteCharacterAck { result, char_uid };
    sess.handle
        .send_event(UndeleteCharacterAck::OPCODE, &ack.to_bytes(), corr);
}

/// `CheatSystemDeleteCharacterReq` -> `CheatSystemDeleteCharacterAck`.
pub fn handle_cheat_system_delete_character(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = CheatSystemDeleteCharacterReq::from_bytes(body).unwrap_or_default();
    let ok = state.db.delete_character(req.char_uid).unwrap_or(false);
    if ok && sess.char_id == Some(req.char_uid) {
        crate::handlers::on_disconnect(state, req.char_uid, sess.handle.host_id);
        sess.char_id = None;
    }
    let ack = CheatSystemDeleteCharacterAck {
        result: if ok { 0 } else { 1 },
        char_uid: req.char_uid,
    };
    sess.handle
        .send_event(CheatSystemDeleteCharacterAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2441 CharSlotExtendReq` -> `2442 CharSlotExtendAck`.
pub fn handle_char_slot_extend(sess: &mut GameSession, corr: u64) {
    let ack = CharSlotExtendAck {
        result: 0,
        limit_create_char: CHAR_SLOTS,
        items: Vec::new(),
    };
    sess.handle
        .send_event(CharSlotExtendAck::OPCODE, &ack.to_bytes(), corr);
}

/// `5128 ImpliedJoinLayerReq` -> `5031 JoinLayerAck`.
pub fn handle_implied_join_layer(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = ImpliedJoinLayerReq::from_bytes(body).unwrap_or_default();
    let join = darkblood_protocol::messages::lobby::JoinLayerReq {
        layer_net_id: req.layer_net_id as u64,
        ..Default::default()
    };
    crate::handlers::square::handle_join_layer(state, sess, corr, &join.to_bytes());
}

/// Extract `DBACC:<account>;` from the 5386 auth ticket bytes, if present.
fn extract_account_from_ticket(body: &[u8]) -> Option<String> {
    let marker = b"DBACC:";
    let pos = body.windows(marker.len()).position(|w| w == marker)?;
    let rest = &body[pos + marker.len()..];
    let end = rest
        .iter()
        .position(|&b| b == b';' || b == 0)
        .unwrap_or(rest.len());
    let name = std::str::from_utf8(&rest[..end]).ok()?.trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_owned())
    }
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn current_utc_day_string() -> String {
    let days = unix_now() / 86_400;
    format!("day-{days}")
}
