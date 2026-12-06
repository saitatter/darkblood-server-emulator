// SPDX-License-Identifier: AGPL-3.0-only
//! `JHashString` (client string hash).
//!
//! DJB2 (`seed = 5381`, `h = h * 33 + c`) over the UTF-16LE bytes of the string,
//! with each byte sign-extended (`i8` -> `i32` -> `u32`).

/// Compute the 32-bit `JHashString` hash of `text`.
pub fn jhash(text: &str) -> u32 {
    let mut h: u32 = 5381;
    for unit in text.encode_utf16() {
        for byte in unit.to_le_bytes() {
            let signed = i32::from(byte as i8) as u32;
            h = h.wrapping_mul(33).wrapping_add(signed);
        }
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jhash_matches_client_djb2_vectors() {
        assert_eq!(jhash(""), 5381);
        assert_eq!(
            jhash("A"),
            5381u32
                .wrapping_mul(33)
                .wrapping_add(0x41)
                .wrapping_mul(33)
        );
        assert_eq!(jhash("Act1"), 0x5f98_afae);
        assert_eq!(jhash("Act1_G1_A10"), 0x32ad_cd46);
    }

    #[test]
    fn jhash_sign_extends_high_bytes() {
        // Non-ASCII UTF-16LE byte >= 0x80 must be sign-extended as i8.
        // U+00E9 ('é') -> UTF-16LE bytes [0xE9, 0x00] -> i8(-23), i8(0).
        let expected = 5381u32
            .wrapping_mul(33)
            .wrapping_add((-23i32) as u32)
            .wrapping_mul(33);
        assert_eq!(jhash("\u{00e9}"), expected);
    }
}
