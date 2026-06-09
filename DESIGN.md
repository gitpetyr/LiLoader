# LiLoader - Windows Shellcode 加载器设计方案

## 项目概述

LiLoader 是一个面向红队渗透测试的高级 Windows shellcode 加载器，使用 Rust 开发。

**使用场景**: 授权渗透测试、红队演练、安全研究和教育
**重点技术**: 
- 多样化加载技术（直接系统调用、进程镂空、模块踩踏）
- 强加密保护（AES-256-GCM、ChaCha20-Poly1305、XOR、RC4）
- 深度反检测（内存权限管理、API unhooking、AMSI/ETW 绕过）
- 合法性伪装（模块克隆、内存区域伪装）

## 架构设计

### 核心模块

1. **Loader 模块** - 加载器核心
   - 直接系统调用加载器 (NtAllocateVirtualMemory + NtCreateThreadEx)
   - 进程镂空加载器 (Process Hollowing)
   - 模块踩踏加载器 (Module Stomping)
   - APC 注入
   - 回调执行机制

2. **Crypto 模块** - 加密解密
   - AES-256-GCM (主推荐)
   - ChaCha20-Poly1305
   - XOR + 自定义算法
   - RC4 流加密
   - 多层加密组合

3. **Evasion 模块** - 反检测
   - 内存权限管理 (RWX→RX、Sleep加密)
   - API Unhooking (ntdll刷新)
   - AMSI Bypass
   - ETW Patching
   - 沙箱检测

4. **Syscall 模块** - 系统调用抽象
   - SSN 解析 (Hell's Gate/Halo's Gate)
   - 直接 syscall 执行
   - 间接 syscall

5. **Obfuscation 模块** - 混淆伪装
   - Sleep Obfuscation (Ekko/Zilean)
   - 调用栈欺骗
   - 模块克隆

### 项目结构

```
src/
├── main.rs              # CLI入口
├── lib.rs               # 库导出
├── loader/              # 加载器
├── crypto/              # 加密
├── evasion/             # 反检测
├── syscall/             # 系统调用
├── obfuscation/         # 混淆
├── pe/                  # PE处理
├── process/             # 进程操作
├── config/              # 配置
└── utils/               # 工具
```

## 实现计划

### Phase 1: 基础设施
- 项目结构
- Cargo配置
- 系统调用抽象层
- 错误处理

### Phase 2: 核心加载器
- 直接系统调用加载器
- 进程镂空加载器
- 基础内存管理

### Phase 3: 加密模块
- AES-256-GCM
- ChaCha20-Poly1305
- XOR/RC4
- 多层加密

### Phase 4: 反检测
- API Unhooking
- AMSI/ETW bypass
- 内存保护
- 沙箱检测

### Phase 5: 高级特性
- 模块踩踏
- Sleep obfuscation
- 调用栈欺骗

## 关键技术实现

### 直接系统调用
使用内联汇编直接执行 syscall 指令，绕过用户态 hook。

### 进程镂空
1. 创建挂起进程
2. 解除映射原进程
3. 写入shellcode
4. 恢复执行

### API Unhooking
从磁盘读取干净 ntdll，复制 .text 段到内存，恢复被 hook 的 API。

### Sleep Obfuscation
在睡眠期间加密内存，唤醒后解密，隐藏 shellcode 特征。

## 安全声明

⚠️ **本工具仅供以下合法用途**:
- 授权渗透测试
- 红队演练（已获授权）
- 安全研究和教育
- 防御性安全分析

未经授权使用本工具进行攻击属于违法行为。开发者不对滥用行为负责。

## 许可证

MIT License - Copyright 2026 Liveless Zhong
