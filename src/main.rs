//! LiLoader CLI - Command-line interface for the loader
//!
//! ⚠️ For authorized security testing only

use liloader::prelude::*;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!(r#"
    ╔═══════════════════════════════════════════════════════╗
    ║              LiLoader - Shellcode Loader              ║
    ║      Advanced Windows Shellcode Loading Tool         ║
    ║                                                       ║
    ║  ⚠️  FOR AUTHORIZED SECURITY TESTING ONLY  ⚠️         ║
    ╚═══════════════════════════════════════════════════════╝
    "#);

    println!("\n[!] LEGAL NOTICE:");
    println!("    This tool is for authorized penetration testing,");
    println!("    red team exercises, and security research ONLY.");
    println!("    Unauthorized use is ILLEGAL.\n");

    // Simple command-line interface
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        print_usage(&args[0]);
        return;
    }

    let shellcode_path = &args[1];

    match run_loader(shellcode_path) {
        Ok(_) => println!("\n[+] Execution completed successfully"),
        Err(e) => eprintln!("\n[!] Error: {}", e),
    }
}

fn run_loader(shellcode_path: &str) -> Result<()> {
    println!("[*] Loading shellcode from: {}", shellcode_path);

    // Read shellcode
    let shellcode = fs::read(shellcode_path)
        .map_err(|e| Error::Io(e))?;

    println!("[*] Shellcode size: {} bytes", shellcode.len());

    // Configure loader
    let config = LoaderConfig::builder()
        .loader_type(LoaderType::DirectSyscall)
        .build();

    println!("[*] Loader type: {:?}", config.loader_type);

    // Create loader
    let loader = Loader::new(config)?;

    println!("[*] Loading and executing shellcode...");

    // Execute
    loader.load_and_execute(&shellcode)?;

    Ok(())
}

fn print_usage(program: &str) {
    println!("Usage: {} <shellcode_file>", program);
    println!();
    println!("Examples:");
    println!("  {} shellcode.bin", program);
    println!("  {} payload.enc", program);
    println!();
    println!("For more options, see examples/ directory");
}
