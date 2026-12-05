# Proposal

## Why

当前项目由 `.bat` 启动器与 Windows PowerShell 5.1 脚本构成，存在终端交互体验割裂、依赖特定 PowerShell 宿主版本（Win10 上不可使用 `pwsh`）、缺少图形化进度反馈与安装包拖拽能力等问题。将其彻底重构为基于 **Tauri 2 + 纯原生 Rust 引擎 + Stitch 设计语言** 的单文件便携 Windows 应用，可在不改变官方 MSIX 安全校验与系统部署语义的前提下，提供双击即用的现代化图形界面、完整的原生部署能力以及面向批量装机的静默命令行模式。

## What Changes

- **BREAKING**: 移除全部 `.bat` 入口脚本（`安装ChatGPT桌面版.bat`、`卸载ChatGPT桌面版.bat`、`下载ChatGPT安装包.bat`）、`scripts/*.ps1` PowerShell 实现以及基于 PowerShell 的测试套件（`tests/*.ps1`），改为纯 Rust + Tauri 2 工作区与 Rust 自动化测试。
- 新增单文件便携可执行程序（`ChatGPT-Offline.exe`）双模式入口：无参数双击启动 Tauri 2 GUI，带子命令进入无头静默 CLI，并支持 `--worker` 内部提权执行模式。
- 使用纯原生 Rust Windows API（WinRT `PackageManager`、`dismapi.dll`、`WinVerifyTrust`、SCM、`TlHelp32`、`reqwest`）重写环境检测、官方安装包下载、MSIX 清单与数字签名强校验、就地升级/降级、自定义 NTFS 盘符迁移、整机预置及残留清理逻辑。
- 实现按需 UAC 提权架构：GUI 默认以普通用户权限运行以支持拖拽与无感知状态检查/下载；执行安装、预置或卸载清理时通过 `ShellExecuteW("runas")` 拉起 `--worker` 子进程，强制校验 `OriginatingUserSid` 一致性并通过命名管道流式回传进度与日志。
- 使用 Stitch 设计并实现现代 Windows 极简工具风格的 4 视图桌面 UI（安装与迁移、下载安装包、卸载与清理、日志与诊断），支持浅色/深色系统自适应与**简体中文 / English** 实时切换。
- 更新 GitHub Actions 工作流为 Rust 单元测试、跨平台契约测试以及 Windows `x64` / `arm64` 便携可执行文件构建与验证。

### Non-Goals

- 不解包、二次打包、修改或破解官方 `OpenAI.Codex` MSIX 安装包，不尝试绕过 Windows AppModel / 系统服务运行限制使 ChatGPT 本体免安装裸跑。
- 不内嵌约 150 MB 的 WebView2 Fixed Runtime，保持单文件轻量便携；缺少 WebView2 Runtime 的极老离线环境通过原生 Win32 对话框提示引导并允许继续使用 CLI 模式。
- 不创建或自动删除 Windows 防火墙规则（延续现有非托管原则，保留 `--clean-firewall` 兼容提示）。

## Capabilities

### New Capabilities

- `portable-runtime`: 单文件便携运行模型、同目录 `pkg/` / `log/` / `config.json` 管理、只读介质安全回退、WebView2 缺失检测与 Win32 引导、简体中文 / English 双语状态持久化。
- `msix-package-trust`: 官方 MSIX 压缩包内 `AppxManifest.xml` 解析（包名、版本、架构、系统服务权限声明）、`WinVerifyTrust` Authenticode 验签与 `OpenAI.Codex` 发布者固定校验（不可被强制参数绕过）。
- `official-package-downloader`: 面向 OpenAI 官方 CDN 的 `ChatGPT-x64.msix`、`ChatGPT-arm64.msix` 与 `ChatGPT-License.xml` 原生流式下载、`HEAD` 体积预检、独立临时目录原子替换、本地已验签包复用与进度/取消控制。
- `native-desktop-deployment`: 原生 Windows MSIX 安装、就地降级（拒绝不安全的卸载回退）、NTFS `AppxVolume` 卷创建与跨盘迁移、旁加载策略放行、`dismapi.dll` 整机预置、按需 UAC `--worker` + `OriginatingUserSid` 校验 + 命名管道通信，以及卸载与 `sc.exe`/SCM `1060` 级服务残留核验。
- `desktop-ui-and-cli`: 基于 Stitch 设计的 Tauri 2 四视图便携桌面界面（安装/迁移、下载、卸载/清理、日志/诊断，含拖放 `.msix`、中英实时切换与结构化诊断导出）以及双模式静默 CLI（`status` / `download` / `install` / `uninstall`）。

### Modified Capabilities

- 无既有 OpenSpec 能力规范需要修改（`openspec/specs/` 当前为空）。

## Impact

- **仓库结构**：移除根目录下 `.bat`、移除 `scripts/` 与 `tests/*.ps1`；引入 Cargo Workspace（如 `crates/chatgpt-core`、`crates/chatgpt-win`、`src-tauri/`）及前端工程（`ui/`）。
- **外部依赖**：Rust 工具链（`windows` / `windows-rs`、`tauri` v2、`reqwest`、`zip`、`quick-xml`、`tokio`、`clap`、`serde`）与前端基础依赖；目标机运行 GUI 依赖系统 WebView2 Runtime（CLI 无此依赖）。
- **CI/CD**：`.github/workflows/windows-tests.yml` 需替换为 Cargo 测试矩阵及 Windows `x64`/`arm64` 产物构建工作流。
- **用户契约**：面向最终用户由双击 `.bat` 变为双击单个 `ChatGPT-Offline.exe`；面向批量脚本调用由 `.bat -Param` 迁移为标准 CLI 子命令与参数（如 `ChatGPT-Offline.exe install --drive D: --force`）。
