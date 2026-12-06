# Proposal

## Why

在已安装 Microsoft Store 版 ChatGPT（`OpenAI.Codex_26.1201.5006.0_x64__2p2nqsd0c76g0`）的真实 Windows 11 主机上运行 `ChatGPT-Offline.exe` 时，桌面 GUI 与 `status --json` 均错误显示“未安装 ChatGPT”（`installed_packages: []`）。根因是 `WindowsPlatform::find_installed_packages` 调用了需要管理员权限的 WinRT 全用户 API（`FindPackagesByPackageFamilyName` / `FindPackagesByNamePublisher`），在普通便携非提权进程中静默返回 `0x80070005` 拒绝访问；同时 `find_provisioned_packages` 在非提权下也静默失效，且卸载流程第 1 步先于停止 `LocalSystem` 沙盒服务直接强杀安装目录进程、提权安装错误固定返回英文。需要统一修复原生检测与提权部署/卸载生命周期，并在本机执行真实下载、卸载、安装全链路实测。

## What Changes

- 修复 `crates/chatgpt-win/src/native.rs` 的 `find_installed_packages`：优先使用当前用户作用域 WinRT 查询接口（`FindPackagesByUserSecurityIdPackageFamilyName` 与 `FindPackagesByUserSecurityIdNamePublisher`，传入当前用户 SID 或空串），确保非提权 GUI 与 `status` 命令准确识别当前用户已安装的 Store/侧载 `OpenAI.Codex` 包；仅在提权状态下回退至全用户查询。
- 修复 `crates/chatgpt-win/src/native.rs` 的 `find_provisioned_packages`：非提权调用 `PackageManager::FindProvisionedPackages` 返回拒绝访问时，通过只读注册表 `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Applications` 回退探测 `OpenAI.Codex` 预置包状态。
- 改进 `crates/chatgpt-core/src/platform.rs` 与 `crates/chatgpt-win/src/native.rs` 的卸载前服务停止顺序：新增 `PlatformAdapter::stop_service`（仅发送 `SERVICE_CONTROL_STOP` 并等待停止，不删除服务），在卸载 Step 1 清理安装目录进程前优雅停止 `CodexSandboxService.OpenAI.Codex`，同时严格保留“零残留包确认后再 `DeleteService` 与 SCM `1060` 校验”的顺序契约。
- 修复 `crates/chatgpt-win/src/protocol.rs`、`crates/chatgpt-win/src/elevation.rs`、`src-tauri/src/commands.rs` 与 `src-tauri/src/cli.rs`：为 `WorkerCommand::Install` 透传 `lang: Language`，使提权安装失败时的结构化错误信息遵循当前界面/CLI 语言。
- 在 `crates/chatgpt-core/tests/core_contracts.rs` 与 `crates/chatgpt-win/tests/win_protocol.rs` 补充回归测试，并在真实 Windows 主机上执行完整的官方包下载、已安装 ChatGPT 检测、真实卸载与真实离线安装全流程端到端验证。

## Capabilities

### New Capabilities

（无新增能力）

### Modified Capabilities

- `native-desktop-deployment`: 明确非提权宿主检查必须准确探测当前用户已安装的 `OpenAI.Codex` 包与只读预置状态，且卸载流程在终止安装目录进程前先优雅停止运行中的沙盒服务（删除与 `1060` 核验仍严格后置于包移除验证）。
- `desktop-ui-and-cli`: 明确非提权桌面 GUI 与 `status` 命令在宿主已安装 ChatGPT 时准确展示已安装版本与盘符状态，且提权安装失败时按当前语言配置返回结构化本地化错误。

## Impact

- **核心与 Windows 原生层**：`crates/chatgpt-core/src/platform.rs`、`crates/chatgpt-win/src/native.rs`、`crates/chatgpt-win/src/protocol.rs`、`crates/chatgpt-win/src/elevation.rs`。
- **宿主入口层**：`src-tauri/src/commands.rs`、`src-tauri/src/cli.rs`。
- **自动化测试与实机验证**：`crates/chatgpt-core/tests/core_contracts.rs`、`crates/chatgpt-win/tests/win_protocol.rs`，以及本机真实下载 / 卸载 / 安装全流程实测。
