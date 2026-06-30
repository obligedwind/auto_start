# Auto Start / 快捷启动项管理工具

## 中文介绍

Auto Start 是一个面向 Windows 的快捷启动项管理工具，使用 Tauri 2、React、TypeScript 和 Rust 构建。它用于集中查看、搜索、启用、禁用、新增和移除系统启动项，同时尽量保持操作边界清晰：只修改启动项记录，不删除真实应用程序文件。

### 核心特性

- 真实启动项扫描：读取 HKCU/HKLM 的 Run、RunOnce 注册表项，以及当前用户和公共 Startup 文件夹。
- StartupApproved 状态识别：展示 Windows 对启动项启用/禁用状态的记录。
- 风险提示：识别目标文件缺失、疑似系统名称伪装等常见风险信号。
- 安全编辑：支持当前用户启动项的新增、启用、禁用和移除；移除时只删除启动入口或包装文件，不删除目标 exe。
- 管理员模式：标准模式下只处理用户范围启动项；需要修改 HKLM 或公共 Startup 文件夹时，可按需以管理员权限重启。
- 受限管理员辅助边界：管理员能力仅限启动项管理，不暴露任意命令执行、任意注册表编辑或任意文件写入。
- 延迟启动管理：支持 Auto Start 托管启动项，保存目标路径、参数、工作目录、环境变量、启用状态、延迟秒数和执行顺序。
- 自动变更监听：监听注册表和 Startup 文件夹变化，外部变更会触发前端自动刷新。
- 备份与审计：写操作可先备份，审计日志、配置和备份统一存储在 `%APPDATA%\AutoStart` 下。
- 中文界面：默认界面语言为中文，适合日常 Windows 桌面管理场景。

### 部署与运行

#### 环境要求

- Windows 10/11
- Node.js 与 npm
- Rust、Cargo、rustup，使用 MSVC 工具链
- Microsoft Edge WebView2 Runtime
- Visual Studio Build Tools 或 Visual Studio C++ 构建工具

#### 开发运行

```powershell
npm install
npm run tauri:dev
```

#### 前端构建

```powershell
npm run build
```

#### Tauri 打包

```powershell
npm run tauri:build
```

打包产物会由 Tauri 输出到 `src-tauri\target\release\bundle` 相关目录，具体格式取决于本机 Tauri 配置和 Windows 打包环境。

#### 本地快速启动

开发机上可以直接运行调试版可执行文件：

```powershell
src-tauri\target\debug\auto-start.exe
```

如果需要管理所有用户范围的启动项，请从应用内切换到管理员模式，或以管理员权限启动程序。

### 验证命令

```powershell
npm run build
npm run lint
cd src-tauri
cargo check
cargo test -- --nocapture
```

## English Introduction

Auto Start is a Windows desktop startup item manager built with Tauri 2, React, TypeScript, and Rust. It provides a focused place to inspect, search, enable, disable, add, and remove startup entries while keeping system writes conservative: it edits startup records only and never deletes the real application executable.

### Key Features

- Real startup scanning: reads HKCU/HKLM Run and RunOnce registry keys, plus current-user and public Startup folders.
- StartupApproved awareness: displays Windows enable/disable metadata when available.
- Risk hints: flags missing targets and common suspicious patterns such as system-name impersonation.
- Conservative editing: supports adding, enabling, disabling, and removing current-user startup entries without deleting target programs.
- Administrator mode: standard mode handles user-scope entries; machine-scope HKLM and public Startup folder operations require elevation.
- Restricted admin helper boundary: elevated operations are limited to startup management and do not expose arbitrary command execution, registry editing, or file writes.
- Delayed managed launches: Auto Start can manage delayed startup items with target path, arguments, working directory, environment variables, enabled state, delay seconds, and execution order.
- Live change watching: registry and Startup folder watchers notify the frontend so external changes can be refreshed automatically.
- Backup and audit trail: write operations can create backups first; logs, configs, and backups live under `%APPDATA%\AutoStart`.
- Chinese-first UI: the default interface is Chinese, designed for everyday Windows desktop startup management.

### Deployment And Usage

#### Requirements

- Windows 10/11
- Node.js and npm
- Rust, Cargo, and rustup with the MSVC toolchain
- Microsoft Edge WebView2 Runtime
- Visual Studio Build Tools or Visual Studio C++ build tools

#### Run In Development

```powershell
npm install
npm run tauri:dev
```

#### Build Frontend

```powershell
npm run build
```

#### Package Desktop App

```powershell
npm run tauri:build
```

Tauri writes bundled artifacts under `src-tauri\target\release\bundle`, with the exact installer/package format depending on the local Tauri and Windows build environment.

#### Local Debug Launch

On a development machine, you can start the debug executable directly:

```powershell
src-tauri\target\debug\auto-start.exe
```

To manage all-users startup entries, switch to administrator mode inside the app or launch the app with administrator privileges.

### Verification

```powershell
npm run build
npm run lint
cd src-tauri
cargo check
cargo test -- --nocapture
```
