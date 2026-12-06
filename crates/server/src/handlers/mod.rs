// SPDX-License-Identifier: AGPL-3.0-only
//! Domain packet handlers for `darkblood-server`.

pub mod arena;
pub mod commerce;
pub mod dungeon;
pub mod gm;
pub mod guild;
pub mod inventory;
pub mod lobby;
pub mod parity;
pub mod pets;
pub mod quests;
pub mod social;

pub use arena::events as arena_events;
pub use gm::native as gm_ext;
pub use inventory::crafting as inventory_ext;
pub use lobby::square;
pub use parity::extended;
pub use parity::secondary as parity_ext;
pub use pets as pets_life;
pub use quests::skills;
pub use social::ext as social_guild_ext;

use std::sync::Arc;

use darkblood_database::CharacterRecord;
use darkblood_protocol::messages::character::{CharacterWorldDetails, LobbyCharacterEntry};
use darkblood_protocol::messages::inventory::DyeBlock;
use darkblood_protocol::messages::lobby::{LeaveLayerNot, PageCharTemp};
use darkblood_protocol::messages::skills::{LearnedSkill, QuickSlot};
use darkblood_protocol::proudnet::PEER_SERVER_BITS;
use darkblood_protocol::types::{EQUIPPED_CONTAINER, layer_net_id};

use crate::state::ServerState;

pub const CHAR_SLOTS: u8 = 18;

/// Default 24-byte `GameOption` block (matches Python `Character.DEFAULT_PLAY_OPTION`).
/// Enables party invites, trade/guild, whisper, 0.5f sliders, and helmet display.
const DEFAULT_PLAY_OPTION: [u8; 24] = [
    1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 1, 1, 1, 1, 1, // 15 option booleans
    0x00, 0x00, 0x00, 0x3f, // 0.5f32
    0x00, 0x00, 0x00, 0x3f, // 0.5f32
    0,    // ShowHelmet
];

/// Build a `LobbyCharacterEntry` from a persisted `CharacterRecord`.
pub fn build_lobby_entry(ch: &CharacterRecord) -> LobbyCharacterEntry {
    let s49 = if ch.hair_dye == (0, 0, 0) {
        (23, 25, 27)
    } else {
        ch.hair_dye
    };
    let s53 = if ch.skin_dye == (0, 0, 0) {
        (29, 31, 33)
    } else {
        ch.skin_dye
    };
    LobbyCharacterEntry {
        body_sliders: ch.appearance.body_sliders.to_vec(),
        char_id: ch.id as u64,
        level: ch.level.min(255) as u8,
        char_class: ch.char_class,
        name: ch.name.clone(),
        face: ch.appearance.face,
        hair: ch.appearance.hair,
        u2e: 7,
        join_layer_net_id: layer_net_id(&ch.square, ch.layer),
        s49_a: s49.0,
        s49_b: s49.1,
        s49_c: s49.2,
        s53_a: s53.0,
        s53_b: s53.1,
        s53_c: s53.2,
        pending_delete: ch.delete_time.is_some(),
        delete_seconds_left: if ch.delete_time.is_some() { 0 } else { 9 },
        guild_uid: ch.guild_id.unwrap_or(-1),
        bonus_rate: 1.0,
        u6e: 15,
        ..Default::default()
    }
}

/// Build `CharacterWorldDetails` for `2007 SelectCharacterAck`.
pub fn build_world_details(state: &ServerState, ch: &CharacterRecord) -> CharacterWorldDetails {
    let total_ap = state.game_data.character.total_ap(ch.level).max(0) as u32;
    let remaining_ap = total_ap.saturating_sub(ch.sp_spent.max(0) as u32);
    let mut play_option = DEFAULT_PLAY_OPTION;
    if ch.play_options.len() == 24 {
        play_option.copy_from_slice(&ch.play_options);
    }

    CharacterWorldDetails {
        body_sliders: ch.appearance.body_sliders.to_vec(),
        sp_values: vec![remaining_ap, remaining_ap],
        name: ch.name.clone(),
        char_id: ch.id as u64,
        guild_uid: ch.guild_id.unwrap_or(-1),
        char_id_2c: ch.id as u64,
        char_class: ch.char_class,
        face: ch.appearance.face,
        hair: ch.appearance.hair,
        u2e: 7,
        level: ch.level.min(255) as u8,
        exp: ch.exp.max(0) as u32,
        gold: ch.gold.max(0) as u64,
        total_ap,
        play_option,
        join_layer_net_id: layer_net_id(&ch.square, ch.layer),
        tutorial_cleared: ch.tutorial_cleared,
        rebirth_coins: ch.rebirth_coins,
        hair_dye: DyeBlock {
            part: ch.hair_dye.0,
            color: ch.hair_dye.1,
            effect: ch.hair_dye.2,
        },
        skin_dye: DyeBlock {
            part: ch.skin_dye.0,
            color: ch.skin_dye.1,
            effect: ch.skin_dye.2,
        },
        active_mark: ch.level >= 30,
        mark_base_count: match ch.level {
            50.. => 3,
            40..=49 => 2,
            30..=39 => 1,
            _ => 0,
        },
        greeting: ch.greeting.clone(),
        ..Default::default()
    }
}

/// Build a `PageCharTemp` town peer spawn record.
pub fn build_page_char_temp(state: &ServerState, ch: &CharacterRecord) -> PageCharTemp {
    let guild_name = ch
        .guild_id
        .and_then(|gid| state.db.get_guild(gid).ok().flatten())
        .map(|g| g.name)
        .unwrap_or_default();
    PageCharTemp {
        char_id: ch.id,
        x: 0.0,
        y: 0.0,
        z: 0.0,
        name: ch.name.clone(),
        char_class: ch.char_class,
        level: i64::from(ch.level),
        guild_uid: ch.guild_id.unwrap_or(0),
        guild_name,
        server_bits: PEER_SERVER_BITS,
    }
}

/// Build learned skills map for `2007`.
pub fn build_learned_skills(ch: &CharacterRecord) -> std::collections::BTreeMap<u16, LearnedSkill> {
    ch.skills
        .iter()
        .map(|(&idx, &lv)| {
            (
                idx,
                LearnedSkill {
                    skill_index: idx,
                    level: lv as u8,
                    ..Default::default()
                },
            )
        })
        .collect()
}

/// Build quickslot vector for `2007`.
pub fn build_quickslots(ch: &CharacterRecord) -> Vec<QuickSlot> {
    ch.quickslots
        .iter()
        .map(|q| QuickSlot {
            r#type: q.kind,
            slot: q.slot,
            ref_id: q.ref_id,
            ref_uid: q.ref_uid,
        })
        .collect()
}

/// Collect worn items (container == 1) across a character list for `2009 CharListAck`.
pub fn collect_worn_items(chars: &[CharacterRecord]) -> Vec<darkblood_protocol::types::Item> {
    let mut out = Vec::new();
    for ch in chars {
        for it in &ch.items {
            if it.container == EQUIPPED_CONTAINER {
                out.push(it.to_wire(ch.id));
            }
        }
    }
    out
}

/// Clean up world presence, rooms, and arena memberships when a game connection closes.
pub fn on_disconnect(state: &Arc<ServerState>, char_id: i64, host_id: u32) {
    let departed = {
        let mut online = state.online.write();
        if online
            .get(&char_id)
            .is_some_and(|p| p.handle.host_id == host_id)
        {
            online.remove(&char_id)
        } else {
            None
        }
    };

    if let Some(p) = departed {
        let leave = LeaveLayerNot {
            result: 0,
            char_uid: char_id,
        };
        state.broadcast_layer(
            &p.square,
            p.layer,
            LeaveLayerNot::OPCODE,
            &leave.to_bytes(),
            Some(char_id),
        );
    }

    // Remove from dungeon room if present
    if let Some(room_id) = state.char_room.lock().remove(&char_id) {
        let mut rooms = state.dungeon_rooms.lock();
        if let Some(room) = rooms.get_mut(&room_id) {
            room.members.retain(|&m| m != char_id);
            if room.members.is_empty() {
                rooms.remove(&room_id);
            } else if room.host_id == char_id {
                room.host_id = room.members[0];
            }
        }
    }

    // Remove from arena room if present
    if let Some(room_id) = state.char_arena_room.lock().remove(&char_id) {
        let mut rooms = state.arena_rooms.lock();
        if let Some(room) = rooms.get_mut(&room_id) {
            room.members.retain(|&m| m != char_id);
            room.ready.remove(&char_id);
            if room.members.is_empty() {
                rooms.remove(&room_id);
            } else if room.host_id == char_id {
                room.host_id = room.members[0];
            }
        }
    }

    // Remove personal stall
    state.stalls.lock().remove(&char_id);
}
