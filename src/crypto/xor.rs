//! XOR cipher implementation with key rotation

use crate::crypto::Cipher;
use crate::utils::error::{Error, Result};

pub struct XorCipher;

impl Cipher for XorCipher {
    fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        if key.is_empty() {
            return Err(Error::Crypto("Key cannot be empty".to_string()));
        }

        Ok(xor_bytes(plaintext, key))
    }

    fn decrypt(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        if key.is_empty() {
            return Err(Error::Crypto("Key cannot be empty".to_string()));
        }

        // XOR is symmetric
        Ok(xor_bytes(ciphertext, key))
    }
}

/// XOR bytes with key rotation
fn xor_bytes(data: &[u8], key: &[u8]) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, &byte)| byte ^ key[i % key.len()])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xor_roundtrip() {
        let cipher = XorCipher;
        let key = b"secret_key_12345";
        let plaintext = b"This is a test message for XOR encryption";

        let encrypted = cipher.encrypt(plaintext, key).unwrap();
        assert_ne!(plaintext.as_slice(), encrypted.as_slice());

        let decrypted = cipher.decrypt(&encrypted, key).unwrap();
        assert_eq!(plaintext.as_slice(), decrypted.as_slice());
    }

    #[test]
    fn test_xor_empty_key() {
        let cipher = XorCipher;
        let plaintext = b"test";
        let result = cipher.encrypt(plaintext, b"");
        assert!(result.is_err());
    }
}
