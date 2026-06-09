//! Basic shellcode loading example
//!
//! ⚠️ This example is for authorized security testing only

use liloader::prelude::*;

fn main() -> Result<()> {
    println!("[*] LiLoader - Basic Shellcode Loading Example");
    println!("[!] For authorized security testing only\n");

    // Example shellcode (harmless - just returns)
    // In real scenarios, this would be your actual shellcode
    #[cfg(target_arch = "x86_64")]
    let shellcode: Vec<u8> = vec![
        0xC3, // ret - immediately return (harmless)
    ];

    #[cfg(not(target_arch = "x86_64"))]
    let shellcode: Vec<u8> = vec![0xC3];

    println!("[*] Shellcode size: {} bytes", shellcode.len());

    // Configure loader
    let config = LoaderConfig::builder()
        .loader_type(LoaderType::DirectSyscall)
        .build();

    println!("[*] Using loader type: {:?}", config.loader_type);

    // Create loader
    let loader = Loader::new(config)?;

    println!("[*] Loading shellcode...");

    // Load and execute
    loader.load_and_execute(&shellcode)?;

    println!("[+] Shellcode executed successfully!");

    Ok(())
}
