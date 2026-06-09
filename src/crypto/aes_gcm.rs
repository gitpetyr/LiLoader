//! AES-256-GCM encryption implementation

use crate::crypto::Cipher;
use crate::utils::error::{Error, Result};
use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Nonce,
};
use sha2::{Digest, Sha256};

pub struct AesGcmCipher;

impl Cipher for AesGcmCipher {
    fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        // Derive a 32-byte key from input
        let derived_key = derive_key(key);

        // Create cipher
        let cipher = Aes256Gcm::new_from_slice(&derived_key)
            .map_err(|e| Error::Crypto(format!("Failed to create cipher: {}", e)))?;

        // Generate random nonce (12 bytes for GCM)
        let nonce_bytes = crate::utils::random::random_nonce(12);
        let nonce = Nonce::from_slice(&nonce_bytes);

        // Encrypt
        let ciphertext = cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| Error::Crypto(format!("Encryption failed: {}", e)))?;

        // Prepend nonce to ciphertext
        let mut result = nonce_bytes;
        result.extend_from_slice(&ciphertext);

        Ok(result)
    }

    fn decrypt(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        if ciphertext.len() < 12 {
            return Err(Error::Crypto("Ciphertext too short".to_string()));
        }

        // Derive key
        let derived_key = derive_key(key);

        // Create cipher
        let cipher = Aes256Gcm::new_from_slice(&derived_key)
            .map_err(|e| Error::Crypto(format!("Failed to create cipher: {}", e)))?;

        // Extract nonce (first 12 bytes)
        let nonce = Nonce::from_slice(&ciphertext[..12]);

        // Decrypt
        let plaintext = cipher
            .decrypt(nonce, &ciphertext[12..])
            .map_err(|e| Error::Crypto(format!("Decryption failed: {}", e)))?;

        Ok(plaintext)
    }
}

/// Derive a 32-byte key using SHA-256
fn derive_key(key: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(key);
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aes_gcm_roundtrip() {
        let cipher = AesGcmCipher;
        let key = b"test_key_123";
        let plaintext = b"Hello, World!";

        let encrypted = cipher.encrypt(plaintext, key).unwrap();
        let decrypted = cipher.decrypt(&encrypted, key).unwrap();

        assert_eq!(plaintext.as_slice(), decrypted.as_slice());
    }
}
