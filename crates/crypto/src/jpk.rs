// SPDX-License-Identifier: AGPL-3.0-only
//! JPK archive entry cipher (subtract-1 + 73-byte repeating XOR).

/// 73-byte key recovered from the Dark Blood client's JPK archive reader.
pub const JPK_KEY_73: &[u8; 73] =
    b"305D006B-8D74-458f-BB80-CA243100F0DA-11406C9F-8393-42e8-9037-077D988CCF80";

/// Decrypt an encrypted JPK entry blob in place.
pub fn decrypt_jpk_in_place(data: &mut [u8]) {
    for (i, byte) in data.iter_mut().enumerate() {
        *byte = byte.wrapping_sub(1) ^ JPK_KEY_73[i % JPK_KEY_73.len()];
    }
}

/// Decrypt an encrypted JPK entry blob, returning a new buffer.
pub fn decrypt_jpk_blob(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    decrypt_jpk_in_place(&mut out);
    out
}

/// Encrypt a plaintext JPK entry blob in place.
pub fn encrypt_jpk_in_place(data: &mut [u8]) {
    for (i, byte) in data.iter_mut().enumerate() {
        *byte = (*byte ^ JPK_KEY_73[i % JPK_KEY_73.len()]).wrapping_add(1);
    }
}

/// Encrypt a plaintext JPK entry blob, returning a new buffer.
pub fn encrypt_jpk_blob(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    encrypt_jpk_in_place(&mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jpk_cipher_roundtrip() {
        let plain = b"\x1bLuaQ-- DarkBlood test payload spanning more than 73 bytes of data to verify wrap-around!";
        assert!(plain.len() > JPK_KEY_73.len());
        let enc = encrypt_jpk_blob(plain);
        assert_ne!(enc.as_slice(), plain.as_slice());
        assert_eq!(decrypt_jpk_blob(&enc), plain);
    }
}
