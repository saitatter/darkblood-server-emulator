// SPDX-License-Identifier: AGPL-3.0-only
//! Typed opcode dispatcher routing incoming `JEvent`s to domain handlers.

use std::sync::Arc;

use darkblood_protocol::messages::{
    arena, commerce, dungeon, events, fishing, gm, guild, inventory, lobby, mail, party, pets,
    quests, skills, social, stalls, system,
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
        handlers::lobby::OPCODE_DB_LIST_REQ => handlers::lobby::handle_db_list(state, sess, corr),
        handlers::lobby::OPCODE_SERVER_LIST_REQ => handlers::lobby::handle_knock_server(sess, corr),
        handlers::lobby::OPCODE_CHANNEL_LIST_REQ => {
            handlers::lobby::handle_channel_list(sess, corr)
        }
        lobby::JoinSquareReq::OPCODE => {
            handlers::lobby::handle_join_square(state, sess, corr, body)
        }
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
        handlers::lobby::OPCODE_UNDELETE_CHAR_REQ => {
            handlers::lobby::handle_undelete_character(state, sess, corr, body)
        }
        lobby::CheatSystemDeleteCharacterReq::OPCODE => {
            handlers::lobby::handle_cheat_system_delete_character(state, sess, corr, body)
        }
        lobby::CharSlotExtendReq::OPCODE => handlers::lobby::handle_char_slot_extend(sess, corr),
        lobby::ImpliedJoinLayerReq::OPCODE => {
            handlers::lobby::handle_implied_join_layer(state, sess, corr, body)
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
        quests::TutorialMonsterDeadNot::OPCODE => {
            handlers::square::handle_tutorial_monster_dead(state, sess, body)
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
        inventory::SwitchBagReq::OPCODE => {
            handlers::inventory_ext::handle_switch_bag(state, sess, corr, body)
        }
        inventory::BagChangeSellEnableReq::OPCODE => {
            handlers::inventory_ext::handle_bag_change_sell_enable(state, sess, corr, body)
        }
        inventory::ChangeBagPropertyReq::OPCODE => {
            handlers::inventory_ext::handle_change_bag_property(sess, corr, body)
        }
        inventory::SealItemReq::OPCODE => {
            handlers::inventory_ext::handle_seal_item(state, sess, corr, body)
        }
        inventory::UseSelectedSkillChangeItemReq::OPCODE => {
            handlers::inventory_ext::handle_use_selected_skill_change_item(state, sess, corr, body)
        }
        inventory::ItemDecomposeReq::OPCODE => {
            handlers::inventory_ext::handle_item_decompose(state, sess, corr, body)
        }
        inventory::UseItemLeaguePointAddReq::OPCODE => {
            handlers::inventory_ext::handle_use_item_league_point_add(state, sess, corr, body)
        }
        system::UseArenaSpItemReq::OPCODE => {
            handlers::inventory_ext::handle_use_arena_sp_item(state, sess, corr, body)
        }
        inventory::DurabilityRepairByItemReq::OPCODE => {
            handlers::inventory_ext::handle_durability_repair_by_item(state, sess, corr, body)
        }
        inventory::MagicEnchantExpendSlotReq::OPCODE => {
            handlers::inventory_ext::handle_magic_enchant_expend_slot(state, sess, corr, body)
        }
        inventory::RandomItemUpgradeReq::OPCODE => {
            handlers::inventory_ext::handle_random_item_upgrade(state, sess, corr, body)
        }
        inventory::FixItemUpgradeReq::OPCODE => {
            handlers::inventory_ext::handle_fix_item_upgrade(state, sess, corr, body)
        }
        inventory::ItemSpiritChangeReq::OPCODE => {
            handlers::inventory_ext::handle_item_spirit_change(state, sess, corr, body)
        }
        inventory::AvatarZamInsertReq::OPCODE => {
            handlers::inventory_ext::handle_avatar_zam_insert(state, sess, corr, body)
        }
        inventory::AvatarZamEraseReq::OPCODE => {
            handlers::inventory_ext::handle_avatar_zam_erase(state, sess, corr, body)
        }
        inventory::AvatarZamSeparateReq::OPCODE => {
            handlers::inventory_ext::handle_avatar_zam_separate(state, sess, corr, body)
        }
        inventory::AvatarZamMergeReq::OPCODE => {
            handlers::inventory_ext::handle_avatar_zam_merge(state, sess, corr, body)
        }
        inventory::AvatarMergeReq::OPCODE => {
            handlers::inventory_ext::handle_avatar_merge(state, sess, corr, body)
        }
        inventory::AvatarChangerReq::OPCODE => {
            handlers::inventory_ext::handle_avatar_changer(state, sess, corr, body)
        }
        inventory::RandomOptionChangeReq::OPCODE => {
            handlers::inventory_ext::handle_random_option_change(state, sess, corr, body)
        }
        inventory::RareAvatarChangeLookReq::OPCODE => {
            handlers::inventory_ext::handle_rare_avatar_change_look(state, sess, corr, body)
        }
        inventory::ItemClassSmeltingReq::OPCODE => {
            handlers::inventory_ext::handle_item_class_smelting(state, sess, corr, body)
        }
        inventory::MarkOptionChangeReq::OPCODE => {
            handlers::inventory_ext::handle_mark_option_change(state, sess, corr, body)
        }
        inventory::DepotSlotExtendReq::OPCODE => {
            handlers::inventory_ext::handle_depot_slot_extend(state, sess, corr, body)
        }
        social::AlarmUpdateReq::OPCODE => {
            handlers::inventory_ext::handle_alarm_update(sess, corr, body)
        }
        system::CharVerifyStatReq::OPCODE => {
            handlers::inventory_ext::handle_char_verify_stat(sess, corr)
        }

        // Skills
        skills::LearnSkillReq::OPCODE => {
            handlers::skills::handle_learn_skill(state, sess, corr, body)
        }
        skills::LearnSkillListReq::OPCODE => {
            handlers::skills::handle_learn_skill_list(state, sess, corr, body)
        }
        skills::ModifySkillSpeechReq::OPCODE => {
            handlers::skills::handle_modify_skill_speech(sess, corr, body)
        }
        skills::DeleteSkillSpeechReq::OPCODE => {
            handlers::skills::handle_delete_skill_speech(sess, corr, body)
        }
        skills::UpdateSkillLockedReq::OPCODE => {
            handlers::skills::handle_update_skill_locked(sess, corr, body)
        }
        skills::UseLearnSkillItemReq::OPCODE => {
            handlers::skills::handle_use_learn_skill_item(state, sess, corr, body)
        }
        skills::DualSkillChangeIndexReq::OPCODE => {
            handlers::skills::handle_dual_skill_change(state, sess, corr, body)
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
        dungeon::FinishGameReq::OPCODE => {
            handlers::dungeon::handle_finish_game(state, sess, corr, body)
        }
        dungeon::ChangeDungeonLayerNot::OPCODE => {
            handlers::dungeon::handle_change_dungeon_layer(state, sess, body)
        }
        dungeon::MonsterDeadReq::OPCODE => {
            handlers::dungeon::handle_monster_dead(state, sess, body)
        }
        inventory::PickUpItemReq::OPCODE => {
            handlers::dungeon::handle_pickup_item(state, sess, body)
        }
        dungeon::LeaveRoomReq::OPCODE => handlers::dungeon::handle_leave_room(state, sess, corr),
        dungeon::ChangeRoomInfoReq::OPCODE => {
            handlers::dungeon::handle_change_room_info(state, sess, corr, body)
        }
        dungeon::ChangeRoomHostReq::OPCODE => {
            handlers::dungeon::handle_change_room_host(state, sess, corr, body)
        }
        dungeon::RequestJoinRoomReq::OPCODE => {
            handlers::dungeon::handle_request_join_room(sess, corr, body)
        }
        dungeon::TrainingJoinRoomReq::OPCODE => {
            handlers::dungeon::handle_training_join_room(sess, corr)
        }
        dungeon::TrainingLeaveRoomReq::OPCODE => {
            handlers::dungeon::handle_training_leave_room(sess, corr)
        }
        dungeon::MonsterRegenReq::OPCODE => handlers::dungeon::handle_monster_regen(sess, corr),
        dungeon::TreasureFindReq::OPCODE => handlers::dungeon::handle_treasure_find(sess, corr),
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
        party::PartyInviteReq::OPCODE => {
            handlers::social::handle_party_invite(state, sess, corr, body)
        }
        party::InviteUseNickReq::OPCODE => {
            handlers::social::handle_invite_use_nick(state, sess, corr, body)
        }
        social::FriendBlockListAddReq::OPCODE => {
            handlers::social::handle_friend_block_add(state, sess, corr, body)
        }
        social::FriendBlockListDeleteReq::OPCODE => {
            handlers::social::handle_friend_block_delete(state, sess, corr, body)
        }
        social::RequestCharInfoByNickReq::OPCODE => {
            handlers::social::handle_char_info_by_nick(state, sess, corr, body)
        }
        party::PartyAcceptInviteReq::OPCODE => {
            handlers::social::handle_party_accept(state, sess, corr, body)
        }
        social::ChatReq::OPCODE => handlers::social::handle_chat(state, sess, corr, body),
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
        guild::GuildLevelUpReq::OPCODE => handlers::guild::handle_guild_level_up(state, sess, corr),
        guild::GuildNoticeDeleteReq::OPCODE => {
            handlers::guild::handle_guild_notice_delete(state, sess, corr)
        }
        guild::GuildNameChangeReq::OPCODE => {
            handlers::guild::handle_guild_name_change(state, sess, corr, body)
        }
        guild::GuildPersonExpulsionReq::OPCODE => {
            handlers::guild::handle_guild_expulsion(state, sess, corr, body)
        }
        guild::GuildGradeDelegationReq::OPCODE => {
            handlers::guild::handle_guild_grade_delegation(state, sess, corr, body)
        }
        guild::GuildDismissalStartReq::OPCODE => {
            handlers::guild::handle_guild_dismissal(state, sess, corr)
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
        arena::GbbChallengeReq::OPCODE => {
            handlers::arena_events::handle_gbb_challenge(sess, corr, body)
        }
        arena::GbbGiveupReq::OPCODE => handlers::arena_events::handle_gbb_giveup(sess, corr),
        arena::ArenaReadyGameReq::OPCODE => {
            handlers::arena_events::handle_arena_ready_game(state, sess, corr, body)
        }
        arena::ArenaStartGameReq::OPCODE => {
            handlers::arena_events::handle_arena_start_game(state, sess, corr)
        }
        arena::ArenaBanishUserReq::OPCODE => {
            handlers::arena_events::handle_arena_banish_user(state, sess, corr, body)
        }
        lobby::ArenaBackToSquareReq::OPCODE => {
            handlers::arena_events::handle_arena_back_to_square(state, sess, corr)
        }
        dungeon::CronosDateReq::OPCODE => handlers::arena_events::handle_cronos_date(sess, corr),
        social::FriendBlockListUpdateReq::OPCODE => {
            handlers::social_guild_ext::handle_friend_block_update(state, sess, corr, body)
        }
        social::RequestItemInfoReq::OPCODE => {
            handlers::social_guild_ext::handle_request_item_info(state, sess, corr, body)
        }
        commerce::InsertTradeItemReq::OPCODE => {
            handlers::social_guild_ext::handle_insert_trade_item(state, sess, corr, body)
        }
        commerce::DeleteTradeItemReq::OPCODE => {
            handlers::social_guild_ext::handle_delete_trade_item(state, sess, corr, body)
        }
        stalls::PersonalShopGetProductsReq::OPCODE => {
            handlers::social_guild_ext::handle_personal_shop_get_products(state, sess, corr, body)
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
        commerce::SteamInitBuyItemNot::OPCODE => {
            handlers::commerce::handle_steam_init_buy(state, sess, body)
        }
        handlers::commerce::OPCODE_STEAM_FINALIZE_BUY_REQ => {
            handlers::commerce::handle_steam_finalize_buy(state, sess, corr)
        }
        commerce::BillingGetItemListReq::OPCODE => {
            handlers::commerce::handle_billing_get_item_list(state, sess, corr)
        }
        commerce::BillingUseItemReq::OPCODE => {
            handlers::commerce::handle_billing_use_item(state, sess, corr, body)
        }
        commerce::SellItemAllReq::OPCODE => {
            handlers::commerce::handle_sell_item_all(state, sess, corr)
        }
        commerce::BeautyShopCareReq::OPCODE => {
            handlers::commerce::handle_beauty_shop_care(state, sess, corr, body)
        }
        commerce::RouletteRollDiceReq::OPCODE => {
            handlers::commerce::handle_roulette_roll_dice(state, sess, corr, body)
        }
        stalls::PersonalShopBuyReq::OPCODE => {
            handlers::commerce::handle_personal_shop_buy(state, sess, corr, body)
        }
        pets::PetSummonReq::OPCODE => handlers::pets_life::handle_pet_summon(state, sess, corr),
        pets::PetNickChangeReq::OPCODE => {
            handlers::pets_life::handle_pet_nick_change(state, sess, corr, body)
        }
        pets::PetCreateReq::OPCODE => {
            handlers::pets_life::handle_pet_create(state, sess, corr, body)
        }
        pets::PetDeleteReq::OPCODE => {
            handlers::pets_life::handle_pet_delete(state, sess, corr, body)
        }
        pets::PetReleaseSummonReq::OPCODE => {
            handlers::pets_life::handle_pet_release_summon(state, sess, corr)
        }
        pets::PetEatNormalReq::OPCODE => {
            handlers::pets_life::handle_pet_eat_normal(state, sess, corr, body)
        }
        pets::PetEatCashReq::OPCODE => {
            handlers::pets_life::handle_pet_eat_cash(state, sess, corr, body)
        }
        pets::PetCashFoodEquipReq::OPCODE => {
            handlers::pets_life::handle_pet_cash_food_equip(sess, corr, body)
        }
        pets::PetCashFoodUnequipReq::OPCODE => {
            handlers::pets_life::handle_pet_cash_food_unequip(sess, corr)
        }
        pets::PetSaveReq::OPCODE => handlers::pets_life::handle_pet_save(sess, corr, body),
        pets::PetLoadReq::OPCODE => handlers::pets_life::handle_pet_load(sess, corr, body),
        pets::PetReplaceReq::OPCODE => handlers::pets_life::handle_pet_replace(sess, corr, body),
        pets::PetEvolutionReq::OPCODE => {
            handlers::pets_life::handle_pet_evolution(state, sess, corr)
        }
        pets::PetExtendDepotReq::OPCODE => {
            handlers::pets_life::handle_pet_extend_depot(state, sess, corr, body)
        }
        pets::PetSwitchStorageReq::OPCODE => {
            handlers::pets_life::handle_pet_switch_storage(sess, corr, body)
        }
        pets::RidingGetListReq::OPCODE => handlers::pets_life::handle_riding_get_list(sess, corr),
        pets::RidingRideObjectReq::OPCODE => {
            handlers::pets_life::handle_riding_ride_object(sess, corr, body)
        }
        pets::RidingExpireUpdateReq::OPCODE => {
            handlers::pets_life::handle_riding_expire_update(state, sess, corr, body)
        }
        pets::MonsterCardInsertReq::OPCODE => {
            handlers::pets_life::handle_monster_card_insert(state, sess, corr, body)
        }
        pets::MonsterCardMergeReq::OPCODE => {
            handlers::pets_life::handle_monster_card_merge(state, sess, corr, body)
        }
        pets::MonsterCardSetCharDeckReq::OPCODE => {
            handlers::pets_life::handle_monster_card_set_deck(sess, corr, body)
        }
        pets::MonsterCardReleaseAllCharReq::OPCODE => {
            handlers::pets_life::handle_monster_card_release_all(sess, corr, body)
        }
        pets::MonsterCardExtendSlotReq::OPCODE => {
            handlers::pets_life::handle_monster_card_extend_slot(state, sess, corr)
        }
        pets::MonsterCardLottoRegReq::OPCODE => {
            handlers::pets_life::handle_monster_card_lotto_reg(state, sess, corr)
        }
        pets::MonsterCardGetRewardLottoReq::OPCODE => {
            handlers::pets_life::handle_monster_card_lotto_reward(sess, corr, body)
        }
        pets::MonsterCardGetRewardPointArrivalReq::OPCODE => {
            handlers::pets_life::handle_monster_card_point_reward(sess, corr, body)
        }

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
            handlers::extended::handle_keyboard_custom_key(state, sess, corr, body)
        }
        system::AchieveGetListReq::OPCODE => {
            handlers::extended::handle_achieve_get_list(state, sess, corr)
        }
        quests::WaypointInsertReq::OPCODE => {
            handlers::extended::handle_waypoint_insert(state, sess, corr, body)
        }
        quests::TutorialQuestStartReq::OPCODE => {
            handlers::extended::handle_tutorial_quest_start(state, sess, corr, body)
        }
        quests::QuestUpdateMissionReq::OPCODE => {
            handlers::extended::handle_quest_update_mission(state, sess, corr, body)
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
        gm::CheatInsertApReq::OPCODE => {
            handlers::extended::handle_cheat_insert_ap(state, sess, corr, body)
        }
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
        gm::CheatLearnAllSkillReq::OPCODE => {
            handlers::gm::handle_cheat_learn_all_skill(state, sess, corr)
        }
        gm::CheatLearnSkillReq::OPCODE => {
            handlers::gm::handle_cheat_learn_skill(state, sess, corr, body)
        }
        gm::CheatInsertCoinReq::OPCODE => {
            handlers::gm::handle_cheat_insert_coin(state, sess, corr, body)
        }
        gm::CheatBillingCashChangeReq::OPCODE => {
            handlers::gm::handle_cheat_billing_cash_change(state, sess, corr, body)
        }
        gm::CheatGuildLevelReq::OPCODE => {
            handlers::gm::handle_cheat_guild_level(state, sess, corr, body)
        }
        gm::CheatPetSatietyReq::OPCODE => {
            handlers::gm::handle_cheat_pet_satiety(state, sess, corr, body)
        }
        gm::CheatPetLevelReq::OPCODE => {
            handlers::gm::handle_cheat_pet_level(state, sess, corr, body)
        }
        gm::CheatQuestResetReq::OPCODE => {
            handlers::gm::handle_cheat_quest_reset(state, sess, corr, body)
        }
        gm::CheatDungeonMasterReq::OPCODE => {
            handlers::gm::handle_cheat_dungeon_master(state, sess, body)
        }
        gm::CheatVisibleChangeReq::OPCODE => {
            handlers::gm::handle_cheat_visible_change(sess, corr, body)
        }
        gm::CheatInsertPvpPointReq::OPCODE => {
            handlers::gm::handle_cheat_insert_pvp_point(state, sess, corr, body)
        }
        gm::CheatPleaseReq::OPCODE => handlers::gm_ext::handle_cheat_please(sess, corr),
        gm::CheatProficiencyChangeReq::OPCODE => {
            handlers::gm_ext::handle_cheat_proficiency_change(sess, corr, body)
        }
        gm::CheatInitProficiencyReq::OPCODE => {
            handlers::gm_ext::handle_cheat_init_proficiency(state, sess, corr, body)
        }
        gm::CheatPetEvolutionReq::OPCODE => {
            handlers::gm_ext::handle_cheat_pet_evolution(state, sess, corr)
        }
        gm::CheatItemDropReq::OPCODE => handlers::gm_ext::handle_cheat_item_drop(sess, corr),
        gm::CheatChangeItemQualityReq::OPCODE => {
            handlers::gm_ext::handle_cheat_change_item_quality(state, sess, corr, body)
        }
        gm::CheatForceItemUpgradeReq::OPCODE => {
            handlers::gm_ext::handle_cheat_force_item_upgrade(state, sess, corr, body)
        }
        gm::CheatQuestCompleteReq::OPCODE => {
            handlers::gm_ext::handle_cheat_quest_complete(state, sess, corr, body)
        }
        gm::CheatQuestStartReq::OPCODE => {
            handlers::gm_ext::handle_cheat_quest_start(state, sess, corr, body)
        }
        gm::CheatMissionCompleteReq::OPCODE => {
            handlers::gm_ext::handle_cheat_mission_complete(state, sess)
        }
        gm::CheatGuildAddPointReq::OPCODE => {
            handlers::gm_ext::handle_cheat_guild_add_point(state, sess, corr)
        }
        gm::CheatArenaLevelUpReq::OPCODE => {
            handlers::gm_ext::handle_cheat_arena_level_up(state, sess, corr)
        }
        gm::CheatTeachingChangeInfoReq::OPCODE => {
            handlers::gm_ext::handle_cheat_teaching_change_info(sess, corr, body)
        }
        gm::CheatDepotSizeIncreaseReq::OPCODE => {
            handlers::gm_ext::handle_cheat_ok_ack(sess, gm::CheatDepotSizeIncreaseAck::OPCODE, corr)
        }
        gm::CheatMonsterCardClearReq::OPCODE => {
            handlers::gm_ext::handle_cheat_ok_ack(sess, gm::CheatMonsterCardClearAck::OPCODE, corr)
        }
        gm::CheatExploreCompleteReq::OPCODE => {
            handlers::gm_ext::handle_cheat_ok_ack(sess, gm::CheatExploreCompleteAck::OPCODE, corr)
        }
        gm::CheatGuildFalloutFinishReq::OPCODE => handlers::gm_ext::handle_cheat_ok_ack(
            sess,
            gm::CheatGuildFalloutFinishAck::OPCODE,
            corr,
        ),
        gm::CheatGuildDismissalFinishReq::OPCODE => handlers::gm_ext::handle_cheat_ok_ack(
            sess,
            gm::CheatGuildDismissalFinishAck::OPCODE,
            corr,
        ),
        gm::CheatGuildAllSkillInitReq::OPCODE => {
            handlers::gm_ext::handle_cheat_ok_ack(sess, gm::CheatGuildAllSkillInitAck::OPCODE, corr)
        }
        gm::CheatGuildBrokerExitReq::OPCODE => {
            handlers::gm_ext::handle_cheat_ok_ack(sess, gm::CheatGuildBrokerExitAck::OPCODE, corr)
        }
        gm::CheatGuildBrokerRewardReq::OPCODE => {
            handlers::gm_ext::handle_cheat_ok_ack(sess, gm::CheatGuildBrokerRewardAck::OPCODE, corr)
        }
        gm::CheatChangeValidGuildCountReq::OPCODE => handlers::gm_ext::handle_cheat_ok_ack(
            sess,
            gm::CheatChangeValidGuildCountAck::OPCODE,
            corr,
        ),
        gm::CheatSecondPassDeleteReq::OPCODE => {
            handlers::gm_ext::handle_cheat_ok_ack(sess, gm::CheatSecondPassDeleteAck::OPCODE, corr)
        }
        gm::CheatChangeStressReq::OPCODE
        | gm::CheatLeagueSeasonArenaStatExpReq::OPCODE
        | gm::CheatItemUpgradeReq::OPCODE
        | gm::CheatForceItemDropNot::OPCODE
        | gm::CheatDepotShareExpireTimeAddReq::OPCODE
        | gm::CheatPersonalShopExpireTimeUpdateReq::OPCODE
        | gm::CheatPersonalShopExpireTimeClearReq::OPCODE
        | gm::CheatFullItemDropNot::OPCODE
        | gm::CheatViewItemDropNot::OPCODE
        | gm::CheatMonsterCardInsertReq::OPCODE
        | gm::CheatDungeonCountClearReq::OPCODE
        | gm::CheatAchieveCompleteReq::OPCODE
        | gm::CheatTitleGetAllReq::OPCODE
        | gm::CheatTitleChangeReq::OPCODE
        | gm::CheatSummonRequestNot::OPCODE
        | gm::CheatRequestTeleportNot::OPCODE
        | gm::CheatKickCharReq::OPCODE
        | gm::CheatIndulgenceTimeChangeReq::OPCODE => {}

        // Remaining domain parity handlers (387/387 complete Python parity)
        handlers::parity_ext::OPCODE_FRIEND_BLOCK_LIST_REQ => {
            handlers::parity_ext::handle_friend_block_list(state, sess, corr)
        }
        lobby::CharNickChangeByIntegrateReq::OPCODE => {
            handlers::parity_ext::handle_char_nick_change_integrate(state, sess, corr, body)
        }
        lobby::EventDeleteCharacterReq::OPCODE => {
            handlers::parity_ext::handle_event_delete_character(state, sess, corr, body)
        }
        quests::QuestAlimiChangeNot::OPCODE => {
            handlers::parity_ext::handle_quest_alimi_change(state, sess, body)
        }
        handlers::parity_ext::OPCODE_ROULETTE_MANAGER_INFO_REQ => {
            handlers::parity_ext::handle_roulette_manager_info(sess, corr)
        }
        handlers::parity_ext::OPCODE_DEPOT_SHARE_EXPIRE_REQ => {
            handlers::parity_ext::handle_depot_share_expire(sess, corr)
        }
        handlers::parity_ext::OPCODE_ENTER_MAPTOOL_REQ => {
            handlers::parity_ext::handle_enter_maptool(sess, corr)
        }
        handlers::parity_ext::OPCODE_MONSTER_CARD_LIST_REQ
        | handlers::parity_ext::OPCODE_MONSTER_CARD_DECK_REQ
        | handlers::parity_ext::OPCODE_MONSTER_CARD_ALBUM_REQ => {
            handlers::parity_ext::handle_monster_card_query(sess, opcode, corr)
        }
        // Ported 1:1 handlers (quests/skills/items, pets/stalls/profile, guild admin/siege, arena/duels)
        quests::NpcMakingKairoReq::OPCODE => {
            handlers::quests::handle_npc_making_kairo(state, sess, corr, body)
        }
        quests::NpcSealItemReq::OPCODE => {
            handlers::quests::handle_npc_seal_item(state, sess, corr, body)
        }
        skills::InitProficiencyReq::OPCODE => {
            handlers::skills::handle_init_proficiency(state, sess, corr, body)
        }
        skills::ReadjustQualityReq::OPCODE => {
            handlers::skills::handle_readjust_quality(state, sess, corr, body)
        }
        inventory::DurabilityChangeReq::OPCODE => {
            handlers::inventory_ext::handle_durability_change(state, sess, corr, body)
        }
        pets::TameingMonsterInsertReq::OPCODE => {
            handlers::pets::handle_taming_monster_insert(state, sess, corr, body)
        }
        pets::TameingMonsterDeleteReq::OPCODE => {
            handlers::pets::handle_taming_monster_delete(state, sess, corr, body)
        }
        stalls::SaleByBulkOptionReq::OPCODE => {
            handlers::social_guild_ext::handle_sale_by_bulk_option(state, sess, corr, body)
        }
        stalls::SaleByBulkRegistReq::OPCODE => {
            handlers::social_guild_ext::handle_sale_by_bulk_regist(state, sess, corr, body)
        }
        system::AchieveUpdateReq::OPCODE => {
            handlers::social_guild_ext::handle_achieve_update(state, sess, corr, body)
        }
        social::BanishUserReq::OPCODE => {
            handlers::social_guild_ext::handle_banish_user(state, sess, corr, body)
        }
        guild::GuildCreateProposalReq::OPCODE => {
            handlers::guild::handle_guild_create_proposal(state, sess, corr, body)
        }
        guild::GuildPersonIntroductionReq::OPCODE => {
            handlers::guild::handle_guild_person_introduction(state, sess, corr, body)
        }
        guild::GuildFalloutStartReq::OPCODE => {
            handlers::guild::handle_guild_fallout_start(state, sess, corr)
        }
        guild::GuildFalloutStopReq::OPCODE => {
            handlers::guild::handle_guild_fallout_stop(state, sess, corr)
        }
        guild::GuildDismissalStopReq::OPCODE => {
            handlers::guild::handle_guild_dismissal_stop(state, sess, corr)
        }
        guild::GuildAllSkillInitReq::OPCODE => {
            handlers::guild::handle_guild_all_skill_init(state, sess, corr)
        }
        guild::GuildLearnSkillReq::OPCODE => {
            handlers::guild::handle_guild_learn_skill(state, sess, corr, body)
        }
        guild::GuildSkillChangeUseStateReq::OPCODE => {
            handlers::guild::handle_guild_skill_change_use_state(state, sess, corr, body)
        }
        guild::GuildPersonSiegeTeamIdxModifyReq::OPCODE => {
            handlers::guild::handle_guild_person_siege_team_idx_modify(sess, corr, body)
        }
        arena::DuelStartReq::OPCODE => handlers::arena::handle_duel_start(state, sess, corr, body),
        arena::ArenaTeamCreateReq::OPCODE => {
            handlers::arena::handle_arena_team_create(state, sess, corr, body)
        }
        arena::ArenaTeamJoinReq::OPCODE => {
            handlers::arena::handle_arena_team_join(state, sess, corr, body)
        }
        arena::ArenaTeamLeaveReq::OPCODE => {
            handlers::arena::handle_arena_team_leave(state, sess, corr)
        }
        arena::ArenaChangeRoomCharInfoReq::OPCODE
        | arena::ArenaChangeSlotCharInfoReq::OPCODE
        | arena::ArenaRandomMatchingRequestReq::OPCODE
        | arena::ArenaTeamBanishReq::OPCODE
        | arena::LeagueSeasonArenaCharStatInitReq::OPCODE
        | arena::LeagueSeasonArenaCharStatUpdateReq::OPCODE
        | social::ContractUpdateReq::OPCODE
        | system::HttpNoticeCheckReq::OPCODE
        | stalls::BrokerPriceReq::OPCODE
        | commerce::StorageShareReq::OPCODE
        | events::GoldGoblinAttackReq::OPCODE
        | events::GoldGoblinDeadReq::OPCODE
        | dungeon::ClearRankHistoryInfoReq::OPCODE
        | dungeon::ClearRankInfoReq::OPCODE
        | dungeon::CronosInfoReq::OPCODE
        | dungeon::CronosRewardReq::OPCODE
        | dungeon::CronosStampReq::OPCODE
        | dungeon::CronosTodayTimeReq::OPCODE
        | dungeon::ExploreCancelByUserUidReq::OPCODE
        | dungeon::ExploreCancelReq::OPCODE
        | dungeon::ExploreGetRewardReq::OPCODE
        | dungeon::ExploreJoinReq::OPCODE
        | dungeon::ExploreLeaveReq::OPCODE
        | dungeon::ExploreStartReq::OPCODE
        | quests::GuideBeginnerUpdateReq::OPCODE
        | social::ChangeTeamReq::OPCODE
        | fishing::FishingStopReq::OPCODE
        | mail::PostSaveReq::OPCODE
        | quests::GetQuestTagReq::OPCODE
        | quests::QuestItemDropReq::OPCODE
        | social::ChatNotifyReq::OPCODE
        | social::UseSpeakerItemReq::OPCODE
        | social::GetInviteListReq::OPCODE
        | guild::CitadelRoundClearReq::OPCODE
        | guild::GuildBrokerBidReq::OPCODE
        | guild::GuildBrokerListReq::OPCODE
        | guild::GuildBrokerReturnPointReq::OPCODE
        | guild::GuildPersonArenaGradeModifyReq::OPCODE
        | guild::GuildSiegeChangeOfficerReq::OPCODE
        | guild::GuildSupplyGetRewardReq::OPCODE
        | events::AcceptRequestTeachingReq::OPCODE
        | events::RequestTeachingReq::OPCODE
        | party::GuideDonelistUpdateReq::OPCODE
        | party::GuideWaitlistUpdateReq::OPCODE
        | party::TeachingDeleteReq::OPCODE
        | party::TeachingStressRewardReq::OPCODE
        | party::TeachingSummonAcceptReq::OPCODE
        | party::TeachingSummonRequestReq::OPCODE
        | social::WatchEventSeenReq::OPCODE
        | system::SecondPassAuthReq::OPCODE
        | system::SecondPassCreateReq::OPCODE
        | system::SecondPassModifyReq::OPCODE => {
            handlers::parity_ext::handle_secondary_ack(sess, opcode, corr)
        }
        arena::DuelP2pDirectConnectResultNot::OPCODE
        | arena::ArenaChangeTeamInfoReq::OPCODE
        | arena::ArenaTeamChangeHostReq::OPCODE
        | arena::ArenaGetInviteListReq::OPCODE
        | commerce::SteamBuyPackageReq::OPCODE
        | commerce::RouletteNoticeReq::OPCODE
        | dungeon::ActiveWarFlagReq::OPCODE
        | skills::SkillUpdateShowCoolTimeReq::OPCODE
        | guild::RefuseGuildInviteNot::OPCODE
        | guild::GuildViewedNoticeNot::OPCODE
        | party::SummonAcknowledgeReq::OPCODE
        | party::TeachingGraduationRewardReq::OPCODE
        | system::TitleChangeReq::OPCODE
        | handlers::parity_ext::OPCODE_CLEAR_OPENING_NOT
        | handlers::parity_ext::OPCODE_TITLE_INFO_NOT
        | handlers::parity_ext::OPCODE_WAR_FLAG_NOT
        | handlers::parity_ext::OPCODE_PROFILE_PING_NOT
        | handlers::parity_ext::OPCODE_MONSTER_LAYER_MOVE_NOT => {}

        // Heartbeat / no-op
        0 => {}
        other => {
            let name = state.game_data.opcodes.name(other).unwrap_or("UNKNOWN");
            debug!(opcode = other, name, len = body.len(), "unhandled opcode");
        }
    }
}
