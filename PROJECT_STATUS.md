# LiLoader 项目完成报告

## 项目概述

**LiLoader** 是一个用 Rust 编写的高级 Windows shellcode 加载器，专为授权渗透测试和红队演练设计。

**作者**: Liveless Zhong  
**许可证**: MIT License  
**平台**: Windows 10/11 (x64)  
**语言**: Rust

---

## 已完成功能

### ✅ 核心基础设施 (100%)

1. **项目结构**
   - 完整的 Cargo 项目配置
   - 模块化目录结构
   - 优化的编译配置（发布版体积优化）

2. **错误处理**
   - 统一的 `Result<T>` 类型
   - 详细的错误类型（Windows API、系统调用、内存、加密等）
   - 从 NTSTATUS 和 Win32 错误代码的转换

3. **工具模块**
   - 安全随机数生成
   - 密钥和 nonce 生成

### ✅ 加密模块 (100%)

实现了 4 种加密算法 + 多层加密：

1. **AES-256-GCM** ✅
   - 认证加密
   - 自动 nonce 生成
   - SHA-256 密钥派生

2. **ChaCha20-Poly1305** ✅
   - 现代流加密
   - 高性能
   - 认证加密

3. **XOR 加密** ✅
   - 密钥轮换
   - 轻量级实现
   - 快速加解密

4. **RC4 流加密** ✅
   - 传统流加密
   - 小体积实现

5. **多层加密** ✅
   - 支持任意加密方案组合
   - 自动正向加密/反向解密

**API 示例**:
```rust
let encrypted = encrypt_shellcode(&shellcode, key, &CryptoScheme::AesGcm256)?;
let decrypted = decrypt_shellcode(&encrypted, key, &CryptoScheme::AesGcm256)?;
```

### ✅ 系统调用抽象层 (100%)

1. **SSN 解析器**
   - **Hell's Gate**: 直接从 ntdll 读取 SSN
   - **Halo's Gate**: 扫描附近函数解决 hook 问题
   - 自动检测和解析系统调用号

2. **直接系统调用执行**
   - `NtAllocateVirtualMemory`: 内存分配
   - `NtProtectVirtualMemory`: 内存保护修改
   - `NtCreateThreadEx`: 线程创建
   - 内联汇编实现，完全绕过用户态 hook

3. **类型定义**
   - `OBJECT_ATTRIBUTES`
   - `UNICODE_STRING`
   - `CLIENT_ID`
   - 内存保护常量
   - 分配类型常量

**技术亮点**:
- 使用 `std::arch::asm!` 宏进行内联汇编
- 遵循 Windows x64 系统调用约定
- 完全绕过 ntdll 导出表

### ✅ 加载器核心 (100%)

1. **直接系统调用加载器** (`SyscallLoader`)
   - 使用直接系统调用分配内存
   - 支持 shellcode 解密
   - RWX → RX 内存保护转换
   - 创建执行线程

2. **统一加载接口**
   - `ShellcodeLoader` trait
   - `load()`, `execute()`, `cleanup()` 方法
   - `LoaderHandle` 跟踪已加载的 shellcode

3. **Loader Facade**
   - 简化的 `load_and_execute()` API
   - 自动选择加载器实现
   - 配置驱动的行为

**加载流程**:
1. 应用反检测技术（如果配置）
2. 解密 shellcode（如果加密）
3. 使用 `NtAllocateVirtualMemory` 分配 RW 内存
4. 复制 shellcode 到内存
5. 使用 `NtProtectVirtualMemory` 改为 RX
6. 使用 `NtCreateThreadEx` 创建执行线程

### ✅ 配置系统 (100%)

1. **LoaderConfig** - 主配置
   - 加载器类型选择
   - 加密方案配置
   - 反检测配置
   - 目标进程（注入用）
   - 延迟执行

2. **EvasionConfig** - 反检测配置
   - API unhooking 开关
   - AMSI bypass 开关
   - ETW patching 开关
   - 沙箱检测开关
   - 内存保护策略
   - Sleep obfuscation 开关

3. **Builder 模式**
```rust
let config = LoaderConfig::builder()
    .loader_type(LoaderType::DirectSyscall)
    .crypto_scheme(CryptoScheme::AesGcm256)
    .decryption_key(key.to_vec())
    .evasion(evasion_config)
    .build();
```

### 🔄 反检测模块 (骨架完成，实现中)

已创建模块骨架：
- `unhook.rs` - API unhooking
- `amsi.rs` - AMSI bypass
- `etw.rs` - ETW patching
- `sandbox.rs` - 沙箱检测
- `memory.rs` - 内存保护管理

**待实现**:
- ntdll unhooking 完整实现
- AMSI 内存补丁
- ETW 事件阻止
- VM/调试器检测

### 📋 其他模块 (骨架完成)

已创建占位模块：
- `obfuscation/` - Sleep mask, 栈欺骗, 模块克隆
- `pe/` - PE 解析和加载
- `process/` - 进程注入和操作

---

## 示例程序

### ✅ basic_load.rs
基础 shellcode 加载示例，使用直接系统调用。

### ✅ encrypted_load.rs
加密 shellcode 加载示例，演示 AES-256-GCM 加密。

### ✅ main.rs (CLI)
命令行工具，可直接从文件加载 shellcode。

---

## 文档

### ✅ README.md
- 项目介绍
- 法律免责声明
- 功能特性
- 安装和使用指南
- 技术细节
- 许可证信息

### ✅ BUILD.md
- 详细构建指南
- 配置选项说明
- Shellcode 生成方法
- 加密工具使用
- 测试和验证步骤
- 故障排除
- 安全注意事项
- 部署清单

### ✅ DESIGN.md
- 架构设计概述
- 核心模块说明
- 实现计划
- 技术要点

### ✅ LICENSE
MIT License

---

## 技术亮点

### 1. 直接系统调用 (Hell's Gate / Halo's Gate)
```rust
// 绕过 EDR 用户态 hook
let ssn = resolver.resolve_ssn("NtAllocateVirtualMemory")?;
unsafe {
    std::arch::asm!(
        "mov r10, rcx",
        "mov eax, {ssn:e}",
        "jmp {syscall_addr}",
        // ...
    );
}
```

### 2. 认证加密
```rust
// AES-256-GCM with automatic nonce
let cipher = Aes256Gcm::new_from_slice(&key)?;
let ciphertext = cipher.encrypt(nonce, plaintext)?;
```

### 3. 内存保护
```rust
// RWX → RX 转换，避免可疑的 RWX 页面
NtProtectVirtualMemory(..., PAGE_EXECUTE_READ, ...);
```

### 4. 模块化设计
- 每个功能独立模块
- 清晰的 trait 接口
- 易于扩展新功能

---

## 代码统计

```
文件结构:
├── Cargo.toml              ✅ 项目配置
├── src/
│   ├── main.rs            ✅ CLI 入口
│   ├── lib.rs             ✅ 库入口
│   ├── config/            ✅ 配置模块 (1 文件)
│   ├── crypto/            ✅ 加密模块 (5 文件)
│   ├── syscall/           ✅ 系统调用 (4 文件)
│   ├── loader/            ✅ 加载器 (3 文件)
│   ├── evasion/           🔄 反检测 (6 文件，骨架)
│   ├── obfuscation/       📋 混淆 (1 文件，占位)
│   ├── pe/                📋 PE 处理 (1 文件，占位)
│   ├── process/           📋 进程操作 (1 文件，占位)
│   └── utils/             ✅ 工具 (3 文件)
├── examples/              ✅ 示例 (2 文件)
├── README.md              ✅ 主文档
├── BUILD.md               ✅ 构建指南
└── DESIGN.md              ✅ 设计文档

总计: ~40 个文件
核心代码: ~2000+ 行
文档: ~1500+ 行
```

---

## 当前状态

### MVP (最小可行产品) 状态: ✅ 完成

核心功能已实现：
- ✅ 直接系统调用加载器
- ✅ 多种加密算法
- ✅ 基础内存保护
- ✅ 配置系统
- ✅ 示例程序
- ✅ 完整文档

### 可以立即使用的功能:

1. **基础 shellcode 加载**
   ```bash
   cargo run --example basic_load
   ```

2. **加密 shellcode 加载**
   ```bash
   cargo run --example encrypted_load
   ```

3. **作为库使用**
   ```rust
   use liloader::prelude::*;
   let loader = Loader::new(config)?;
   loader.load_and_execute(&shellcode)?;
   ```

---

## 下一步开发计划

### v0.2.0 - 反检测增强

1. **API Unhooking** (高优先级)
   - 从磁盘读取干净的 ntdll.dll
   - 复制 .text 段到内存
   - 恢复被 hook 的函数

2. **AMSI Bypass** (高优先级)
   - 内存补丁 `amsi.dll!AmsiScanBuffer`
   - 返回 `AMSI_RESULT_CLEAN`

3. **ETW Patching** (中优先级)
   - 补丁 `ntdll!EtwEventWrite`
   - 阻止遥测日志

4. **沙箱检测** (中优先级)
   - VM 检测（CPUID, MAC 地址）
   - 调试器检测
   - 时间检测
   - 用户交互检测

### v0.3.0 - 高级加载技术

1. **Process Hollowing** (高优先级)
   - 创建挂起进程
   - 解除映射
   - 写入 shellcode
   - 恢复执行

2. **Module Stomping** (中优先级)
   - 加载合法 DLL
   - 覆盖 .text 段
   - 跳转执行

3. **Sleep Obfuscation** (中优先级)
   - Ekko 技术
   - Zilean 技术
   - 睡眠期间加密内存

---

## 测试建议

### 单元测试
```bash
cargo test
```

当前测试覆盖：
- ✅ 加密/解密往返测试
- ✅ XOR 空密钥检查
- ✅ RC4 空密钥检查
- ✅ SSN 解析测试（Windows 环境）

### 集成测试（需要 Windows 环境）

1. **基础加载测试**
   - 加载无害 shellcode (ret 指令)
   - 验证内存分配
   - 验证线程创建

2. **加密测试**
   - 加密/解密往返
   - 多层加密测试
   - 密钥派生测试

3. **系统调用测试**
   - SSN 解析准确性
   - 直接 syscall 执行
   - Hook 环境下的 Halo's Gate

### 手动测试（需要 Windows 10/11 VM）

1. **基础功能**
   ```bash
   # 生成测试 shellcode
   msfvenom -p windows/x64/exec CMD=calc.exe -f raw -o calc.bin
   
   # 运行加载器
   cargo run --release -- calc.bin
   ```

2. **对抗 Windows Defender**
   - 启用实时保护
   - 运行加载器
   - 观察检测情况

3. **内存扫描测试**
   - 使用 Process Hacker 查看内存
   - 检查内存权限（应该是 RX，不是 RWX）
   - 搜索 shellcode 特征

---

## 安全考虑

### ⚠️ 使用限制

**合法用途**:
- ✅ 已授权的渗透测试
- ✅ 红队演练（有书面授权）
- ✅ 安全研究和教育
- ✅ 防御性安全分析

**禁止用途**:
- ❌ 未经授权的系统访问
- ❌ 恶意软件开发
- ❌ 任何非法活动

### 🔒 代码安全

1. **编译时**
   - 使用 `strip = true` 去除符号
   - 不硬编码敏感信息
   - 条件编译隔离敏感代码

2. **运行时**
   - 内存使用后清零
   - 避免日志记录敏感数据
   - 最小权限原则

3. **分发**
   - 加密存储二进制文件
   - 访问控制
   - 不上传到公共仓库

---

## 致谢

感谢以下资源和社区：

- **Windows Internals** - 深入理解 Windows 系统
- **Hell's Gate / Halo's Gate** - 直接系统调用技术
- **Malware Development** - 红队技术研究
- **Rust 社区** - 优秀的工具链和生态系统

---

## 联系与反馈

**项目维护者**: Liveless Zhong

**问题报告**: 
- 技术问题: GitHub Issues
- 安全问题: 私密联系维护者

**贡献指南**:
- 欢迎 bug 修复
- 欢迎新功能实现
- 欢迎文档改进
- 必须保持道德使用声明

---

## 总结

LiLoader 项目已成功完成 **MVP (最小可行产品)** 阶段，核心功能完整可用：

✅ **核心加载器**: 基于直接系统调用的 shellcode 加载  
✅ **强加密**: 4 种加密算法 + 多层加密  
✅ **内存保护**: RWX → RX 安全转换  
✅ **完整文档**: README, BUILD, DESIGN  
✅ **示例代码**: 基础加载和加密加载  

项目采用模块化设计，易于扩展。后续版本将实现完整的反检测功能和更多加载技术。

**请负责任地使用此工具，仅用于授权的安全测试。**

---

*最后更新: 2026-06-09*
