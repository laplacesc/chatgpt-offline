# Tasks

## 1. Non-Elevated Package & Provisioning Detection

- [x] 1.1 Update `WindowsPlatform::find_installed_packages` in `crates/chatgpt-win/src/native.rs` to query current-user scope first via `FindPackagesByUserSecurityIdPackageFamilyName` and `FindPackagesByUserSecurityIdNamePublisher` (`&HSTRING::new()`), falling back to machine-wide `FindPackagesByPackageFamilyName` / `FindPackagesByNamePublisher` only when elevated
- [x] 1.2 Update `WindowsPlatform::find_provisioned_packages` in `crates/chatgpt-win/src/native.rs` to fall back to read-only registry inspection under `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Applications` when non-elevated `FindProvisionedPackages()` fails

## 2. Uninstall Service Stop Ordering & Worker Language

- [x] 2.1 Add `PlatformAdapter::stop_service` to `crates/chatgpt-core/src/platform.rs`, `crates/chatgpt-win/src/native.rs`, `crates/chatgpt-win/src/fallback.rs`, and `crates/chatgpt-core/tests/core_contracts.rs`, and invoke it before Step 1 process termination in `execute_uninstall` when the sandbox service exists (retaining `DeleteService` and `1060` verification after package removal)
- [x] 2.2 Add `lang: Language` to `WorkerCommand::Install` in `crates/chatgpt-win/src/protocol.rs`, update callers in `src-tauri/src/commands.rs` and `src-tauri/src/cli.rs`, and format elevated install errors with `lang` in `crates/chatgpt-win/src/elevation.rs`

## 3. Unit Tests & Full Real-Host Verification

- [x] 3.1 Add contract tests covering `stop_service` before process termination in `crates/chatgpt-core/tests/core_contracts.rs` and `WorkerCommand::Install` language propagation in `crates/chatgpt-win/tests/win_protocol.rs`
- [x] 3.2 Run `npm --prefix ui run build`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo build --release --manifest-path src-tauri/Cargo.toml --locked`
- [x] 3.3 Execute end-to-end real-host verification using the release binary: confirm non-elevated `status --json` and GUI both detect installed `OpenAI.Codex`, download official `ChatGPT-x64.msix` + `ChatGPT-License.xml`, perform a real elevated uninstall (verifying `0` packages and SCM `1060`), and perform a real elevated offline install (verifying `OpenAI.Codex` and `CodexSandboxService.OpenAI.Codex` restore cleanly)
