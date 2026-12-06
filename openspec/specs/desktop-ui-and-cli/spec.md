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
The executable SHALL expose `status`, `download`, `install`, and `uninstall` subcommands supporting scripted flags (`--arch`, `--out-dir`, `--package`, `--drive`, `--force`, `--skip-provision`, `--remove-user-data`, `--remove-cli-config`, `--clean-firewall`, `--json`, `--lang`) without opening any GUI window.

#### Scenario: Automated batch installation via CLI
- **WHEN** an administrator runs `ChatGPT-Offline.exe install --drive D: --force`
- **THEN** the executable runs headlessly in the console, prints step progress (or JSON events with `--json`), and exits `0` on verified success or non-zero on failure

### Requirement: Accurate theme state display and immediate theme toggling
The desktop GUI SHALL derive the active dark or light appearance from the configured theme mode (`system`, `light`, or `dark`) and the host OS color scheme, display an indicator consistent with the configured and active state, and switch the visible theme immediately on the first toggle click while persisting the selected theme to `config.json` when writable.

#### Scenario: Default system theme on a dark OS
- **WHEN** the application starts with `theme: "system"` on a Windows host using dark mode
- **THEN** the GUI renders in dark mode, the sidebar theme control displays the localized system theme label (`跟随系统` / `System`) rather than Light, and the first click switches immediately to light mode and persists `"light"` to `config.json`

#### Scenario: Default system theme on a light OS
- **WHEN** the application starts with `theme: "system"` on a Windows host using light mode
- **THEN** the GUI renders in light mode, the sidebar theme control displays the localized system theme label (`跟随系统` / `System`), and the first click switches immediately to dark mode and persists `"dark"` to `config.json`

#### Scenario: Live OS theme change while following system
- **WHEN** the configured theme is `"system"` and the host OS color scheme changes between light and dark while the GUI is open
- **THEN** the GUI updates its rendered dark/light classes immediately without requiring an application restart

### Requirement: Localized error reporting for elevated install worker failures
When an installation fails inside the elevated worker process, the worker SHALL format its structured error using the caller's active UI or CLI language (`zh-CN` or `en-US`).

#### Scenario: Elevated install failure under Simplified Chinese locale
- **WHEN** a user running the GUI or CLI in `zh-CN` triggers an elevated install that fails during preflight, deployment, or verification
- **THEN** the returned structured error message and remediation hint are localized in Simplified Chinese
