//! Error handling for LiLoader

use thiserror::Error;

/// Result type alias for LiLoader operations
pub type Result<T> = std::result::Result<T, Error>;

/// Error types for LiLoader
#[derive(Error, Debug)]
pub enum Error {
    /// Windows API error
    #[error("Windows API error: {0}")]
    WindowsApi(String),

    /// System call error
    #[error("System call failed: {0}")]
    Syscall(String),

    /// Memory operation error
    #[error("Memory operation failed: {0}")]
    Memory(String),

    /// Cryptography error
    #[error("Cryptography error: {0}")]
    Crypto(String),

    /// Process operation error
    #[error("Process operation failed: {0}")]
    Process(String),

    /// PE parsing error
    #[error("PE parsing error: {0}")]
    PeParsing(String),

    /// Configuration error
    #[error("Configuration error: {0}")]
    Config(String),

    /// Not supported on this platform
    #[error("Not supported on this platform")]
    NotSupported,

    /// Generic error
    #[error("{0}")]
    Generic(String),

    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

impl Error {
    /// Create a Windows API error from GetLastError
    pub fn from_win32() -> Self {
        unsafe {
            let error_code = windows::Win32::Foundation::GetLastError();
            Error::WindowsApi(format!("Error code: {:?}", error_code))
        }
    }

    /// Create a syscall error with NTSTATUS
    pub fn from_ntstatus(status: i32) -> Self {
        Error::Syscall(format!("NTSTATUS: 0x{:08X}", status))
    }
}
