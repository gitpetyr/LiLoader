//! Loader context for tracking loaded shellcode

use crate::loader::LoaderType;

/// Context information for loaded shellcode
pub struct LoaderContext {
    pub base_address: *mut std::ffi::c_void,
    pub size: usize,
    pub loader_type: LoaderType,
    pub original_protection: u32,
}

impl LoaderContext {
    /// Create a new loader context
    pub fn new(
        base_address: *mut std::ffi::c_void,
        size: usize,
        loader_type: LoaderType,
    ) -> Self {
        Self {
            base_address,
            size,
            loader_type,
            original_protection: 0,
        }
    }

    /// Check if the context is valid
    pub fn is_valid(&self) -> bool {
        !self.base_address.is_null() && self.size > 0
    }
}
