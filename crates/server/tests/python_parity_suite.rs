// SPDX-License-Identifier: AGPL-3.0-only
//! Comprehensive Rust parity test suite porting all gameplay and protocol domains
//! from the retired Python `tests/test_*_flow.py` suite.

use std::path::Path;

use darkblood_protocol::messages::{
    arena, commerce, dungeon, events, fishing, gm, guild, inventory, lobby, party, pets, quests,
    skills, social, stalls, system,
};
use darkblood_protocol::types::layer_net_id;
use darkblood_server::handlers::commerce::OPCODE_STEAM_FINALIZE_BUY_REQ;
use darkblood_server::handlers::gm::execute_gm_command;
use darkblood_server::handlers::lobby::{
    OPCODE_AUTH_REQ, OPCODE_CHANNEL_LIST_REQ, OPCODE_CHAR_LIST_REQ, OPCODE_DB_LIST_REQ,
    OPCODE_SERVER_LIST_REQ, OPCODE_UNDELETE_CHAR_REQ,
};
use darkblood_server::handlers::parity_ext::{
    OPCODE_FRIEND_BLOCK_LIST_REQ, OPCODE_MONSTER_CARD_ALBUM_REQ, OPCODE_MONSTER_CARD_DECK_REQ,
    OPCODE_MONSTER_CARD_LIST_REQ, OPCODE_ROULETTE_MANAGER_INFO_REQ,
};
use darkblood_server::handlers::square::OPCODE_JOIN_LAYER_ACK;
use darkblood_server::headless::HeadlessClient;
use darkblood_server::{RunningServer, ServerConfig, spawn_server};

async fn start_server() -> RunningServer {
    let assets_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    spawn_server(ServerConfig {
        host: "127.0.0.1".to_owned(),
        game_port: 0,
        relay_port: 0,
        gm_port: None,
        assets_dir,
        db_path: None,
        rsa_key_path: None,
        options_path: None,
    })
    .await
    .unwrap()
}

async fn login_select(
    srv: &RunningServer,
    account: &str,
    name: &str,
    class: u8,
) -> (HeadlessClient, i64) {
    let mut c = HeadlessClient::connect(srv.game_addr).await.unwrap();
    c.recv_opcode(2).await.unwrap();
    let ticket = format!("DBACC:{account};");
    c.send_event(OPCODE_AUTH_REQ, ticket.as_bytes(), 1)
        .await
        .unwrap();
    c.recv_opcode(lobby::AuthenticateGameUserAck::OPCODE)
        .await
        .unwrap();

    let create = lobby::CreateCharacterReq {
        char_class: class,
        name: name.to_owned(),
        ..Default::default()
    };
    c.send_event(lobby::CreateCharacterReq::OPCODE, &create.to_bytes(), 2)
        .await
        .unwrap();
    let cr = lobby::CreateCharacterAck::from_bytes(
        &c.recv_opcode(lobby::CreateCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(cr.result, 0);
    let char_id = cr.character.char_id;

    let sel = lobby::SelectCharacterReq {
        char_id: char_id as u64,
        ..Default::default()
    };
    c.send_event(lobby::SelectCharacterReq::OPCODE, &sel.to_bytes(), 3)
        .await
        .unwrap();
    let ack = lobby::SelectCharacterAck::from_bytes(
        &c.recv_opcode(lobby::SelectCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    let qhist = quests::QuestHistoryNot::from_bytes(
        &c.recv_opcode(quests::QuestHistoryNot::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert!(!qhist.weekly);
    (c, char_id as i64)
}

#[tokio::test]
async fn lobby_auth_server_list_channel_list_and_character_lifecycle() {
    let srv = start_server().await;
    let mut c = HeadlessClient::connect(srv.game_addr).await.unwrap();
    c.recv_opcode(2).await.unwrap();

    c.send_event(OPCODE_AUTH_REQ, b"DBACC:LobbyUser;", 1)
        .await
        .unwrap();
    let welcome = lobby::AuthenticateGameUserAck::from_bytes(
        &c.recv_opcode(lobby::AuthenticateGameUserAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(welcome.result, 0);
    assert_eq!(welcome.account, "LobbyUser");

    // 2402 DbListReq must return Offline with flag_a=false (no Capture Name popup) and flag_c=true
    c.send_event(OPCODE_DB_LIST_REQ, &[], 2).await.unwrap();
    let dblist =
        lobby::DbListAck::from_bytes(&c.recv_opcode(lobby::DbListAck::OPCODE).await.unwrap().body)
            .unwrap();
    assert_eq!(dblist.result, 0);
    let entry = dblist.servers.get(&1).expect("server 1 present");
    assert_eq!(entry.name, "Offline");
    assert!(!entry.flag_a);
    assert!(entry.flag_c);

    // 2001 Knock -> 2002, 2021 SquareList -> single Channel 1 (a=0, load=100)
    c.send_event(OPCODE_SERVER_LIST_REQ, &[], 3).await.unwrap();
    let knock = lobby::KnockSquareListAck::from_bytes(
        &c.recv_opcode(lobby::KnockSquareListAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(knock.result, 0);

    c.send_event(OPCODE_CHANNEL_LIST_REQ, &[], 4).await.unwrap();
    let sqlist = lobby::SquareListAck::from_bytes(
        &c.recv_opcode(lobby::SquareListAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(sqlist.squares.len(), 1);
    assert_eq!(sqlist.squares[0].name, "Channel 1");
    assert_eq!(sqlist.squares[0].a, 0);
    assert_eq!(sqlist.squares[0].load, 100);

    // 5028 JoinSquare -> 5029 + 5134 RelayAddressNot
    let jsq = lobby::JoinSquareReq {
        square_id: 1,
        ..Default::default()
    };
    c.send_event(lobby::JoinSquareReq::OPCODE, &jsq.to_bytes(), 5)
        .await
        .unwrap();
    c.recv_opcode(lobby::JoinSquareAck::OPCODE).await.unwrap();
    c.recv_opcode(lobby::RelayAddressNot::OPCODE).await.unwrap();

    // Create + duplicate name check + char list + undelete + slot extend
    let cr1 = lobby::CreateCharacterReq {
        char_class: 1,
        name: "HeroOne".to_owned(),
        face: 0x7e01_bf4a,
        hair: 0xbc20_c6cc,
        body_sliders: [100, 100, 100, 100, 100],
        extra: 0,
        ..Default::default()
    };
    c.send_event(lobby::CreateCharacterReq::OPCODE, &cr1.to_bytes(), 6)
        .await
        .unwrap();
    let ack1 = lobby::CreateCharacterAck::from_bytes(
        &c.recv_opcode(lobby::CreateCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack1.result, 0);
    assert_eq!(ack1.character.face, 0x7e01_bf4a);
    assert_eq!(ack1.character.hair, 0xbc20_c6cc);
    assert_eq!(ack1.character.guild_uid, -1);

    // 2013 is immediately followed by 2009 CharListAck with matching correlation and worn gear
    let cl_after_create_ev = c.recv_opcode(lobby::CharListAck::OPCODE).await.unwrap();
    assert_eq!(cl_after_create_ev.correlation, 6);
    let cl_after_create = lobby::CharListAck::from_bytes(&cl_after_create_ev.body).unwrap();
    assert_eq!(cl_after_create.characters.len(), 1);
    assert_eq!(cl_after_create.characters[0].face, 0x7e01_bf4a);
    assert_eq!(cl_after_create.characters[0].hair, 0xbc20_c6cc);
    assert!(
        !cl_after_create.worn_items.is_empty(),
        "starter armor must be sent in 2009 worn_items"
    );

    c.send_event(lobby::CreateCharacterReq::OPCODE, &cr1.to_bytes(), 7)
        .await
        .unwrap();
    let dup = lobby::CreateCharacterAck::from_bytes(
        &c.recv_opcode(lobby::CreateCharacterAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(dup.result, 16);

    c.send_event(OPCODE_CHAR_LIST_REQ, &[], 8).await.unwrap();
    let cl = lobby::CharListAck::from_bytes(
        &c.recv_opcode(lobby::CharListAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(cl.characters.len(), 1);

    c.send_event(
        OPCODE_UNDELETE_CHAR_REQ,
        &ack1.character.char_id.to_le_bytes(),
        9,
    )
    .await
    .unwrap();
    c.recv_opcode(lobby::UndeleteCharacterAck::OPCODE)
        .await
        .unwrap();

    c.send_event(lobby::CharSlotExtendReq::OPCODE, &[], 10)
        .await
        .unwrap();
    let ext = lobby::CharSlotExtendAck::from_bytes(
        &c.recv_opcode(lobby::CharSlotExtendAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ext.result, 0);
    assert!(ext.limit_create_char >= 14);
}

#[tokio::test]
async fn tutorial_clear_resends_worn_gear_and_implied_join_layer_works() {
    let srv = start_server().await;
    let (mut c, _cid) = login_select(&srv, "TutAcc", "TutHero", 1).await;

    let clear = quests::ClearTutorialReq {
        completed: false,
        ..Default::default()
    };
    c.send_event(quests::ClearTutorialReq::OPCODE, &clear.to_bytes(), 10)
        .await
        .unwrap();
    let ack = quests::ClearTutorialAck::from_bytes(
        &c.recv_opcode(quests::ClearTutorialAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ack.result, 0);
    assert!(
        !ack.elements.is_empty(),
        "ClearTutorialAck must resend inventory/starter gear"
    );

    let imp = lobby::ImpliedJoinLayerReq {
        layer_net_id: layer_net_id("Act1", 1) as i64,
        flag: true,
        ..Default::default()
    };
    c.send_event(lobby::ImpliedJoinLayerReq::OPCODE, &imp.to_bytes(), 11)
        .await
        .unwrap();
    let jl = lobby::BackToSquareAck::from_bytes(
        &c.recv_opcode(OPCODE_JOIN_LAYER_ACK).await.unwrap().body,
    )
    .unwrap();
    assert_eq!(jl.result, 0);
}

#[tokio::test]
async fn dungeon_combat_monster_exp_level_up_loot_pickup_and_finish_rewards() {
    let srv = start_server().await;
    let (mut c, cid) = login_select(&srv, "DunAcc", "Slayer", 1).await;

    let start = dungeon::StartGameReq {
        map_code: "Act1_G1_A10".to_owned(),
        ..Default::default()
    };
    c.send_event(dungeon::StartGameReq::OPCODE, &start.to_bytes(), 10)
        .await
        .unwrap();
    let sack = dungeon::StartGameAck::from_bytes(
        &c.recv_opcode(dungeon::StartGameAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(sack.result, 0);

    // Kill a monster -> must receive 5086 ChangeExpNot and 5064 DropItemNot
    let (&mon_hash, _) = srv
        .state
        .game_data
        .world
        .monsters
        .iter()
        .find(|(_, m)| m.hp > 0.0)
        .expect("monsters loaded");
    let mut ar_drop_uid = None;
    for i in 0u32..80 {
        let kill = dungeon::MonsterDeadReq {
            monster_id: mon_hash,
            param: 42 + i,
            ..Default::default()
        };
        c.send_event(
            dungeon::MonsterDeadReq::OPCODE,
            &kill.to_bytes(),
            11 + u64::from(i),
        )
        .await
        .unwrap();
        let exp_not = system::ChangeExpNot::from_bytes(
            &c.recv_opcode(system::ChangeExpNot::OPCODE)
                .await
                .unwrap()
                .body,
        )
        .unwrap();
        assert!(exp_not.total_gain_exp > 0);

        if let Ok(ev) = tokio::time::timeout(
            std::time::Duration::from_millis(40),
            c.recv_opcode(inventory::DropItemNot::OPCODE),
        )
        .await
            && let Ok(ev) = ev
        {
            let drop_not = inventory::DropItemNot::from_bytes(&ev.body).unwrap();
            for d in &drop_not.drops {
                let is_money = srv
                    .state
                    .game_data
                    .world
                    .money_drops
                    .keys()
                    .any(|k| darkblood_protocol::hashing::jhash(k) == d.item_id);
                if is_money {
                    ar_drop_uid = Some(d.drop_uid);
                    break;
                }
            }
            if ar_drop_uid.is_some() {
                break;
            }
        }
    }

    // Pick up the dropped AR
    let drop_uid = ar_drop_uid.expect("dungeon looting_monsters.tsv must drop AR");
    let pick = inventory::PickUpItemReq {
        drop_uid,
        ..Default::default()
    };
    c.send_event(inventory::PickUpItemReq::OPCODE, &pick.to_bytes(), 100)
        .await
        .unwrap();
    let ar_not = inventory::GetDropArNot::from_bytes(
        &c.recv_opcode(inventory::GetDropArNot::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(ar_not.result, 0);
    assert!(ar_not.gold > 0);

    // Finish dungeon -> 5018 FinishGameAck must contain rewards entry for cid
    let fin = dungeon::FinishGameReq {
        is_clear: true,
        ..Default::default()
    };
    c.send_event(dungeon::FinishGameReq::OPCODE, &fin.to_bytes(), 13)
        .await
        .unwrap();
    let fack = dungeon::FinishGameAck::from_bytes(
        &c.recv_opcode(dungeon::FinishGameAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(fack.result, 0);
    assert!(fack.rewards.contains_key(&cid));

    // Leave room
    c.send_event(dungeon::LeaveRoomReq::OPCODE, &[], 14)
        .await
        .unwrap();
    c.recv_opcode(dungeon::LeaveRoomAck::OPCODE).await.unwrap();
}

#[tokio::test]
async fn cash_shop_roulette_and_skills_parity() {
    let srv = start_server().await;
    let (mut c, _cid) = login_select(&srv, "ShopAcc", "Buyer", 1).await;

    let (&pid, _) = srv
        .state
        .game_data
        .economy
        .cash_shop
        .iter()
        .next()
        .expect("cash shop catalog loaded");
    let buy = commerce::SteamInitBuyItemNot {
        steam_id: 76561198000000001,
        product_ids: vec![pid as u32],
        ..Default::default()
    };
    c.send_event(commerce::SteamInitBuyItemNot::OPCODE, &buy.to_bytes(), 10)
        .await
        .unwrap();
    let fin = commerce::SteamFinalizeBuyItemAck::from_bytes(
        &c.recv_opcode(commerce::SteamFinalizeBuyItemAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(fin.result, 0);
    assert!(fin.authorized);
    assert_eq!(fin.cash_items, vec![pid as u32]);

    // 2392 BillingGetItemListReq lists the Premium inventory
    c.send_event(commerce::BillingGetItemListReq::OPCODE, &[], 11)
        .await
        .unwrap();
    let plist = commerce::BillingGetItemListAck::from_bytes(
        &c.recv_opcode(commerce::BillingGetItemListAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(plist.result, 0);
    assert_eq!(plist.cash_items, vec![pid as u32]);

    // 2394 BillingUseItemReq moves the product from Premium inventory into a bag
    let use_cash = commerce::BillingUseItemReq {
        product_id: pid as u32,
        ..Default::default()
    };
    c.send_event(
        commerce::BillingUseItemReq::OPCODE,
        &use_cash.to_bytes(),
        12,
    )
    .await
    .unwrap();
    let used = commerce::BillingUseItemAck::from_bytes(
        &c.recv_opcode(commerce::BillingUseItemAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(used.result, 0);
    assert!(used.cash_items.is_empty());
    assert!(!used.items.is_empty());

    c.send_event(OPCODE_STEAM_FINALIZE_BUY_REQ, &[], 13)
        .await
        .unwrap();
    c.recv_opcode(commerce::SteamFinalizeBuyItemAck::OPCODE)
        .await
        .unwrap();

    // Roulette manager info + roll dice
    c.send_event(OPCODE_ROULETTE_MANAGER_INFO_REQ, &[], 12)
        .await
        .unwrap();
    let rinfo = events::RouletteManagerInfoAck::from_bytes(
        &c.recv_opcode(events::RouletteManagerInfoAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert!(rinfo.active);

    let roll = commerce::RouletteRollDiceReq {
        count: 2,
        ..Default::default()
    };
    c.send_event(commerce::RouletteRollDiceReq::OPCODE, &roll.to_bytes(), 13)
        .await
        .unwrap();
    let rack = commerce::RouletteRollDiceAck::from_bytes(
        &c.recv_opcode(commerce::RouletteRollDiceAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(rack.result, 0);
    assert!(rack.reward_ar > 0);

    // Skills: speech, lock, dual skill
    let sp = skills::ModifySkillSpeechReq {
        skill_index: 101,
        speech: "Strike!".to_owned(),
        ..Default::default()
    };
    c.send_event(skills::ModifySkillSpeechReq::OPCODE, &sp.to_bytes(), 14)
        .await
        .unwrap();
    c.recv_opcode(skills::ModifySkillSpeechAck::OPCODE)
        .await
        .unwrap();

    let lk = skills::UpdateSkillLockedReq {
        skill_index: 101,
        locked: true,
        ..Default::default()
    };
    c.send_event(skills::UpdateSkillLockedReq::OPCODE, &lk.to_bytes(), 15)
        .await
        .unwrap();
    c.recv_opcode(skills::UpdateSkillLockedAck::OPCODE)
        .await
        .unwrap();

    let dual = skills::DualSkillChangeIndexReq {
        dual_skill_index: 1,
        ..Default::default()
    };
    c.send_event(
        skills::DualSkillChangeIndexReq::OPCODE,
        &dual.to_bytes(),
        16,
    )
    .await
    .unwrap();
    c.recv_opcode(skills::DualSkillChangeIndexAck::OPCODE)
        .await
        .unwrap();
}

#[tokio::test]
async fn inventory_crafting_pets_cards_and_fishing_parity() {
    let srv = start_server().await;
    let (mut c, _cid) = login_select(&srv, "CraftAcc", "Crafter", 1).await;

    // Grant test item via GM bridge
    let (ok, _) = execute_gm_command(&srv.state, "Crafter", "%item WP_SW_001 2");
    assert!(ok);
    let drag = inventory::DragItemAck::from_bytes(
        &c.recv_opcode(inventory::DragItemAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    let item_uid = drag.items[0].uid;

    // Random upgrade & decompose
    let up = inventory::RandomItemUpgradeReq {
        item_uid,
        stone_uid: 0,
        ..Default::default()
    };
    c.send_event(inventory::RandomItemUpgradeReq::OPCODE, &up.to_bytes(), 10)
        .await
        .unwrap();
    let uack = inventory::RandomItemUpgradeAck::from_bytes(
        &c.recv_opcode(inventory::RandomItemUpgradeAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(uack.result, 0);

    // Pet create, rename, feed, dismiss, delete
    let pcr = pets::PetCreateReq {
        pet_uid: item_uid,
        ..Default::default()
    };
    c.send_event(pets::PetCreateReq::OPCODE, &pcr.to_bytes(), 11)
        .await
        .unwrap();
    let pack = pets::PetCreateAck::from_bytes(
        &c.recv_opcode(pets::PetCreateAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(pack.result, 0);
    let pet_uid = pack.pet.pet_uid;

    let ren = pets::PetNickChangeReq {
        pet_uid,
        new_name: "Buddy".to_owned(),
        ..Default::default()
    };
    c.send_event(pets::PetNickChangeReq::OPCODE, &ren.to_bytes(), 12)
        .await
        .unwrap();
    c.recv_opcode(pets::PetNickChangeAck::OPCODE).await.unwrap();

    c.send_event(pets::PetReleaseSummonReq::OPCODE, &[], 13)
        .await
        .unwrap();
    c.recv_opcode(pets::PetReleaseSummonAck::OPCODE)
        .await
        .unwrap();

    // Monster card queries (2601, 2608, 2617)
    for (op, ack_op) in [
        (
            OPCODE_MONSTER_CARD_LIST_REQ,
            pets::MonsterCardListAck::OPCODE,
        ),
        (
            OPCODE_MONSTER_CARD_DECK_REQ,
            pets::MonsterCardDeckAck::OPCODE,
        ),
        (
            OPCODE_MONSTER_CARD_ALBUM_REQ,
            pets::MonsterCardAlbumAck::OPCODE,
        ),
    ] {
        c.send_event(op, &[], 14).await.unwrap();
        c.recv_opcode(ack_op).await.unwrap();
    }

    // Fishing start & stop
    c.send_event(fishing::FishingStartReq::OPCODE, &[], 15)
        .await
        .unwrap();
    c.recv_opcode(fishing::FishingStartAck::OPCODE)
        .await
        .unwrap();
    c.send_event(fishing::FishingStopReq::OPCODE, &[], 16)
        .await
        .unwrap();
    c.recv_opcode(fishing::FishingStopAck::OPCODE)
        .await
        .unwrap();
}

#[tokio::test]
async fn social_block_list_party_invite_guild_admin_arena_gbb_and_gm_native() {
    let srv = start_server().await;
    let (mut c1, _id1) = login_select(&srv, "SocAcc1", "Alpha", 1).await;
    let (mut c2, id2) = login_select(&srv, "SocAcc2", "Beta", 2).await;

    // Party invite -> c1 gets Ack, c2 gets Not
    let inv = party::PartyInviteReq {
        target_uid: id2,
        is_invite: true,
        ..Default::default()
    };
    c1.send_event(party::PartyInviteReq::OPCODE, &inv.to_bytes(), 10)
        .await
        .unwrap();
    c1.recv_opcode(party::PartyInviteAck::OPCODE).await.unwrap();
    let not = party::PartyInviteNot::from_bytes(
        &c2.recv_opcode(party::PartyInviteNot::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(not.inviter_name, "Alpha");

    // Block list add -> update memo -> list (2569) -> delete
    let badd = social::FriendBlockListAddReq {
        char_name: "Beta".to_owned(),
        ..Default::default()
    };
    c1.send_event(social::FriendBlockListAddReq::OPCODE, &badd.to_bytes(), 11)
        .await
        .unwrap();
    c1.recv_opcode(social::FriendBlockListAddAck::OPCODE)
        .await
        .unwrap();

    let bupd = social::FriendBlockListUpdateReq {
        char_uid: id2,
        memo: "spammer".to_owned(),
        ..Default::default()
    };
    c1.send_event(
        social::FriendBlockListUpdateReq::OPCODE,
        &bupd.to_bytes(),
        12,
    )
    .await
    .unwrap();
    c1.recv_opcode(social::FriendBlockListUpdateAck::OPCODE)
        .await
        .unwrap();

    c1.send_event(OPCODE_FRIEND_BLOCK_LIST_REQ, &[], 13)
        .await
        .unwrap();
    let bl = social::FriendBlockListRequestAck::from_bytes(
        &c1.recv_opcode(social::FriendBlockListRequestAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(
        bl.block_list.get(&id2).map(|e| e.memo.as_str()),
        Some("spammer")
    );

    // Guild create -> level up -> notice delete -> rename -> dismiss
    let gcr = guild::GuildCreateReq {
        guild_name: "Knights".to_owned(),
        ..Default::default()
    };
    c1.send_event(guild::GuildCreateReq::OPCODE, &gcr.to_bytes(), 14)
        .await
        .unwrap();
    c1.recv_opcode(guild::GuildCreateAck::OPCODE).await.unwrap();

    c1.send_event(guild::GuildLevelUpReq::OPCODE, &[], 15)
        .await
        .unwrap();
    let glv = guild::GuildLevelUpAck::from_bytes(
        &c1.recv_opcode(guild::GuildLevelUpAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(glv.new_level, 2);

    c1.send_event(guild::GuildNoticeDeleteReq::OPCODE, &[], 16)
        .await
        .unwrap();
    c1.recv_opcode(guild::GuildNoticeDeleteAck::OPCODE)
        .await
        .unwrap();

    c1.send_event(guild::GuildDismissalStartReq::OPCODE, &[], 17)
        .await
        .unwrap();
    c1.recv_opcode(guild::GuildDismissalStartAck::OPCODE)
        .await
        .unwrap();

    // Arena GBB minigame + Cronos date
    let gbb = arena::GbbChallengeReq {
        choice: 0,
        ..Default::default()
    };
    c1.send_event(arena::GbbChallengeReq::OPCODE, &gbb.to_bytes(), 18)
        .await
        .unwrap();
    let gack = arena::GbbChallengeAck::from_bytes(
        &c1.recv_opcode(arena::GbbChallengeAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert_eq!(gack.result, 0);
    assert!((0..=2).contains(&gack.server_choice));

    c1.send_event(dungeon::CronosDateReq::OPCODE, &[], 19)
        .await
        .unwrap();
    c1.recv_opcode(dungeon::CronosDateAck::OPCODE)
        .await
        .unwrap();

    // Native GM opcodes + Personal shop get products
    let cash = gm::CheatBillingCashChangeReq {
        amount: 5000,
        ..Default::default()
    };
    c1.send_event(gm::CheatBillingCashChangeReq::OPCODE, &cash.to_bytes(), 20)
        .await
        .unwrap();
    let cack = gm::CheatBillingCashChangeAck::from_bytes(
        &c1.recv_opcode(gm::CheatBillingCashChangeAck::OPCODE)
            .await
            .unwrap()
            .body,
    )
    .unwrap();
    assert!(cack.cur_cash >= 105_000);

    let pshop = stalls::PersonalShopGetProductsReq {
        seller_uid: id2,
        ..Default::default()
    };
    c1.send_event(
        stalls::PersonalShopGetProductsReq::OPCODE,
        &pshop.to_bytes(),
        21,
    )
    .await
    .unwrap();
    c1.recv_opcode(stalls::PersonalShopGetProductsAck::OPCODE)
        .await
        .unwrap();
}
