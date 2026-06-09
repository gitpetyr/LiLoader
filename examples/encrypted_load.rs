//! Encrypted shellcode loading example
//!
//! ⚠️ This example is for authorized security testing only

use liloader::prelude::*;
use liloader::crypto::{encrypt_shellcode, CryptoScheme};

fn main() -> Result<()> {
    println!("[*] LiLoader - Encrypted Shellcode Loading Example");
    println!("[!] For authorized security testing only\n");

    // Example shellcode (harmless)
    #[cfg(target_arch = "x86_64")]
    let shellcode: Vec<u8> = vec![
        0xC3, // ret
    ];

    #[cfg(not(target_arch = "x86_64"))]
    let shellcode: Vec<u8> = vec![0xC3];

    // Encryption key
    let key = b"my_secret_key_for_encryption_32b";

    println!("[*] Original shellcode size: {} bytes", shellcode.len());

    // Encrypt shellcode
    let scheme = CryptoScheme::AesGcm256;
    let encrypted = encrypt_shellcode(&shellcode, key, &scheme)?;

    println!("[*] Encrypted shellcode size: {} bytes", encrypted.len());
    println!("[*] Encryption scheme: {:?}", scheme);

    // Configure loader with decryption
    let config = LoaderConfig::builder()
        .loader_type(LoaderType::DirectSyscall)
        .crypto_scheme(scheme)
        .decryption_key(key.to_vec())
        .build();

    // Create loader
    let loader = Loader::new(config)?;

    println!("[*] Loading and decrypting shellcode...");

    // Load and execute (will decrypt automatically)
    loader.load_and_execute(&encrypted)?;

    println!("[+] Encrypted shellcode executed successfully!");

    Ok(())
}
