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
pub mod opcodes;
pub mod proudnet;
pub mod results;

pub use hashing::jhash;
pub use jser::{
    JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError, event, parse_event,
    read_varuint, varuint,
};
pub use opcodes::OpcodeTable;
pub use proudnet::ProtocolError;
pub use results::ResultCodeTable;
