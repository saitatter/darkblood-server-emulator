// SPDX-License-Identifier: AGPL-3.0-only
//! Character entity: creation defaults and its wire encodings (lobby entry, world details).

use std::collections::HashSet;

use darkblood_assets::GameData;
use darkblood_database::{CharacterAppearance, CharacterRecord, ItemRecord};
use darkblood_protocol::messages::character::{CharacterWorldDetails, LobbyCharacterEntry};
use darkblood_protocol::messages::inventory::DyeBlock;
use darkblood_protocol::messages::lobby::PageCharTemp;
use darkblood_protocol::proudnet::square_uid;

use super::inventory::{EQUIP_CONTAINER, INVENTORY_BAG_CONTAINER, equip_slot_for};
use super::progression::{mark_base_count, mark_base_wire, now_secs};
use crate::state::ServerState;

/// Character select page size: 3 pages x 6 models.
pub const CHAR_SLOTS: u8 = 18;
/// Pending deletion delay (UI_PUB_006: characters are held for 2 days).
pub const CHAR_DELETE_DELAY_SECS: i64 = 2 * 24 * 3600;

pub const KNIGHT: u8 = 1;
/// Stock Knight face and hair from the creation screen (promoted Knights keep them too).
pub const KNIGHT_FACE: u32 = 0x7e01_bf4a;
pub const KNIGHT_HAIR: u32 = 0xbc20_c6cc;

/// Default 24-byte `GameOption` block: 15 option booleans, two 0.5 sliders, `ShowHelmet`.
pub const DEFAULT_PLAY_OPTION: [u8; 24] = [
    1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 1, 1, 1, 1, 1, 0x00, 0x00, 0x00, 0x3f, 0x00, 0x00, 0x00, 0x3f, 0,
];

/// Seconds until a pending deletion completes (never negative).
pub fn delete_seconds_left(delete_time: i64) -> i64 {
    (delete_time - now_secs()).max(0)
}

/// Face and hair with the Knight fallback applied.
pub fn effective_appearance(ch: &CharacterRecord) -> (u32, u32) {
    let (mut face, mut hair) = (ch.appearance.face, ch.appearance.hair);
    if ch.char_class & 0x0f == KNIGHT {
        if face == 0 {
            face = KNIGHT_FACE;
        }
        if hair == 0 {
            hair = KNIGHT_HAIR;
        }
    }
    (face, hair)
}

/// A new character with its class's default equipment and first bag (`ensure_inventory`).
///
/// Equipment is the client's default set for the job (`DictItem:LoadDefaultEquipItem`),
/// worn in container 1; costume package entries (`C*`) are skipped and items without a
/// free equipment slot go to the starter bag.
pub fn new_character(
    gd: &GameData,
    account: &str,
    name: &str,
    char_class: u8,
    appearance: CharacterAppearance,
) -> CharacterRecord {
    let mut ch = CharacterRecord::new(0, account.to_owned(), name.trim().to_owned(), char_class);
    ch.appearance = appearance;
    let (face, hair) = effective_appearance(&ch);
    ch.appearance.face = face;
    ch.appearance.hair = hair;
    let gear: Vec<String> = gd
        .character
        .starter_equipment
        .get(&char_class)
        .cloned()
        .unwrap_or_default();
    let mut equipped = HashSet::new();
    for code in gear.iter().filter(|c| !c.starts_with('C')) {
        let uid = ch.alloc_item_uid();
        let (container, slot) = match equip_slot_for(code, &equipped) {
            Some(slot) => {
                equipped.insert(slot);
                (EQUIP_CONTAINER, slot)
            }
            None => {
                let used = ch
                    .items
                    .iter()
                    .filter(|i| i.container == INVENTORY_BAG_CONTAINER)
                    .count();
                (INVENTORY_BAG_CONTAINER, used as u8)
            }
        };
        ch.items
            .push(ItemRecord::new(uid, code, container, slot, 1));
    }
    crate::handlers::skills::ensure_base_life_skills(&mut ch);
    ch
}

fn guild_name(_state: &ServerState, ch: &CharacterRecord) -> String {
    ch.guild_name.clone()
}

/// Character select entry (`LobbyCharacterEntry`).
pub fn lobby_entry(ch: &CharacterRecord) -> LobbyCharacterEntry {
    let (face, hair) = effective_appearance(ch);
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
        face,
        hair,
        u2e: 7,
        join_layer_net_id: ch.join_layer_net_id,
        s49_a: s49.0,
        s49_b: s49.1,
        s49_c: s49.2,
        s53_a: s53.0,
        s53_b: s53.1,
        s53_c: s53.2,
        pending_delete: ch.delete_time.is_some(),
        delete_seconds_left: ch.delete_time.map_or(9, |t| delete_seconds_left(t) as u32),
        guild_uid: ch.guild_id.unwrap_or(-1),
        guild_grade: ch.guild_grade,
        bonus_rate: 1.0,
        bonus: 0,
        u6e: 15,
        ..Default::default()
    }
}

/// Character details (`CharacterWorldDetails`, 2007 / 5096) on town layer `layer_id`.
pub fn world_details(
    state: &ServerState,
    ch: &CharacterRecord,
    layer_id: u64,
) -> CharacterWorldDetails {
    let (face, hair) = effective_appearance(ch);
    let total_ap = super::progression::total_ap(&state.game_data, ch).max(0) as u32;
    let sp = ch.sp.max(0) as u32;
    let mut play_option = DEFAULT_PLAY_OPTION;
    if ch.play_options.len() == 24 {
        play_option.copy_from_slice(&ch.play_options);
    }
    let now = now_secs();
    let active_mark = ch.mark_active || ch.level >= 30;
    let mut base_cnt = ch.mark_base_count.max(mark_base_count(ch.level));
    if active_mark && base_cnt == 0 {
        base_cnt = 3;
    }
    let dye = |d: (u16, u32, u32)| DyeBlock {
        part: d.0,
        color: d.1,
        effect: d.2,
    };
    CharacterWorldDetails {
        body_sliders: ch.appearance.body_sliders.to_vec(),
        sp_values: vec![sp, sp],
        name: ch.name.clone(),
        char_id: ch.id as u64,
        guild_uid: ch.guild_id.unwrap_or(-1),
        char_id_2c: ch.id as u64,
        char_class: ch.char_class,
        face,
        hair,
        u2e: 7,
        level: ch.level.min(255) as u8,
        exp: ch.exp.max(0) as u32,
        gold: ch.gold.max(0) as u64,
        total_ap,
        stress: ch.stress,
        stress_week: ch.stress_week,
        stress_pcb: ch.stress_pcb,
        play_option,
        join_layer_net_id: layer_id,
        tutorial_cleared: ch.tutorial_cleared,
        rebirth_coins: ch.rebirth_coins,
        daily_rebirth_recv: ch.daily_rebirth_recv,
        hair_dye: dye(ch.hair_dye),
        skin_dye: dye(ch.skin_dye),
        dual_skill_index: ch.dual_skill_index,
        dual_skill_remain_sec: (ch.dual_skill_expire - now).max(0) as u64,
        active_mark,
        mark_base_count: mark_base_wire(base_cnt),
        mark_bonus_count: ch.mark_bonus_count,
        // Persisted client state restored at login (recovered fields).
        guide_donelist: ch.guide_donelist.clone(),
        guide_waitlist: ch.guide_waitlist.clone(),
        roulette_points: ch.roulette_points,
        main_spirit_stone_item_id: ch.main_spirit_stone_item_id,
        greeting: ch.greeting.clone(),
        ..Default::default()
    }
}

/// Town peer spawn record (`5027 JoinLayerNot`).
pub fn page_char_temp(
    state: &ServerState,
    ch: &CharacterRecord,
    square_id: u32,
    pos: (f32, f32, f32),
) -> PageCharTemp {
    PageCharTemp {
        char_id: ch.id,
        x: pos.0,
        y: pos.1,
        z: pos.2,
        name: ch.name.clone(),
        char_class: ch.char_class,
        level: i64::from(ch.level),
        guild_uid: ch.guild_id.unwrap_or(-1),
        guild_name: guild_name(state, ch),
        server_bits: square_uid(u64::from(square_id)),
    }
}

/// `5096 UpdateCharInfoNot` for a town peer.
pub fn update_char_info_not(
    state: &ServerState,
    ch: &CharacterRecord,
    layer_id: u64,
) -> darkblood_protocol::messages::system::UpdateCharInfoNot {
    darkblood_protocol::messages::system::UpdateCharInfoNot {
        character: world_details(state, ch, layer_id),
        guild_name: guild_name(state, ch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn starter_gear_and_knight_appearance() {
        let gd =
            GameData::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")).unwrap();
        let w = new_character(
            &gd,
            "acc",
            " WarriorOne ",
            0,
            CharacterAppearance::default(),
        );
        assert_eq!(w.name, "WarriorOne");
        assert!(w.items.iter().any(|i| i.container == EQUIP_CONTAINER));
        assert!(
            w.items
                .iter()
                .any(|i| i.code == "Waxew0000" && i.container == INVENTORY_BAG_CONTAINER),
            "a single-weapon class keeps its alternate weapon in the bag"
        );
        assert!(!w.items.iter().any(|i| i.code.starts_with('C')));
        let k = new_character(&gd, "acc", "Knight", KNIGHT, CharacterAppearance::default());
        assert_eq!(
            (k.appearance.face, k.appearance.hair),
            (KNIGHT_FACE, KNIGHT_HAIR)
        );
    }
}
