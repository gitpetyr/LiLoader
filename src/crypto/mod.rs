//! Cryptography module for shellcode encryption/decryption

use crate::utils::error::{Error, Result};
use serde::{Deserialize, Serialize};

pub mod aes_gcm;
pub mod chacha20;
pub mod rc4;
pub mod xor;

/// Cryptography scheme
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CryptoScheme {
    /// AES-256-GCM
    AesGcm256,

    /// ChaCha20-Poly1305
    ChaCha20Poly1305,

    /// XOR cipher
    Xor,

    /// RC4 stream cipher
    Rc4,

    /// Layered encryption (multiple schemes applied in order)
    Layered(Vec<CryptoScheme>),
}

/// Trait for encryption/decryption operations
pub trait Cipher {
    /// Encrypt plaintext with key
    fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>>;

    /// Decrypt ciphertext with key
    fn decrypt(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>>;
}

/// Decrypt shellcode using the specified scheme
pub fn decrypt_shellcode(
    ciphertext: &[u8],
    key: &[u8],
    scheme: &CryptoScheme,
) -> Result<Vec<u8>> {
    match scheme {
        CryptoScheme::AesGcm256 => aes_gcm::AesGcmCipher.decrypt(ciphertext, key),
        CryptoScheme::ChaCha20Poly1305 => chacha20::ChaCha20Cipher.decrypt(ciphertext, key),
        CryptoScheme::Xor => xor::XorCipher.decrypt(ciphertext, key),
        CryptoScheme::Rc4 => rc4::Rc4Cipher.decrypt(ciphertext, key),
        CryptoScheme::Layered(schemes) => {
            let mut data = ciphertext.to_vec();
            // Decrypt in reverse order
            for scheme in schemes.iter().rev() {
                data = decrypt_shellcode(&data, key, scheme)?;
            }
            Ok(data)
        }
    }
}

/// Encrypt shellcode using the specified scheme
pub fn encrypt_shellcode(plaintext: &[u8], key: &[u8], scheme: &CryptoScheme) -> Result<Vec<u8>> {
    match scheme {
        CryptoScheme::AesGcm256 => aes_gcm::AesGcmCipher.encrypt(plaintext, key),
        CryptoScheme::ChaCha20Poly1305 => chacha20::ChaCha20Cipher.encrypt(plaintext, key),
        CryptoScheme::Xor => xor::XorCipher.encrypt(plaintext, key),
        CryptoScheme::Rc4 => rc4::Rc4Cipher.encrypt(plaintext, key),
        CryptoScheme::Layered(schemes) => {
            let mut data = plaintext.to_vec();
            // Encrypt in forward order
            for scheme in schemes.iter() {
                data = encrypt_shellcode(&data, key, scheme)?;
            }
            Ok(data)
        }
    }
}
