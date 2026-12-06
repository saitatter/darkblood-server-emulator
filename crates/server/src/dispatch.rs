// SPDX-License-Identifier: AGPL-3.0-only
//! Typed opcode dispatcher routing incoming `JEvent`s to domain handlers.

use std::sync::Arc;

use darkblood_protocol::messages::{arena, dungeon, fishing, inventory, lobby, mail, party, quests, skills, social};
use tracing::debug;

use crate::handlers;
use crate::state::ServerState;
use crate::transport::GameSession;

pub fn dispatch_event(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) {
    match opcode {
        // Lobby & Auth
        handlers::lobby::OPCODE_AUTH_REQ => handlers::lobby::handle_auth(state, sess, corr, body),
        handlers::lobby::OPCODE_SERVER_LIST_REQ => handlers::lobby::handle_knock_server(sess, corr),
        handlers::lobby::OPCODE_CHANNEL_LIST_REQ => handlers::lobby::handle_channel_list(sess, corr),
        lobby::JoinSquareReq::OPCODE => handlers::lobby::handle_join_square(sess, corr, body),
        handlers::lobby::OPCODE_CHAR_LIST_REQ => handlers::lobby::handle_char_list(state, sess, corr),
        lobby::CreateCharacterReq::OPCODE => {
            handlers::lobby::handle_create_character(state, sess, corr, body)
        }
        lobby::DeleteCharacterReq::OPCODE => {
            handlers::lobby::handle_delete_character(state, sess, corr, body)
        }
        lobby::SelectCharacterReq::OPCODE => {
            handlers::lobby::handle_select_character(state, sess, corr, body)
        }
        quests::ClearTutorialReq::OPCODE => {
            handlers::lobby::handle_clear_tutorial(state, sess, corr, body)
        }

        // Square & Town Presence
        lobby::JoinLayerReq::OPCODE => handlers::square::handle_join_layer(state, sess, corr, body),
        handlers::square::OPCODE_LEAVE_SQUARE_REQ | handlers::square::OPCODE_LEAVE_LAYER_REQ => {
            handlers::square::handle_leave_square(state, sess, opcode, corr)
        }
        handlers::square::OPCODE_BACK_TO_SQUARE_REQ => {
            handlers::square::handle_back_to_square(state, sess, corr)
        }
        handlers::square::OPCODE_GTARGET_LIST_REQ => {
            handlers::square::handle_gtarget_list(state, sess, corr)
        }

        // Inventory & Quickslots
        inventory::DragItemReq::OPCODE => {
            handlers::inventory::handle_drag_item(state, sess, corr, body)
        }
        inventory::UseItemReq::OPCODE => {
            handlers::inventory::handle_use_item(state, sess, corr, body)
        }
        inventory::DeleteItemReq::OPCODE => {
            handlers::inventory::handle_delete_item(state, sess, corr, body)
        }
        inventory::OpenBagReq::OPCODE => {
            handlers::inventory::handle_open_bag(state, sess, corr, body)
        }
        inventory::AssignQuickslotReq::OPCODE => {
            handlers::inventory::handle_assign_quickslot(state, sess, corr, body)
        }

        // Skills
        skills::LearnSkillReq::OPCODE => {
            handlers::skills::handle_learn_skill(state, sess, corr, body)
        }
        skills::LearnSkillListReq::OPCODE => {
            handlers::skills::handle_learn_skill_list(state, sess, corr, body)
        }

        // Quests
        quests::NpcFirstMeetReq::OPCODE => {
            handlers::quests::handle_npc_first_meet(state, sess, corr, body)
        }
        quests::QuestStartReq::OPCODE => {
            handlers::quests::handle_quest_start(state, sess, corr, body)
        }
        quests::QuestCompleteReq::OPCODE => {
            handlers::quests::handle_quest_complete(state, sess, corr, body)
        }
        quests::QuestGiveupReq::OPCODE => {
            handlers::quests::handle_quest_giveup(state, sess, corr, body)
        }

        // Dungeons & Rooms
        dungeon::RoomInfoListReq::OPCODE => handlers::dungeon::handle_room_list(state, sess, corr),
        dungeon::CreateRoomReq::OPCODE => {
            handlers::dungeon::handle_create_room(state, sess, corr, body)
        }
        dungeon::JoinRoomReq::OPCODE => {
            handlers::dungeon::handle_join_room(state, sess, corr, body)
        }
        handlers::dungeon::OPCODE_SELECT_DUNGEON_REQ => {
            handlers::dungeon::handle_select_dungeon(state, sess, corr, body)
        }
        handlers::dungeon::OPCODE_CHANGE_MAP_CODE_REQ => {
            handlers::dungeon::handle_change_map_code(state, sess, corr, body)
        }
        dungeon::StartGameReq::OPCODE => {
            handlers::dungeon::handle_start_game(state, sess, corr, body)
        }
        dungeon::FinishGameReq::OPCODE => handlers::dungeon::handle_finish_game(state, sess, corr),
        dungeon::ChoiceRewardPartyRankReq::OPCODE => {
            handlers::dungeon::handle_choice_reward(state, sess, corr, body)
        }
        dungeon::GameplayDieCharReq::OPCODE => {
            handlers::dungeon::handle_die_char(state, sess, corr, body)
        }
        dungeon::AgainSelectDungeonReq::OPCODE => {
            handlers::dungeon::handle_again_select_dungeon(state, sess, corr)
        }
        dungeon::DailyRebirthCoinUseReq::OPCODE => {
            handlers::dungeon::handle_daily_rebirth_coins(state, sess, corr)
        }
        dungeon::RoomMemInfoReq::OPCODE => handlers::dungeon::handle_room_mem_info(sess, corr),
        dungeon::ChangeItemObtainReq::OPCODE => {
            handlers::dungeon::handle_change_looting_mode(state, sess, corr, body)
        }

        // Social, Mail, Party, Inspect, Chat
        handlers::social::OPCODE_FRIEND_LIST_REQ => {
            handlers::social::handle_friend_list(state, sess, corr)
        }
        social::FriendListAddReq::OPCODE => {
            handlers::social::handle_friend_add(state, sess, corr, body)
        }
        mail::PostListReq::OPCODE => handlers::social::handle_post_list(state, sess, corr),
        mail::PostSendReq::OPCODE => handlers::social::handle_post_send(state, sess, corr, body),
        social::RequestCharInfoReq::OPCODE => {
            handlers::social::handle_char_info(state, sess, corr, body)
        }
        party::PartyAcceptInviteReq::OPCODE => {
            handlers::social::handle_party_accept(state, sess, corr, body)
        }
        handlers::social::OPCODE_CHAT_REQ => handlers::social::handle_chat(state, sess, body),

        // Arena, Duels, League & GBB Minigame
        arena::DuelRequestReq::OPCODE => {
            handlers::arena::handle_duel_request(state, sess, corr, body)
        }
        arena::DuelRefuseReq::OPCODE => {
            handlers::arena::handle_duel_refuse(state, sess, corr, body)
        }
        arena::DuelResultReq::OPCODE => {
            handlers::arena::handle_duel_result(state, sess, corr, body)
        }
        arena::ArenaSquareListReq::OPCODE => handlers::arena::handle_arena_square_list(sess, corr),
        arena::ArenaJoinSquareReq::OPCODE => {
            handlers::arena::handle_arena_join_square(state, sess, corr, body)
        }
        arena::ArenaLeaveSquareReq::OPCODE => {
            handlers::arena::handle_arena_leave_square(sess, corr)
        }
        arena::ArenaJoinLayerReq::OPCODE => {
            handlers::arena::handle_arena_join_layer(sess, corr, body)
        }
        arena::ArenaGetRoomListReq::OPCODE => {
            handlers::arena::handle_arena_room_list(state, sess, corr)
        }
        arena::ArenaCreateRoomReq::OPCODE => {
            handlers::arena::handle_arena_create_room(state, sess, corr, body)
        }
        arena::ArenaJoinRoomReq::OPCODE => {
            handlers::arena::handle_arena_join_room(state, sess, corr, body)
        }
        arena::ArenaLeaveRoomReq::OPCODE => {
            handlers::arena::handle_arena_leave_room(state, sess, corr)
        }
        arena::ArenaChangeRoomHostReq::OPCODE => {
            handlers::arena::handle_arena_change_host(state, sess, corr, body)
        }
        arena::ArenaFinishGameReq::OPCODE => {
            handlers::arena::handle_arena_finish_game(state, sess, corr)
        }
        arena::LeagueSeasonArenaGetRankReq::OPCODE => {
            handlers::arena::handle_league_rank(state, sess, corr)
        }
        arena::LeagueSeasonArenaGetMyRankReq::OPCODE => {
            handlers::arena::handle_league_my_rank(sess, corr)
        }
        arena::MinigameGbbStartReq::OPCODE => handlers::arena::handle_gbb_start(sess, corr),

        // Commerce & Life Skills
        handlers::commerce::OPCODE_CURRENT_CASH_REQ => {
            handlers::commerce::handle_current_cash(state, sess, corr)
        }
        fishing::FishingStartReq::OPCODE => handlers::commerce::handle_fishing_start(sess, corr),

        // Heartbeat / no-op
        0 => {}
        other => {
            let name = state.game_data.opcodes.name(other).unwrap_or("UNKNOWN");
            debug!(opcode = other, name, len = body.len(), "unhandled opcode");
        }
    }
}
