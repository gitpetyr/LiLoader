//! # LiLoader - Advanced Windows Shellcode Loader
//!
//! LiLoader is a sophisticated shellcode loader designed for authorized security testing,
//! red team operations, and security research.
//!
//! ## ⚠️ SECURITY NOTICE
//!
//! This tool is intended ONLY for:
//! - Authorized penetration testing
//! - Red team exercises with explicit authorization
//! - Security research and education
//! - Defensive security analysis
//!
//! Unauthorized use of this tool for malicious purposes is illegal and unethical.
//! The authors assume no liability for misuse.
//!
//! ## Features
//!
//! - **Multiple Loading Techniques**: Direct syscalls, process hollowing, module stomping
//! - **Strong Encryption**: AES-256-GCM, ChaCha20-Poly1305, XOR, RC4, multi-layer encryption
//! - **Advanced Evasion**: API unhooking, AMSI/ETW bypass, memory protection, sandbox detection
//! - **Obfuscation**: Sleep obfuscation, stack spoofing, module cloning
//!
//! ## Example
//!
//! ```rust,no_run
//! use liloader::prelude::*;
//!
//! fn main() -> Result<()> {
//!     let shellcode = include_bytes!("shellcode.bin");
//!
//!     let config = LoaderConfig::builder()
//!         .loader_type(LoaderType::DirectSyscall)
//!         .build();
//!
//!     let loader = Loader::new(config)?;
//!     loader.load_and_execute(shellcode)?;
//!
//!     Ok(())
//! }
//! ```

#![cfg(windows)]
#![warn(missing_docs)]

pub mod config;
pub mod crypto;
pub mod evasion;
pub mod loader;
pub mod obfuscation;
pub mod pe;
pub mod process;
pub mod syscall;
pub mod utils;

/// Prelude module re-exporting common types
pub mod prelude {
    pub use crate::config::*;
    pub use crate::crypto::CryptoScheme;
    pub use crate::loader::{Loader, LoaderType};
    pub use crate::utils::error::Result;
}

// Re-export common types
pub use config::LoaderConfig;
pub use loader::{Loader, LoaderType};
pub use utils::error::{Error, Result};
