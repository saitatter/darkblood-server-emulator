// SPDX-License-Identifier: AGPL-3.0-only
//! RSA-OAEP-SHA1 session key exchange matching libtomcrypt in the Dark Blood client.

use std::fs;
use std::path::Path;

use rand::rngs::OsRng;
use rsa::pkcs1::{DecodeRsaPrivateKey, EncodeRsaPrivateKey, EncodeRsaPublicKey};
use rsa::{Oaep, RsaPrivateKey, RsaPublicKey};
use sha1::Sha1;

use crate::CryptoError;

/// Server RSA keypair used for ProudNet session-key exchange.
#[derive(Clone, Debug)]
pub struct RsaKey {
    private: RsaPrivateKey,
}

impl RsaKey {
    /// Generate a fresh RSA keypair (Dark Blood uses 1024-bit keys).
    pub fn generate(bits: usize) -> Result<Self, CryptoError> {
        let mut rng = OsRng;
        let private =
            RsaPrivateKey::new(&mut rng, bits).map_err(|e| CryptoError::RsaError(e.to_string()))?;
        Ok(Self { private })
    }

    /// Load a PKCS#1 DER key from `path`, or generate and persist a new one.
    pub fn load_or_create(path: impl AsRef<Path>, bits: usize) -> Result<Self, CryptoError> {
        let path = path.as_ref();
        if let Ok(bytes) = fs::read(path)
            && let Ok(private) = RsaPrivateKey::from_pkcs1_der(&bytes)
        {
            return Ok(Self { private });
        }
        let key = Self::generate(bits)?;
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|e| CryptoError::IoError(e.to_string()))?;
        }
        let der = key
            .private
            .to_pkcs1_der()
            .map_err(|e| CryptoError::RsaError(e.to_string()))?;
        fs::write(path, der.as_bytes()).map_err(|e| CryptoError::IoError(e.to_string()))?;
        Ok(key)
    }

    /// PKCS#1 `RSAPublicKey` DER (`SEQUENCE { INTEGER n, INTEGER e }`) expected by libtomcrypt.
    pub fn public_der(&self) -> Result<Vec<u8>, CryptoError> {
        let public = RsaPublicKey::from(&self.private);
        let doc = public
            .to_pkcs1_der()
            .map_err(|e| CryptoError::RsaError(e.to_string()))?;
        Ok(doc.as_bytes().to_vec())
    }

    /// Decrypt an RSA-OAEP-SHA1 ciphertext with an optional label (default empty).
    pub fn oaep_decrypt(&self, cipher: &[u8], label: &str) -> Result<Vec<u8>, CryptoError> {
        let padding = if label.is_empty() {
            Oaep::new::<Sha1>()
        } else {
            Oaep::new_with_label::<Sha1, _>(label)
        };
        self.private
            .decrypt(padding, cipher)
            .map_err(|e| CryptoError::RsaError(e.to_string()))
    }

    /// Encrypt plaintext using RSA-OAEP-SHA1 (used by headless client tests).
    pub fn oaep_encrypt(&self, plain: &[u8], label: &str) -> Result<Vec<u8>, CryptoError> {
        let public = RsaPublicKey::from(&self.private);
        oaep_encrypt_with_public(&public, plain, label)
    }
}

/// Encrypt plaintext using a PKCS#1 DER public key (used by headless client tests).
pub fn oaep_encrypt_der(
    public_der: &[u8],
    plain: &[u8],
    label: &str,
) -> Result<Vec<u8>, CryptoError> {
    use rsa::pkcs1::DecodeRsaPublicKey;
    let public = RsaPublicKey::from_pkcs1_der(public_der)
        .map_err(|e| CryptoError::RsaError(e.to_string()))?;
    oaep_encrypt_with_public(&public, plain, label)
}

fn oaep_encrypt_with_public(
    public: &RsaPublicKey,
    plain: &[u8],
    label: &str,
) -> Result<Vec<u8>, CryptoError> {
    let mut rng = OsRng;
    let padding = if label.is_empty() {
        Oaep::new::<Sha1>()
    } else {
        Oaep::new_with_label::<Sha1, _>(label)
    };
    public
        .encrypt(&mut rng, padding, plain)
        .map_err(|e| CryptoError::RsaError(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rsa_oaep_sha1_roundtrip_via_public_der() {
        let key = RsaKey::generate(1024).unwrap();
        let der = key.public_der().unwrap();
        assert_eq!(der[0], 0x30, "PKCS#1 RSAPublicKey starts with SEQUENCE tag");

        let aes_key = [0xabu8; 16];
        let ct = oaep_encrypt_der(&der, &aes_key, "").unwrap();
        assert_eq!(ct.len(), 128);
        let pt = key.oaep_decrypt(&ct, "").unwrap();
        assert_eq!(pt, aes_key);
    }
}
