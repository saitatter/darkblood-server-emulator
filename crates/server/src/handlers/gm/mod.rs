// SPDX-License-Identifier: AGPL-3.0-only
//! GM cheats (`eEGS_CHEAT_*`, enabled by `[server] gm_mode = 1`): the client's console commands
//! on the character, items, guilds, arena, other players, quests and dungeons. The launcher
//! bridge commands are in [`bridge`].

pub mod bridge;

pub use bridge::execute_gm_command;

mod character;
use character::handle_character;
mod items;
use items::handle_items;
mod world;
use world::handle_world;
mod quests;
use quests::handle_quests;

use std::collections::BTreeMap;

use darkblood_database::CharacterRecord;
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::character::ArenaGradeInfo;
use darkblood_protocol::messages::commerce::DepotShareExpireTimeAddNot;
use darkblood_protocol::messages::gm::*;
use darkblood_protocol::messages::inventory::ItemUpgradeAck;
use darkblood_protocol::messages::quests::{
    QuestCompleteAck, QuestObjective, QuestStartAck, QuestUpdateNot,
};
use darkblood_protocol::messages::skills::InitSkillNot;
use darkblood_protocol::messages::system::RebirthCoinChangeNot;
use darkblood_protocol::proudnet::square_uid;
use darkblood_protocol::results;
use darkblood_protocol::types::UPDATE_OWNER;

use crate::game::character::world_details;
use crate::game::gm::*;
use crate::game::progression::{level_up_not, now_secs, rune_slate_notices};
use crate::handlers::lobby::select::learned_skill_map;
use crate::handlers::pets::cards::{grant_monster_card, monster_card_code};
use crate::handlers::pets::rules::{consume_pet_energy, pet_for_feeding, pet_max_energy};
use crate::handlers::skills::reset_proficiency;
use crate::state::{OnlinePlayer, ServerState};
use crate::transport::GameSession;

/// Proficiency slots the client tracks.
const PROFICIENCY_SLOTS: usize = 10;

fn current(state: &ServerState, sess: &GameSession) -> Option<CharacterRecord> {
    state.db.get_character(sess.char_id?).ok().flatten()
}

fn save(state: &ServerState, ch: &CharacterRecord) {
    let _ = state.db.save_character(ch);
}

/// An online player by name (case-insensitive).
fn online_by_name(state: &ServerState, nick: &str) -> Option<OnlinePlayer> {
    let nick = nick.trim().to_lowercase();
    state
        .online
        .read()
        .values()
        .find(|p| p.name.to_lowercase() == nick)
        .cloned()
}

/// Run `f` on the session's character and save it; `None` without a character.
fn with_char<T>(
    state: &ServerState,
    sess: &GameSession,
    f: impl FnOnce(&mut CharacterRecord) -> T,
) -> Option<T> {
    let mut ch = current(state, sess)?;
    let out = f(&mut ch);
    save(state, &ch);
    Some(out)
}

pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    handle_character(state, sess, opcode, corr, body)
        || handle_items(state, sess, opcode, corr, body)
        || handle_world(state, sess, opcode, corr, body)
        || handle_quests(state, sess, opcode, corr, body)
}
