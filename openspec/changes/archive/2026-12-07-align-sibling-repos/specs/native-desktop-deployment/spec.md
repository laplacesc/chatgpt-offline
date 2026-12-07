# Spec Delta

## ADDED Requirements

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
