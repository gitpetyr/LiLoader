//! ChaCha20-Poly1305 encryption implementation

use crate::crypto::Cipher;
use crate::utils::error::{Error, Result};
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce,
};
use sha2::{Digest, Sha256};

pub struct ChaCha20Cipher;

impl Cipher for ChaCha20Cipher {
    fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        // Derive a 32-byte key
        let derived_key = derive_key(key);

        // Create cipher
        let cipher = ChaCha20Poly1305::new_from_slice(&derived_key)
            .map_err(|e| Error::Crypto(format!("Failed to create cipher: ", e)))?;

        // Generate random nonce (12 bytes for ChaCha20-Poly1305)
        let nonce_bytes = crate::utils::random::random_nonce(12);
        let nonce = Nonce::from_slice(&nonce_bytes);

        // Encrypt
        let ciphertext = cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| Error::Crypto(format!("Encryption failed: {}", e)))?;

        // Prepend nonce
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
        let cipher = ChaCha20Poly1305::new_from_slice(&derived_key)
            .map_err(|e| Error::Crypto(format!("Failed to create cipher: {}", e)))?;

        // Extract nonce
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
    fn test_chacha20_roundtrip() {
        let cipher = ChaCha20Cipher;
        let key = b"test_key_123";
        let plaintext = b"Hello, ChaCha20!";

        let encrypted = cipher.encrypt(plaintext, key).unwrap();
        let decrypted = cipher.decrypt(&encrypted, key).unwrap();

        assert_eq!(plaintext.as_slice(), decrypted.as_slice());
    }
}
