//! System call abstraction layer
//!
//! This module provides direct system call capabilities to bypass usermode hooks.
//! It uses techniques like Hell's Gate and Halo's Gate to resolve system call numbers (SSNs).

use crate::utils::error::{Error, Result};
use std::ptr;
use windows::Win32::Foundation::HANDLE;

pub mod resolver;
pub mod direct;
pub mod types;

pub use resolver::SyscallResolver;
pub use types::*;

/// NTSTATUS type
pub type NTSTATUS = i32;

// Common NTSTATUS codes
pub const STATUS_SUCCESS: NTSTATUS = 0x00000000;
pub const STATUS_ACCESS_DENIED: NTSTATUS = 0xC0000022u32 as i32;
pub const STATUS_INVALID_PARAMETER: NTSTATUS = 0xC000000Du32 as i32;

/// Check if NTSTATUS indicates success
pub fn nt_success(status: NTSTATUS) -> bool {
    status >= 0
}

/// System call interface
pub trait Syscall {
    /// Get the system call number
    fn ssn(&self) -> u32;

    /// Get the syscall instruction address
    fn syscall_address(&self) -> *const u8;
}
