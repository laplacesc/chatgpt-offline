# Design

## Context

动机参见 `proposal.md`。本机实测确认：
1. `crates/chatgpt-win/src/native.rs:634-658` 中 `find_installed_packages()` 直接调用 `PackageManager::FindPackagesByPackageFamilyName` 与 `FindPackagesByNamePublisher`。Windows Runtime 对这两个全用户枚举接口要求管理员权限，普通便携非提权进程调用时固定返回 `E_ACCESSDENIED (0x80070005)`，代码以 `if let Ok(...)` 忽略后返回空列表。
2. `crates/chatgpt-win/src/native.rs:660-679` 中 `find_provisioned_packages()` 调用 `PackageManager::FindProvisionedPackages()`，在非提权进程下同样返回 `0x80070005`；但注册表 `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Applications` 对普通用户可读。
3. 真实环境 `CodexSandboxService.OpenAI.Codex` 以 `LocalSystem` 运行。`execute_uninstall` Step 1 尚未通过 SCM 停止服务就直接遍历并 `TerminateProcess` 安装目录内所有进程，可能在提权无 `SeDebugPrivilege` 或有恢复策略时失败/重启。
4. `WorkerCommand::Install`（`crates/chatgpt-win/src/protocol.rs:11-13`）未携带 `lang: Language`，`serve_elevated_worker` 第 265 行硬编码 `Language::EnUs`。

## Goals / Non-Goals

**Goals:**
- 非提权 GUI 与 `status` 在本机已安装 Store/侧载 `OpenAI.Codex` 时准确返回已安装信息与预置状态。
- 卸载流程先通过 SCM 优雅停止沙盒服务再强杀残留应用进程，同时保持包移除校验后置 `DeleteService` 与 `1060` 核验契约。
- 提权安装错误遵守调用方 `lang` 设置。
- 新增单元测试后在真实 Windows 主机上完成下载、检测、卸载、重装实测验证。

**Non-Goals:**
- 不在探索/规划阶段之外引入第三方 Windows API crate；继续使用现有 `windows` 0.58 + `winreg` 能力（注意 `crates/chatgpt-win/Cargo.toml` 已直接依赖 `windows` Win32 Registry API，无需额外依赖）。
- 不卸载用户的 `OpenAI.CodexPrimaryRuntime.*` 开发运行时包，也不默认删除 `%LOCALAPPDATA%\OpenAI` 与 `~/.codex`。

## Decisions

### 1. 当前用户作用域优先 + 提权全用户回退的包检测

- **决策**：在 `WindowsPlatform::find_installed_packages()` 中：
  1. 优先使用 `pm.FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &HSTRING::from(APP_FAMILY_NAME))`（空 SID 表示当前用户，非提权完全可用）；若为空，再试 `pm.FindPackagesByUserSecurityIdNamePublisher(&HSTRING::new(), &HSTRING::from(APP_PACKAGE_NAME), &HSTRING::from(APP_PUBLISHER))`。
  2. 若仍为空且当前进程已提权（`query_current_process_identity()` 返回 `is_elevated == true`），再回退到 `FindPackagesByPackageFamilyName` / `FindPackagesByNamePublisher` 捕获跨用户残留安装。
  3. 按 `full_name` 去重。
- **理由**：`&HSTRING::new()`（空串）在 WinRT `PackageManager` 中语义为当前调用用户的安全上下文，无需管理员权限即可精确查出 Store 版和侧载版 `OpenAI.Codex`；在 `--elevated-worker` 中因已强校验 `actual_sid == expected_sid`，依然命中使用者本人的安装。

### 2. 非提权预置包探测的只读注册表回退

- **决策**：在 `WindowsPlatform::find_provisioned_packages()` 中，若 `pm.FindProvisionedPackages()` 成功（提权状态）则直接使用其结果；若失败（非提权 `0x80070005`），则打开 `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Applications` 并枚举子键名（如 `OpenAI.Codex_<version>_...`），匹配以 `OpenAI.Codex_` 开头或精确等于 `OpenAI.Codex` 的条目并收集到结果中。
- **理由**：无需高权限即可让 `HostStatus.provisioned_present` 和卸载前清单准确反映整机预置状态；而实际 `add_provisioned_package` / `remove_provisioned_package` 仍只在提权后执行。

### 3. 卸载 Step 1 前优雅停止服务（`PlatformAdapter::stop_service`）

- **决策**：
  - 在 `PlatformAdapter` trait 新增 `fn stop_service(&self, service_name: &str) -> Result<(), AppError>`（`WindowsPlatform` 通过 `OpenSCManagerW` + `OpenServiceW(SERVICE_QUERY_STATUS | SERVICE_STOP)` + `ControlService(SERVICE_CONTROL_STOP)` 轮询等待 `SERVICE_STOPPED` 最多 10 秒，服务不存在 `1060` 时返回 `Ok(())`；`NonWindowsStub` 与 `MockPlatform` 同步实现）。
  - 在 `execute_uninstall` 中，当 `status.service_status.exists` 时，在 Step 1 遍历 `terminate_process` 之前先调用 `let _ = adapter.stop_service(APP_SERVICE_NAME);`（若仅停止失败不提前阻断，后续 `terminate_process` 与 Step 4 `stop_and_delete_service` 仍会兜底并由 `1060` 严格验收）。
  - 为避免 `LocalSystem` 服务进程或竞态导致 `stop_service` 后进程残留句柄尚未彻底退出，可跳过已经在 `stop_service` 成功停止后的延迟等待（最长 wait loop 内等待 `SERVICE_STOPPED` 后再列举进程）。
- **理由**：`SERVICE_CONTROL_STOP` 通过 SCM 合法通知 `LocalSystem` 服务进程退出，不会触发 `OpenProcess(PROCESS_TERMINATE)` 对系统账号的权限问题，也不会触发服务恢复重启；同时 `DeleteService` 仍严格保持在 `remaining.is_empty()` 之后，完全满足既有的 `native-desktop-deployment` 卸载顺序规范。

### 4. `WorkerCommand::Install` 透传 `lang`

- **决策**：在 `WorkerCommand::Install` 增加 `#[serde(default)] lang: Language`（`Language` 需确认是否实现 `Default`；若无则可不加 `default` 直接在全部发送端传入 `lang`，发送端仅有 `src-tauri/src/commands.rs` 与 `src-tauri/src/cli.rs` 两处）。同时在 `serve_elevated_worker` 使用该 `lang` 格式化 `AppError::to_structured(lang)`。

## Risks / Trade-offs

- **本机 Store 版 ChatGPT 在真实卸载/重装实测中的状态变化**：本机目前安装的是 Store 版 `OpenAI.Codex_26.1201.5006.0_x64__2p2nqsd0c76g0`。执行真实卸载后，再用官方下载的 `ChatGPT-x64.msix` 重装，本机将切换为官方离线签名包版本（可能与 Store 版版本一致或更高/更低），用户登录态或 Store 沙盒 `LocalState` 可能受 Windows Appx 卸载影响；`%LOCALAPPDATA%\OpenAI` 与 `~/.codex` 因不勾选清理选项而保持不动。
- **UAC 交互提示**：真实安装/卸载测试中会弹出一次或两次 Windows UAC 提权确认对话框，需要交互确认（或若从已提权终端运行则会走非提权校验分支还是直接提权分支，实测时我们从普通进程触发 UAC 并配合 GUI/CLI 实测）。
