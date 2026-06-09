//! Evasion module - Anti-detection and anti-analysis techniques

pub mod memory;
pub mod unhook;
pub mod amsi;
pub mod etw;
pub mod sandbox;

pub use memory::MemoryProtector;
