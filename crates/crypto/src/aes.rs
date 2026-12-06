// SPDX-License-Identifier: AGPL-3.0-only
//! FIPS-197 AES-128/192/256 ECB and ProudNet CRC-32 envelope cipher.
//!
//! Envelope layout written before in-place ECB encryption:
//! `plaintext | 0x00 * pad | u32_le crc32(plaintext) | u8 pad`
//! where `pad = 16 - (plaintext.len() + 5) % 16` (`1..=16`).

use std::sync::OnceLock;

use crate::CryptoError;

pub const AES_BLOCK_SIZE: usize = 16;

struct AesTables {
    sbox: [u8; 256],
    inv_sbox: [u8; 256],
    mul2: [u8; 256],
    mul3: [u8; 256],
    mul9: [u8; 256],
    mul11: [u8; 256],
    mul13: [u8; 256],
    mul14: [u8; 256],
}

const fn xtime(a: u8) -> u8 {
    if a & 0x80 != 0 {
        (a << 1) ^ 0x1b
    } else {
        a << 1
    }
}

const fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut r = 0u8;
    while b != 0 {
        if b & 1 != 0 {
            r ^= a;
        }
        a = xtime(a);
        b >>= 1;
    }
    r
}

fn tables() -> &'static AesTables {
    static TABLES: OnceLock<AesTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut sbox = [0u8; 256];
        let mut inv_sbox = [0u8; 256];
        let mut p: u8 = 1;
        let mut q: u8 = 1;
        loop {
            p = p ^ (p << 1) ^ if p & 0x80 != 0 { 0x1b } else { 0 };
            q ^= q << 1;
            q ^= q << 2;
            q ^= q << 4;
            if q & 0x80 != 0 {
                q ^= 0x09;
            }
            let x = q ^ q.rotate_left(1) ^ q.rotate_left(2) ^ q.rotate_left(3) ^ q.rotate_left(4);
            let s = x ^ 0x63;
            sbox[p as usize] = s;
            inv_sbox[s as usize] = p;
            if p == 1 {
                break;
            }
        }
        sbox[0] = 0x63;
        inv_sbox[0x63] = 0;

        let mut mul2 = [0u8; 256];
        let mut mul3 = [0u8; 256];
        let mut mul9 = [0u8; 256];
        let mut mul11 = [0u8; 256];
        let mut mul13 = [0u8; 256];
        let mut mul14 = [0u8; 256];
        let mut i = 0usize;
        while i < 256 {
            let b = i as u8;
            mul2[i] = gf_mul(b, 2);
            mul3[i] = gf_mul(b, 3);
            mul9[i] = gf_mul(b, 9);
            mul11[i] = gf_mul(b, 11);
            mul13[i] = gf_mul(b, 13);
            mul14[i] = gf_mul(b, 14);
            i += 1;
        }

        AesTables {
            sbox,
            inv_sbox,
            mul2,
            mul3,
            mul9,
            mul11,
            mul13,
            mul14,
        }
    })
}

/// Standard IEEE 802.3 CRC-32 (matching `zlib.crc32`).
pub fn crc32(data: &[u8]) -> u32 {
    static TABLE: OnceLock<[u32; 256]> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut t = [0u32; 256];
        let mut i = 0u32;
        while i < 256 {
            let mut c = i;
            let mut j = 0;
            while j < 8 {
                if c & 1 != 0 {
                    c = 0xedb8_8320 ^ (c >> 1);
                } else {
                    c >>= 1;
                }
                j += 1;
            }
            t[i as usize] = c;
            i += 1;
        }
        t
    });

    let mut crc = 0xffff_ffffu32;
    for &b in data {
        crc = table[((crc ^ u32::from(b)) & 0xff) as usize] ^ (crc >> 8);
    }
    !crc
}

/// Expanded AES-128 / AES-192 / AES-256 key schedule.
#[derive(Clone, Debug)]
pub struct Aes {
    rounds: usize,
    round_keys: Vec<[u8; 16]>,
}

impl Aes {
    pub fn new(key: &[u8]) -> Result<Self, CryptoError> {
        if !matches!(key.len(), 16 | 24 | 32) {
            return Err(CryptoError::InvalidKeyLength(key.len()));
        }
        let t = tables();
        let nk = key.len() / 4;
        let rounds = nk + 6;
        let total_words = 4 * (rounds + 1);
        let mut words = Vec::with_capacity(total_words);
        for i in 0..nk {
            words.push([
                key[4 * i],
                key[4 * i + 1],
                key[4 * i + 2],
                key[4 * i + 3],
            ]);
        }

        let mut rcon = 1u8;
        for i in nk..total_words {
            let mut temp = words[i - 1];
            if i % nk == 0 {
                temp = [
                    t.sbox[temp[1] as usize] ^ rcon,
                    t.sbox[temp[2] as usize],
                    t.sbox[temp[3] as usize],
                    t.sbox[temp[0] as usize],
                ];
                rcon = xtime(rcon);
            } else if nk > 6 && i % nk == 4 {
                for b in &mut temp {
                    *b = t.sbox[*b as usize];
                }
            }
            let prev = words[i - nk];
            words.push([
                prev[0] ^ temp[0],
                prev[1] ^ temp[1],
                prev[2] ^ temp[2],
                prev[3] ^ temp[3],
            ]);
        }

        let mut round_keys = Vec::with_capacity(rounds + 1);
        for r in 0..=rounds {
            let mut rk = [0u8; 16];
            for c in 0..4 {
                rk[4 * c..4 * c + 4].copy_from_slice(&words[4 * r + c]);
            }
            round_keys.push(rk);
        }

        Ok(Self { rounds, round_keys })
    }

    pub fn encrypt_block(&self, block: &[u8; 16]) -> [u8; 16] {
        let t = tables();
        let mut s = [0u8; 16];
        for i in 0..16 {
            s[i] = block[i] ^ self.round_keys[0][i];
        }

        for r in 1..=self.rounds {
            // SubBytes + ShiftRows fused
            let shifted = [
                t.sbox[s[0] as usize],
                t.sbox[s[5] as usize],
                t.sbox[s[10] as usize],
                t.sbox[s[15] as usize],
                t.sbox[s[4] as usize],
                t.sbox[s[9] as usize],
                t.sbox[s[14] as usize],
                t.sbox[s[3] as usize],
                t.sbox[s[8] as usize],
                t.sbox[s[13] as usize],
                t.sbox[s[2] as usize],
                t.sbox[s[7] as usize],
                t.sbox[s[12] as usize],
                t.sbox[s[1] as usize],
                t.sbox[s[6] as usize],
                t.sbox[s[11] as usize],
            ];
            let kr = &self.round_keys[r];
            if r != self.rounds {
                let mut out = [0u8; 16];
                for c in (0..16).step_by(4) {
                    let (a0, a1, a2, a3) = (
                        shifted[c] as usize,
                        shifted[c + 1] as usize,
                        shifted[c + 2] as usize,
                        shifted[c + 3] as usize,
                    );
                    out[c] = (t.mul2[a0] ^ t.mul3[a1] ^ shifted[c + 2] ^ shifted[c + 3]) ^ kr[c];
                    out[c + 1] =
                        (shifted[c] ^ t.mul2[a1] ^ t.mul3[a2] ^ shifted[c + 3]) ^ kr[c + 1];
                    out[c + 2] =
                        (shifted[c] ^ shifted[c + 1] ^ t.mul2[a2] ^ t.mul3[a3]) ^ kr[c + 2];
                    out[c + 3] =
                        (t.mul3[a0] ^ shifted[c + 1] ^ shifted[c + 2] ^ t.mul2[a3]) ^ kr[c + 3];
                }
                s = out;
            } else {
                for i in 0..16 {
                    s[i] = shifted[i] ^ kr[i];
                }
            }
        }
        s
    }

    pub fn decrypt_block(&self, block: &[u8; 16]) -> [u8; 16] {
        let t = tables();
        let mut s = [0u8; 16];
        let kl = &self.round_keys[self.rounds];
        for i in 0..16 {
            s[i] = block[i] ^ kl[i];
        }

        for r in (0..self.rounds).rev() {
            let kr = &self.round_keys[r];
            // InvShiftRows + InvSubBytes + AddRoundKey fused
            let inv = [
                t.inv_sbox[s[0] as usize] ^ kr[0],
                t.inv_sbox[s[13] as usize] ^ kr[1],
                t.inv_sbox[s[10] as usize] ^ kr[2],
                t.inv_sbox[s[7] as usize] ^ kr[3],
                t.inv_sbox[s[4] as usize] ^ kr[4],
                t.inv_sbox[s[1] as usize] ^ kr[5],
                t.inv_sbox[s[14] as usize] ^ kr[6],
                t.inv_sbox[s[11] as usize] ^ kr[7],
                t.inv_sbox[s[8] as usize] ^ kr[8],
                t.inv_sbox[s[5] as usize] ^ kr[9],
                t.inv_sbox[s[2] as usize] ^ kr[10],
                t.inv_sbox[s[15] as usize] ^ kr[11],
                t.inv_sbox[s[12] as usize] ^ kr[12],
                t.inv_sbox[s[9] as usize] ^ kr[13],
                t.inv_sbox[s[6] as usize] ^ kr[14],
                t.inv_sbox[s[3] as usize] ^ kr[15],
            ];
            if r != 0 {
                let mut out = [0u8; 16];
                for c in (0..16).step_by(4) {
                    let (a0, a1, a2, a3) = (
                        inv[c] as usize,
                        inv[c + 1] as usize,
                        inv[c + 2] as usize,
                        inv[c + 3] as usize,
                    );
                    out[c] = t.mul14[a0] ^ t.mul11[a1] ^ t.mul13[a2] ^ t.mul9[a3];
                    out[c + 1] = t.mul9[a0] ^ t.mul14[a1] ^ t.mul11[a2] ^ t.mul13[a3];
                    out[c + 2] = t.mul13[a0] ^ t.mul9[a1] ^ t.mul14[a2] ^ t.mul11[a3];
                    out[c + 3] = t.mul11[a0] ^ t.mul13[a1] ^ t.mul9[a2] ^ t.mul14[a3];
                }
                s = out;
            } else {
                s = inv;
            }
        }
        s
    }
}

/// Encrypt `plain` into a ProudNet AES-ECB envelope with zero-padding and CRC-32.
pub fn envelope_encrypt(aes: &Aes, plain: &[u8]) -> Vec<u8> {
    let pad = AES_BLOCK_SIZE - (plain.len() + 5) % AES_BLOCK_SIZE;
    let total = plain.len() + pad + 5;
    let mut buf = Vec::with_capacity(total);
    buf.extend_from_slice(plain);
    buf.resize(plain.len() + pad, 0u8);
    buf.extend_from_slice(&crc32(plain).to_le_bytes());
    buf.push(pad as u8);

    let mut out = Vec::with_capacity(total);
    for chunk in buf.chunks_exact(AES_BLOCK_SIZE) {
        let block: [u8; 16] = chunk.try_into().expect("chunk size is 16");
        out.extend_from_slice(&aes.encrypt_block(&block));
    }
    out
}

/// Decrypt a ProudNet AES-ECB envelope and validate its padding and CRC-32.
pub fn envelope_decrypt(aes: &Aes, cipher: &[u8]) -> Result<Vec<u8>, CryptoError> {
    if cipher.is_empty() || !cipher.len().is_multiple_of(AES_BLOCK_SIZE) {
        return Err(CryptoError::InvalidCiphertextLength(cipher.len()));
    }
    let mut data = Vec::with_capacity(cipher.len());
    for chunk in cipher.chunks_exact(AES_BLOCK_SIZE) {
        let block: [u8; 16] = chunk.try_into().expect("chunk size is 16");
        data.extend_from_slice(&aes.decrypt_block(&block));
    }

    let pad = *data.last().expect("non-empty") as usize;
    if !(1..=AES_BLOCK_SIZE).contains(&pad) || data.len() < 5 + pad {
        return Err(CryptoError::InvalidPadding);
    }
    let size = data.len() - 5 - pad;
    let plain = &data[..size];
    let expected = u32::from_le_bytes(
        data[size + pad..size + pad + 4]
            .try_into()
            .expect("4-byte crc"),
    );
    let actual = crc32(plain);
    if expected != actual {
        return Err(CryptoError::CrcMismatch { expected, actual });
    }
    Ok(plain.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fips197_aes128_vector() {
        let key = [
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f,
        ];
        let pt = [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff,
        ];
        let expected_ct = [
            0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4,
            0xc5, 0x5a,
        ];
        let aes = Aes::new(&key).unwrap();
        let ct = aes.encrypt_block(&pt);
        assert_eq!(ct, expected_ct);
        assert_eq!(aes.decrypt_block(&ct), pt);
    }

    #[test]
    fn fips197_aes256_vector() {
        let key: [u8; 32] = core::array::from_fn(|i| i as u8);
        let pt = [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff,
        ];
        let expected_ct = [
            0x8e, 0xa2, 0xb7, 0xca, 0x51, 0x67, 0x45, 0xbf, 0xea, 0xfc, 0x49, 0x90, 0x4b, 0x49,
            0x60, 0x89,
        ];
        let aes = Aes::new(&key).unwrap();
        let ct = aes.encrypt_block(&pt);
        assert_eq!(ct, expected_ct);
        assert_eq!(aes.decrypt_block(&ct), pt);
    }

    #[test]
    fn crc32_standard_vector() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b""), 0x0000_0000);
    }

    #[test]
    fn envelope_roundtrip_all_padding_boundaries() {
        let aes = Aes::new(&[0x42u8; 16]).unwrap();
        for len in 0..=40 {
            let plain: Vec<u8> = (0..len).map(|i| (i * 7 + 3) as u8).collect();
            let ct = envelope_encrypt(&aes, &plain);
            assert_eq!(ct.len() % 16, 0);
            let dec = envelope_decrypt(&aes, &ct).unwrap();
            assert_eq!(dec, plain);
        }
    }

    #[test]
    fn envelope_rejects_tampered_ciphertext() {
        let aes = Aes::new(&[0x11u8; 16]).unwrap();
        let mut ct = envelope_encrypt(&aes, b"DarkBlood");
        ct[0] ^= 0x01;
        assert!(envelope_decrypt(&aes, &ct).is_err());
    }
}
