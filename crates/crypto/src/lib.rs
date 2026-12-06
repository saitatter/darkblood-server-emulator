// SPDX-License-Identifier: AGPL-3.0-only
//! Dark Blood Online session and asset cryptography.
//!
//! Covers:
//! - [`aes`]: FIPS-197 AES-128/192/256 ECB and ProudNet CRC-32 envelope encryption/decryption.
//! - [`rsa`]: RSA-1024/2048 keypair management, PKCS#1 DER public key export, and RSA-OAEP-SHA1.
//! - [`jpk`]: 73-byte repeating XOR + byte-shift cipher used by encrypted JPK archives.

pub mod aes;
pub mod jpk;
pub mod rsa;

use std::fmt;

pub use crate::aes::{Aes, crc32, envelope_decrypt, envelope_encrypt};
pub use crate::jpk::{JPK_KEY_73, decrypt_jpk_blob, encrypt_jpk_blob};
pub use crate::rsa::RsaKey;

/// Errors returned by cryptographic operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CryptoError {
    InvalidKeyLength(usize),
    InvalidCiphertextLength(usize),
    InvalidPadding,
    CrcMismatch { expected: u32, actual: u32 },
    RsaError(String),
    IoError(String),
}

impl fmt::Display for CryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidKeyLength(len) => {
                write!(f, "AES key must be 16, 24 or 32 bytes (got {len})")
            }
            Self::InvalidCiphertextLength(len) => {
                write!(
                    f,
                    "ciphertext length {len} is not a non-empty multiple of block size"
                )
            }
            Self::InvalidPadding => write!(f, "invalid ProudNet envelope padding"),
            Self::CrcMismatch { expected, actual } => {
                write!(
                    f,
                    "envelope CRC-32 mismatch (expected 0x{expected:08x}, got 0x{actual:08x})"
                )
            }
            Self::RsaError(msg) => write!(f, "RSA error: {msg}"),
            Self::IoError(msg) => write!(f, "I/O error: {msg}"),
        }
    }
}

impl std::error::Error for CryptoError {}
