// SPDX-License-Identifier: AGPL-3.0-only
//! Client result-code table (`assets/protocol/result_codes.tsv`).

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

pub const JERI_CMD_DELETE_SESSION: i32 = -2;
pub const JERI_FAILED: i32 = -1;
pub const JERI_OK: i32 = 0;

// Named codes used by server ACKs. A nonzero result makes the client look the
// code up in its `JERI_*` map and show the localized text as a system message.
// Code 1 is `JERI_NO_EXIST_CHAR`, not a generic failure.
pub const OK: i32 = 0;
pub const FAILED: i32 = -1;
pub const NO_EXIST_CHAR: i32 = 1;
pub const JOIN_FAIL_ROOM_FULL: i32 = 3;
pub const ALREADY_PLAY_GAME: i32 = 4;
pub const ROOM_NOT_EXISTS: i32 = 7;
pub const INVALID_STATE: i32 = 12;
pub const NICK_INVALID: i32 = 15;
pub const NICK_ALREADY_EXISTS: i32 = 16;
pub const ALREADY_JOIN_CHAR: i32 = 49;
pub const INVEN_NO_BAG_SPACE: i32 = 62;
pub const INVEN_ITEM_NOT_FOUND: i32 = 63;
pub const INVEN_FULL: i32 = 67;
pub const TRADE_UNEXCHANGEABLE: i32 = 112;
pub const LEVEL_NOT_MET: i32 = 131;
pub const ROOM_ITEM_MISSING: i32 = 138;
pub const ROOM_ENTRY_LIMIT: i32 = 139;
pub const NOT_ENOUGH_AR: i32 = 168;
pub const ROUTER_NO_CHAR: i32 = 206;
pub const FRIEND_00: i32 = 207;
pub const GUILD_ALREADY_IN_GUILD: i32 = 225;
pub const GUILD_NAME_IN_USE: i32 = 226;
pub const GUILD_MEMBER_IN_GUILD: i32 = 228;
pub const GUILD_MASTER_LOCKED: i32 = 237;
pub const GUILD_FUNDS_EXCEEDED: i32 = 260;
pub const DUN_REWARD_SENT_MAIL: i32 = 294;

/// Entry from `assets/protocol/result_codes.tsv`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultCodeEntry {
    pub code: i32,
    pub key: String,
    pub text: String,
}

/// Lookup table for Dark Blood `JERI_*` result codes.
#[derive(Debug, Default, Clone)]
pub struct ResultCodeTable {
    by_code: HashMap<i32, ResultCodeEntry>,
    by_key: HashMap<String, i32>,
}

impl ResultCodeTable {
    pub fn parse(text: &str) -> Self {
        let mut by_code = HashMap::new();
        let mut by_key = HashMap::new();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let mut parts = line.splitn(3, '\t');
            let Some(code_str) = parts.next() else {
                continue;
            };
            let Some(key_str) = parts.next() else {
                continue;
            };
            let msg = parts.next().unwrap_or("").trim().to_owned();
            if let Ok(code) = code_str.trim().parse::<i32>() {
                let key = key_str.trim().to_owned();
                by_key.insert(key.clone(), code);
                by_code.insert(
                    code,
                    ResultCodeEntry {
                        code,
                        key,
                        text: msg,
                    },
                );
            }
        }
        Self { by_code, by_key }
    }

    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        Ok(Self::parse(&text))
    }

    pub fn get(&self, code: i32) -> Option<&ResultCodeEntry> {
        self.by_code.get(&code)
    }

    pub fn code(&self, key: &str) -> Option<i32> {
        self.by_key.get(key).copied()
    }

    pub fn len(&self) -> usize {
        self.by_code.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_code.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_bundled_result_codes_tsv() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/protocol/result_codes.tsv");
        let table = ResultCodeTable::load(path).unwrap();
        assert!(table.len() > 450);
        assert_eq!(table.code("JERI_OK"), Some(JERI_OK));
        assert_eq!(table.code("JERI_FAILED"), Some(JERI_FAILED));
        assert_eq!(
            table.get(1).map(|e| e.key.as_str()),
            Some("JERI_NO_EXIST_CHAR")
        );
    }
}
