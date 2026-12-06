// SPDX-License-Identifier: AGPL-3.0-only
//! Full JPK archive reader & extractor (mirrors `tools/client_data/jpk_extractor.py`).

use std::fs;
use std::io::{self, Read};
use std::path::Path;

use darkblood_crypto::decrypt_jpk_blob;
use darkblood_protocol::jser::{JSerReader, read_varuint};
use flate2::read::ZlibDecoder;

const JPK_MAGIC: &[u8; 8] = b"J\x00P\x00K\x00\x00\x00";

#[derive(Debug, Clone)]
pub struct JpkEntry {
    pub name: String,
    pub size: u32,
    pub offset: u32,
}

#[derive(Debug)]
pub struct JpkArchive {
    pub encrypted: bool,
    pub data_base: usize,
    pub entries: Vec<JpkEntry>,
    raw: Vec<u8>,
}

impl JpkArchive {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let raw = fs::read(path)?;
        if raw.len() < 0x22b || &raw[..8] != JPK_MAGIC {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "not a valid JPK archive",
            ));
        }
        let head_size = u32::from_le_bytes(raw[0x218..0x21c].try_into().expect("4")) as usize;
        let entry_count = u32::from_le_bytes(raw[0x21c..0x220].try_into().expect("4")) as usize;
        let encrypted = raw[0x226] != 0;
        let data_base = 0x218 + 4 + head_size;

        let mut r = JSerReader::new(&raw[0x22b..]);
        let mut entries = Vec::with_capacity(entry_count.min(65536));
        for _ in 0..entry_count {
            let Ok(name) = r.read_wstring() else { break };
            let Ok(_alias) = r.read_wstring() else { break };
            let Ok(_crc) = r.read_u32() else { break };
            let Ok(_zsize) = r.read_u32() else { break };
            let Ok(size) = r.read_u32() else { break };
            let Ok(offset) = r.read_u32() else { break };
            let Ok(_flags) = r.read_u8() else { break };
            entries.push(JpkEntry { name, size, offset });
        }

        Ok(Self {
            encrypted,
            data_base,
            entries,
            raw,
        })
    }

    pub fn extract_entry(&self, entry: &JpkEntry) -> io::Result<Vec<u8>> {
        let start = self.data_base + entry.offset as usize;
        let end = start + entry.size as usize;
        if end > self.raw.len() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                format!("entry {} out of bounds", entry.name),
            ));
        }
        let mut blob = if self.encrypted {
            decrypt_jpk_blob(&self.raw[start..end])
        } else {
            self.raw[start..end].to_vec()
        };

        // `.j` entries wrap `varint len, u8 compressed, [u32 raw_size], zlib stream`.
        if entry.name.to_ascii_lowercase().ends_with(".j")
            && let Ok((_len, off)) = read_varuint(&blob, 0)
            && off < blob.len()
        {
            let compressed = blob[off] != 0;
            if compressed && off + 5 < blob.len() {
                let mut dec = ZlibDecoder::new(&blob[off + 5..]);
                let mut inflated = Vec::new();
                if dec.read_to_end(&mut inflated).is_ok() {
                    blob = inflated;
                }
            } else if !compressed && off < blob.len() {
                blob = blob[off + 1..].to_vec();
            }
        }
        Ok(blob)
    }
}
