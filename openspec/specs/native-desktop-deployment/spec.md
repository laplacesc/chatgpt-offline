# native-desktop-deployment Specification

## Purpose

定义纯原生 Windows 部署引擎的环境前提检查、按需提权与账户边界校验、MSIX 安装/就地降级/跨盘迁移/整机预置流程，以及彻底卸载和基于 SCM 确认的残留清理契约。

## Requirements

### Requirement: Host prerequisite and target volume validation
The deployment engine SHALL verify Windows 10 Build 19041 or higher, 64-bit (`x64` or `arm64`) CPU architecture, and at least 3 GiB of free space (without rounding up fractional values below 3 GiB) on the target drive, and SHALL validate that any custom install drive is an existing online local fixed NTFS volume.

#### Scenario: Sub-threshold disk space precision
- **WHEN** the target drive has 2.96 GiB of free space
- **THEN** the pre-flight check rejects installation for insufficient disk space

#### Scenario: Invalid or non-NTFS install drive
- **WHEN** the user specifies a network share, FAT32 drive, or arbitrary folder path as the install drive
- **THEN** validation fails with a drive-format error before any deployment starts

### Requirement: On-demand UAC elevation with originating account enforcement
Privileged deployment and cleanup actions triggered from a non-elevated GUI SHALL launch an elevated worker process that verifies the elevated token SID equals the originating user SID before mutating system state, and SHALL report failure if the worker terminates without returning a verified result record.

#### Scenario: Different administrator credentials entered in UAC prompt
- **WHEN** an elevated worker detects that its current user SID differs from the originating user SID passed by the launcher
- **THEN** the worker aborts before modifying packages, volumes, services, or user data and returns an account-mismatch error

#### Scenario: Worker process killed externally before completion
- **WHEN** the elevated worker exits or is terminated without transmitting a valid completion payload over the IPC channel
- **THEN** the launcher reports an unconfirmed task failure rather than assuming success

### Requirement: Safe version transition and in-place downgrade protection
The installer SHALL skip identical-version reinstallation unless forced (while still migrating to a requested target drive), require confirmation before downgrading unless forced, perform downgrades strictly via in-place force-update without pre-uninstalling, and refuse downgrade if the host deployment API does not support in-place downgrade.

#### Scenario: Downgrade attempted without in-place capability
- **WHEN** an older verified MSIX is deployed over a newer installed version and the host deployment API lacks force-update-from-any-version support
- **THEN** installation aborts with an explicit error and leaves the existing installation intact

#### Scenario: Same version installed with a different target drive
- **WHEN** the target version is already installed on `C:` and the user runs install targeting `D:` without `--force`
- **THEN** the engine initializes or locates the `D:` app volume and migrates the existing package to `D:`

### Requirement: Sideloading policy, package deployment, and machine-wide provisioning
When elevated, the installer SHALL ensure trusted sideloading policy is enabled, install the MSIX package for the current user (migrating or targeting the custom NTFS volume when specified), and provision the package machine-wide unless skipped by `--skip-provision`, downgrade mode, or lack of administrator privileges. Choosing a custom install drive or migrating to another drive SHALL NOT skip provisioning, because provisioning with `ChatGPT-License.xml` is what imports the offline license required for app activation.

#### Scenario: Package requires system service without administrator rights
- **WHEN** a non-elevated caller attempts to deploy a package whose manifest declares a `windows.service` extension
- **THEN** deployment stops before calling the Appx API and reports error `0x80073D28`

#### Scenario: Machine-wide provisioning failure does not fail user install
- **WHEN** current-user installation succeeds and verifies, while machine-wide provisioning fails
- **THEN** the engine logs a warning about provisioning failure and reports current-user installation as succeeded

### Requirement: Strict uninstall sequencing and service absence verification
During uninstall, the engine SHALL terminate only processes whose verified executable path resides inside confirmed official `OpenAI.Codex` install roots, remove machine-wide provisioning and packages, confirm zero remaining packages before cleaning `CodexSandboxService.OpenAI.Codex` and execution aliases, and MUST verify service absence via SCM query (`ERROR_SERVICE_DOES_NOT_EXIST` / 1060) rather than treating query failure as absence.

#### Scenario: Process with matching name outside official package root
- **WHEN** a running process named `codex` or `chrome_proxy` has an executable path outside verified `OpenAI.Codex` install roots or an unreadable path
- **THEN** the uninstaller leaves that process running

#### Scenario: Package removal fails during uninstall
- **WHEN** at least one `OpenAI.Codex` package remains installed after package removal attempts
- **THEN** the uninstaller stops before deleting the sandbox service, execution aliases, or user data and exits with failure

#### Scenario: Service marked for deletion or query fails
- **WHEN** service deletion leaves the service pending deletion (`ERROR_SERVICE_MARKED_FOR_DELETE` / 1072) or SCM status cannot be verified as 1060
- **THEN** the uninstaller reports failure so the caller knows a reboot or handle release is required

### Requirement: Opt-in data cleanup and unmanaged firewall preservation
The uninstaller SHALL NOT proactively delete `%LOCALAPPDATA%\OpenAI`, `%LOCALAPPDATA%\Packages\OpenAI.Codex_*`, or `%USERPROFILE%\.codex` unless explicitly requested, SHALL warn that Windows may remove packaged app data during Appx uninstall, and SHALL preserve all existing Windows Firewall rules while printing a compatibility notice if `--clean-firewall` is passed.

#### Scenario: Legacy clean-firewall flag passed
- **WHEN** the user invokes uninstall with `--clean-firewall`
- **THEN** no firewall rules are deleted and the output states that existing rules were preserved because the tool manages no firewall inventory

### Requirement: Non-elevated current-user package and provisioning detection
The deployment engine SHALL detect installed `OpenAI.Codex` packages for the current originating user without requiring Administrator privileges, and SHALL fall back to read-only machine provisioning inspection when non-elevated callers lack permission for `PackageManager::FindProvisionedPackages`.

#### Scenario: Installed Store or sideloaded ChatGPT queried from a non-elevated process
- **WHEN** a non-elevated GUI or `status` command inspects a host where `OpenAI.Codex` is installed for the current user
- **THEN** the returned `installed_packages` includes the installed `OpenAI.Codex` entry with its exact version, full name, and install location

#### Scenario: Elevated inspection falls back across users if current user has none
- **WHEN** an elevated process runs host inspection and finds no `OpenAI.Codex` package under the direct user scope
- **THEN** it may fall back to machine-wide package enumeration to surface remaining installations

### Requirement: Graceful sandbox service stop prior to process termination during uninstall
During uninstall, when `CodexSandboxService.OpenAI.Codex` exists, the elevated engine SHALL attempt to stop the service via Service Control Manager before terminating remaining verified processes inside `OpenAI.Codex` install roots, while still deferring service deletion and `1060` verification until zero packages remain.

#### Scenario: LocalSystem sandbox service is running when uninstall begins
- **WHEN** uninstall runs while `CodexSandboxService.OpenAI.Codex` is running as `LocalSystem` alongside active `ChatGPT.exe` or `codex.exe` processes
- **THEN** the uninstaller stops the service via SCM first, terminates any remaining verified app-root processes, removes all `OpenAI.Codex` packages, and only then deletes the service and verifies SCM query code `1060`

### Requirement: Post-deployment presence verification
After the deployment operation succeeds, the engine SHALL re-query the installed packages and SHALL report failure when the official package is not present, and SHALL include any non-fatal warnings in the result.

#### Scenario: Deployment reports success but package is absent
- **WHEN** `AddPackage` completes without error but the re-query finds no official package
- **THEN** the install fails with an explicit verification error instead of reporting the manifest version as installed

### Requirement: Pre-flight detection of pending deletion and reboot state
Before installing, the engine SHALL detect `CodexSandboxService` marked for deletion (`1072`), an orphan service registry entry, and a blocking Windows Servicing reboot lock, and SHALL surface a reboot-required diagnostic instead of an opaque deployment error. Routine `PendingFileRenameOperations` entries SHALL NOT block installation.

#### Scenario: Service marked for deletion
- **WHEN** the sandbox service query returns error `1072`
- **THEN** installation stops before deployment with a diagnostic that asks for a reboot

### Requirement: Elevation-aware sideloading and downgrade handling
The engine SHALL enable the sideloading policy only when the process is elevated and the policy is off, and SHALL fail with a downgrade-unsupported error when in-place downgrade was requested but `SetForceUpdateFromAnyVersion` fails. Moving a package between volumes SHALL force application shutdown.

#### Scenario: Non-elevated install with sideloading already enabled
- **WHEN** a non-elevated process installs while sideloading is already enabled
- **THEN** no policy write is attempted and installation proceeds

### Requirement: Structured elevated worker errors
Errors produced in the elevated worker SHALL reach the caller as the same structured error (code, message, HRESULT, hint), and an unexpected pipe failure in the worker SHALL end the worker with a failure exit code rather than a panic. The HRESULT `0x80073D28` SHALL only accompany errors that actually require elevation for a packaged service.

#### Scenario: UAC prompt cancelled
- **WHEN** the user cancels the UAC prompt
- **THEN** the error reports elevation was declined and does not carry HRESULT `0x80073D28`
