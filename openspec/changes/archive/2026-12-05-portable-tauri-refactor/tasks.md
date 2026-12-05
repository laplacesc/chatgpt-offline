# Tasks

## 1. Workspace & Portable Foundation

- [x] 1.1 Initialize Cargo workspace (`Cargo.toml`, `crates/chatgpt-core`, `crates/chatgpt-win`, `src-tauri`) and frontend workspace (`ui/` with Vite + TypeScript)
- [x] 1.2 Implement portable path resolution in `chatgpt-core` (`pkg/`, `log/`, `config.json` adjacent to executable with read-only media fallback to temp directory and non-blocking warning)
- [x] 1.3 Implement portable `config.json` persistence (`zh-CN` / `en-US` language preference and theme mode) and structured per-run UTF-8 logger (returning `None` rather than a fictitious path on log creation failure)
- [x] 1.4 Implement shared bilingual (`zh-CN` / `en-US`) message catalog and Appx HRESULT error code explainer (`0x80073CF3`..`0x80070005`) in `chatgpt-core`

## 2. MSIX Package Trust & Official Downloader (`chatgpt-core`)

- [x] 2.1 Implement MSIX ZIP reader and `AppxManifest.xml` parser (`zip` + `quick-xml`) extracting identity name, version, processor architecture, publisher, display name, and `windows.service` requirement
- [x] 2.2 Implement `pkg/` package discovery (`ChatGPT-<arch>.msix` priority, fallback to newest `.msix`), minimum 100 MiB size check, official `OpenAI.Codex` / `CN=50BDFD77-8903-4850-9FFE-6E8522F64D5B` pinning, and offline `ChatGPT-License.xml` (`License` root) validator
- [x] 2.3 Implement native streaming downloader (`reqwest` with system TLS / proxy support and cancellation token) for `ChatGPT-x64.msix`, `ChatGPT-arm64.msix`, and `ChatGPT-License.xml`
- [x] 2.4 Implement `HEAD` `Content-Length` precheck, isolated temp-directory download without cross-run resume, verified local reuse, and atomic swap preserving existing valid files on failure

## 3. Core Deployment & Uninstall State Machines (`chatgpt-core`)

- [x] 3.1 Define `PlatformAdapter` trait abstracting OS build/arch, disk space/NTFS checks, Authenticode signature verification, Appx PackageManager, DISM provisioning, Registry sideloading, process enumeration/termination, and SCM service queries
- [x] 3.2 Implement install/upgrade/downgrade/migrate state machine (2.96 GiB unrounded threshold check, NTFS fixed-drive validation, identical-version drive migration, in-place downgrade without uninstall fallback, `0x80073D28` service privilege guard, non-fatal provisioning fallback)
- [x] 3.3 Implement uninstall & cleanup state machine (verified official install-root process ownership filter, package removal verification before service/alias cleanup, SCM `1060` absence requirement, opt-in user data and `~/.codex` cleanup, unmanaged firewall preservation notice)
- [x] 3.4 Port all legacy contract and security regression tests from `tests/*.ps1` to `chatgpt-core` unit and mock-adapter integration tests (`cargo test`)

## 4. Native Windows Engine & On-Demand UAC Worker (`chatgpt-win`)

- [x] 4.1 Implement Windows host inspection (`RtlGetVersion`, `GetNativeSystemInfo`/`IsWow64Process2`, `GetDriveTypeW`, `GetVolumeInformationW`, `GetDiskFreeSpaceExW`) and Authenticode verification (`WinVerifyTrust` + certificate subject extraction)
- [x] 4.2 Implement WinRT `PackageManager` integration (query packages, install with `ForceApplicationShutdown`/`ForceUpdateFromAnyVersion` and async progress callbacks, `FindPackageVolumes`, `AddPackageVolumeAsync`, `MovePackageToVolumeAsync`, `RemovePackageAsync`)
- [x] 4.3 Implement dynamic `dismapi.dll` FFI for machine-wide provisioned Appx query/add/remove and Registry `AllowAllTrustedApps` sideloading unlock
- [x] 4.4 Implement `TlHelp32` + `QueryFullProcessImageNameW` safe process termination and native SCM service stop/delete/query (`ERROR_SERVICE_DOES_NOT_EXIST` 1060 vs `ERROR_SERVICE_MARKED_FOR_DELETE` 1072)
- [x] 4.5 Implement Named Pipe IPC server/client and `ShellExecuteW("runas")` `--worker` elevation with `OriginatingUserSid` verification, NDJSON progress streaming, and child exit-code reconciliation
- [x] 4.6 Implement WebView2 Runtime presence check and native Win32 fallback dialog (`TaskDialogIndirect` / `MessageBoxW`) with offline WebView2 link and CLI usage hint

## 5. Stitch UI Design & Tauri Frontend (`ui/`)

- [x] 5.1 Create Stitch project and design system (modern Windows minimal utility style, light/dark theme tokens, 920x620 desktop layout) and generate the 4 views (`Install & Migrate`, `Download`, `Uninstall & Cleanup`, `Logs & Diagnostics`) via Stitch MCP
- [x] 5.2 Export Stitch HTML/CSS artifacts into `ui/` and structure modular TypeScript views, shared environment header, step timeline, and live `zh-CN` / `en-US` i18n switcher
- [x] 5.3 Wire `Install & Migrate` view to Tauri commands/events: drag-and-drop `.msix` inspection, signature/identity badge, NTFS drive selector, provisioning toggle, downgrade confirmation modal, real-time step progress, and Appx error guidance
- [x] 5.4 Wire `Download`, `Uninstall & Cleanup`, and `Logs & Diagnostics` views: architecture selector + speed/cancel controls, pre-uninstall inventory + opt-in warnings, and log viewer + copy diagnostic summary + open `pkg/`/`log/`

## 6. Dual-Mode Entry, CI & Legacy Cleanup

- [x] 6.1 Implement `src-tauri` single-binary entry dispatching: no-arg Tauri 2 GUI (with WebView2 precheck and portable UDF path), `--worker` elevated pipe worker, and `clap` headless CLI (`status`, `download`, `install`, `uninstall` with `AttachConsole` and `--json` output)
- [x] 6.2 Configure Tauri 2 release profile (`lto`, `strip`, embedded dist) to emit standalone portable `ChatGPT-Offline.exe` for `x64` and `arm64`
- [x] 6.3 Replace `.github/workflows/windows-tests.yml` with Cargo test suite (`chatgpt-core` + `chatgpt-win` compilation/tests) and Windows `x64`/`arm64` portable executable build workflow
- [x] 6.4 Remove legacy `.bat` launchers, `scripts/*.ps1`, and `tests/*.ps1`, and rewrite `README.md` for the portable GUI/CLI executable
