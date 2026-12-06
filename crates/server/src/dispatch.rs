// SPDX-License-Identifier: AGPL-3.0-only
//! Typed opcode dispatcher routing incoming `JEvent`s to domain handlers.

use std::sync::Arc;

use darkblood_protocol::messages::{
    arena, commerce, dungeon, fishing, gm, guild, inventory, lobby, mail, party, pets, quests,
    skills, social, stalls, system,
};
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
        handlers::lobby::OPCODE_CHANNEL_LIST_REQ => {
            handlers::lobby::handle_channel_list(sess, corr)
        }
        lobby::JoinSquareReq::OPCODE => handlers::lobby::handle_join_square(sess, corr, body),
        handlers::lobby::OPCODE_CHAR_LIST_REQ => {
            handlers::lobby::handle_char_list(state, sess, corr)
        }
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

        // Inventory, Equipment, Bags, Quickslots, Repair, Dyeing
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
        inventory::EquipItemReq::OPCODE => {
            handlers::inventory::handle_equip_item(state, sess, corr, body)
        }
        inventory::ChangeBagNameReq::OPCODE => {
            handlers::inventory::handle_change_bag_name(state, sess, corr, body)
        }
        inventory::DurabilityRepairReq::OPCODE => {
            handlers::inventory::handle_durability_repair(state, sess, corr, body)
        }
        inventory::UseDyeingItemReq::OPCODE => {
            handlers::inventory::handle_use_dyeing(state, sess, corr, body)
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

        // Social, Mail, Party, Inspect, Chat, Achievements, Options
        handlers::social::OPCODE_FRIEND_LIST_REQ => {
            handlers::social::handle_friend_list(state, sess, corr)
        }
        social::FriendListAddReq::OPCODE => {
            handlers::social::handle_friend_add(state, sess, corr, body)
        }
        mail::PostListReq::OPCODE => handlers::social::handle_post_list(state, sess, corr),
        mail::PostSendReq::OPCODE => handlers::social::handle_post_send(state, sess, corr, body),
        mail::PostReadReq::OPCODE => handlers::social::handle_post_read(state, sess, corr, body),
        mail::PostReturnReq::OPCODE => {
            handlers::social::handle_post_return(state, sess, corr, body)
        }
        mail::PostDeleteReq::OPCODE => {
            handlers::social::handle_post_delete(state, sess, corr, body)
        }
        social::RequestCharInfoReq::OPCODE => {
            handlers::social::handle_char_info(state, sess, corr, body)
        }
        party::PartyAcceptInviteReq::OPCODE => {
            handlers::social::handle_party_accept(state, sess, corr, body)
        }
        handlers::social::OPCODE_CHAT_REQ => handlers::social::handle_chat(state, sess, body),
        system::AchieveDivUpdateReq::OPCODE => {
            handlers::social::handle_achieve_div_update(state, sess, body)
        }
        system::PlayOptionUpdateReq::OPCODE => {
            handlers::social::handle_play_option_update(state, sess, body)
        }

        // Guilds
        guild::GuildCreateReq::OPCODE => {
            handlers::guild::handle_create_guild(state, sess, corr, body)
        }
        guild::GuildInviteReq::OPCODE => {
            handlers::guild::handle_guild_invite(state, sess, corr, body)
        }
        guild::GuildPersonJoinReq::OPCODE => {
            handlers::guild::handle_guild_join(state, sess, corr, body)
        }
        guild::GuildPersonLeaveReq::OPCODE => {
            handlers::guild::handle_guild_leave(state, sess, corr)
        }
        guild::GuildPersonGradeModifyReq::OPCODE => {
            handlers::guild::handle_guild_grade_modify(state, sess, corr, body)
        }
        guild::GuildMoneyInReq::OPCODE => {
            handlers::guild::handle_guild_money_in(state, sess, corr, body)
        }
        guild::GuildMoneyOutReq::OPCODE => {
            handlers::guild::handle_guild_money_out(state, sess, corr, body)
        }
        guild::GuildNoticeModifyReq::OPCODE => {
            handlers::guild::handle_guild_notice(state, sess, corr, body)
        }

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

        // Commerce, Stores, Depot AR, Trade, Stalls, Broker, Pets, Fishing
        handlers::commerce::OPCODE_CURRENT_CASH_REQ => {
            handlers::commerce::handle_current_cash(state, sess, corr)
        }
        commerce::GetStoreInfoReq::OPCODE => {
            handlers::commerce::handle_store_info(state, sess, corr, body)
        }
        commerce::BuyItemReq::OPCODE => {
            handlers::commerce::handle_buy_item(state, sess, corr, body)
        }
        commerce::SellItemReq::OPCODE => {
            handlers::commerce::handle_sell_item(state, sess, corr, body)
        }
        commerce::DepotSaveArReq::OPCODE => {
            handlers::commerce::handle_depot_save_ar(state, sess, corr, body)
        }
        commerce::DepotLoadArReq::OPCODE => {
            handlers::commerce::handle_depot_load_ar(state, sess, corr, body)
        }
        commerce::RequestTradeReq::OPCODE => {
            handlers::commerce::handle_trade_request(state, sess, corr, body)
        }
        commerce::AcceptRequestTradeReq::OPCODE => {
            handlers::commerce::handle_trade_accept_request(state, sess, corr, body)
        }
        commerce::UpdateTradeArReq::OPCODE => {
            handlers::commerce::handle_trade_update_ar(state, sess, corr, body)
        }
        commerce::AcceptTradeReq::OPCODE => {
            handlers::commerce::handle_trade_lock(state, sess, corr)
        }
        commerce::FinallyAcceptTradeReq::OPCODE => {
            handlers::commerce::handle_trade_confirm(state, sess, corr)
        }
        commerce::CancelTradeReq::OPCODE => {
            handlers::commerce::handle_trade_cancel(state, sess, corr)
        }
        stalls::PersonalShopOpenReq::OPCODE => {
            handlers::commerce::handle_stall_open(state, sess, corr, body)
        }
        stalls::PersonalShopCloseReq::OPCODE => {
            handlers::commerce::handle_stall_close(state, sess, corr)
        }
        stalls::BrokerListReq::OPCODE => handlers::commerce::handle_broker_list(state, sess, corr),
        fishing::FishingStartReq::OPCODE => handlers::commerce::handle_fishing_start(sess, corr),
        pets::PetSummonReq::OPCODE => handlers::pets_life::handle_pet_summon(state, sess, corr),

        // Extended stateful handlers (broker CRUD, upgrade/divide/enchant, mail claim, friends, quests, GM cheats)
        inventory::CloseBagReq::OPCODE => {
            handlers::extended::handle_close_bag(state, sess, corr, body)
        }
        inventory::SwitchQuickslotReq::OPCODE => {
            handlers::extended::handle_switch_quickslot(state, sess, corr, body)
        }
        inventory::ItemUpgradeReq::OPCODE => {
            handlers::extended::handle_item_upgrade(state, sess, corr, body)
        }
        inventory::DivideItemReq::OPCODE => {
            handlers::extended::handle_divide_item(state, sess, corr, body)
        }
        inventory::MagicEnchantEnchantReq::OPCODE => {
            handlers::extended::handle_magic_enchant(state, sess, corr, body)
        }
        inventory::MagicEnchantEraseOptionReq::OPCODE => {
            handlers::extended::handle_magic_enchant_erase(state, sess, corr, body)
        }
        stalls::BrokerMyListReq::OPCODE => {
            handlers::extended::handle_broker_my_list(state, sess, corr)
        }
        stalls::BrokerRegistItemReq::OPCODE => {
            handlers::extended::handle_broker_register(state, sess, corr, body)
        }
        stalls::BrokerBuyItemReq::OPCODE => {
            handlers::extended::handle_broker_buy(state, sess, corr, body)
        }
        stalls::BrokerCancelReq::OPCODE => {
            handlers::extended::handle_broker_cancel(state, sess, corr, body)
        }
        commerce::BuyLifeWaterReq::OPCODE => {
            handlers::extended::handle_buy_life_water(state, sess, corr, body)
        }
        commerce::RepurchaseItemReq::OPCODE => {
            handlers::extended::handle_repurchase_item(sess, corr)
        }
        social::FriendListDeleteReq::OPCODE => {
            handlers::extended::handle_friend_delete(state, sess, corr, body)
        }
        social::FriendListUpdateReq::OPCODE => {
            handlers::extended::handle_friend_memo(state, sess, corr, body)
        }
        mail::PostGetAppendItemReq::OPCODE => {
            handlers::extended::handle_post_claim_item(state, sess, corr, body)
        }
        mail::PostGetAppendArReq::OPCODE => {
            handlers::extended::handle_post_claim_ar(state, sess, corr, body)
        }
        system::CharNickChangeReq::OPCODE => {
            handlers::extended::handle_char_nick_change(state, sess, corr, body)
        }
        system::KeyboardSetCustomKeyReq::OPCODE => {
            handlers::extended::handle_keyboard_custom_key(sess, corr, body)
        }
        system::AchieveGetListReq::OPCODE => {
            handlers::extended::handle_achieve_get_list(state, sess, corr)
        }
        quests::WaypointInsertReq::OPCODE => {
            handlers::extended::handle_waypoint_insert(sess, corr, body)
        }
        quests::TutorialQuestStartReq::OPCODE => {
            handlers::extended::handle_tutorial_quest_start(state, sess, corr, body)
        }
        quests::QuestUpdateMissionReq::OPCODE => {
            handlers::extended::handle_quest_update_mission(sess, corr, body)
        }
        quests::QuestFailReq::OPCODE | quests::QuestDiscardReq::OPCODE => {
            handlers::extended::handle_quest_fail_or_discard(state, sess, opcode, corr, body)
        }
        quests::ActKairoReq::OPCODE => handlers::extended::handle_act_kairo(sess, corr),
        gm::CheatLevelUpReq::OPCODE => {
            handlers::extended::handle_cheat_level_up(state, sess, corr, body)
        }
        gm::CheatInsertArReq::OPCODE => {
            handlers::extended::handle_cheat_insert_ar(state, sess, corr, body)
        }
        gm::CheatInsertApReq::OPCODE => handlers::extended::handle_cheat_insert_ap(sess, corr),
        gm::CheatDeleteAllInvenItemReq::OPCODE => {
            handlers::extended::handle_cheat_clear_inven(state, sess, corr)
        }
        gm::CheatPromotionReq::OPCODE => {
            handlers::extended::handle_cheat_promotion(state, sess, corr, body)
        }
        gm::CheatItemCallReq::OPCODE => {
            handlers::extended::handle_cheat_item_call(state, sess, corr, body)
        }
        gm::CheatInitSkillReq::OPCODE => {
            handlers::extended::handle_cheat_init_skill(state, sess, corr, body)
        }

        // Heartbeat / no-op
        0 => {}
        other => {
            if !handlers::fallbacks::dispatch_secondary(sess, other, corr) {
                let name = state.game_data.opcodes.name(other).unwrap_or("UNKNOWN");
                debug!(opcode = other, name, len = body.len(), "unhandled opcode");
            }
        }
    }
}
