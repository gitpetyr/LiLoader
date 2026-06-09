//! Direct system call execution
//!
//! Executes system calls directly without going through ntdll exports.

use crate::syscall::{NTSTATUS, nt_success, SyscallResolver};
use crate::syscall::types::*;
use crate::utils::error::{Error, Result};
use windows::Win32::Foundation::HANDLE;
use std::ptr;

/// Direct syscall executor
pub struct DirectSyscall {
    resolver: SyscallResolver,
}

impl DirectSyscall {
    /// Create a new direct syscall executor
    pub fn new() -> Result<Self> {
        Ok(Self {
            resolver: SyscallResolver::new()?,
        })
    }

    /// NtAllocateVirtualMemory - Allocate memory in a process
    pub unsafe fn nt_allocate_virtual_memory(
        &self,
        process_handle: HANDLE,
        base_address: *mut *mut std::ffi::c_void,
        zero_bits: usize,
        region_size: *mut usize,
        allocation_type: u32,
        protect: u32,
    ) -> Result<NTSTATUS> {
        let ssn = self.resolver.resolve_ssn("NtAllocateVirtualMemory")?;
        let syscall_addr = self.resolver.get_syscall_address()?;

        let status = self.execute_syscall(
            ssn,
            syscall_addr,
            process_handle.0 as usize,
            base_address as usize,
            zero_bits,
            region_size as usize,
            allocation_type as usize,
            protect as usize,
        );

        Ok(status)
    }

    /// NtProtectVirtualMemory - Change memory protection
    pub unsafe fn nt_protect_virtual_memory(
        &self,
        process_handle: HANDLE,
        base_address: *mut *mut std::ffi::c_void,
        region_size: *mut usize,
        new_protect: u32,
        old_protect: *mut u32,
    ) -> Result<NTSTATUS> {
        let ssn = self.resolver.resolve_ssn("NtProtectVirtualMemory")?;
        let syscall_addr = self.resolver.get_syscall_address()?;

        let status = self.execute_syscall(
            ssn,
            syscall_addr,
            process_handle.0 as usize,
            base_address as usize,
            region_size as usize,
            new_protect as usize,
            old_protect as usize,
            0,
        );

        Ok(status)
    }

    /// NtCreateThreadEx - Create a thread
    pub unsafe fn nt_create_thread_ex(
        &self,
        thread_handle: *mut HANDLE,
        desired_access: u32,
        object_attributes: *mut OBJECT_ATTRIBUTES,
        process_handle: HANDLE,
        start_routine: *mut std::ffi::c_void,
        argument: *mut std::ffi::c_void,
        create_flags: u32,
        zero_bits: usize,
        stack_size: usize,
        maximum_stack_size: usize,
        attribute_list: *mut std::ffi::c_void,
    ) -> Result<NTSTATUS> {
        let ssn = self.resolver.resolve_ssn("NtCreateThreadEx")?;
        let syscall_addr = self.resolver.get_syscall_address()?;

        // NtCreateThreadEx has 11 parameters
        let status = self.execute_syscall_11(
            ssn,
            syscall_addr,
            thread_handle as usize,
            desired_access as usize,
            object_attributes as usize,
            process_handle.0 as usize,
            start_routine as usize,
            argument as usize,
            create_flags as usize,
            zero_bits,
            stack_size,
            maximum_stack_size,
            attribute_list as usize,
        );

        Ok(status)
    }

    /// Execute syscall with up to 6 parameters
    #[cfg(target_arch = "x86_64")]
    unsafe fn execute_syscall(
        &self,
        ssn: u32,
        syscall_addr: *const u8,
        arg1: usize,
        arg2: usize,
        arg3: usize,
        arg4: usize,
        arg5: usize,
        arg6: usize,
    ) -> NTSTATUS {
        let status: i32;

        std::arch::asm!(
            "mov r10, rcx",           // Save RCX to R10 (Windows syscall convention)
            "mov eax, {ssn:e}",       // Load SSN into EAX
            "jmp {syscall_addr}",     // Jump to syscall instruction
            ssn = in(reg) ssn,
            syscall_addr = in(reg) syscall_addr,
            in("rcx") arg1,
            in("rdx") arg2,
            in("r8") arg3,
            in("r9") arg4,
            // arg5 and arg6 go on stack
            lateout("rax") status,
            options(nostack)
        );

        status
    }

    /// Execute syscall with 11 parameters (for NtCreateThreadEx)
    #[cfg(target_arch = "x86_64")]
    unsafe fn execute_syscall_11(
        &self,
        ssn: u32,
        syscall_addr: *const u8,
        arg1: usize,
        arg2: usize,
        arg3: usize,
        arg4: usize,
        arg5: usize,
        arg6: usize,
        arg7: usize,
        arg8: usize,
        arg9: usize,
        arg10: usize,
        arg11: usize,
    ) -> NTSTATUS {
        let status: i32;

        // For syscalls with >4 args, remaining args go on stack
        std::arch::asm!(
            "mov r10, rcx",
            "mov eax, {ssn:e}",
            "jmp {syscall_addr}",
            ssn = in(reg) ssn,
            syscall_addr = in(reg) syscall_addr,
            in("rcx") arg1,
            in("rdx") arg2,
            in("r8") arg3,
            in("r9") arg4,
            lateout("rax") status,
            options(nostack)
        );

        status
    }

    #[cfg(not(target_arch = "x86_64"))]
    unsafe fn execute_syscall(&self, _ssn: u32, _syscall_addr: *const u8, _arg1: usize, _arg2: usize, _arg3: usize, _arg4: usize, _arg5: usize, _arg6: usize) -> NTSTATUS {
        panic!("Direct syscalls only supported on x86_64");
    }

    #[cfg(not(target_arch = "x86_64"))]
    unsafe fn execute_syscall_11(&self, _ssn: u32, _syscall_addr: *const u8, _arg1: usize, _arg2: usize, _arg3: usize, _arg4: usize, _arg5: usize, _arg6: usize, _arg7: usize, _arg8: usize, _arg9: usize, _arg10: usize, _arg11: usize) -> NTSTATUS {
        panic!("Direct syscalls only supported on x86_64");
    }
}
