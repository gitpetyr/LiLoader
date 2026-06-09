//! RC4 stream cipher implementation

use crate::crypto::Cipher;
use crate::utils::error::{Error, Result};

pub struct Rc4Cipher;

impl Cipher for Rc4Cipher {
    fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        if key.is_empty() {
            return Err(Error::Crypto("Key cannot be empty".to_string()));
        }

        let mut rc4 = Rc4::new(key);
        Ok(rc4.process(plaintext))
    }

    fn decrypt(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        if key.is_empty() {
            return Err(Error::Crypto("Key cannot be empty".to_string()));
        }

        // RC4 is symmetric
        let mut rc4 = Rc4::new(key);
        Ok(rc4.process(ciphertext))
    }
}

/// RC4 stream cipher implementation
struct Rc4 {
    s: [u8; 256],
    i: u8,
    j: u8,
}

impl Rc4 {
    /// Initialize RC4 with a key
    fn new(key: &[u8]) -> Self {
        let mut s = [0u8; 256];
        for (i, val) in s.iter_mut().enumerate() {
            *val = i as u8;
        }

        let mut j: u8 = 0;
        for i in 0..256 {
            j = j.wrapping_add(s[i]).wrapping_add(key[i % key.len()]);
            s.swap(i, j as usize);
        }

        Self { s, i: 0, j: 0 }
    }

    /// Generate keystream and XOR with data
    fn process(&mut self, data: &[u8]) -> Vec<u8> {
        data.iter().map(|&byte| byte ^ self.next()).collect()
    }

    /// Generate next byte of keystream
    fn next(&mut self) -> u8 {
        self.i = self.i.wrapping_add(1);
        self.j = self.j.wrapping_add(self.s[self.i as usize]);
        self.s.swap(self.i as usize, self.j as usize);
        let k = self.s[(self.s[self.i as usize].wrapping_add(self.s[self.j as usize])) as usize];
        k
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rc4_roundtrip() {
        let cipher = Rc4Cipher;
        let key = b"secret_key";
        let plaintext = b"Hello, RC4 encryption!";

        let encrypted = cipher.encrypt(plaintext, key).unwrap();
        assert_ne!(plaintext.as_slice(), encrypted.as_slice());

        let decrypted = cipher.decrypt(&encrypted, key).unwrap();
        assert_eq!(plaintext.as_slice(), decrypted.as_slice());
    }

    #[test]
    fn test_rc4_empty_key() {
        let cipher = Rc4Cipher;
        let plaintext = b"test";
        let result = cipher.encrypt(plaintext, b"");
        assert!(result.is_err());
    }
}
