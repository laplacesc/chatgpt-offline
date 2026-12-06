# Spec Delta

## ADDED Requirements

### Requirement: Embedded frontend assets in standalone portable release builds
Standalone release builds of the portable executable SHALL embed and serve the compiled desktop frontend assets through the application's built-in custom protocol without requiring any external or localhost development server.

#### Scenario: Launching standalone release executable without a dev server
- **WHEN** the user launches the release `ChatGPT-Offline.exe` with no arguments on a Windows host where no local development server is listening on port `1420`
- **THEN** the desktop GUI loads the embedded frontend assets directly via the bundled custom protocol and renders the application views without connection errors

#### Scenario: Local development mode opts into live dev server
- **WHEN** a developer builds or runs `src-tauri` with default embedded-asset features disabled for live frontend development
- **THEN** the executable connects to the configured development server URL without breaking release packaging defaults
