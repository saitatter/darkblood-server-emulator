// SPDX-License-Identifier: AGPL-3.0-only
//! Client result-code table (`assets/protocol/result_codes.tsv`).

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

pub const JERI_CMD_DELETE_SESSION: i32 = -2;
pub const JERI_FAILED: i32 = -1;
pub const JERI_OK: i32 = 0;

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
