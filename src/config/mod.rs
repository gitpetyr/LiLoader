//! Configuration for LiLoader

use crate::crypto::CryptoScheme;
use crate::loader::LoaderType;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Main loader configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoaderConfig {
    /// Type of loader to use
    pub loader_type: LoaderType,

    /// Cryptography scheme
    pub crypto_scheme: Option<CryptoScheme>,

    /// Evasion configuration
    pub evasion: EvasionConfig,

    /// Target process for injection (if applicable)
    pub target_process: Option<String>,

    /// Delay before execution
    pub delay_execution: Option<Duration>,

    /// Decryption key (if needed)
    pub decryption_key: Option<Vec<u8>>,
}

/// Evasion techniques configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvasionConfig {
    /// Enable API unhooking
    pub enable_unhooking: bool,

    /// Enable AMSI bypass
    pub enable_amsi_bypass: bool,

    /// Enable ETW patching
    pub enable_etw_patch: bool,

    /// Enable sandbox detection
    pub enable_sandbox_check: bool,

    /// Memory protection strategy
    pub memory_protection: MemoryProtection,

    /// Enable sleep obfuscation
    pub enable_sleep_obfuscation: bool,
}

/// Memory protection strategies
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum MemoryProtection {
    /// No special protection
    None,

    /// RWX → RX after writing
    RxOnly,

    /// Encrypt memory during sleep
    SleepEncryption,
}

impl Default for LoaderConfig {
    fn default() -> Self {
        Self {
            loader_type: LoaderType::DirectSyscall,
            crypto_scheme: None,
            evasion: EvasionConfig::default(),
            target_process: None,
            delay_execution: None,
            decryption_key: None,
        }
    }
}

impl Default for EvasionConfig {
    fn default() -> Self {
        Self {
            enable_unhooking: false,
            enable_amsi_bypass: false,
            enable_etw_patch: false,
            enable_sandbox_check: false,
            memory_protection: MemoryProtection::RxOnly,
            enable_sleep_obfuscation: false,
        }
    }
}

impl LoaderConfig {
    /// Create a new builder
    pub fn builder() -> LoaderConfigBuilder {
        LoaderConfigBuilder::default()
    }
}

/// Builder for LoaderConfig
#[derive(Default)]
pub struct LoaderConfigBuilder {
    loader_type: Option<LoaderType>,
    crypto_scheme: Option<CryptoScheme>,
    evasion: Option<EvasionConfig>,
    target_process: Option<String>,
    delay_execution: Option<Duration>,
    decryption_key: Option<Vec<u8>>,
}

impl LoaderConfigBuilder {
    /// Set loader type
    pub fn loader_type(mut self, loader_type: LoaderType) -> Self {
        self.loader_type = Some(loader_type);
        self
    }

    /// Set crypto scheme
    pub fn crypto_scheme(mut self, scheme: CryptoScheme) -> Self {
        self.crypto_scheme = Some(scheme);
        self
    }

    /// Set evasion config
    pub fn evasion(mut self, evasion: EvasionConfig) -> Self {
        self.evasion = Some(evasion);
        self
    }

    /// Set target process
    pub fn target_process(mut self, process: String) -> Self {
        self.target_process = Some(process);
        self
    }

    /// Set execution delay
    pub fn delay_execution(mut self, delay: Duration) -> Self {
        self.delay_execution = Some(delay);
        self
    }

    /// Set decryption key
    pub fn decryption_key(mut self, key: Vec<u8>) -> Self {
        self.decryption_key = Some(key);
        self
    }

    /// Build the configuration
    pub fn build(self) -> LoaderConfig {
        LoaderConfig {
            loader_type: self.loader_type.unwrap_or(LoaderType::DirectSyscall),
            crypto_scheme: self.crypto_scheme,
            evasion: self.evasion.unwrap_or_default(),
            target_process: self.target_process,
            delay_execution: self.delay_execution,
            decryption_key: self.decryption_key,
        }
    }
}
