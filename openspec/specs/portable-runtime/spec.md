# portable-runtime Specification

## Purpose

定义单文件便携应用的运行目录解析、本地状态持久化、只读介质安全回退、系统运行时缺失引导以及双语首选项管理行为，确保程序在离线与受限环境中免安装稳定运行。

## Requirements

### Requirement: Portable directory resolution and read-only fallback
The application SHALL store and resolve its package directory (`pkg/`), log directory (`log/`), and configuration file (`config.json`) adjacent to the executable path by default, and SHALL fall back to a writable temporary directory for logs and runtime cache without crashing when the executable directory is read-only.

#### Scenario: Writable executable directory
- **WHEN** the application starts from a writable local folder or USB drive
- **THEN** it resolves `pkg/`, `log/`, and `config.json` in the same directory as the executable

#### Scenario: Read-only launch media
- **WHEN** the application starts from a read-only folder or write-protected media
- **THEN** it keeps reading `pkg/` from the executable directory, redirects `log/` and temporary runtime files to a writable temporary directory, and displays a non-blocking warning

### Requirement: Dual-mode entry dispatch
The single executable SHALL launch the desktop GUI when invoked with no operational arguments, execute headless command-line workflows when invoked with CLI subcommands, and execute elevated privileged operations when invoked with the internal worker mode flag.

#### Scenario: Double-click or empty argument launch
- **WHEN** the user launches the executable with no arguments
- **THEN** the application starts the desktop graphical user interface

#### Scenario: Headless CLI invocation
- **WHEN** the user invokes the executable with a CLI subcommand such as `status`, `download`, `install`, or `uninstall`
- **THEN** the application executes without opening a GUI window and exits with a deterministic status code

### Requirement: Missing WebView2 runtime handling
When launched in GUI mode on a system lacking a usable WebView2 Runtime, the application SHALL display a native system dialog guiding offline WebView2 installation and informing the user that CLI mode remains available without WebView2.

#### Scenario: GUI launch without WebView2 Runtime
- **WHEN** the user launches the GUI on a Windows 10 host where WebView2 Runtime is missing
- **THEN** the application presents a native error dialog with offline WebView2 guidance and CLI usage instructions instead of crashing silently

#### Scenario: CLI launch without WebView2 Runtime
- **WHEN** the user invokes any CLI subcommand on a host lacking WebView2 Runtime
- **THEN** the application executes the requested CLI command normally without requiring WebView2

### Requirement: Structured log creation integrity
The application SHALL create a timestamped UTF-8 log file per operation in the resolved log directory and MUST NOT report a log file path if directory or file creation fails.

#### Scenario: Log directory is blocked by a regular file
- **WHEN** log initialization runs while the target `log` path is occupied by an existing file or unwritable
- **THEN** the application records a warning, continues the operation if possible, and leaves the log path unset rather than returning a nonexistent path

### Requirement: Portable bilingual preference persistence
The application SHALL persist the user's interface language and theme preferences in the portable `config.json`, defaulting to `zh-CN` and `system` if no valid preference exists. When the executable directory is read-only, the configuration SHALL be saved to the writable fallback directory and save errors SHALL be reported to the caller. Saving SHALL replace the file atomically so a crash cannot leave no configuration.

#### Scenario: Switching and reloading language preference
- **WHEN** the user switches the interface language to English in a writable portable directory and restarts the application
- **THEN** the application loads `en-US` from `config.json` and renders the interface in English on startup

#### Scenario: Preference change on read-only media
- **WHEN** the user changes the theme while running from read-only media
- **THEN** the preference is written to the fallback configuration path and loaded on the next start

### Requirement: Embedded frontend assets in standalone portable release builds
Standalone release builds of the portable executable SHALL embed and serve the compiled desktop frontend assets through the application's built-in custom protocol without requiring any external or localhost development server.

#### Scenario: Launching standalone release executable without a dev server
- **WHEN** the user launches the release `ChatGPT-Offline.exe` with no arguments on a Windows host where no local development server is listening on port `1420`
- **THEN** the desktop GUI loads the embedded frontend assets directly via the bundled custom protocol and renders the application views without connection errors

#### Scenario: Local development mode opts into live dev server
- **WHEN** a developer builds or runs `src-tauri` with default embedded-asset features disabled for live frontend development
- **THEN** the executable connects to the configured development server URL without breaking release packaging defaults

### Requirement: Log reading confined to the log directory
The GUI log reader SHALL accept only a bare log file name, SHALL reject names containing path separators or `..`, and SHALL resolve the file inside the resolved log directory.

#### Scenario: Path traversal attempt
- **WHEN** the frontend requests a log named `..\..\Windows\win.ini`
- **THEN** the request is rejected with an error and no file outside the log directory is read

### Requirement: WebView2 profile kept off the portable medium
The WebView2 user data folder SHALL live in the temporary runtime directory and not next to the executable. A pre-configured `WEBVIEW2_USER_DATA_FOLDER` SHALL be preserved.

#### Scenario: Running from a USB drive
- **WHEN** the GUI starts from a writable USB drive
- **THEN** no WebView2 profile files are created in the executable directory
