# LiLoader

**Advanced Windows Shellcode Loader for Authorized Security Testing**

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-blue.svg)](https://www.rust-lang.org)
[![Platform](https://img.shields.io/badge/platform-Windows-blue.svg)](https://www.microsoft.com/windows)

## ⚠️ LEGAL DISCLAIMER

**THIS TOOL IS FOR AUTHORIZED SECURITY TESTING ONLY**

LiLoader is designed exclusively for:
- **Authorized penetration testing** with explicit written permission
- **Red team exercises** within authorized engagements
- **Security research and education** in controlled environments
- **Defensive security analysis** and threat modeling

**Unauthorized use of this tool for malicious purposes is illegal and unethical.**

By using this tool, you agree to:
1. Only use it on systems you own or have explicit authorization to test
2. Comply with all applicable laws and regulations
3. Take full responsibility for your actions

The authors and contributors assume **NO LIABILITY** for misuse, damage, or legal consequences arising from the use of this tool.

---

## 🚀 Features

### Multiple Loading Techniques
- **Direct System Calls**: Bypass usermode hooks using direct syscall execution
- **Process Hollowing**: Inject into suspended processes (WIP)
- **Module Stomping**: Overwrite legitimate DLL sections (WIP)
- **APC Injection**: Queue execution via APC (planned)
- **Callback Execution**: Use Windows callbacks for execution (planned)

### Strong Encryption
- **AES-256-GCM**: Industry-standard authenticated encryption ✅
- **ChaCha20-Poly1305**: Modern stream cipher ✅
- **XOR**: Custom multi-key rotation ✅
- **RC4**: Lightweight stream cipher ✅
- **Multi-Layer**: Combine multiple encryption schemes ✅

### Advanced Evasion
- **API Unhooking**: Restore clean ntdll from disk (WIP)
- **AMSI Bypass**: Disable Antimalware Scan Interface (WIP)
- **ETW Patching**: Block Event Tracing for Windows (WIP)
- **Memory Protection**: RWX → RX transitions ✅
- **Sandbox Detection**: VM and debugger detection (WIP)

---

## 📋 Requirements

- **Operating System**: Windows 10/11 (x64)
- **Rust**: 1.70 or later
- **Target**: x86_64 architecture only

---

## 🔧 Installation

### Clone the repository
```bash
git clone https://github.com/yourusername/LiLoader.git
cd LiLoader
```

### Build the project
```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release
```

### Run tests
```bash
cargo test
```

---

## 📖 Usage

### Basic Example

```rust
use liloader::prelude::*;

fn main() -> Result<()> {
    // Load shellcode from file
    let shellcode = std::fs::read("shellcode.bin")?;

    // Configure loader
    let config = LoaderConfig::builder()
        .loader_type(LoaderType::DirectSyscall)
        .build();

    // Create and execute
    let loader = Loader::new(config)?;
    loader.load_and_execute(&shellcode)?;

    Ok(())
}
```

### Encrypted Shellcode

```rust
use liloader::prelude::*;
use liloader::crypto::{encrypt_shellcode, CryptoScheme};

fn main() -> Result<()> {
    let shellcode = std::fs::read("shellcode.bin")?;
    let key = b"my_secret_key_32_bytes_long!!!!!";

    // Encrypt offline
    let encrypted = encrypt_shellcode(&shellcode, key, &CryptoScheme::AesGcm256)?;

    // Load encrypted shellcode
    let config = LoaderConfig::builder()
        .loader_type(LoaderType::DirectSyscall)
        .crypto_scheme(CryptoScheme::AesGcm256)
        .decryption_key(key.to_vec())
        .build();

    let loader = Loader::new(config)?;
    loader.load_and_execute(&encrypted)?;

    Ok(())
}
```

---

## 🏗️ Architecture

```
LiLoader/
├── src/
│   ├── loader/          # Core loading mechanisms
│   ├── crypto/          # Encryption/decryption
│   ├── evasion/         # Anti-detection techniques
│   ├── syscall/         # Direct system call layer
│   ├── obfuscation/     # Code obfuscation
│   └── utils/           # Common utilities
├── examples/            # Usage examples
└── tests/               # Unit tests
```

---

## 🔬 Technical Details

### Direct System Calls

LiLoader uses **Hell's Gate** and **Halo's Gate** techniques to resolve system call numbers (SSNs) and execute syscalls directly, bypassing usermode hooks installed by EDR solutions.

```rust
// Internally uses inline assembly for direct syscall
NtAllocateVirtualMemory(...)
NtProtectVirtualMemory(...)
NtCreateThreadEx(...)
```

### Encryption

All encryption schemes support:
- Random nonce/IV generation
- Key derivation using SHA-256
- Authenticated encryption (where applicable)

### Memory Protection

LiLoader enforces secure memory practices:
1. Allocate with RW permissions
2. Write shellcode
3. Change to RX (no RWX pages)
4. Execute

---

## 🧪 Examples

Run the examples:

```bash
# Basic loading
cargo run --example basic_load

# Encrypted shellcode
cargo run --example encrypted_load
```

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

## ✍️ Author

**Liveless Zhong**

---

**Remember: With great power comes great responsibility. Use this tool ethically and legally.**
