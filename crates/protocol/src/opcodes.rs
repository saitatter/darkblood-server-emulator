// SPDX-License-Identifier: AGPL-3.0-only
//! Client opcode table (`assets/protocol/opcodes.tsv`).

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

/// Bidirectional map between numeric opcodes and their client names.
#[derive(Debug, Default, Clone)]
pub struct OpcodeTable {
    by_code: HashMap<u32, String>,
    by_name: HashMap<String, u32>,
}

impl OpcodeTable {
    /// Parse `opcodes.tsv` text (`<code>\t<name>`, `#` comments ignored).
    pub fn parse(text: &str) -> Self {
        let mut by_code = HashMap::new();
        let mut by_name = HashMap::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((code_str, name)) = line.split_once('\t') else {
                continue;
            };
            if let Ok(code) = code_str.trim().parse::<u32>() {
                let name = name.trim().to_owned();
                by_code.insert(code, name.clone());
                by_name.insert(name, code);
            }
        }
        Self { by_code, by_name }
    }

    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        Ok(Self::parse(&text))
    }

    pub fn name(&self, opcode: u32) -> Option<&str> {
        self.by_code.get(&opcode).map(String::as_str)
    }

    pub fn code(&self, name: &str) -> Option<u32> {
        self.by_name.get(name).copied()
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
    fn loads_bundled_opcodes_tsv() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/protocol/opcodes.tsv");
        let table = OpcodeTable::load(path).unwrap();
        assert!(table.len() > 1400);
        assert_eq!(table.name(0), Some("eE_HEART_BIT"));
        assert_eq!(table.name(2), Some("eE_ACCEPT_NOT"));
        assert_eq!(table.code("eE_ACCEPT_NOT"), Some(2));
    }
}
