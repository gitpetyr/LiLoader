//! Secure random number generation

use rand::{RngCore, thread_rng};

/// Generate random bytes
pub fn random_bytes(size: usize) -> Vec<u8> {
    let mut buffer = vec![0u8; size];
    thread_rng().fill_bytes(&mut buffer);
    buffer
}

/// Generate a random key of specified size
pub fn random_key(size: usize) -> Vec<u8> {
    random_bytes(size)
}

/// Generate a random nonce/IV
pub fn random_nonce(size: usize) -> Vec<u8> {
    random_bytes(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_random_bytes() {
        let bytes1 = random_bytes(32);
        let bytes2 = random_bytes(32);

        assert_eq!(bytes1.len(), 32);
        assert_eq!(bytes2.len(), 32);
        assert_ne!(bytes1, bytes2); // Should be different
    }
}
