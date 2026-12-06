// SPDX-License-Identifier: AGPL-3.0-only
//! Typed default-OK ACK and fire-and-forget routes for secondary opcodes.

use darkblood_protocol::messages::{
    arena, commerce, dungeon, events, fishing, gm, guild, inventory, lobby, mail, party, pets,
    quests, skills, social, stalls, system,
};

use crate::transport::GameSession;

/// Handle a secondary/notification opcode with its schema-generated default ACK (or no-op).
/// Returns `true` if the opcode was owned and handled.
pub fn dispatch_secondary(sess: &mut GameSession, opcode: u32, corr: u64) -> bool {
    match opcode {
        2016 => {
            sess.handle.send_event(
                lobby::EnterMaptoolAck::OPCODE,
                &lobby::EnterMaptoolAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::GetInviteListReq::OPCODE => {
            sess.handle.send_event(
                social::GetInviteListAck::OPCODE,
                &social::GetInviteListAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::SwitchBagReq::OPCODE => {
            sess.handle.send_event(
                inventory::SwitchBagAck::OPCODE,
                &inventory::SwitchBagAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::ChangeBagPropertyReq::OPCODE => {
            sess.handle.send_event(
                inventory::ChangeBagPropertyAck::OPCODE,
                &inventory::ChangeBagPropertyAck::default().to_bytes(),
                corr,
            );
            true
        }
        skills::ModifySkillSpeechReq::OPCODE => {
            sess.handle.send_event(
                skills::ModifySkillSpeechAck::OPCODE,
                &skills::ModifySkillSpeechAck::default().to_bytes(),
                corr,
            );
            true
        }
        skills::DeleteSkillSpeechReq::OPCODE => {
            sess.handle.send_event(
                skills::DeleteSkillSpeechAck::OPCODE,
                &skills::DeleteSkillSpeechAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatItemDropReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatItemDropAck::OPCODE,
                &gm::CheatItemDropAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatLearnAllSkillReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatLearnAllSkillAck::OPCODE,
                &gm::CheatLearnAllSkillAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatLearnSkillReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatLearnSkillAck::OPCODE,
                &gm::CheatLearnSkillAck::default().to_bytes(),
                corr,
            );
            true
        }
        2084 => true,
        gm::CheatPleaseReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatPleaseAck::OPCODE,
                &gm::CheatPleaseAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatQuestCompleteReq::OPCODE => {
            sess.handle.send_event(
                quests::QuestCompleteAck::OPCODE,
                &quests::QuestCompleteAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatQuestResetReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatQuestResetAck::OPCODE,
                &gm::CheatQuestResetAck::default().to_bytes(),
                corr,
            );
            true
        }
        quests::QuestAlimiChangeNot::OPCODE => true,
        gm::CheatQuestStartReq::OPCODE => true,
        gm::CheatInsertCoinReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatInsertCoinAck::OPCODE,
                &gm::CheatInsertCoinAck::default().to_bytes(),
                corr,
            );
            true
        }
        skills::UseLearnSkillItemReq::OPCODE => {
            sess.handle.send_event(
                skills::UseLearnSkillItemAck::OPCODE,
                &skills::UseLearnSkillItemAck::default().to_bytes(),
                corr,
            );
            true
        }
        skills::UpdateSkillLockedReq::OPCODE => {
            sess.handle.send_event(
                skills::UpdateSkillLockedAck::OPCODE,
                &skills::UpdateSkillLockedAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::AlarmUpdateReq::OPCODE => {
            sess.handle.send_event(
                social::AlarmUpdateAck::OPCODE,
                &social::AlarmUpdateAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::ContractUpdateReq::OPCODE => {
            sess.handle.send_event(
                social::ContractUpdateAck::OPCODE,
                &social::ContractUpdateAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatItemUpgradeReq::OPCODE => {
            sess.handle.send_event(
                inventory::ItemUpgradeAck::OPCODE,
                &inventory::ItemUpgradeAck::default().to_bytes(),
                corr,
            );
            true
        }
        quests::GetQuestTagReq::OPCODE => {
            sess.handle.send_event(
                quests::GetQuestTagAck::OPCODE,
                &quests::GetQuestTagAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::UseSpeakerItemReq::OPCODE => {
            sess.handle.send_event(
                social::UseSpeakerItemAck::OPCODE,
                &social::UseSpeakerItemAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatChangeStressReq::OPCODE => true,
        gm::CheatChangeItemQualityReq::OPCODE => true,
        inventory::DurabilityChangeReq::OPCODE => {
            sess.handle.send_event(
                inventory::DurabilityChangeAck::OPCODE,
                &inventory::DurabilityChangeAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::SealItemReq::OPCODE => {
            sess.handle.send_event(
                inventory::SealItemAck::OPCODE,
                &inventory::SealItemAck::default().to_bytes(),
                corr,
            );
            true
        }
        skills::SkillUpdateShowCoolTimeReq::OPCODE => true,
        inventory::DurabilityRepairByItemReq::OPCODE => true,
        guild::GuildFalloutStartReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildFalloutStartAck::OPCODE,
                &guild::GuildFalloutStartAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildFalloutStopReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildFalloutStopAck::OPCODE,
                &guild::GuildFalloutStopAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatGuildFalloutFinishReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatGuildFalloutFinishAck::OPCODE,
                &gm::CheatGuildFalloutFinishAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildGradeDelegationReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildGradeDelegationAck::OPCODE,
                &guild::GuildGradeDelegationAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildPersonExpulsionReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildPersonExpulsionAck::OPCODE,
                &guild::GuildPersonExpulsionAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildLevelUpReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildLevelUpAck::OPCODE,
                &guild::GuildLevelUpAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildViewedNoticeNot::OPCODE => true,
        guild::GuildNoticeDeleteReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildNoticeDeleteAck::OPCODE,
                &guild::GuildNoticeDeleteAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildDismissalStartReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildDismissalStartAck::OPCODE,
                &guild::GuildDismissalStartAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildDismissalStopReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildDismissalStopAck::OPCODE,
                &guild::GuildDismissalStopAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatGuildDismissalFinishReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatGuildDismissalFinishAck::OPCODE,
                &gm::CheatGuildDismissalFinishAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatGuildAddPointReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatGuildAddPointAck::OPCODE,
                &gm::CheatGuildAddPointAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatGuildLevelReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatGuildLevelAck::OPCODE,
                &gm::CheatGuildLevelAck::default().to_bytes(),
                corr,
            );
            true
        }
        2203 => true,
        2204 => true,
        guild::GuildLearnSkillReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildLearnSkillAck::OPCODE,
                &guild::GuildLearnSkillAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildSkillChangeUseStateReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildSkillChangeUseStateAck::OPCODE,
                &guild::GuildSkillChangeUseStateAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatGuildAllSkillInitReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatGuildAllSkillInitAck::OPCODE,
                &gm::CheatGuildAllSkillInitAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildAllSkillInitReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildAllSkillInitAck::OPCODE,
                &guild::GuildAllSkillInitAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::RefuseGuildInviteNot::OPCODE => true,
        gm::CheatDepotSizeIncreaseReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatDepotSizeIncreaseAck::OPCODE,
                &gm::CheatDepotSizeIncreaseAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatProficiencyChangeReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatProficiencyChangeAck::OPCODE,
                &gm::CheatProficiencyChangeAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatDepotShareExpireTimeAddReq::OPCODE => true,
        2242 => {
            sess.handle.send_event(
                commerce::DepotShareExpireTimeGetAck::OPCODE,
                &commerce::DepotShareExpireTimeGetAck::default().to_bytes(),
                corr,
            );
            true
        }
        lobby::CheatSystemDeleteCharacterReq::OPCODE => {
            sess.handle.send_event(
                lobby::CheatSystemDeleteCharacterAck::OPCODE,
                &lobby::CheatSystemDeleteCharacterAck::default().to_bytes(),
                corr,
            );
            true
        }
        2246 => {
            sess.handle.send_event(
                lobby::UndeleteCharacterAck::OPCODE,
                &lobby::UndeleteCharacterAck::default().to_bytes(),
                corr,
            );
            true
        }
        mail::PostSaveReq::OPCODE => {
            sess.handle.send_event(
                mail::PostSaveAck::OPCODE,
                &mail::PostSaveAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::MagicEnchantExpendSlotReq::OPCODE => {
            sess.handle.send_event(
                inventory::MagicEnchantExpendSlotAck::OPCODE,
                &inventory::MagicEnchantExpendSlotAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatVisibleChangeReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatVisibleChangeAck::OPCODE,
                &gm::CheatVisibleChangeAck::default().to_bytes(),
                corr,
            );
            true
        }
        stalls::BrokerPriceReq::OPCODE => {
            sess.handle.send_event(
                stalls::BrokerPriceAck::OPCODE,
                &stalls::BrokerPriceAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatRequestTeleportNot::OPCODE => {
            sess.handle.send_event(
                gm::AcknowledgeTeleportNot::OPCODE,
                &gm::AcknowledgeTeleportNot::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatKickCharReq::OPCODE => true,
        gm::CheatInitProficiencyReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatInitProficiencyAck::OPCODE,
                &gm::CheatInitProficiencyAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::RandomItemUpgradeReq::OPCODE => {
            sess.handle.send_event(
                inventory::RandomItemUpgradeAck::OPCODE,
                &inventory::RandomItemUpgradeAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::CronosRewardReq::OPCODE => {
            sess.handle.send_event(
                dungeon::CronosRewardAck::OPCODE,
                &dungeon::CronosRewardAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::CronosInfoReq::OPCODE => {
            sess.handle.send_event(
                dungeon::CronosInfoAck::OPCODE,
                &dungeon::CronosInfoAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::CronosDateReq::OPCODE => {
            sess.handle.send_event(
                dungeon::CronosDateAck::OPCODE,
                &dungeon::CronosDateAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::CronosTodayTimeReq::OPCODE => {
            sess.handle.send_event(
                dungeon::CronosTodayTimeAck::OPCODE,
                &dungeon::CronosTodayTimeAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::CronosStampReq::OPCODE => {
            sess.handle.send_event(
                dungeon::CronosStampAck::OPCODE,
                &dungeon::CronosStampAck::default().to_bytes(),
                corr,
            );
            true
        }
        skills::ReadjustQualityReq::OPCODE => {
            sess.handle.send_event(
                skills::ReadjustQualityAck::OPCODE,
                &skills::ReadjustQualityAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::ArenaGetInviteListReq::OPCODE => true,
        gm::CheatArenaLevelUpReq::OPCODE => true,
        guild::GuildNameChangeReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildNameChangeAck::OPCODE,
                &guild::GuildNameChangeAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatInsertPvpPointReq::OPCODE => true,
        lobby::CharNickChangeByIntegrateReq::OPCODE => {
            sess.handle.send_event(
                lobby::CharNickChangeByIntegrateAck::OPCODE,
                &lobby::CharNickChangeByIntegrateAck::default().to_bytes(),
                corr,
            );
            true
        }
        system::TitleChangeReq::OPCODE => true,
        inventory::ItemSpiritChangeReq::OPCODE => {
            sess.handle.send_event(
                inventory::ItemSpiritChangeAck::OPCODE,
                &inventory::ItemSpiritChangeAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::TameingMonsterInsertReq::OPCODE => {
            sess.handle.send_event(
                pets::TamingMonsterInsertAck::OPCODE,
                &pets::TamingMonsterInsertAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::TameingMonsterDeleteReq::OPCODE => {
            sess.handle.send_event(
                pets::TamingMonsterDeleteAck::OPCODE,
                &pets::TamingMonsterDeleteAck::default().to_bytes(),
                corr,
            );
            true
        }
        2352 => true,
        quests::TutorialMonsterDeadNot::OPCODE => true,
        social::ChatNotifyReq::OPCODE => {
            sess.handle.send_event(
                social::ChatNotifyAck::OPCODE,
                &social::ChatNotifyAck::default().to_bytes(),
                corr,
            );
            true
        }
        party::GuideWaitlistUpdateReq::OPCODE => {
            sess.handle.send_event(
                party::GuideWaitlistUpdateAck::OPCODE,
                &party::GuideWaitlistUpdateAck::default().to_bytes(),
                corr,
            );
            true
        }
        quests::GuideBeginnerUpdateReq::OPCODE => {
            sess.handle.send_event(
                party::GuideBeginnerUpdateAck::OPCODE,
                &party::GuideBeginnerUpdateAck::default().to_bytes(),
                corr,
            );
            true
        }
        party::GuideDonelistUpdateReq::OPCODE => {
            sess.handle.send_event(
                party::GuideDonelistUpdateAck::OPCODE,
                &party::GuideDonelistUpdateAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::AvatarZamInsertReq::OPCODE => {
            sess.handle.send_event(
                inventory::AvatarZamInsertAck::OPCODE,
                &inventory::AvatarZamInsertAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::AvatarZamEraseReq::OPCODE => {
            sess.handle.send_event(
                inventory::AvatarZamEraseAck::OPCODE,
                &inventory::AvatarZamEraseAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatDungeonCountClearReq::OPCODE => true,
        gm::CheatPersonalShopExpireTimeUpdateReq::OPCODE => true,
        gm::CheatPersonalShopExpireTimeClearReq::OPCODE => true,
        skills::InitProficiencyReq::OPCODE => {
            sess.handle.send_event(
                skills::InitProficiencyAck::OPCODE,
                &skills::InitProficiencyAck::default().to_bytes(),
                corr,
            );
            true
        }
        commerce::RouletteRollDiceReq::OPCODE => {
            sess.handle.send_event(
                commerce::RouletteRollDiceAck::OPCODE,
                &commerce::RouletteRollDiceAck::default().to_bytes(),
                corr,
            );
            true
        }
        commerce::RouletteNoticeReq::OPCODE => true,
        2390 => {
            sess.handle.send_event(
                events::RouletteManagerInfoAck::OPCODE,
                &events::RouletteManagerInfoAck::default().to_bytes(),
                corr,
            );
            true
        }
        commerce::BillingGetItemListReq::OPCODE => {
            sess.handle.send_event(
                commerce::BillingGetItemListAck::OPCODE,
                &commerce::BillingGetItemListAck::default().to_bytes(),
                corr,
            );
            true
        }
        commerce::BillingUseItemReq::OPCODE => {
            sess.handle.send_event(
                commerce::BillingUseItemAck::OPCODE,
                &commerce::BillingUseItemAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatBillingCashChangeReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatBillingCashChangeAck::OPCODE,
                &gm::CheatBillingCashChangeAck::default().to_bytes(),
                corr,
            );
            true
        }
        2402 => {
            sess.handle.send_event(
                lobby::DbListAck::OPCODE,
                &lobby::DbListAck::default().to_bytes(),
                corr,
            );
            true
        }
        lobby::EventDeleteCharacterReq::OPCODE => {
            sess.handle.send_event(
                lobby::EventDeleteCharacterAck::OPCODE,
                &lobby::EventDeleteCharacterAck::default().to_bytes(),
                corr,
            );
            true
        }
        system::CharVerifyStatReq::OPCODE => {
            sess.handle.send_event(
                system::CharVerifyStatAck::OPCODE,
                &system::CharVerifyStatAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::AvatarZamMergeReq::OPCODE => {
            sess.handle.send_event(
                inventory::AvatarZamMergeAck::OPCODE,
                &inventory::AvatarZamMergeAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatMissionCompleteReq::OPCODE => true,
        gm::CheatForceItemUpgradeReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatForceItemUpgradeAck::OPCODE,
                &gm::CheatForceItemUpgradeAck::default().to_bytes(),
                corr,
            );
            true
        }
        commerce::BeautyShopCareReq::OPCODE => {
            sess.handle.send_event(
                commerce::BeautyShopCareAck::OPCODE,
                &commerce::BeautyShopCareAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ActiveWarFlagReq::OPCODE => true,
        guild::GuildPersonArenaGradeModifyReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildPersonArenaGradeModifyAck::OPCODE,
                &guild::GuildPersonArenaGradeModifyAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::UseSelectedSkillChangeItemReq::OPCODE => {
            sess.handle.send_event(
                inventory::UseSelectedSkillChangeItemAck::OPCODE,
                &inventory::UseSelectedSkillChangeItemAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatDungeonMasterReq::OPCODE => true,
        inventory::AvatarMergeReq::OPCODE => {
            sess.handle.send_event(
                inventory::AvatarMergeAck::OPCODE,
                &inventory::AvatarMergeAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::RidingGetListReq::OPCODE => {
            sess.handle.send_event(
                pets::RidingGetListAck::OPCODE,
                &pets::RidingGetListAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::RidingRideObjectReq::OPCODE => {
            sess.handle.send_event(
                pets::RidingRideObjectAck::OPCODE,
                &pets::RidingRideObjectAck::default().to_bytes(),
                corr,
            );
            true
        }
        lobby::CharSlotExtendReq::OPCODE => {
            sess.handle.send_event(
                lobby::CharSlotExtendAck::OPCODE,
                &lobby::CharSlotExtendAck::default().to_bytes(),
                corr,
            );
            true
        }
        system::AchieveUpdateReq::OPCODE => {
            sess.handle.send_event(
                quests::AchieveUpdateAck::OPCODE,
                &quests::AchieveUpdateAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildSiegeChangeOfficerReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildSiegeChangeOfficerAck::OPCODE,
                &guild::GuildSiegeChangeOfficerAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildPersonSiegeTeamIdxModifyReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildPersonSiegeTeamIdxModifyAck::OPCODE,
                &guild::GuildPersonSiegeTeamIdxModifyAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::DepotSlotExtendReq::OPCODE => {
            sess.handle.send_event(
                inventory::DepotSlotExtendAck::OPCODE,
                &inventory::DepotSlotExtendAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetCreateReq::OPCODE => {
            sess.handle.send_event(
                pets::PetCreateAck::OPCODE,
                &pets::PetCreateAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetDeleteReq::OPCODE => {
            sess.handle.send_event(
                pets::PetDeleteAck::OPCODE,
                &pets::PetDeleteAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetReleaseSummonReq::OPCODE => {
            sess.handle.send_event(
                pets::PetReleaseSummonAck::OPCODE,
                &pets::PetReleaseSummonAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetSaveReq::OPCODE => {
            sess.handle.send_event(
                pets::PetSaveAck::OPCODE,
                &pets::PetSaveAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetLoadReq::OPCODE => {
            sess.handle.send_event(
                pets::PetLoadAck::OPCODE,
                &pets::PetLoadAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetReplaceReq::OPCODE => {
            sess.handle.send_event(
                pets::PetReplaceAck::OPCODE,
                &pets::PetReplaceAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetEatNormalReq::OPCODE => {
            sess.handle.send_event(
                pets::PetEatNormalAck::OPCODE,
                &pets::PetEatNormalAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetEatCashReq::OPCODE => {
            sess.handle.send_event(
                pets::PetEatCashAck::OPCODE,
                &pets::PetEatCashAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetEvolutionReq::OPCODE => {
            sess.handle.send_event(
                pets::PetEvolutionAck::OPCODE,
                &pets::PetEvolutionAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatPetLevelReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatPetLevelAck::OPCODE,
                &gm::CheatPetLevelAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatPetSatietyReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatPetSatietyAck::OPCODE,
                &gm::CheatPetSatietyAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatPetEvolutionReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatPetEvolutionAck::OPCODE,
                &gm::CheatPetEvolutionAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetCashFoodEquipReq::OPCODE => {
            sess.handle.send_event(
                pets::PetCashFoodEquipAck::OPCODE,
                &pets::PetCashFoodEquipAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetCashFoodUnequipReq::OPCODE => {
            sess.handle.send_event(
                pets::PetCashFoodUnequipAck::OPCODE,
                &pets::PetCashFoodUnequipAck::default().to_bytes(),
                corr,
            );
            true
        }
        quests::NpcMakingKairoReq::OPCODE => {
            sess.handle.send_event(
                quests::NpcMakingKairoAck::OPCODE,
                &quests::NpcMakingKairoAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetExtendDepotReq::OPCODE => {
            sess.handle.send_event(
                pets::PetExtendDepotAck::OPCODE,
                &pets::PetExtendDepotAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::PetSwitchStorageReq::OPCODE => {
            sess.handle.send_event(
                pets::PetSwitchStorageAck::OPCODE,
                &pets::PetSwitchStorageAck::default().to_bytes(),
                corr,
            );
            true
        }
        2509 => true,
        pets::PetNickChangeReq::OPCODE => {
            sess.handle.send_event(
                pets::PetNickChangeAck::OPCODE,
                &pets::PetNickChangeAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatTitleGetAllReq::OPCODE => true,
        gm::CheatTitleChangeReq::OPCODE => true,
        gm::CheatAchieveCompleteReq::OPCODE => true,
        fishing::FishingStopReq::OPCODE => {
            sess.handle.send_event(
                fishing::FishingStopAck::OPCODE,
                &fishing::FishingStopAck::default().to_bytes(),
                corr,
            );
            true
        }
        commerce::StorageShareReq::OPCODE => {
            sess.handle.send_event(
                commerce::StorageShareAck::OPCODE,
                &commerce::StorageShareAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ClearRankHistoryInfoReq::OPCODE => {
            sess.handle.send_event(
                dungeon::ClearRankHistoryInfoAck::OPCODE,
                &dungeon::ClearRankHistoryInfoAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::AvatarChangerReq::OPCODE => {
            sess.handle.send_event(
                inventory::AvatarChangerAck::OPCODE,
                &inventory::AvatarChangerAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::ItemDecomposeReq::OPCODE => {
            sess.handle.send_event(
                inventory::ItemDecomposeAck::OPCODE,
                &inventory::ItemDecomposeAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::RandomOptionChangeReq::OPCODE => {
            sess.handle.send_event(
                inventory::RandomOptionChangeAck::OPCODE,
                &inventory::RandomOptionChangeAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::LeagueSeasonArenaCharStatUpdateReq::OPCODE => {
            sess.handle.send_event(
                arena::LeagueSeasonArenaCharStatUpdateAck::OPCODE,
                &arena::LeagueSeasonArenaCharStatUpdateAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatLeagueSeasonArenaStatExpReq::OPCODE => true,
        arena::LeagueSeasonArenaCharStatInitReq::OPCODE => {
            sess.handle.send_event(
                arena::LeagueSeasonArenaCharStatInitAck::OPCODE,
                &arena::LeagueSeasonArenaCharStatInitAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::FriendBlockListAddReq::OPCODE => {
            sess.handle.send_event(
                social::FriendBlockListAddAck::OPCODE,
                &social::FriendBlockListAddAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::FriendBlockListDeleteReq::OPCODE => {
            sess.handle.send_event(
                social::FriendBlockListDeleteAck::OPCODE,
                &social::FriendBlockListDeleteAck::default().to_bytes(),
                corr,
            );
            true
        }
        2569 => {
            sess.handle.send_event(
                social::FriendBlockListRequestAck::OPCODE,
                &social::FriendBlockListRequestAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::FriendBlockListUpdateReq::OPCODE => {
            sess.handle.send_event(
                social::FriendBlockListUpdateAck::OPCODE,
                &social::FriendBlockListUpdateAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::UseItemLeaguePointAddReq::OPCODE => {
            sess.handle.send_event(
                inventory::UseItemLeaguePointAddAck::OPCODE,
                &inventory::UseItemLeaguePointAddAck::default().to_bytes(),
                corr,
            );
            true
        }
        skills::DualSkillChangeIndexReq::OPCODE => {
            sess.handle.send_event(
                skills::DualSkillChangeIndexAck::OPCODE,
                &skills::DualSkillChangeIndexAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::RareAvatarChangeLookReq::OPCODE => {
            sess.handle.send_event(
                inventory::RareAvatarChangeLookAck::OPCODE,
                &inventory::RareAvatarChangeLookAck::default().to_bytes(),
                corr,
            );
            true
        }
        stalls::SaleByBulkOptionReq::OPCODE => {
            sess.handle.send_event(
                stalls::SaleByBulkOptionAck::OPCODE,
                &stalls::SaleByBulkOptionAck::default().to_bytes(),
                corr,
            );
            true
        }
        stalls::SaleByBulkRegistReq::OPCODE => {
            sess.handle.send_event(
                stalls::SaleByBulkRegistAck::OPCODE,
                &stalls::SaleByBulkRegistAck::default().to_bytes(),
                corr,
            );
            true
        }
        commerce::SellItemAllReq::OPCODE => {
            sess.handle.send_event(
                commerce::SellItemAllAck::OPCODE,
                &commerce::SellItemAllAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::BagChangeSellEnableReq::OPCODE => {
            sess.handle.send_event(
                inventory::BagChangeSellEnableAck::OPCODE,
                &inventory::BagChangeSellEnableAck::default().to_bytes(),
                corr,
            );
            true
        }
        system::HttpNoticeCheckReq::OPCODE => {
            sess.handle.send_event(
                system::HttpNoticeCheckAck::OPCODE,
                &system::HttpNoticeCheckAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::AvatarZamSeparateReq::OPCODE => {
            sess.handle.send_event(
                inventory::AvatarZamSeparateAck::OPCODE,
                &inventory::AvatarZamSeparateAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::CitadelRoundClearReq::OPCODE => {
            sess.handle.send_event(
                guild::CitadelRoundClearAck::OPCODE,
                &guild::CitadelRoundClearAck::default().to_bytes(),
                corr,
            );
            true
        }
        2601 => {
            sess.handle.send_event(
                pets::MonsterCardListAck::OPCODE,
                &pets::MonsterCardListAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::MonsterCardInsertReq::OPCODE => {
            sess.handle.send_event(
                pets::MonsterCardInsertAck::OPCODE,
                &pets::MonsterCardInsertAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::MonsterCardMergeReq::OPCODE => {
            sess.handle.send_event(
                pets::MonsterCardMergeAck::OPCODE,
                &pets::MonsterCardMergeAck::default().to_bytes(),
                corr,
            );
            true
        }
        2608 => {
            sess.handle.send_event(
                pets::MonsterCardDeckAck::OPCODE,
                &pets::MonsterCardDeckAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::MonsterCardSetCharDeckReq::OPCODE => {
            sess.handle.send_event(
                pets::MonsterCardSetCharDeckAck::OPCODE,
                &pets::MonsterCardSetCharDeckAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatMonsterCardInsertReq::OPCODE => true,
        pets::MonsterCardReleaseAllCharReq::OPCODE => {
            sess.handle.send_event(
                pets::MonsterCardReleaseAllCharAck::OPCODE,
                &pets::MonsterCardReleaseAllCharAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::MonsterCardExtendSlotReq::OPCODE => {
            sess.handle.send_event(
                pets::MonsterCardExtendSlotAck::OPCODE,
                &pets::MonsterCardExtendSlotAck::default().to_bytes(),
                corr,
            );
            true
        }
        2617 => {
            sess.handle.send_event(
                pets::MonsterCardAlbumAck::OPCODE,
                &pets::MonsterCardAlbumAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatMonsterCardClearReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatMonsterCardClearAck::OPCODE,
                &gm::CheatMonsterCardClearAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatIndulgenceTimeChangeReq::OPCODE => true,
        inventory::ItemClassSmeltingReq::OPCODE => {
            sess.handle.send_event(
                inventory::ItemClassSmeltingAck::OPCODE,
                &inventory::ItemClassSmeltingAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::MonsterCardLottoRegReq::OPCODE => {
            sess.handle.send_event(
                pets::MonsterCardLottoRegAck::OPCODE,
                &pets::MonsterCardLottoRegAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::MonsterCardGetRewardLottoReq::OPCODE => {
            sess.handle.send_event(
                pets::MonsterCardGetRewardLottoAck::OPCODE,
                &pets::MonsterCardGetRewardLottoAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::MonsterCardGetRewardPointArrivalReq::OPCODE => {
            sess.handle.send_event(
                pets::MonsterCardGetRewardPointArrivalAck::OPCODE,
                &pets::MonsterCardGetRewardPointArrivalAck::default().to_bytes(),
                corr,
            );
            true
        }
        pets::RidingExpireUpdateReq::OPCODE => {
            sess.handle.send_event(
                pets::RidingExpireUpdateAck::OPCODE,
                &pets::RidingExpireUpdateAck::default().to_bytes(),
                corr,
            );
            true
        }
        party::TeachingStressRewardReq::OPCODE => {
            sess.handle.send_event(
                party::TeachingStressRewardAck::OPCODE,
                &party::TeachingStressRewardAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ExploreStartReq::OPCODE => {
            sess.handle.send_event(
                dungeon::ExploreStartAck::OPCODE,
                &dungeon::ExploreStartAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ExploreCancelReq::OPCODE => {
            sess.handle.send_event(
                dungeon::ExploreCancelAck::OPCODE,
                &dungeon::ExploreCancelAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ExploreGetRewardReq::OPCODE => {
            sess.handle.send_event(
                dungeon::ExploreGetRewardAck::OPCODE,
                &dungeon::ExploreGetRewardAck::default().to_bytes(),
                corr,
            );
            true
        }
        party::TeachingGraduationRewardReq::OPCODE => true,
        gm::CheatExploreCompleteReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatExploreCompleteAck::OPCODE,
                &gm::CheatExploreCompleteAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ExploreCancelByUserUidReq::OPCODE => {
            sess.handle.send_event(
                dungeon::ExploreCancelByUserUidAck::OPCODE,
                &dungeon::ExploreCancelByUserUidAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatTeachingChangeInfoReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatTeachingChangeInfoAck::OPCODE,
                &gm::CheatTeachingChangeInfoAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::FixItemUpgradeReq::OPCODE => {
            sess.handle.send_event(
                inventory::FixItemUpgradeAck::OPCODE,
                &inventory::FixItemUpgradeAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildPersonIntroductionReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildPersonIntroductionAck::OPCODE,
                &guild::GuildPersonIntroductionAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildBrokerListReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildBrokerListAck::OPCODE,
                &guild::GuildBrokerListAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildBrokerBidReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildBrokerBidAck::OPCODE,
                &guild::GuildBrokerBidAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildBrokerReturnPointReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildBrokerReturnPointAck::OPCODE,
                &guild::GuildBrokerReturnPointAck::default().to_bytes(),
                corr,
            );
            true
        }
        guild::GuildSupplyGetRewardReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildSupplyGetRewardAck::OPCODE,
                &guild::GuildSupplyGetRewardAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatGuildBrokerExitReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatGuildBrokerExitAck::OPCODE,
                &gm::CheatGuildBrokerExitAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatGuildBrokerRewardReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatGuildBrokerRewardAck::OPCODE,
                &gm::CheatGuildBrokerRewardAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatChangeValidGuildCountReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatChangeValidGuildCountAck::OPCODE,
                &gm::CheatChangeValidGuildCountAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::WatchEventSeenReq::OPCODE => {
            sess.handle.send_event(
                social::WatchEventSeenAck::OPCODE,
                &social::WatchEventSeenAck::default().to_bytes(),
                corr,
            );
            true
        }
        inventory::MarkOptionChangeReq::OPCODE => {
            sess.handle.send_event(
                inventory::MarkOptionChangeAck::OPCODE,
                &inventory::MarkOptionChangeAck::default().to_bytes(),
                corr,
            );
            true
        }
        system::UseArenaSpItemReq::OPCODE => {
            sess.handle.send_event(
                system::UseArenaSpItemAck::OPCODE,
                &system::UseArenaSpItemAck::default().to_bytes(),
                corr,
            );
            true
        }
        commerce::SteamInitBuyItemNot::OPCODE => true,
        2713 => {
            sess.handle.send_event(
                commerce::SteamFinalizeBuyItemAck::OPCODE,
                &commerce::SteamFinalizeBuyItemAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::GbbChallengeReq::OPCODE => {
            sess.handle.send_event(
                arena::GbbChallengeAck::OPCODE,
                &arena::GbbChallengeAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::GbbGiveupReq::OPCODE => {
            sess.handle.send_event(
                arena::GbbGiveupAck::OPCODE,
                &arena::GbbGiveupAck::default().to_bytes(),
                corr,
            );
            true
        }
        commerce::SteamBuyPackageReq::OPCODE => true,
        quests::NpcSealItemReq::OPCODE => {
            sess.handle.send_event(
                quests::NpcSealItemAck::OPCODE,
                &quests::NpcSealItemAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::LeaveRoomReq::OPCODE => {
            sess.handle.send_event(
                dungeon::LeaveRoomAck::OPCODE,
                &dungeon::LeaveRoomAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::BanishUserReq::OPCODE => {
            sess.handle.send_event(
                social::BanishUserAck::OPCODE,
                &social::BanishUserAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ChangeRoomInfoReq::OPCODE => {
            sess.handle.send_event(
                dungeon::ChangeRoomInfoAck::OPCODE,
                &dungeon::ChangeRoomInfoAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::ChangeTeamReq::OPCODE => {
            sess.handle.send_event(
                social::ChangeTeamAck::OPCODE,
                &social::ChangeTeamAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ChangeRoomHostReq::OPCODE => {
            sess.handle.send_event(
                dungeon::ChangeRoomHostAck::OPCODE,
                &dungeon::ChangeRoomHostAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::ChatReq::OPCODE => {
            sess.handle.send_event(
                social::ChatAck::OPCODE,
                &social::ChatAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::RequestJoinRoomReq::OPCODE => {
            sess.handle.send_event(
                dungeon::RequestJoinRoomAck::OPCODE,
                &dungeon::RequestJoinRoomAck::default().to_bytes(),
                corr,
            );
            true
        }
        party::PartyInviteReq::OPCODE => {
            sess.handle.send_event(
                party::PartyInviteAck::OPCODE,
                &party::PartyInviteAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::MonsterDeadReq::OPCODE => true,
        inventory::PickUpItemReq::OPCODE => {
            sess.handle.send_event(
                inventory::PickUpItemAck::OPCODE,
                &inventory::PickUpItemAck::default().to_bytes(),
                corr,
            );
            true
        }
        commerce::InsertTradeItemReq::OPCODE => {
            sess.handle.send_event(
                commerce::InsertTradeItemAck::OPCODE,
                &commerce::InsertTradeItemAck::default().to_bytes(),
                corr,
            );
            true
        }
        commerce::DeleteTradeItemReq::OPCODE => {
            sess.handle.send_event(
                commerce::DeleteTradeItemAck::OPCODE,
                &commerce::DeleteTradeItemAck::default().to_bytes(),
                corr,
            );
            true
        }
        party::InviteUseNickReq::OPCODE => {
            sess.handle.send_event(
                party::PartyInviteAck::OPCODE,
                &party::PartyInviteAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ChangeDungeonLayerNot::OPCODE => true,
        arena::DuelStartReq::OPCODE => {
            sess.handle.send_event(
                arena::DuelStartAck::OPCODE,
                &arena::DuelStartAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::DuelP2pDirectConnectResultNot::OPCODE => true,
        gm::CheatFullItemDropNot::OPCODE => true,
        gm::CheatViewItemDropNot::OPCODE => true,
        guild::GuildCreateProposalReq::OPCODE => {
            sess.handle.send_event(
                guild::GuildCreateProposalAck::OPCODE,
                &guild::GuildCreateProposalAck::default().to_bytes(),
                corr,
            );
            true
        }
        lobby::ImpliedJoinLayerReq::OPCODE => true,
        gm::CheatSummonRequestNot::OPCODE => true,
        party::SummonAcknowledgeReq::OPCODE => true,
        arena::ArenaBanishUserReq::OPCODE => {
            sess.handle.send_event(
                arena::ArenaBanishUserAck::OPCODE,
                &arena::ArenaBanishUserAck::default().to_bytes(),
                corr,
            );
            true
        }
        lobby::ArenaBackToSquareReq::OPCODE => true,
        arena::ArenaStartGameReq::OPCODE => {
            sess.handle.send_event(
                arena::ArenaStartGameAck::OPCODE,
                &arena::ArenaStartGameAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::ArenaReadyGameReq::OPCODE => {
            sess.handle.send_event(
                arena::ArenaReadyGameAck::OPCODE,
                &arena::ArenaReadyGameAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::ArenaRandomMatchingRequestReq::OPCODE => {
            sess.handle.send_event(
                arena::ArenaRandomMatchingRequestAck::OPCODE,
                &arena::ArenaRandomMatchingRequestAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ClearRankInfoReq::OPCODE => {
            sess.handle.send_event(
                dungeon::ClearRankInfoAck::OPCODE,
                &dungeon::ClearRankInfoAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::TrainingJoinRoomReq::OPCODE => {
            sess.handle.send_event(
                dungeon::TrainingJoinRoomAck::OPCODE,
                &dungeon::TrainingJoinRoomAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::TrainingLeaveRoomReq::OPCODE => {
            sess.handle.send_event(
                dungeon::TrainingLeaveRoomAck::OPCODE,
                &dungeon::TrainingLeaveRoomAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::MonsterRegenReq::OPCODE => {
            sess.handle.send_event(
                dungeon::MonsterRegenAck::OPCODE,
                &dungeon::MonsterRegenAck::default().to_bytes(),
                corr,
            );
            true
        }
        stalls::PersonalShopBuyReq::OPCODE => {
            sess.handle.send_event(
                stalls::PersonalShopBuyAck::OPCODE,
                &stalls::PersonalShopBuyAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatForceItemDropNot::OPCODE => true,
        system::SecondPassCreateReq::OPCODE => {
            sess.handle.send_event(
                system::SecondPassCreateAck::OPCODE,
                &system::SecondPassCreateAck::default().to_bytes(),
                corr,
            );
            true
        }
        system::SecondPassModifyReq::OPCODE => {
            sess.handle.send_event(
                system::SecondPassModifyAck::OPCODE,
                &system::SecondPassModifyAck::default().to_bytes(),
                corr,
            );
            true
        }
        system::SecondPassAuthReq::OPCODE => {
            sess.handle.send_event(
                system::SecondPassAuthAck::OPCODE,
                &system::SecondPassAuthAck::default().to_bytes(),
                corr,
            );
            true
        }
        gm::CheatSecondPassDeleteReq::OPCODE => {
            sess.handle.send_event(
                gm::CheatSecondPassDeleteAck::OPCODE,
                &gm::CheatSecondPassDeleteAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::ArenaChangeRoomCharInfoReq::OPCODE => {
            sess.handle.send_event(
                arena::ArenaChangeRoomCharInfoAck::OPCODE,
                &arena::ArenaChangeRoomCharInfoAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::ArenaChangeSlotCharInfoReq::OPCODE => {
            sess.handle.send_event(
                arena::ArenaChangeSlotCharInfoAck::OPCODE,
                &arena::ArenaChangeSlotCharInfoAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::ArenaTeamCreateReq::OPCODE => {
            sess.handle.send_event(
                arena::ArenaTeamCreateAck::OPCODE,
                &arena::ArenaTeamCreateAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::ArenaTeamJoinReq::OPCODE => {
            sess.handle.send_event(
                arena::ArenaTeamJoinAck::OPCODE,
                &arena::ArenaTeamJoinAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::ArenaTeamLeaveReq::OPCODE => {
            sess.handle.send_event(
                arena::ArenaTeamLeaveAck::OPCODE,
                &arena::ArenaTeamLeaveAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::ArenaTeamBanishReq::OPCODE => {
            sess.handle.send_event(
                arena::ArenaTeamBanishAck::OPCODE,
                &arena::ArenaTeamBanishAck::default().to_bytes(),
                corr,
            );
            true
        }
        arena::ArenaTeamChangeHostReq::OPCODE => true,
        arena::ArenaChangeTeamInfoReq::OPCODE => true,
        dungeon::TreasureFindReq::OPCODE => {
            sess.handle.send_event(
                dungeon::TreasureFindAck::OPCODE,
                &dungeon::TreasureFindAck::default().to_bytes(),
                corr,
            );
            true
        }
        events::RequestTeachingReq::OPCODE => {
            sess.handle.send_event(
                events::RequestTeachingAck::OPCODE,
                &events::RequestTeachingAck::default().to_bytes(),
                corr,
            );
            true
        }
        events::AcceptRequestTeachingReq::OPCODE => {
            sess.handle.send_event(
                events::AcceptRequestTeachingAck::OPCODE,
                &events::AcceptRequestTeachingAck::default().to_bytes(),
                corr,
            );
            true
        }
        party::TeachingSummonAcceptReq::OPCODE => {
            sess.handle.send_event(
                party::TeachingSummonAcceptAck::OPCODE,
                &party::TeachingSummonAcceptAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ExploreJoinReq::OPCODE => {
            sess.handle.send_event(
                dungeon::ExploreJoinAck::OPCODE,
                &dungeon::ExploreJoinAck::default().to_bytes(),
                corr,
            );
            true
        }
        dungeon::ExploreLeaveReq::OPCODE => {
            sess.handle.send_event(
                dungeon::ExploreLeaveAck::OPCODE,
                &dungeon::ExploreLeaveAck::default().to_bytes(),
                corr,
            );
            true
        }
        events::GoldGoblinAttackReq::OPCODE => {
            sess.handle.send_event(
                events::GoldGoblinAttackAck::OPCODE,
                &events::GoldGoblinAttackAck::default().to_bytes(),
                corr,
            );
            true
        }
        events::GoldGoblinDeadReq::OPCODE => {
            sess.handle.send_event(
                events::GoldGoblinDeadAck::OPCODE,
                &events::GoldGoblinDeadAck::default().to_bytes(),
                corr,
            );
            true
        }
        quests::QuestItemDropReq::OPCODE => {
            sess.handle.send_event(
                quests::QuestItemDropAck::OPCODE,
                &quests::QuestItemDropAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::RequestCharInfoByNickReq::OPCODE => true,
        stalls::PersonalShopGetProductsReq::OPCODE => {
            sess.handle.send_event(
                stalls::PersonalShopGetProductsAck::OPCODE,
                &stalls::PersonalShopGetProductsAck::default().to_bytes(),
                corr,
            );
            true
        }
        social::RequestItemInfoReq::OPCODE => {
            sess.handle.send_event(
                social::RequestItemInfoAck::OPCODE,
                &social::RequestItemInfoAck::default().to_bytes(),
                corr,
            );
            true
        }
        party::TeachingDeleteReq::OPCODE => {
            sess.handle.send_event(
                party::TeachingDeleteAck::OPCODE,
                &party::TeachingDeleteAck::default().to_bytes(),
                corr,
            );
            true
        }
        party::TeachingSummonRequestReq::OPCODE => {
            sess.handle.send_event(
                party::TeachingSummonRequestAck::OPCODE,
                &party::TeachingSummonRequestAck::default().to_bytes(),
                corr,
            );
            true
        }
        _ => false,
    }
}
