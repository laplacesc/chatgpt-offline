# Spec Delta

## ADDED Requirements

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
