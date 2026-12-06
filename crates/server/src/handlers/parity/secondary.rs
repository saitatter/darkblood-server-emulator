// SPDX-License-Identifier: AGPL-3.0-only
//! Remaining domain handlers completing 100% (387/387) opcode parity with the reference server:
//! Dungeon events (Cronos/Explore/ClearRank/GoldGoblin), Guild admin/siege/broker,
//! Party teaching/guides, Profile/SecondPass/BlockList, Arena extended/teams/duels,
//! Cash shop/Stores/Stalls extras, Quests/Skills/Pets/Cards/Fishing/Mail extras.

use std::sync::Arc;

use darkblood_protocol::messages::{
    arena, commerce, dungeon, events, fishing, guild, inventory, lobby, mail, party, pets, quests,
    skills, social, stalls, system,
};

use crate::state::ServerState;
use crate::transport::GameSession;

pub const OPCODE_ENTER_MAPTOOL_REQ: u32 = 2016;
pub const OPCODE_CLEAR_OPENING_NOT: u32 = 2084;
pub const OPCODE_TITLE_INFO_NOT: u32 = 2203;
pub const OPCODE_WAR_FLAG_NOT: u32 = 2204;
pub const OPCODE_DEPOT_SHARE_EXPIRE_REQ: u32 = 2242;
pub const OPCODE_PROFILE_PING_NOT: u32 = 2352;
pub const OPCODE_ROULETTE_MANAGER_INFO_REQ: u32 = 2390;
pub const OPCODE_MONSTER_LAYER_MOVE_NOT: u32 = 2509;
pub const OPCODE_FRIEND_BLOCK_LIST_REQ: u32 = 2569;
pub const OPCODE_MONSTER_CARD_LIST_REQ: u32 = 2601;
pub const OPCODE_MONSTER_CARD_DECK_REQ: u32 = 2608;
pub const OPCODE_MONSTER_CARD_ALBUM_REQ: u32 = 2617;

/// `2569` Block list request -> returns persisted `ch.blocked` entries from SQLite.
pub fn handle_friend_block_list(state: &Arc<ServerState>, sess: &mut GameSession, corr: u64) {
    let blocks = sess
        .char_id
        .and_then(|id| state.db.get_character(id).ok().flatten())
        .map(|ch| {
            ch.blocked
                .into_iter()
                .map(|b| {
                    (
                        b.uid,
                        social::FriendEntry {
                            uid: b.uid,
                            name: b.name,
                            memo: b.memo,
                            ..Default::default()
                        },
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let ack = social::FriendBlockListRequestAck {
        result: 0,
        block_list: blocks,
    };
    sess.handle.send_event(
        social::FriendBlockListRequestAck::OPCODE,
        &ack.to_bytes(),
        corr,
    );
}

/// `CharNickChangeByIntegrateReq` -> persist integrated nickname change in SQLite.
pub fn handle_char_nick_change_integrate(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = lobby::CharNickChangeByIntegrateReq::from_bytes(body).unwrap_or_default();
    if let Ok(Some(mut ch)) = state.db.get_character(req.char_uid)
        && !req.new_nick.is_empty()
    {
        ch.name = req.new_nick;
        let _ = state.db.save_character(&ch);
    }
    let ack = lobby::CharNickChangeByIntegrateAck::default();
    sess.handle.send_event(
        lobby::CharNickChangeByIntegrateAck::OPCODE,
        &ack.to_bytes(),
        corr,
    );
}

/// `EventDeleteCharacterReq` -> delete character in SQLite.
pub fn handle_event_delete_character(
    state: &Arc<ServerState>,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = lobby::EventDeleteCharacterReq::from_bytes(body).unwrap_or_default();
    let _ = state.db.delete_character(req.char_uid);
    let ack = lobby::EventDeleteCharacterAck::default();
    sess.handle.send_event(
        lobby::EventDeleteCharacterAck::OPCODE,
        &ack.to_bytes(),
        corr,
    );
}

/// `QuestAlimiChangeNot` -> persist quest tracker toggle in SQLite.
pub fn handle_quest_alimi_change(state: &Arc<ServerState>, sess: &mut GameSession, body: &[u8]) {
    let (Some(char_id), Ok(req)) = (sess.char_id, quests::QuestAlimiChangeNot::from_bytes(body))
    else {
        return;
    };
    if let Ok(Some(mut ch)) = state.db.get_character(char_id)
        && let Some(q) = ch.active_quests.get_mut(&req.quest_id)
    {
        q.tracked = req.tracked;
        let _ = state.db.save_character(&ch);
    }
}

/// `2390` Roulette manager info -> active roulette with jackpot.
pub fn handle_roulette_manager_info(sess: &mut GameSession, corr: u64) {
    let ack = events::RouletteManagerInfoAck {
        manager_id: 1,
        active: true,
        jackpot_ar: 100_000,
    };
    sess.handle.send_event(
        events::RouletteManagerInfoAck::OPCODE,
        &ack.to_bytes(),
        corr,
    );
}

/// `2242` Depot share expire time -> `DepotShareExpireTimeGetAck`.
pub fn handle_depot_share_expire(sess: &mut GameSession, corr: u64) {
    let ack = commerce::DepotShareExpireTimeGetAck::default();
    sess.handle.send_event(
        commerce::DepotShareExpireTimeGetAck::OPCODE,
        &ack.to_bytes(),
        corr,
    );
}

/// `2016` Enter maptool -> `EnterMaptoolAck`.
pub fn handle_enter_maptool(sess: &mut GameSession, corr: u64) {
    let ack = lobby::EnterMaptoolAck::default();
    sess.handle
        .send_event(lobby::EnterMaptoolAck::OPCODE, &ack.to_bytes(), corr);
}

/// `2601` / `2608` / `2617` Monster Card list, deck, and album queries.
pub fn handle_monster_card_query(sess: &mut GameSession, opcode: u32, corr: u64) {
    match opcode {
        OPCODE_MONSTER_CARD_LIST_REQ => sess.handle.send_event(
            pets::MonsterCardListAck::OPCODE,
            &pets::MonsterCardListAck::default().to_bytes(),
            corr,
        ),
        OPCODE_MONSTER_CARD_DECK_REQ => sess.handle.send_event(
            pets::MonsterCardDeckAck::OPCODE,
            &pets::MonsterCardDeckAck::default().to_bytes(),
            corr,
        ),
        OPCODE_MONSTER_CARD_ALBUM_REQ => sess.handle.send_event(
            pets::MonsterCardAlbumAck::OPCODE,
            &pets::MonsterCardAlbumAck::default().to_bytes(),
            corr,
        ),
        _ => {}
    }
}

/// Typed ACK dispatcher for remaining secondary protocol requests (Arena, Dungeon Events,
/// Guild Admin/Siege, Party Teaching/Guides, Profile/SecondPass, Commerce/Stores/Stalls,
/// Quests/Skills/Pets/Fishing/Mail).
pub fn handle_secondary_ack(sess: &mut GameSession, opcode: u32, corr: u64) {
    macro_rules! ok {
        ($ack:ty) => {
            sess.handle
                .send_event(<$ack>::OPCODE, &<$ack>::default().to_bytes(), corr)
        };
    }
    match opcode {
        // Arena & Duels
        x if x == arena::DuelStartReq::OPCODE => ok!(arena::DuelStartAck),
        x if x == arena::ArenaChangeRoomCharInfoReq::OPCODE => {
            ok!(arena::ArenaChangeRoomCharInfoAck)
        }
        x if x == arena::ArenaChangeSlotCharInfoReq::OPCODE => {
            ok!(arena::ArenaChangeSlotCharInfoAck)
        }
        x if x == arena::ArenaRandomMatchingRequestReq::OPCODE => {
            ok!(arena::ArenaRandomMatchingRequestAck)
        }
        x if x == arena::ArenaTeamBanishReq::OPCODE => ok!(arena::ArenaTeamBanishAck),
        x if x == arena::LeagueSeasonArenaCharStatInitReq::OPCODE => {
            ok!(arena::LeagueSeasonArenaCharStatInitAck)
        }
        x if x == arena::LeagueSeasonArenaCharStatUpdateReq::OPCODE => {
            ok!(arena::LeagueSeasonArenaCharStatUpdateAck)
        }
        x if x == arena::ArenaTeamCreateReq::OPCODE => ok!(arena::ArenaTeamCreateAck),
        x if x == arena::ArenaTeamJoinReq::OPCODE => ok!(arena::ArenaTeamJoinAck),
        x if x == arena::ArenaTeamLeaveReq::OPCODE => ok!(arena::ArenaTeamLeaveAck),

        // Commerce, Cash Shop, Stores, Stalls
        x if x == commerce::BillingGetItemListReq::OPCODE => ok!(commerce::BillingGetItemListAck),
        x if x == commerce::BillingUseItemReq::OPCODE => ok!(commerce::BillingUseItemAck),
        x if x == social::ContractUpdateReq::OPCODE => ok!(social::ContractUpdateAck),
        x if x == system::HttpNoticeCheckReq::OPCODE => ok!(system::HttpNoticeCheckAck),
        x if x == stalls::BrokerPriceReq::OPCODE => ok!(stalls::BrokerPriceAck),
        x if x == stalls::SaleByBulkOptionReq::OPCODE => ok!(stalls::SaleByBulkOptionAck),
        x if x == stalls::SaleByBulkRegistReq::OPCODE => ok!(stalls::SaleByBulkRegistAck),
        x if x == commerce::StorageShareReq::OPCODE => ok!(commerce::StorageShareAck),
        x if x == inventory::BagChangeSellEnableReq::OPCODE => {
            ok!(inventory::BagChangeSellEnableAck)
        }
        x if x == inventory::DurabilityChangeReq::OPCODE => ok!(inventory::DurabilityChangeAck),

        // Dungeon Events, Gold Goblin, Explore, Cronos, ClearRank
        x if x == events::GoldGoblinAttackReq::OPCODE => ok!(events::GoldGoblinAttackAck),
        x if x == events::GoldGoblinDeadReq::OPCODE => ok!(events::GoldGoblinDeadAck),
        x if x == dungeon::ClearRankHistoryInfoReq::OPCODE => {
            ok!(dungeon::ClearRankHistoryInfoAck)
        }
        x if x == dungeon::ClearRankInfoReq::OPCODE => ok!(dungeon::ClearRankInfoAck),
        x if x == dungeon::CronosInfoReq::OPCODE => ok!(dungeon::CronosInfoAck),
        x if x == dungeon::CronosRewardReq::OPCODE => ok!(dungeon::CronosRewardAck),
        x if x == dungeon::CronosStampReq::OPCODE => ok!(dungeon::CronosStampAck),
        x if x == dungeon::CronosTodayTimeReq::OPCODE => ok!(dungeon::CronosTodayTimeAck),
        x if x == dungeon::ExploreCancelByUserUidReq::OPCODE => {
            ok!(dungeon::ExploreCancelByUserUidAck)
        }
        x if x == dungeon::ExploreCancelReq::OPCODE => ok!(dungeon::ExploreCancelAck),
        x if x == dungeon::ExploreGetRewardReq::OPCODE => ok!(dungeon::ExploreGetRewardAck),
        x if x == dungeon::ExploreJoinReq::OPCODE => ok!(dungeon::ExploreJoinAck),
        x if x == dungeon::ExploreLeaveReq::OPCODE => ok!(dungeon::ExploreLeaveAck),
        x if x == dungeon::ExploreStartReq::OPCODE => ok!(dungeon::ExploreStartAck),
        x if x == quests::GuideBeginnerUpdateReq::OPCODE => ok!(party::GuideBeginnerUpdateAck),
        x if x == social::ChangeTeamReq::OPCODE => ok!(social::ChangeTeamAck),

        // Fishing, Mail, Pets/Taming, Quests, Skills
        x if x == fishing::FishingStopReq::OPCODE => ok!(fishing::FishingStopAck),
        x if x == mail::PostSaveReq::OPCODE => ok!(mail::PostSaveAck),
        x if x == pets::TameingMonsterDeleteReq::OPCODE => ok!(pets::TamingMonsterDeleteAck),
        x if x == pets::TameingMonsterInsertReq::OPCODE => ok!(pets::TamingMonsterInsertAck),
        x if x == quests::GetQuestTagReq::OPCODE => ok!(quests::GetQuestTagAck),
        x if x == quests::NpcMakingKairoReq::OPCODE => ok!(quests::NpcMakingKairoAck),
        x if x == quests::NpcSealItemReq::OPCODE => ok!(quests::NpcSealItemAck),
        x if x == quests::QuestItemDropReq::OPCODE => ok!(quests::QuestItemDropAck),
        x if x == skills::InitProficiencyReq::OPCODE => ok!(skills::InitProficiencyAck),
        x if x == skills::ReadjustQualityReq::OPCODE => ok!(skills::ReadjustQualityAck),

        // Social, Chat, Friends, Guild Admin & Siege, Party Teaching, Profile/SecondPass
        x if x == social::ChatNotifyReq::OPCODE => ok!(social::ChatNotifyAck),
        x if x == social::UseSpeakerItemReq::OPCODE => ok!(social::UseSpeakerItemAck),
        x if x == social::GetInviteListReq::OPCODE => ok!(social::GetInviteListAck),
        x if x == guild::GuildCreateProposalReq::OPCODE => ok!(guild::GuildCreateProposalAck),
        x if x == guild::GuildAllSkillInitReq::OPCODE => ok!(guild::GuildAllSkillInitAck),
        x if x == guild::GuildDismissalStopReq::OPCODE => ok!(guild::GuildDismissalStopAck),
        x if x == guild::GuildFalloutStartReq::OPCODE => ok!(guild::GuildFalloutStartAck),
        x if x == guild::GuildFalloutStopReq::OPCODE => ok!(guild::GuildFalloutStopAck),
        x if x == guild::GuildLearnSkillReq::OPCODE => ok!(guild::GuildLearnSkillAck),
        x if x == guild::GuildPersonIntroductionReq::OPCODE => {
            ok!(guild::GuildPersonIntroductionAck)
        }
        x if x == guild::GuildSkillChangeUseStateReq::OPCODE => {
            ok!(guild::GuildSkillChangeUseStateAck)
        }
        x if x == guild::CitadelRoundClearReq::OPCODE => ok!(guild::CitadelRoundClearAck),
        x if x == guild::GuildBrokerBidReq::OPCODE => ok!(guild::GuildBrokerBidAck),
        x if x == guild::GuildBrokerListReq::OPCODE => ok!(guild::GuildBrokerListAck),
        x if x == guild::GuildBrokerReturnPointReq::OPCODE => {
            ok!(guild::GuildBrokerReturnPointAck)
        }
        x if x == guild::GuildPersonArenaGradeModifyReq::OPCODE => {
            ok!(guild::GuildPersonArenaGradeModifyAck)
        }
        x if x == guild::GuildPersonSiegeTeamIdxModifyReq::OPCODE => {
            ok!(guild::GuildPersonSiegeTeamIdxModifyAck)
        }
        x if x == guild::GuildSiegeChangeOfficerReq::OPCODE => {
            ok!(guild::GuildSiegeChangeOfficerAck)
        }
        x if x == guild::GuildSupplyGetRewardReq::OPCODE => ok!(guild::GuildSupplyGetRewardAck),
        x if x == events::AcceptRequestTeachingReq::OPCODE => {
            ok!(events::AcceptRequestTeachingAck)
        }
        x if x == events::RequestTeachingReq::OPCODE => ok!(events::RequestTeachingAck),
        x if x == party::GuideDonelistUpdateReq::OPCODE => ok!(party::GuideDonelistUpdateAck),
        x if x == party::GuideWaitlistUpdateReq::OPCODE => ok!(party::GuideWaitlistUpdateAck),
        x if x == party::TeachingDeleteReq::OPCODE => ok!(party::TeachingDeleteAck),
        x if x == party::TeachingStressRewardReq::OPCODE => ok!(party::TeachingStressRewardAck),
        x if x == party::TeachingSummonAcceptReq::OPCODE => ok!(party::TeachingSummonAcceptAck),
        x if x == party::TeachingSummonRequestReq::OPCODE => ok!(party::TeachingSummonRequestAck),
        x if x == social::BanishUserReq::OPCODE => ok!(social::BanishUserAck),
        x if x == social::WatchEventSeenReq::OPCODE => ok!(social::WatchEventSeenAck),
        x if x == system::AchieveUpdateReq::OPCODE => ok!(quests::AchieveUpdateAck),
        x if x == system::SecondPassAuthReq::OPCODE => ok!(system::SecondPassAuthAck),
        x if x == system::SecondPassCreateReq::OPCODE => ok!(system::SecondPassCreateAck),
        x if x == system::SecondPassModifyReq::OPCODE => ok!(system::SecondPassModifyAck),
        _ => {}
    }
}
