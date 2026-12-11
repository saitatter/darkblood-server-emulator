// SPDX-License-Identifier: AGPL-3.0-only
//! Dark Blood Online wire protocol primitives.
//!
//! Covers:
//! - [`hashing`]: `JHashString` (DJB2 over sign-extended UTF-16LE bytes).
//! - [`proudnet`]: ProudNet TCP framing, width-prefixed signed scalars, control payloads, and relay endpoints.
//! - [`jser`]: `JSerBuffer` varuints (bit 7 terminal), `JEvent` envelope with zlib compression, reader and writer.
//! - [`opcodes`]: Client opcode table loader (`assets/protocol/opcodes.tsv`).
//! - [`results`]: Client result-code table loader (`assets/protocol/result_codes.tsv`).

pub mod hashing;
pub mod jser;
#[rustfmt::skip]
pub mod messages;
pub mod opcodes;
pub mod proudnet;
pub mod results;
pub mod types;

pub use hashing::jhash;
pub use jser::{
    JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError, event, parse_event,
    read_varuint, varuint,
};
pub use opcodes::OpcodeTable;
pub use proudnet::ProtocolError;
pub use results::ResultCodeTable;

/// A typed `JEvent` body with a client opcode (implemented by every generated message).
pub trait Message: Sized {
    const OPCODE: u32;
    fn to_bytes(&self) -> Vec<u8>;
    fn from_bytes(data: &[u8]) -> Result<Self, WireError>;
}

#[cfg(test)]
mod generated_tests {
    use crate::messages::{arena, character, dungeon, lobby, mail};
    use crate::types::{ActiveQuest, Bag, Item};

    #[test]
    fn generated_messages_roundtrip() {
        let details = character::CharacterWorldDetails::default();
        let bytes = details.to_bytes();
        let dec = character::CharacterWorldDetails::from_bytes(&bytes).unwrap();
        assert_eq!(dec, details);

        let entry = character::LobbyCharacterEntry::default();
        assert_eq!(
            character::LobbyCharacterEntry::from_bytes(&entry.to_bytes()).unwrap(),
            entry
        );

        let mut die = dungeon::GameplayDieCharAck {
            result: 0,
            bDie: false,
            ..Default::default()
        };
        assert_eq!(
            dungeon::GameplayDieCharAck::from_bytes(&die.to_bytes()).unwrap(),
            die
        );
        die.bDie = true;
        assert_eq!(
            dungeon::GameplayDieCharAck::from_bytes(&die.to_bytes()).unwrap(),
            die
        );

        let err_ack = arena::DuelRequestAck {
            result: 1,
            ..Default::default()
        };
        assert_eq!(err_ack.to_bytes(), 1u32.to_le_bytes());

        let mail_ack = mail::PostListAck::default();
        assert_eq!(
            mail::PostListAck::from_bytes(&mail_ack.to_bytes()).unwrap(),
            mail_ack
        );

        let sv = lobby::SquareListAck::default();
        assert_eq!(
            lobby::SquareListAck::from_bytes(&sv.to_bytes()).unwrap(),
            sv
        );

        let item = Item {
            code: "Ihppa0001".to_owned(),
            uid: 42,
            owner: 1,
            container: 3,
            slot: 2,
            count: 5,
            ..Default::default()
        };
        let mut w = crate::jser::JSerWriter::new();
        item.encode(&mut w);
        let mut r = crate::jser::JSerReader::new(w.as_bytes());
        let dec_item = Item::decode(&mut r).unwrap();
        assert_eq!(dec_item.uid, 42);
        assert_eq!(dec_item.count, 5);
        assert_eq!(dec_item.effective_hash(), item.effective_hash());

        let bag = Bag::with_code_str(3, "Ibaga0004");
        let mut bw = crate::jser::JSerWriter::new();
        bag.encode(&mut bw);
        let mut br = crate::jser::JSerReader::new(bw.as_bytes());
        assert_eq!(Bag::decode(&mut br).unwrap(), bag);

        let q = ActiveQuest {
            quest_id: 0x34c5_8e7c,
            uid: 7,
            tracked: true,
            counters: vec![1, 2],
            start_time: 100,
        };
        let mut qw = crate::jser::JSerWriter::new();
        q.encode(&mut qw);
        let mut qr = crate::jser::JSerReader::new(qw.as_bytes());
        assert_eq!(ActiveQuest::decode(&mut qr).unwrap(), q);
    }
}
