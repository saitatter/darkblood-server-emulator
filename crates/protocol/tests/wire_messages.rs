// SPDX-License-Identifier: AGPL-3.0-only
//! Port of Python `test_wire_messages.py`, `test_hashing.py`, and `test_transport.py`.

use darkblood_protocol::hashing::jhash;
use darkblood_protocol::jser::{JSerReader, JSerWriter, event, parse_event, read_varuint, varuint};
use darkblood_protocol::messages::{
    character, commerce, dungeon, inventory, lobby, quests, social,
};
use darkblood_protocol::proudnet::{frame, pop_frame, read_scalar, scalar};
use darkblood_protocol::types::{Bag, Item, ItemDye, layer_net_id};

#[test]
fn varuint_and_jevent_roundtrip_compressed_and_uncompressed() {
    for v in [0u32, 1, 127, 128, 255, 863, 16384, 1_000_000] {
        let enc = varuint(v);
        let (dec, next) = read_varuint(&enc, 0).unwrap();
        assert_eq!(dec, v);
        assert_eq!(next, enc.len());
    }

    let body = b"hello darkblood protocol world".repeat(16);
    for compress in [false, true] {
        let raw = event(2007, &body, 0x1234_5678, compress);
        let parsed = parse_event(&raw, true).unwrap();
        assert_eq!(parsed.opcode, 2007);
        assert_eq!(parsed.correlation, 0x1234_5678);
        assert_eq!(parsed.compressed, compress);
        assert_eq!(parsed.body, body);
    }

    let empty = event(2, &[], 0, false);
    let parsed = parse_event(&empty, true).unwrap();
    assert_eq!(parsed.opcode, 2);
    assert!(parsed.body.is_empty());
}

#[test]
fn proudnet_scalar_and_frame_roundtrip() {
    for v in [0i64, 1, 127, 128, 32767, 65536, 1_000_000] {
        let enc = scalar(v);
        let (dec, next) = read_scalar(&enc, 0).unwrap().unwrap();
        assert_eq!(dec, v);
        assert_eq!(next, enc.len());
    }

    let payload = vec![0x02, 0xaa, 0xbb, 0xcc, 0xdd];
    let mut framed = frame(&payload).unwrap();
    let popped = pop_frame(&mut framed).unwrap().unwrap();
    assert_eq!(popped, payload);
    assert!(framed.is_empty());
}

#[test]
fn lobby_character_entry_and_char_list_ack_roundtrip() {
    let entry = character::LobbyCharacterEntry {
        body_sliders: vec![100, 90, 80, 70, 60],
        char_id: 42,
        level: 15,
        char_class: 0x11,
        name: "TestKnight".to_owned(),
        face: 0x7e01_bf4a,
        hair: 0xbc20_c6cc,
        u2e: 7,
        join_layer_net_id: layer_net_id("Act1", 5),
        s49_a: 23,
        s49_b: 25,
        s49_c: 27,
        s53_a: 29,
        s53_b: 31,
        s53_c: 33,
        pending_delete: false,
        delete_seconds_left: 9,
        guild_uid: -1,
        guild_grade: 0,
        bonus_rate: 1.0,
        bonus: 0,
        u6e: 15,
        b72: false,
        b73: false,
        blocked: false,
    };
    let bytes = entry.to_bytes();
    let decoded = character::LobbyCharacterEntry::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, entry);

    let worn = Item {
        code: "Waxew0000".to_owned(),
        uid: 107,
        owner: 42,
        container: 1,
        slot: 0,
        count: 1,
        durability: 18.0,
        upgrade: 0xffff,
        quality: 0,
        dyes: vec![ItemDye {
            part: 0,
            color: 0xff11_2233,
            effect: 0,
        }],
        rand_attrs: vec![jhash("REF_01")],
        ..Item::default()
    };
    let ack = lobby::CharListAck {
        result: 0,
        characters: vec![entry],
        worn_items: vec![worn],
        slots: 18,
    };
    let ack_bytes = ack.to_bytes();
    let decoded_ack = lobby::CharListAck::from_bytes(&ack_bytes).unwrap();
    assert_eq!(decoded_ack.result, 0);
    assert_eq!(decoded_ack.slots, 18);
    assert_eq!(decoded_ack.characters.len(), 1);
    assert_eq!(decoded_ack.characters[0].name, "TestKnight");
    assert_eq!(decoded_ack.characters[0].level, 15);
    assert_eq!(
        decoded_ack.characters[0].join_layer_net_id,
        layer_net_id("Act1", 5)
    );
    assert_eq!(decoded_ack.worn_items.len(), 1);
    assert_eq!(decoded_ack.worn_items[0].uid, 107);
}

#[test]
fn pet_depot_slot_info_wire_size_is_27_bytes() {
    // Client reads 0x1B (27) raw bytes per PetDepotSlotInfo entry (unlike DepotSlotInfo's 19 bytes).
    let slot = lobby::PetDepotSlotInfo::default();
    assert_eq!(slot.to_bytes().len(), 0x1b);
    let depot_slot = lobby::DepotSlotInfo::default();
    assert_eq!(depot_slot.to_bytes().len(), 0x13);
}

#[test]
fn core_domain_messages_roundtrip() {
    // Bag with code hash
    let bag = Bag::with_code_str(3, "Ibaga0004");
    let mut w = JSerWriter::new();
    bag.encode(&mut w);
    let mut r = JSerReader::new(w.as_bytes());
    let dec_bag = Bag::decode(&mut r).unwrap();
    assert_eq!(dec_bag.bag_id, 3);
    assert_eq!(dec_bag.code, jhash("Ibaga0004") as i32);

    // ChatReq / ChatAck
    let chat = social::ChatReq {
        channel: 2,
        target: "Bob".to_owned(),
        message: "Hello".to_owned(),
        linked_item_uid: 999,
        ..Default::default()
    };
    assert_eq!(social::ChatReq::from_bytes(&chat.to_bytes()).unwrap(), chat);

    // SellItemAck / FinishGameAck / QuestCompleteAck / BagChangeSellEnableReq
    let sell = commerce::SellItemAck {
        result: 0,
        repurchase_price: 250,
        gold: 1250,
        ..Default::default()
    };
    let dec_sell = commerce::SellItemAck::from_bytes(&sell.to_bytes()).unwrap();
    assert_eq!(dec_sell.result, 0);
    assert_eq!(dec_sell.gold, 1250);
    assert_eq!(dec_sell.repurchase_price, 250);

    let fin = dungeon::FinishGameAck {
        result: 0,
        is_clear: true,
        map_code: "Act1_G1_A10".to_owned(),
        rank_first: 5,
        rank_final: 5,
        extra_box_cost: 1000,
        ..Default::default()
    };
    assert_eq!(
        dungeon::FinishGameAck::from_bytes(&fin.to_bytes()).unwrap(),
        fin
    );

    let qc = quests::QuestCompleteAck {
        result: 0,
        quest_id: 12345,
        total: 500,
        exp: 300,
        ..Default::default()
    };
    assert_eq!(
        quests::QuestCompleteAck::from_bytes(&qc.to_bytes()).unwrap(),
        qc
    );

    let bse = inventory::BagChangeSellEnableReq {
        bag_id: 3,
        enabled: false,
    };
    assert_eq!(
        inventory::BagChangeSellEnableReq::from_bytes(&bse.to_bytes()).unwrap(),
        bse
    );
}
