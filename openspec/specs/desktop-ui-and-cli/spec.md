# desktop-ui-and-cli Specification

## Purpose

定义基于 Stitch 设计的四视图便携桌面界面交互契约与双模式静默命令行接口规范，覆盖实时进度反馈、错误码解析、安装文件拖放、中英双语切换与自动化装机参数。

## Requirements

### Requirement: Four-view desktop navigation and live environment header
The desktop GUI SHALL provide a top status bar displaying host OS build, architecture, privilege status, and installed ChatGPT state alongside a four-view sidebar navigation (`Install / Migrate`, `Download`, `Uninstall / Cleanup`, `Logs / Diagnostics`).

#### Scenario: Startup environment inspection in GUI
- **WHEN** the user opens the GUI
- **THEN** the top status bar and Install view automatically reflect detected host readiness, any installed `OpenAI.Codex` version/location, and any valid `.msix` found in `pkg/`

### Requirement: Drag-and-drop MSIX selection and real-time progress streaming
The Install view SHALL allow selecting an `.msix` file via file picker or drag-and-drop, display parsed package identity/version/architecture and Authenticode signature status before deployment, and render real-time step progress and human-readable Appx error explanations (`0x80073CF3`..`0x80070005`).

#### Scenario: Dropping a mismatched or unsigned MSIX onto the Install view
- **WHEN** the user drops an `.msix` file with an invalid signature or wrong CPU architecture onto the Install view
- **THEN** the package card immediately surfaces the verification failure reason and disables the install action until a valid package is chosen

### Requirement: Dedicated Download, Uninstall, and Diagnostics views
The Download view SHALL support architecture selection, byte/percentage progress, and cancellation; the Uninstall view SHALL display pre-uninstall inventory and opt-in checkboxes for user data and `~/.codex`; and the Logs view SHALL browse historical run logs, export diagnostic summaries, and open `pkg/` or `log/`.

#### Scenario: Opt-in cleanup warnings in Uninstall view
- **WHEN** the user navigates to the Uninstall view
- **THEN** user data and `~/.codex` cleanup checkboxes default to unchecked, and a visible notice states that Windows may still remove packaged app data and that firewall rules are never auto-deleted

### Requirement: Live bilingual switching between Simplified Chinese and English
The GUI SHALL provide an immediate language toggle between `简体中文` (`zh-CN`) and `English` (`en-US`) that updates all navigation labels, status badges, step logs, and translated Appx error descriptions without requiring an application restart.

#### Scenario: Toggling language mid-session
- **WHEN** the user switches the language toggle from `zh-CN` to `en-US`
- **THEN** all visible UI text updates immediately to English and persists to `config.json` when writable

### Requirement: Headless CLI subcommands for automated provisioning
The executable SHALL expose `status`, `download`, `install`, and `uninstall` subcommands supporting scripted flags (`--arch`, `--out`, `--package`, `--drive`, `--force`, `--skip-provision`, `--allow-downgrade`, `--remove-user-data`, `--remove-cli-config`, `--clean-firewall`, `--json`) without opening any GUI window, and SHALL report failed commands with `--json` as a structured object that preserves the error code, message, HRESULT and hint, including errors raised inside the elevated worker.

#### Scenario: Automated batch installation via CLI
- **WHEN** an administrator runs `ChatGPT-Offline.exe install --drive D: --force`
- **THEN** the executable runs headlessly in the console, prints step progress (or JSON events with `--json`), and exits `0` on verified success or non-zero on failure

#### Scenario: Elevated worker failure keeps structure
- **WHEN** an install fails inside the elevated worker with a known HRESULT
- **THEN** the CLI JSON error and the GUI error card carry the same code, HRESULT and hint that the worker produced

### Requirement: Accurate theme state display and immediate theme toggling
The desktop GUI SHALL offer a three-way theme selector (`system`, `light`, `dark`) that derives the active appearance from the selected mode and the host OS color scheme, marks the selected mode, applies the choice immediately, and persists it to `config.json` when writable.

#### Scenario: Default system theme on a dark OS
- **WHEN** the application starts with `theme: "system"` on a Windows host using dark mode
- **THEN** the GUI renders in dark mode and the `system` option is marked selected

#### Scenario: Choosing a theme explicitly
- **WHEN** the user selects `light` while the OS is in dark mode
- **THEN** the GUI switches to light immediately and persists `"light"` to `config.json`

#### Scenario: Returning to system theme
- **WHEN** the user selects `system` after having chosen `dark`
- **THEN** the GUI follows the OS color scheme again, including live OS changes while the GUI is open

#### Scenario: Default system theme on a light OS
- **WHEN** the application starts with `theme: "system"` on a Windows host using light mode
- **THEN** the GUI renders in light mode and the `system` option is marked selected

#### Scenario: Live OS theme change while following system
- **WHEN** the configured theme is `"system"` and the host OS color scheme changes between light and dark while the GUI is open
- **THEN** the GUI updates its rendered dark/light classes immediately without requiring an application restart

### Requirement: Localized error reporting for elevated install worker failures
When an installation fails inside the elevated worker process, the worker SHALL format its structured error using the caller's active UI or CLI language (`zh-CN` or `en-US`).

#### Scenario: Elevated install failure under Simplified Chinese locale
- **WHEN** a user running the GUI or CLI in `zh-CN` triggers an elevated install that fails during preflight, deployment, or verification
- **THEN** the returned structured error message and remediation hint are localized in Simplified Chinese

### Requirement: Persistent workbench shell and environment header
The desktop GUI SHALL render a fixed top bar with the brand mark, installed version, Windows build and architecture, privilege and sideloading states, language control and theme control, plus a left navigation rail for the four views whose footer shows portable mode and `pkg/` status with an action to open `pkg/`.

#### Scenario: Standard user launches the GUI
- **WHEN** the GUI is launched without elevation
- **THEN** the top bar shows a non-elevated privilege state and the rail footer shows portable mode and package status

### Requirement: NTFS drive capacity cards
The Install view SHALL list only fixed drives as cards with file system badge, usage bar, free and total space and an installed-here marker, SHALL disable drives that are not NTFS or have less than `3 GiB` free while showing the reason, and SHALL NOT invent a drive when none is reported.

#### Scenario: Ineligible drive
- **WHEN** a FAT32 drive and an NTFS drive with enough space are present
- **THEN** the FAT32 card is disabled with its reason and the default selection is the eligible drive

### Requirement: Bottom action bar and task progress drawer
The Install, Download and Uninstall views SHALL keep a bottom action bar with a summary and primary action, and an expandable drawer that keeps the step log and final outcome of the running or last job, including structured error code, HRESULT and hint. Progress events SHALL be shown only in the view of the operation that emitted them.

#### Scenario: Progress during an install while viewing Uninstall
- **WHEN** an install is emitting progress and the user opens the Uninstall view
- **THEN** no install steps appear in the Uninstall view and returning to Install shows the full step log

### Requirement: Explicit downgrade confirmation
Installing a lower version SHALL require the explicit downgrade confirmation option regardless of the force option.

#### Scenario: Downgrade with force only
- **WHEN** the selected package is older than the installed one and only force is enabled
- **THEN** the primary install action stays disabled until downgrade confirmation is checked

### Requirement: Download telemetry and uninstall inventory feedback
The Download view SHALL show resolved version, percentage, transferred and total bytes, speed, ETA and verification phase, and its error card SHALL include hint and HRESULT. The Uninstall view SHALL show a localized error banner with retry when inventory detection fails and SHALL render each cleanup checkbox once.

#### Scenario: Inventory detection fails
- **WHEN** the uninstall inventory IPC call rejects
- **THEN** the view leaves the loading state, shows an error banner and keeps Refresh enabled

### Requirement: Logs and diagnostics workbench
The Logs view SHALL provide a searchable list of log files tagged by operation, and a viewer with level filter, content search, word wrap, line numbers, level highlighting, copy content, copy diagnostic summary, refresh, and buttons to open `pkg/` and `log/`.

#### Scenario: Filtering warnings
- **WHEN** the user selects a log and filters by `WARN`
- **THEN** only warning lines remain visible with line numbers preserved
