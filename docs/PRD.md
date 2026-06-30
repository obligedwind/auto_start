# Auto Start PRD

## 1. 产品概述

### 1.1 产品名称

Auto Start

### 1.2 产品定位

Auto Start 是一个面向 Windows 的本地桌面工具，用于以简洁、安全、可审计的方式查看、启用、禁用、新增和清理非系统软件的开机自启动项。

产品采用 Tauri + React + TypeScript + Rust 技术栈。界面风格参考 Clash for Windows：轻量、紧凑、左侧导航、主面板以列表管理为核心。

### 1.3 目标用户

首要用户是开发者本人，同时项目应便于迁移到其他 Windows 用户设备上使用。迁移后不应暴露与自启动项管理无关的能力。

### 1.4 核心目标

- 展示当前 Windows 中已经生效或可识别的自启动项。
- 支持管理非系统软件自启动项：启用、禁用、新增、删除语义操作、编辑启动配置。
- 能察觉外部工具、注册表编辑器或其他软件对自启动项的修改，并刷新 UI。
- 对系统项、服务、驱动、系统任务保持谨慎：默认隐藏明确 Windows 系统项，服务和计划任务只识别展示，不纳入编辑。
- 通过受限命令模板支持带参数、工作目录、环境变量的启动方式，避免自由脚本带来的权限扩散。
- 支持管理员模式，但采用普通模式启动、需要时提升权限的策略。

## 2. 范围定义

### 2.1 第一版纳入管理的来源

第一版应支持编辑以下来源中的非系统软件启动项：

- 当前用户注册表启动项：
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\RunOnce`
- 本机级注册表启动项：
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\Run`
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\RunOnce`
- Windows 启动状态辅助键：
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run`
  - `HKLM\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run`
  - 对应 Startup Folder 的 `StartupApproved` 键
- 当前用户启动文件夹：
  - `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup`
- 公共启动文件夹：
  - `%ProgramData%\Microsoft\Windows\Start Menu\Programs\Startup`

### 2.2 第一版只识别不编辑的来源

以下来源仅识别和展示，可在设置页控制是否显示：

- Windows 服务中的自动启动服务
- 计划任务中登录触发或开机触发的任务
- 明确 Windows 系统项

对这些来源的处理策略：

- 默认隐藏明确 Windows 系统项。
- 设置页允许显示系统项和高级来源。
- 服务、计划任务、驱动、系统任务不提供启用、禁用、删除、编辑操作。
- 如果识别到疑似第三方计划任务或服务，可只读展示其名称、来源、状态和目标信息。

### 2.3 第一版明确不做

- 不编辑 Windows 服务。
- 不编辑计划任务。
- 不编辑驱动、Shell 扩展、自启动 DLL、LSA、Winlogon、AppInit_DLLs 等高风险系统级启动机制。
- 不做全局启动顺序接管。
- 不做自由 PowerShell/BAT 脚本执行器。
- 不删除目标 `.exe` 文件。

## 3. 产品原则

### 3.1 最小权限

应用默认以普通权限启动。只有操作 HKLM、公共启动文件夹或其他需要管理员权限的来源时，才触发提升权限。

管理员辅助进程只接受有限命令，例如：

- 读取指定自启动来源
- 写入指定自启动来源
- 删除指定自启动来源中的项
- 更新指定 StartupApproved 状态
- 写入本应用配置目录中的受控启动配置

不得提供任意命令执行、任意注册表编辑或任意文件系统写入能力。

### 3.2 不接管默认启动

Windows 默认启动项保持原有启动方式。Auto Start 不默认接管所有自启动项，也不强制改变现有启动机制。

启动延迟和受控命令配置只作用于用户明确选择由本应用生成或管理的项目。普通启动项如果没有启用延迟或受控配置，应保持等价于双击 `.exe` 的默认启动方式。

### 3.3 外部变更可感知

应用需要监听注册表和启动文件夹变化。外部工具、注册表编辑器、安装器或卸载器修改启动项后，Auto Start 应能刷新列表。

左上角提供刷新按钮，手动刷新等效于重新扫描所有来源。

### 3.4 删除语义保守

用户删除启动项时，其语义是“禁用或移除自启动记录”，而不是删除目标程序。

如果该启动项有关联的本应用生成配置或脚本包装文件，应删除这些配置或包装文件。

### 3.5 自动清理有边界

本应用生成的坏项可以自动删除。外部来源坏项只提示风险并提供一键清理。

默认开启自动清理无效项，但清理策略应遵循：

- 目标文件不存在：提示风险，可清理。
- 本应用备份、包装或配置项残留且对应应用已不存在：自动清理。
- 本应用生成配置命令解析失败：报错后自动删除该本应用配置。
- 外部来源命令解析失败：报错并提示一键清理，不直接自动删除。

## 4. 用户体验

### 4.1 信息架构

应用包含两个主要页面：

- 仪表盘
- 设置

左侧为窄导航栏，风格参考 Clash for Windows。主内容区以紧凑列表为核心，不做营销式首页。

### 4.2 仪表盘

仪表盘以启动项列表为主。

顶部区域包含：

- 当前权限状态：普通模式 / 管理员模式
- 刷新按钮
- 新增启动项按钮
- 搜索框
- 简要统计：全部、启用、禁用、异常、只读

列表字段：

- 启动项名称
- 启动对象
- 启用状态
- 来源
- 命令，仅在非默认启动时突出显示
- 启动延迟时间
- 启动顺序位次，仅用于本应用管理的延迟启动项
- 风险状态
- 操作按钮

行级操作：

- 启用 / 禁用
- 编辑
- 删除，语义为禁用或移除自启动记录
- 打开目标位置
- 查看详情

只读项行级操作：

- 查看详情
- 打开目标位置，如果能解析路径
- 不显示编辑、删除、启用、禁用按钮，或将其置灰并说明原因

### 4.3 新增启动项

新增启动项支持：

- 选择 `.exe`
- 填写启动项名称
- 选择作用范围：当前用户 / 全局
- 默认启动：等价于双击打开 exe
- 高级启动配置：
  - 参数
  - 工作目录
  - 环境变量
  - 启动延迟时间

第一版不支持自由脚本。所谓脚本式启动应实现为受限模板：用户填写 exe、参数、工作目录和环境变量，应用生成受控启动命令或受控配置。

### 4.4 编辑启动项

可编辑字段：

- 名称
- 启用状态
- 启动对象
- 参数
- 工作目录
- 环境变量
- 启动延迟时间

对外部普通注册表项，如果用户只修改启用状态，应优先使用 `StartupApproved` 或保留原值的方式实现。对无法安全修改的项目，应提示限制。

### 4.5 启动延迟

Windows 原生注册表 `Run` 不保证用户自定义启动顺序。第一版不做全量接管。

启动延迟仅用于用户明确选择由 Auto Start 管理的项目。实现方式：

- Auto Start 注册一个自身轻量启动器。
- 用户将某个启动项设置为延迟启动时，该项从原来源禁用或迁移为受控配置。
- 启动器开机后读取本应用配置，按延迟时间执行对应 exe。
- 未设置延迟的外部启动项保持原生随机或系统默认顺序。

启动顺序的表现形式：

- 列表中可编辑延迟秒数。
- 对本应用管理的延迟启动项显示位次。
- 位次按延迟时间排序；延迟相同则按配置顺序。

### 4.6 设置页

设置项：

- 自动清理无效项：默认开启
- 操作前备份：默认关闭
- 显示系统项：默认关闭，只读
- 显示服务和计划任务：默认关闭，只读
- 主题：浅色 / 深色 / 跟随系统
- 语言：中文 / English，默认中文
- 备份目录查看
- 日志目录查看

## 5. 功能需求

### 5.1 扫描启动项

系统应扫描所有纳入范围的启动来源，归一化为统一数据结构。

每个启动项应尽量解析：

- id
- name
- source
- scope
- target_path
- raw_command
- normalized_command
- args
- working_directory
- env
- enabled
- editable
- readonly_reason
- delay_seconds
- order_index
- risk_flags
- last_seen_at

### 5.2 启用 / 禁用

启用和禁用策略采用方案 C：

- 优先使用 Windows 认可的启用状态机制，例如 `StartupApproved`。
- 如果无法可靠使用，则使用本应用备份区或受控配置进行管理。
- 不应无理由删除原始注册表值。

对 HKLM 和公共启动文件夹操作需要管理员权限。

### 5.3 新增启动项

新增启动项默认写入当前用户范围。

新增为全局启动项时，需要管理员权限。

新增项可以是：

- 默认 exe 启动
- 受限模板启动
- 带延迟的 Auto Start 管理项

### 5.4 删除启动项

删除含义：

- 对可编辑外部启动项：禁用或移除自启动来源记录。
- 对本应用管理项：移除本应用配置，并删除本应用生成的包装文件。
- 永不删除目标 exe。

删除前应提示确认。若设置中关闭备份，危险操作前建议开启备份或生成手动快照。

### 5.5 外部变更检测

应用运行时应监听：

- 注册表 Run / RunOnce / StartupApproved 相关路径
- 当前用户启动文件夹
- 公共启动文件夹

变化发生后应触发增量刷新或完整刷新。

手动刷新按钮应执行完整扫描，并与当前 UI 状态合并。

### 5.6 风险提示

第一版风险提示包含：

- 目标文件不存在
- 启动项名称伪装系统组件
- 命令解析失败

伪装系统组件的初步判定：

- 名称与常见 Windows 组件相似，但目标路径不在可信 Windows 系统路径。
- 名称包含 Windows、Microsoft、Defender、Update、Security 等关键词，但发布者或路径不匹配。

风险提示仅辅助判断，不自动定性为恶意。

### 5.7 备份与恢复

备份采用 JSON 文件，保存在固定目录。

默认不自动备份。

支持：

- 手动导出备份
- 从已有 JSON 备份恢复
- 危险操作前建议用户开启备份

备份 JSON 字段保持英文。

建议备份目录：

- `%APPDATA%\AutoStart\backups`

建议配置目录：

- `%APPDATA%\AutoStart\config`

建议日志目录：

- `%APPDATA%\AutoStart\logs`

### 5.8 操作日志

所有写操作必须记录审计日志。

日志字段：

- timestamp
- action
- actor_mode
- source
- item_id
- item_name
- before
- after
- result
- error

日志不应记录敏感环境变量值的完整内容。可记录键名和值摘要。

## 6. 权限模型

### 6.1 普通模式

普通模式可执行：

- 读取当前用户启动项
- 读取可访问的只读信息
- 编辑 HKCU 启动项
- 编辑当前用户启动文件夹
- 修改本应用用户配置
- 查看只读系统项

### 6.2 管理员模式

管理员模式用于：

- 读取和编辑 HKLM 启动项
- 编辑公共启动文件夹
- 读取更多系统级只读来源

### 6.3 管理员辅助进程

建议实现普通主进程 + 管理员辅助进程。

管理员辅助进程只暴露白名单 API：

- list_startup_items
- enable_startup_item
- disable_startup_item
- add_startup_item
- remove_startup_entry
- update_startup_item
- cleanup_managed_invalid_items

所有请求必须验证：

- 来源路径是否在允许列表
- 注册表路径是否在允许列表
- 文件写入是否在允许目录
- 命令模板是否符合受限模型

## 7. 数据模型草案

### 7.1 StartupItem

```json
{
  "id": "string",
  "name": "string",
  "source": "registry_run | registry_run_once | startup_folder | service_readonly | task_readonly | managed",
  "scope": "user | machine",
  "targetPath": "string",
  "rawCommand": "string",
  "args": ["string"],
  "workingDirectory": "string",
  "environment": {
    "KEY": "VALUE"
  },
  "enabled": true,
  "editable": true,
  "readonlyReason": null,
  "launchMode": "default | template",
  "delaySeconds": 0,
  "orderIndex": 0,
  "riskFlags": ["missing_target"],
  "managedByAutoStart": false,
  "lastSeenAt": "2026-06-30T00:00:00+08:00"
}
```

### 7.2 AppSettings

```json
{
  "autoCleanupInvalidItems": true,
  "backupBeforeOperations": false,
  "showSystemItems": false,
  "showServicesAndTasks": false,
  "theme": "system",
  "language": "zh-CN"
}
```

### 7.3 ManagedLaunchConfig

```json
{
  "id": "string",
  "name": "string",
  "targetPath": "string",
  "args": ["string"],
  "workingDirectory": "string",
  "environment": {
    "KEY": "VALUE"
  },
  "delaySeconds": 0,
  "orderIndex": 0,
  "enabled": true,
  "createdAt": "2026-06-30T00:00:00+08:00",
  "updatedAt": "2026-06-30T00:00:00+08:00"
}
```

## 8. 技术方案

### 8.1 技术栈

- 桌面框架：Tauri
- 前端：React + TypeScript
- 后端：Rust
- 样式：CSS Modules 或 Tailwind CSS，需保持紧凑工具风格
- 状态管理：Zustand 或 React Query
- 配置存储：JSON 文件
- 日志：Rust tracing + 文件输出

### 8.2 Rust 后端模块

建议模块：

- `startup_scanner`
  - 扫描注册表、启动文件夹、只读服务、只读计划任务
- `registry`
  - 封装 Windows 注册表读写
- `startup_approved`
  - 解析和写入 StartupApproved 状态
- `startup_folder`
  - 解析 `.lnk`、创建快捷方式、删除本应用生成文件
- `command_parser`
  - 解析启动命令，提取 exe、参数和工作目录
- `risk`
  - 风险规则检测
- `settings`
  - 读取和写入 AppSettings
- `backup`
  - JSON 备份导出和恢复
- `audit_log`
  - 审计日志
- `elevation`
  - 管理员模式检测和辅助进程通信
- `watcher`
  - 注册表和文件系统监听

### 8.3 前端页面结构

建议结构：

```text
src/
  app/
  components/
    Sidebar.tsx
    HeaderBar.tsx
    StartupTable.tsx
    StartupEditor.tsx
    SettingsPanel.tsx
    ConfirmDialog.tsx
  pages/
    Dashboard.tsx
    Settings.tsx
  stores/
    startupStore.ts
    settingsStore.ts
  lib/
    tauriApi.ts
    i18n.ts
```

### 8.4 Tauri 命令

建议命令：

- `get_startup_items()`
- `refresh_startup_items()`
- `watch_startup_changes()`
- `enable_startup_item(id)`
- `disable_startup_item(id)`
- `add_startup_item(payload)`
- `update_startup_item(id, payload)`
- `remove_startup_item(id)`
- `cleanup_invalid_items()`
- `get_settings()`
- `update_settings(payload)`
- `export_backup()`
- `restore_backup(path)`
- `get_audit_logs()`
- `is_elevated()`
- `restart_as_admin()`

## 9. 开发计划

### Phase 0: 项目初始化

- 创建 `E:\project\auto_start`
- 初始化 Tauri + React + TypeScript + Rust
- 建立目录结构
- 配置基本 lint、format、开发脚本
- 搭建 Clash 风格基础 UI 框架

交付物：

- 可启动的 Tauri 空应用
- 左侧导航 + 仪表盘 + 设置页

### Phase 1: 只读扫描与 UI 展示

- 扫描 HKCU/HKLM Run/RunOnce
- 扫描用户启动文件夹和公共启动文件夹
- 解析命令、目标路径和参数
- 识别 StartupApproved 状态
- UI 展示启动项列表
- 增加搜索、刷新、来源过滤

交付物：

- 能真实读取 Windows 启动项
- 能展示启用状态和基础风险

### Phase 2: 编辑能力

- 实现 HKCU 启用/禁用
- 实现 HKCU 新增/删除语义
- 实现启动文件夹新增/删除语义
- 支持受限模板编辑
- 记录审计日志

交付物：

- 普通权限下可管理当前用户启动项

### Phase 3: 管理员模式

- 检测当前权限
- 实现按需管理员提升
- 管理员辅助进程白名单 API
- 支持 HKLM 和公共启动文件夹管理

交付物：

- 可管理系统级非系统软件启动项
- 管理员辅助进程权限边界明确

### Phase 4: 外部变更监听

- 注册表监听
- 启动文件夹监听
- UI 自动刷新
- 手动刷新等效完整扫描

交付物：

- 外部修改可被感知并刷新

### Phase 5: 延迟启动与受控配置

- 实现本应用管理配置
- 实现轻量启动器
- 支持用户明确选择的延迟启动项
- 支持延迟时间和顺序位次
- 失败写入日志

交付物：

- 支持按延迟启动指定项目，但不接管全部启动项

### Phase 6: 清理、备份、国际化

- 自动清理本应用坏项
- 外部坏项风险提示和一键清理
- JSON 备份导出和恢复
- 中英文 UI
- 浅色、深色、跟随系统主题

交付物：

- 达到第一版完整可用状态

## 10. 验收标准

### 10.1 基础验收

- 应用可在 Windows 上启动。
- 默认中文界面。
- 仪表盘能显示注册表和启动文件夹来源的启动项。
- 设置页能保存并恢复配置。

### 10.2 管理验收

- 可新增当前用户启动项。
- 可启用和禁用当前用户启动项。
- 可删除启动项记录但不删除目标 exe。
- 需要系统级写入时能提示进入管理员模式。
- 服务和计划任务只读展示，不可编辑。

### 10.3 安全验收

- 管理员辅助进程不能执行任意命令。
- 写注册表仅限允许的启动项路径。
- 写文件仅限允许的配置、日志、备份和启动文件夹范围。
- 所有写操作有审计日志。

### 10.4 监听验收

- 使用注册表编辑器修改 Run 项后，应用能感知并刷新。
- 修改启动文件夹内容后，应用能感知并刷新。
- 手动刷新按钮可重新扫描所有来源。

### 10.5 风险和清理验收

- 目标文件不存在时有风险提示。
- 疑似伪装系统组件时有风险提示。
- 本应用生成的坏配置可自动清理。
- 外部坏项不自动删除，只提示并提供一键清理。

## 11. 后续可扩展方向

- 更完整的数字签名和发布者识别。
- 更细致的启动影响评估。
- 计划任务的安全编辑能力。
- 服务的只读详情增强。
- 备份差异对比。
- 配置导入导出和迁移向导。
- 托盘模式和后台监听开关。

