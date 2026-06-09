//! System call number (SSN) resolver
//!
//! Implements Hell's Gate and Halo's Gate techniques to resolve SSNs
//! even when APIs are hooked.

use crate::utils::error::{Error, Result};
use std::ptr;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows::core::s;

/// System call resolver
pub struct SyscallResolver {
    ntdll_base: HMODULE,
}

impl SyscallResolver {
    /// Create a new resolver
    pub fn new() -> Result<Self> {
        unsafe {
            let ntdll_base = GetModuleHandleA(s!("ntdll.dll"))
                .map_err(|_| Error::Syscall("Failed to get ntdll handle".to_string()))?;

            Ok(Self { ntdll_base })
        }
    }

    /// Resolve system call number for a function
    pub fn resolve_ssn(&self, function_name: &str) -> Result<u32> {
        unsafe {
            // Get function address
            let func_addr = self.get_function_address(function_name)?;

            // Try Hell's Gate first (direct read)
            if let Some(ssn) = self.hells_gate(func_addr) {
                return Ok(ssn);
            }

            // If hooked, try Halo's Gate (scan nearby functions)
            if let Some(ssn) = self.halos_gate(func_addr) {
                return Ok(ssn);
            }

            Err(Error::Syscall(format!(
                "Failed to resolve SSN for {}",
                function_name
            )))
        }
    }

    /// Get function address from ntdll
    fn get_function_address(&self, name: &str) -> Result<*const u8> {
        unsafe {
            let c_name = std::ffi::CString::new(name)
                .map_err(|_| Error::Syscall("Invalid function name".to_string()))?;

            let addr = GetProcAddress(self.ntdll_base, windows::core::PCSTR(c_name.as_ptr() as *const u8));

            addr.ok_or_else(|| Error::Syscall(format!("Function {} not found", name)))
                .map(|f| f as *const u8)
        }
    }

    /// Hell's Gate: Direct SSN extraction
    ///
    /// Looks for the pattern:
    /// ```asm
    /// mov r10, rcx
    /// mov eax, <SSN>
    /// ```
    fn hells_gate(&self, func_addr: *const u8) -> Option<u32> {
        unsafe {
            // Check if this looks like a syscall stub
            // Pattern: 4C 8B D1 B8 ?? ?? 00 00
            //          mov r10, rcx; mov eax, <ssn>

            let bytes = std::slice::from_raw_parts(func_addr, 8);

            if bytes[0] == 0x4C && bytes[1] == 0x8B && bytes[2] == 0xD1 && bytes[3] == 0xB8 {
                // Extract SSN from bytes 4-7 (little endian)
                let ssn = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
                return Some(ssn);
            }

            None
        }
    }

    /// Halo's Gate: Scan nearby functions if current one is hooked
    fn halos_gate(&self, func_addr: *const u8) -> Option<u32> {
        unsafe {
            // Scan up to 32 bytes forward and backward
            for offset in 1..=10 {
                // Try forward
                let forward_addr = func_addr.add(offset * 32);
                if let Some(ssn) = self.hells_gate(forward_addr) {
                    // Estimate the SSN for our function
                    return Some(ssn.wrapping_sub(offset as u32));
                }

                // Try backward
                let backward_addr = func_addr.sub(offset * 32);
                if let Some(ssn) = self.hells_gate(backward_addr) {
                    return Some(ssn.wrapping_add(offset as u32));
                }
            }

            None
        }
    }

    /// Get syscall instruction address from ntdll
    pub fn get_syscall_address(&self) -> Result<*const u8> {
        unsafe {
            // Find any syscall stub and extract the syscall instruction address
            let func_addr = self.get_function_address("NtQuerySystemInformation")?;

            // Scan for syscall instruction (0F 05)
            let bytes = std::slice::from_raw_parts(func_addr, 32);
            for i in 0..28 {
                if bytes[i] == 0x0F && bytes[i + 1] == 0x05 {
                    return Ok(func_addr.add(i));
                }
            }

            Err(Error::Syscall("Syscall instruction not found".to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(windows)]
    fn test_resolver_creation() {
        let resolver = SyscallResolver::new();
        assert!(resolver.is_ok());
    }

    #[test]
    #[cfg(windows)]
    fn test_ssn_resolution() {
        let resolver = SyscallResolver::new().unwrap();

        // Try to resolve common syscalls
        let result = resolver.resolve_ssn("NtAllocateVirtualMemory");
        // On Windows, this should succeed (SSN varies by version)
        assert!(result.is_ok());
    }
}
