# Design

## Context

动机与范围参见 `proposal.md`；系统外部行为契约参见 `specs/` 下五个能力规范。
本仓库原有逻辑全部位于 Windows PowerShell 5.1 脚本（`scripts/*.ps1`）与 `.bat` 启动器中，积累了大量强安全边界（官方发布者双核对、跨账户 UAC SID 防护、就地降级保护、应用目录进程归属校验、SCM `1060` 级服务核验、下载原子替换）。同时，当前开发工作站位于 macOS，而生产目标为 Windows 10 (Build 19041+) / Windows 11 的 `x64` 与 `arm64` 设备（常处于内网或离线环境）。

因此架构设计必须在**保持与原生 Windows 部署语义 100% 等价甚至更强安全性**的同时，让核心业务逻辑与状态机能够在非 Windows 开发机上进行单元测试和契约回归，并将原生系统调用清晰隔离在 Windows 后端层中。

## Goals / Non-Goals

**Goals:**
- 用纯原生 Rust（`windows` crate + FFI）彻底替代 PowerShell 5.1 / `DISM` CLI / `sc.exe` / `curl.exe` 外部进程调用。
- 构建单文件便携 `ChatGPT-Offline.exe`，同时支持无参 Tauri 2 GUI、静默子命令 CLI 以及 `--worker` 提权执行器三种模式。
- 利用按需 UAC 提权模型 + 命名管道实时流式回传步骤、百分比与结构化事件，避免 GUI 常驻管理员权限导致拖拽失效与安全面扩大。
- 借助 Stitch 生成统一、高可读性的 4 视图极简桌面 UI，并在前端实现零刷新 `zh-CN` / `en-US` 双语切换。

**Non-Goals:**
- 不使用嵌入式 PowerShell 引擎（如 `System.Management.Automation`）或回退执行 `.ps1` 脚本。
- 不打包 WebView2 Fixed Runtime，也不维护额外的独立命令行可执行文件。
- 不在非 Windows 环境模拟执行真实 Windows Appx 安装（非 Windows 环境通过 Trait Mock 验证状态机与策略）。

## Decisions

### 1. Cargo Workspace 分层与可测试性边界

采用 3 层 Rust Workspace + 前端静态构建产物嵌入结构：

```text
chatgpt-offline/
|- Cargo.toml                 (workspace root)
|- crates/
|  |- chatgpt-core/           (跨平台纯 Rust：领域模型、状态机、MSIX ZIP/XML 解析、
|  |                           trust 策略、下载器、error code 映射、i18n、portable 路径、
|  |                           PlatformAdapter trait + MockAdapter 集成测试)
|  +- chatgpt-win/            (cfg(windows) 原生实现：WinRT PackageManager、WinVerifyTrust、
|                              dismapi.dll、SCM、TlHelp32、Registry、ShellExecuteW runas、
|                              Named Pipe IPC、WebView2/TaskDialog 检测)
|- src-tauri/                 (单文件入口 bin：clap CLI 解析 + --worker 服务 + Tauri 2 GUI 宿主)
+- ui/                        (Stitch 设计衍生前端：HTML/CSS/TypeScript + Vite 构建进 Tauri dist)
```

- **理由**：`chatgpt-core` 不依赖 `windows` crate，可在 macOS/Linux 上直接运行 `cargo test`，覆写全部策略回归（包选择、2.96 GiB 阈值精度、`-Force` 不绕过发布者校验、就地降级保护、下载原子替换、卸载顺序守卫、路径归属规则）；`chatgpt-win` 通过实现 `PlatformAdapter` trait 注入真实 Win32/WinRT 后端。
- **备选方案**：直接在 `src-tauri` 内编写 `#[cfg(windows)]` 函数。未采用的原因是会导致业务逻辑与 Tauri/Windows API 紧耦合，在非 Windows 主机无法做完整流程单元测试。

### 2. 原生 Windows API 映射（替代 PowerShell 5.1）

| 能力域 | 旧 PowerShell 实现 | 新原生 Rust (`chatgpt-win`) 实现 |
| :--- | :--- | :--- |
| 系统版本/架构/盘符 | `Get-CimInstance Win32_OperatingSystem` / `Win32_LogicalDisk` | `RtlGetVersion`（避免 Manifest 兼容层谎报版本号）、`GetNativeSystemInfo` / `IsWow64Process2`、`GetDriveTypeW` + `GetVolumeInformationW` + `GetDiskFreeSpaceExW` |
| MSIX 清单解析 | `System.IO.Compression.ZipFile` + `[xml]` | `chatgpt-core` 使用 `zip` + `quick-xml` 纯 Rust 解析 `AppxManifest.xml`（零 COM/CLR 依赖） |
| 数字签名校验 | `Get-AuthenticodeSignature` | `WinVerifyTrust` (`WINTRUST_ACTION_GENERIC_VERIFY_V2`) + `CryptQueryObject` / `CertGetNameStringW` 提取签名证书 Subject & Issuer，严格比对 `CN=50BDFD77-8903-4850-9FFE-6E8522F64D5B` |
| 已装包与卷管理 | `Get-AppxPackage` / `Add-AppxPackage` / `Move-AppxPackage` / `Add-AppxVolume` | `windows::Management::Deployment::PackageManager` WinRT COM 接口：`FindPackagesByUserSecurityId` / `FindPackages`、`AddPackageByUriAsync`（携带 `DeploymentOptions::ForceApplicationShutdown` / `ForceUpdateFromAnyVersion`）、`FindPackageVolumes`、`AddPackageVolumeAsync`、`MovePackageToVolumeAsync` |
| 整机预置与清理 | `Get/Add/Remove-AppxProvisionedPackage` | 动态加载 `dismapi.dll`（`DismInitialize` / `DismOpenSession(DISM_ONLINE_IMAGE)` / `DismGetProvisionedAppxPackages` / `DismAddProvisionedAppxPackage` / `DismRemoveProvisionedAppxPackage` / `DismCloseSession` / `DismShutdown`） |
| 进程与服务清理 | `Get-Process` + `Stop-Process` + `Get-Service` + `sc.exe` | `CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS)` + `OpenProcess` + `QueryFullProcessImageNameW`（结合 `Test-AppOwnedPath` 语义）+ `TerminateProcess`；SCM API：`OpenSCManagerW`、`OpenServiceW`、`ControlService(STOP)`、`DeleteService`、`QueryServiceStatusEx`（严格区分 `ERROR_SERVICE_DOES_NOT_EXIST` 1060 与 `ERROR_SERVICE_MARKED_FOR_DELETE` 1072 / 访问拒绝） |
| 旁加载策略 | `HKLM:\...\AppModelUnlock\AllowAllTrustedApps` | `RegOpenKeyExW` / `RegQueryValueExW` / `RegSetValueExW` |
| HTTP 下载 | `curl.exe` / BITS / `Invoke-WebRequest` | `reqwest`（`rustls-tls`，支持系统代理与 CancellationToken），流式写入临时目录 |

- **WinRT `ForceUpdateFromAnyVersion` 能力探测**：Windows 10 Build 19041+ 均支持 `DeploymentOptions::ForceUpdateFromAnyVersion`，但在调用前仍需检查目标环境支持性并在异常时拒绝回退至 `RemovePackage`，防止损坏用户现有应用数据。
- **TLS 后端选择**：采用 `reqwest` + `rustls`（或 `native-tls` 视企业内网根证书需要而定）——**注意内网/企业代理场景**：Windows 企业网络常部署自定义根证书用于 HTTPS 审查，因此使用 `rustls-tls-native-roots`（或 `native-tls` SChannel）才能读取 Windows 系统证书存储，避免内网机器报错证书无效。优先选用 **`native-tls`（Windows SChannel）**，天然兼容系统代理与 Windows 根证书存储。

### 3. 按需提权与 Named Pipe Worker 协议

```text
[GUI Process (Standard User)]                    [Worker Process (Elevated)]
  |                                                 |
  |-- 1. Create Named Pipe Server                   |
  |      \\.\pipe\chatgpt-offline-<uuid>            |
  |      (ACL: Current User + Administrators)       |
  |-- 2. ShellExecuteW("runas", exe,                |
  |      "--worker --pipe <name> --sid <user_sid>") |
  |                                                 |
  |<-- 3. Connect & Handshake ----------------------| 3a. Verify current token SID == <user_sid>
  |                                                 |     (Mismatch -> send Error & exit 1)
  |-- 4. Send WorkerCommand JSON (Install/Uninstall)|
  |                                                 |
  |<-- 5. Stream WorkerEvent NDJSON ----------------| 5. Execute via PackageManager / DISM / SCM
  |       { step, progress_pct, level, message }    |    Emit real WinRT AsyncOperationWithProgress %
  |<-- 6. Receive Final WorkerResult ---------------| 6. Write log + send Result { exit_code, ... }
  |       (WaitForSingleObject verifies exit code)  |
```

- **为什么按需提权而不是程序清单写死 `requireAdministrator`**：
  1. 以普通权限启动后，Windows 文件资源管理器（普通权限运行）才允许将 `.msix` 直接拖放到 Tauri 窗口中（UIPI 安全边界会拦截非管理员进程向管理员窗口发送拖拽消息）。
  2. 只读状态查询与从官方源下载包均无需管理员权限，减少不必要 UAC 弹窗。
- **结果防伪与完整性校验**：与原 `launch-chatgpt-desktop.ps1` 一致，如果管道提前断开未收到 `WorkerResult`，或子进程真实 `GetExitCodeProcess` 与 `WorkerResult.exit_code` 不一致，GUI/CLI 必须报错“无法确认任务完成”，绝不假定成功。

### 4. 便携运行与 WebView2 缺失处理

- **便携路径解析**：通过 `std::env::current_exe()` 获取可执行文件目录 `exe_dir`。尝试在 `exe_dir` 创建/写入探针；若可写，使用 `exe_dir/pkg`、`exe_dir/log`、`exe_dir/config.json`；若只读，保留只读探测 `exe_dir/pkg`，将 `log` 重定向至 `%LOCALAPPDATA%\Temp\ChatGPT-Offline\log`（或 `std::env::temp_dir()`），并在 UI 顶部提示“当前运行目录只读，日志已转存至临时目录”。
- **WebView2 User Data Folder (UDF)**：为防止在用户 `%LOCALAPPDATA%` 留下长期缓存或受只读 U 盘影响，将 Tauri 的 `data_directory` 配置到 `%TEMP%\ChatGPT-Offline\webview2`（或便携可写时 `exe_dir/.runtime` 并在设置/退出策略中可控，优先放在 `%TEMP%\ChatGPT-Offline\webview2` 以保持分发目录干净且兼容只读目录）。
- **单文件体积与 WebView2 缺失降级**：使用 Tauri `bundle` 配置嵌入式前端资源（不生成 MSI/NSIS 安装器，直接发布便携单文件 `ChatGPT-Offline.exe`）。启动 GUI 前先调用 `webview2_com` / 注册表检测 WebView2 Runtime 版本；若未安装，通过原生 Win32 `TaskDialogIndirect` / `MessageBoxW` 弹出友好的中英双语提示（附微软官方离线安装包地址 `https://go.microsoft.com/fwlink/p/?LinkId=2124703` 及 CLI 用法说明）。

### 5. Stitch UI 设计落地与前端架构

- **设计系统与生成流程**：在实施阶段使用 Stitch MCP 创建项目与设计系统，生成 4 个核心页面的高保真 HTML/Tailwind 视觉稿并导出至 `ui/` 进行模块化落地：
  1. `Install & Migrate`（主视图：环境状态条、`.msix` 拖放/自动发现卡片、签名徽章、目标 NTFS 盘符选择器、整机预置开关、6 步时间线进度条、Appx 错误码人话诊断面板）。
  2. `Download`（架构选择 `auto` / `x64` / `arm64`、输出目录、`ChatGPT-x64/arm64.msix` + `ChatGPT-License.xml` 进度条与速率、校验与复用状态、取消按钮）。
  3. `Uninstall & Cleanup`（当前系统盘点：已装包、整机预置、沙箱服务状态；Opt-in 清理项：`RemoveUserData`、`RemoveCliConfig`、`CleanFirewall` 说明；分步复查报告）。
  4. `Logs & Diagnostics`（历史日志列表与检索、单次日志正文、复制排障诊断报告、`pkg/` 与 `log/` 快速打开按钮）。
- **前端技术栈选型**：保持零重框架开销——使用 **Vite + TypeScript + 原生组件/轻量响应式模块（或 Tailwind CSS）**，直接复用 Stitch 产出的语义化 HTML 结构与 CSS Design Tokens（支持 `prefers-color-scheme` 浅/深色自动切换与手动覆盖，以及 `zh-CN` / `en-US` 词典实时切换）。
- **统一错误码与国际化策略**：`chatgpt-core` 定义结构化错误枚举与错误码（如 `AppError::AppxError { code: "0x80073D28", raw: ... }`），同时向前端与 CLI 返回机器可读错误码，CLI 与 UI 共用双语翻译表，确保终端输出和图形提示完全一致。

### 6. CLI 模式与旧资产迁移

- **CLI 子命令设计**（使用 `clap`）：
  - `ChatGPT-Offline.exe`（无参）→ GUI
  - `ChatGPT-Offline.exe status [--json] [--lang zh-CN|en-US]`
  - `ChatGPT-Offline.exe download [--arch auto|x64|arm64] [--out-dir <path>] [--force] [--json]`
  - `ChatGPT-Offline.exe install [--package <path>] [--drive <D:>] [--force] [--skip-provision] [--json]`
  - `ChatGPT-Offline.exe uninstall [--force] [--remove-user-data] [--remove-cli-config] [--clean-firewall] [--json]`
  - `ChatGPT-Offline.exe --worker --pipe <name> --sid <sid>`（隐藏内部参数）
- **控制台附加处理**：Windows GUI 子系统 (`windows_subsystem = "windows"`) 下双击不会闪黑框；当检测到 CLI 参数时，先调用 `AttachConsole(ATTACH_PARENT_PROCESS)`（必要时 `AllocConsole`）绑定标准输入输出，以保证在 `cmd.exe` / PowerShell / 脚本重定向中正常打印与返回退出码。

## Risks / Trade-offs

- **[Windows GUI 子系统下 CLI 同步输出]** → `windows_subsystem = "windows"` 程序从 `cmd.exe` 启动时默认异步返回命令提示符。**缓解**：提供准确的文档说明（批处理中用 `start /wait` 或直接通过 PowerShell `& .\ChatGPT-Offline.exe ... | Out-Null` / 管道等待），并在 CLI 分支中通过 `AttachConsole` 保证 stdout/stderr 重定向与句柄继承完整可用；CI 同时验证真实 `cmd /c` 与重定向场景。
- **[原生 WinRT / DISM API 在不同 Win10/11 Build 行为差异]** → 特别是 `AddPackageVolumeAsync`、`MovePackageToVolumeAsync` 和 `dismapi.dll` 在部分精简系统或非管理员会话的表现。**缓解**：严格保留原脚本已验证的前置条件与异常边界（例如先验证 `0x80073D28` 服务权限要求、先验证 `Get-Provisioned` 与 `sc.exe 1060`），在 `windows-latest` CI 编译链接并通过完整 mock 回归，关键真机路径保留明确的手工验证清单。
- **[macOS 开发机无法运行 Win32/WinRT 真实测试]** → **缓解**：所有业务状态机和策略校验在 `chatgpt-core` 中以跨平台 Rust 代码实现并本地全量跑通 `cargo test`；`chatgpt-win` 的编译检查可通过 `cargo check --target x86_64-pc-windows-msvc` / CI Windows runner 覆盖。
- **[企业内网自定义证书导致下载 TLS 失败]** → **缓解**：`reqwest` 在 Windows 上使用 `native-tls`（SChannel），自动信任 Windows 系统根证书存储与系统代理配置。
- **[单文件体积控制]** → **缓解**：Release Profile 开启 `lto = true`、`codegen-units = 1`、`strip = true`、`opt-level = "z"` 或 `"s"`，不内嵌大型前端框架和 WebView2 Fixed Runtime，将可执行文件控制在 ~6–10 MB 级别。

## Migration Plan

1. 建立 Cargo Workspace 与 `ui/` 目录结构，实现 `chatgpt-core` 并移植原 `tests/*.ps1` 中的全部契约测试为 Rust 单元测试/集成测试。
2. 使用 Stitch MCP 设计并生成 4 视图 UI，落地到 `ui/` 并接入 Tauri commands & events。
3. 实现 `chatgpt-win` 原生后端与 `--worker` 命名管道提权闭环。
4. 更新 `.github/workflows/windows-tests.yml` 为 Rust 测试 + Windows `x64`/`arm64` 便携构建。
5. 删除旧的根 `.bat` 文件、`scripts/*.ps1` 与 `tests/*.ps1`，同步重写 `README.md` 为单文件便携工具文档。
