# Auto Start

Auto Start is a Windows desktop startup item manager built with Tauri, React,
TypeScript, and Rust.

## 2026-07-11 Windows services, scheduled tasks, UI, and packaging

### 中文

- 新增 Windows 服务扫描和受限管理，区分系统服务、资源引用服务和第三方软件服务。
- 新增 Microsoft/第三方计划任务扫描；仅在用户开启该功能时请求管理员模式。
- 将服务和计划任务拆分为独立设置，并修复设置并发覆盖问题。
- 新增目标文件定位、异常提示详情、来源筛选、固定侧栏、独立内容滚动和主题切换。
- 生成 Windows x64 NSIS 安装包 `release/Auto_start_v0.1.exe`。

### English

- Added Windows service discovery and restricted management with system, resource-reference, and third-party classifications.
- Added Microsoft/third-party scheduled-task discovery; administrator mode is requested only when task discovery is enabled.
- Split service and task visibility into independent settings and fixed concurrent settings overwrites.
- Added target reveal, detailed review hints, source filters, a fixed sidebar, independent content scrolling, and functional themes.
- Produced the Windows x64 NSIS installer at `release/Auto_start_v0.1.exe`.

## Phase 0 Status

- Tauri + React + TypeScript project structure is initialized.
- Basic lint, format, build, and Tauri scripts are configured.
- The first UI shell is available: left navigation, dashboard, startup item
  table, and settings page.
- Rust backend modules are scaffolded for the later scanner, registry,
  StartupApproved, folder, settings, backup, audit log, elevation, watcher, and
  risk phases.

## Commands

```powershell
npm install
npm run dev
npm run build
npm run lint
npm run tauri -- info
npm run tauri:dev
```

`npm run tauri:dev` requires Rust, Cargo, rustup, WebView2, and MSVC.

For quick local launching, the project root contains:

```text
E:\project\auto_start\Auto Start.lnk
```

The shortcut points to `src-tauri\target\debug\auto-start.exe` and uses
`E:\project\auto_start` as its working directory.

## Phase 1 Status

- Rust/rustup is installed on this machine.
- `npm run tauri:dev` starts the native Tauri development app.
- The dashboard reads real Windows startup entries from:
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\RunOnce`
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\Run`
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\RunOnce`
  - Current-user Startup folder
  - Public Startup folder
- The dashboard also exposes Clash for Windows auto-launch configuration from
  its Electron app config as a read-only application-config item:
  - `%APPDATA%\clash_win\Local Storage\leveldb`
  - `autoLaunch=true/false`
- StartupApproved status is read for Run and Startup folder entries when
  Windows provides it.
- Basic command parsing, missing-target risk flags, system-name impersonation
  flags, search, refresh, source filtering, and app-config source labeling are
  in place.

## Phase 2 Status

- Current-user startup writes are available for:
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\RunOnce`
  - Current-user Startup folder
- Enable/disable uses `StartupApproved` for HKCU Run/RunOnce and current-user
  Startup folder entries.
- Add/remove operations use conservative startup-record semantics:
  - registry operations write or delete only the startup value;
  - Startup folder operations create or remove only the startup wrapper file;
  - target `.exe` files are never deleted.
- Add operations are restricted to existing absolute `.exe` targets.
- Restricted template mode supports arguments, working directory, and
  environment variables through an Auto Start generated wrapper rather than
  arbitrary user script text.
- Write operations append JSONL audit records to
  `%APPDATA%\AutoStart\logs\audit.jsonl`.
- The dashboard now wires row enable/disable and remove actions to the Rust
  backend, with a confirmation prompt for removal.

## Phase 3 Status

- The backend now detects whether the app process is running with administrator
  privileges.
- The dashboard header shows the current permission mode:
  - Standard mode
  - Administrator mode
- Standard mode can request an on-demand administrator restart through the mode
  control.
- HKLM and public Startup folder operations are available only when the app is
  elevated.
- Machine-scope startup writes are limited to explicit allowlists:
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\Run`
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\RunOnce`
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run`
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder`
  - `%ProgramData%\Microsoft\Windows\Start Menu\Programs\Startup`
- The administrator helper boundary supports only startup-management actions:
  - add registry startup value
  - remove registry startup value
  - update StartupApproved enabled state
  - add public Startup folder wrapper
  - remove public Startup folder wrapper
- It does not expose arbitrary command execution, arbitrary registry editing, or
  arbitrary file-system writes.
- The add-item dialog supports choosing current-user or all-users scope.
- HKLM and public Startup folder rows become editable after administrator
  restart; otherwise they remain read-only with an administrator-required reason.
- The debug executable is configured with the Windows subsystem, so launching
  `auto-start.exe` or `Auto Start.lnk` does not show a separate CLI window.

## Phase 4 Status

- The backend starts a native Windows startup watcher when the Tauri app starts.
- Registry watchers cover:
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\RunOnce`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder`
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\Run`
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\RunOnce`
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run`
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder`
- Startup folder watchers cover:
  - `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup`
  - `%ProgramData%\Microsoft\Windows\Start Menu\Programs\Startup`
- Registry and folder watcher notifications emit `startup://changed` to the
  frontend.
- The dashboard subscribes once to `startup://changed`, debounces bursts, and
  reuses the existing full scan refresh path so external edits merge into the
  current UI state.
- Manual refresh still performs a full rescan through the existing startup
  store refresh flow.

## Phase 5 Status

- Added Auto Start managed launch configuration stored at
  `%APPDATA%\AutoStart\config\managed_launches.json`.
- Adding a startup item with a delay now creates a managed Auto Start item
  instead of taking over every native Windows startup entry.
- Managed items preserve target path, arguments, working directory,
  environment variables, enabled state, delay seconds, and order index.
- The scanner now shows managed items as `managed` source rows with delay and
  order metadata.
- Enable, disable, and remove actions work for managed items.
- A lightweight launcher registration is written to HKCU Run as
  `Auto Start Managed Launcher` when managed items exist.
- The app supports `--run-managed-launches`; in that mode it runs enabled
  managed items in delay/order order, logs successes and failures, and exits.

## Phase 6 Status

- Settings are now persisted to `%APPDATA%\AutoStart\config\settings.json`.
- The settings page loads and saves settings through backend commands.
- `backupBeforeOperations` is honored before add, enable, disable, and remove
  operations.
- JSON backup export writes snapshots to `%APPDATA%\AutoStart\backups`.
- JSON backup restore restores persisted settings and managed launch configs.
- Managed invalid-item cleanup removes Auto Start managed configs whose target
  executable no longer exists.
- Audit logs, backups, and config paths share the `%APPDATA%\AutoStart`
  directory model.
- The frontend default interface has been restored to Chinese. Chinese UI text
  is encoded in source through Unicode escape strings so debug shells or
  codepage settings do not corrupt the displayed language.

## Development Log

### 2026-06-30 Enable Disable Hive Fix

- Fixed enable/disable for current-user HKCU startup items after testing showed they were incorrectly treated as HKLM operations.
- The bug happened because HKCU and HKLM Run paths share the same relative registry path, while the editable target only preserved the path and not the hive.
- Registry startup item IDs now preserve the parsed hive (HKCU or HKLM) through edit operations.
- Current-user Run/RunOnce items now write HKCU StartupApproved in standard mode, while HKLM items still require administrator mode.
- Added a regression test to ensure identical HKCU/HKLM relative paths keep distinct hives.


### 2026-06-30 Phase 5 Delayed Managed Launch

- Added the managed launch config module and persisted managed launch JSON.
- Added delayed startup item creation through the existing add-item flow.
- Added managed item scanning, enable/disable, removal, invalid cleanup, and
  launcher execution mode.
- Registered a lightweight HKCU Run launcher only for Auto Start managed delay
  items.

### 2026-06-30 Phase 6 Cleanup Backup I18n

- Added persisted settings, update settings, backup export, backup restore, and
  invalid-item cleanup commands.
- Connected the settings UI to backend persistence and backup/cleanup actions.
- Honored backup-before-operations for startup write actions.
- Reworked visible UI copy back to Chinese and avoided raw non-ASCII TSX text
  in source to prevent debug/codepage corruption.

### 2026-06-30 Phase 4 External Change Watcher

- Implemented the `watcher` backend with Windows native registry and startup
  folder notifications.
- Added Tauri app startup wiring for the watcher and frontend event emission.
- Added frontend `startup://changed` subscription with debounced automatic
  refresh.
- Kept manual refresh as a full scan and reused the existing scanner/store
  pipeline for external-change refreshes.

### 2026-06-30 Phase 3 Administrator Mode

- Added real Windows administrator detection for the backend and UI mode pill.
- Added on-demand administrator restart from the UI.
- Added a restricted administrator helper boundary for HKLM and public Startup
  folder writes.
- Enabled HKLM Run/RunOnce and public Startup folder enable, disable, add, and
  remove operations only when the app is elevated.
- Kept administrator operations on an allowlist: HKLM startup registry paths,
  StartupApproved startup paths, and the public Startup folder only.
- Added all-users scope to the add-item dialog.
- Created `E:\project\auto_start\Auto Start.lnk` for quick local launching.
- Changed the debug Tauri executable to use the Windows subsystem so shortcut
  launches do not show a separate CLI window.

### 2026-06-30 Phase 0

- Read the PRD and initialized `E:\project\auto_start`.
- Created a Tauri + React + TypeScript + Rust project skeleton.
- Added base scripts for development, build, lint, format, and Tauri commands.
- Added the first Clash-style UI shell with left navigation, dashboard,
  startup table, settings page, compact controls, and source filtering.
- Added Rust module placeholders for scanner, registry, StartupApproved,
  startup folder, command parsing, risk checks, settings, backup, audit log,
  elevation, and watcher.

### 2026-06-30 Toolchain And Tauri

- Installed Rust/rustup with the stable MSVC toolchain.
- Confirmed Tauri environment readiness:
  - WebView2 available.
  - MSVC available.
  - `rustc`, `cargo`, and `rustup` available.
- Fixed the missing Windows resource icon by adding `src-tauri/icons/icon.ico`.
- Ran `npm run tauri:dev`; the native development app starts and runs
  `target\debug\auto-start.exe`.

### 2026-06-30 Phase 1 Read-Only Scan

- Replaced sample startup data with real read-only scanning.
- Implemented scanning for HKCU/HKLM Run and RunOnce registry keys.
- Implemented scanning for current-user and public Startup folders.
- Implemented StartupApproved read support for Run and Startup folder entries.
- Added basic startup command parsing, target-path extraction, argument parsing,
  working-directory inference, and risk flags.
- Connected the frontend store to Tauri commands:
  - `get_startup_items`
  - `refresh_startup_items`
- Added loading/error states for scan results.

### 2026-06-30 Clash For Windows App Config

- Investigated why Clash for Windows did not appear in Run/RunOnce or Startup
  folder scans.
- Confirmed the visible shortcut is a normal Start Menu shortcut, not a Startup
  folder item:
  - `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Clash for Windows.lnk`
- Found that Clash for Windows stores `autoLaunch` in Electron/Chromium
  LocalStorage LevelDB under `%APPDATA%\clash_win`.
- Added an `app_config_readonly` startup source to expose this configuration in
  the dashboard as a read-only item.
- Fixed the first-pass CFW parser after discovering LevelDB retains historical
  `autoLaunch=true` and `autoLaunch=false` records. The current implementation
  treats `autoLaunch=true` as enabling evidence and records both true/false
  evidence in the raw command text for diagnostics.

### 2026-06-30 Phase 2 Editing

- Added Phase 2 backend write commands:
  - `enable_startup_item`
  - `disable_startup_item`
  - `add_startup_item`
  - `remove_startup_item`
- Implemented HKCU Run/RunOnce enable/disable through `StartupApproved`.
- Implemented HKCU Run/RunOnce add and remove semantics without deleting target
  programs.
- Implemented current-user Startup folder add/remove semantics using generated
  `.cmd` startup wrapper files.
- Added restricted template validation for `.exe` target paths, arguments,
  working directory, and environment variables.
- Added JSONL audit logging for write operations.
- Connected dashboard row actions and the add-item dialog to the Tauri
  backend.

## Verification

```powershell
npm run build
npm run lint
cd src-tauri
cargo check
cargo test -- --nocapture
```

Current verification status:

- `npm run build`: passed.
- `npm run lint`: passed.
- `cargo check`: passed.
- `cargo test -- --nocapture`: passed. Current run: 4 tests passed.
- `cargo build`: passed and rebuilt
  `src-tauri\target\debug\auto-start.exe`.
- Startup scanner test completed and scanned 12 startup items on this machine,
  including the Clash for Windows app-config item.
- `npm run tauri:dev`: starts the native app and rebuilds after Rust changes.
- `E:\project\auto_start\Auto Start.lnk`: created and points to
  `src-tauri\target\debug\auto-start.exe`.
- `src-tauri\target\debug\auto-start.exe`: rebuilt after hiding the debug CLI
  window.

