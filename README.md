# ChatGPT Offline _(chatgpt-offline)_

<p align="center">
  <img src="src-tauri/icons/source/app-icon.svg" width="128" height="128" alt="ChatGPT Offline">
</p>

[![standard-readme compliant](https://img.shields.io/badge/readme%20style-standard-brightgreen.svg)](https://github.com/RichardLitt/standard-readme)

Portable Windows offline installer and manager for ChatGPT Desktop

English | [简体中文](README.zh.md)

A portable offline installer, migration, official package downloader and safe uninstall tool for the ChatGPT desktop app on Windows, built with **Tauri 2 + Rust + native WinRT/Win32 APIs**.

No installation and no PowerShell execution policy setup: extract it to a USB drive or an intranet share and run it. A full command-line (CLI) mode is also included for silent deployment and automated operations.

> **Related project**: Looking for the same kind of portable offline installer for **Claude Desktop**? See the sister project [**Claude Offline**](https://github.com/laplacesc/claude-desktop-offline): a portable single-file tool with the same Tauri 2 + Rust native WinRT/Win32 architecture for offline installation, cross-drive migration, official package download and safe uninstall of Claude Desktop.

## Table of Contents

- [Background](#background)
- [Install](#install)
- [Usage](#usage)
- [Portable directory layout](#portable-directory-layout)
- [Troubleshooting](#troubleshooting)
- [Repository layout](#repository-layout)
- [Maintainers](#maintainers)
- [Contributing](#contributing)
- [License](#license)

## Background

### Core features

- **Truly portable (Portable-First)**: a single `ChatGPT-Offline.exe`. Packages, config and logs are stored next to the program by default (`./pkg`, `./config.json`, `./log`). If the media is read-only (such as a read-only USB drive or optical disc), logs and config automatically fall back to `%TEMP%\ChatGPT-Offline\` with a notice in the UI, without blocking startup. WebView2 browser data always lives in `%TEMP%\ChatGPT-Offline\webview2` and is never written to the portable media.
- **Zero external script dependencies**: pure Rust calling native Windows WinRT/Win32 APIs (`PackageManager`, `WinVerifyTrust`, `CryptQueryObject`, `OpenSCManagerW`, `ShellExecuteExW`), with no more PowerShell 5.1/7 differences, console mojibake or execution policy restrictions.
- **Strict security and trust baseline**:
  - **Pinned publisher signature**: Authenticode must be valid, and the signer `CN`, parsed as an X.500 RDN, must exactly match the official `CN=50BDFD77-8903-4850-9FFE-6E8522F64D5B` (substring forgery is rejected) (`-Force` cannot bypass this).
  - **Secure UAC elevation channel**: UAC is triggered only when deploying the `windows.service` extension or during uninstall cleanup. Communication goes over an SDDL-restricted named pipe with strict verification of `OriginatingUserSid` and the child process exit code; error codes, HRESULTs and hints from the elevated process are passed back to the UI and CLI unchanged.
  - **In-place downgrade without data loss**: deploys in place with `ForceUpdateFromAnyVersion` and never uninstalls the user's existing version when a downgrade fails.
  - **Migration to a custom NTFS drive**: install or migrate to any fixed NTFS drive with `>= 3.00 GiB` free (checked against exact, unrounded bytes). Installing or migrating to the selected drive imports the `ChatGPT-License.xml` offline license through all-user provisioning (without the license, launch fails with `0x80072EE2`).
  - **Precise process and service cleanup**: uninstall only terminates owned processes located inside the verified official install directory; it confirms via SCM `1060` (`ERROR_SERVICE_DOES_NOT_EXIST`) that `CodexSandboxService.OpenAI.Codex` is completely removed. User conversation data (`%LOCALAPPDATA%\OpenAI`) and CLI config (`%USERPROFILE%\.codex`) are kept by default, and firewall rules are not deleted by default.
- **Secure official package downloader**: streams `ChatGPT-<arch>.msix` and `ChatGPT-License.xml` directly from the official OpenAI CDN, with cancellation, a live speed progress bar, a separate temporary staging directory, a 20-second connect timeout, an optional HEAD size precheck (skipped automatically if the server does not support HEAD) and atomic replacement after full signature verification.
- **Bilingual desktop workbench UI and unified icon family**: shares the desktop workbench layout with the sister project `Claude Offline` (**ChatGPT Emerald green `#10A37F` / `#34C39F`**): a global top bar with live host status, a portable mode card pinned in the left sidebar, a window-wide `.msix` / `.msixbundle` drag-and-drop overlay, a fixed bottom action bar and an expandable task progress drawer. Supports live `zh-CN` / `en-US` switching and System/Light/Dark themes, with no external CDN font dependencies. The app icon shares the rounded-square and offline package badge family syntax with `Claude Offline`, embeds a 7-layer 16–256px RGBA ICO and is generated deterministically from SVG source files.

## Install

Download the portable package for your architecture (`chatgpt-offline_<version>_windows_amd64.zip` or `chatgpt-offline_<version>_windows_arm64.zip`) from [GitHub Releases](https://github.com/laplacesc/chatgpt-offline/releases), check it against `chatgpt-offline_<version>_checksums.txt` and extract it. Using the GitHub CLI for x64:

```powershell
gh release download --repo laplacesc/chatgpt-offline --pattern 'chatgpt-offline_*_windows_amd64.zip' --pattern 'chatgpt-offline_*_checksums.txt'
Get-FileHash .\chatgpt-offline_*_windows_amd64.zip -Algorithm SHA256
Expand-Archive (Get-Item .\chatgpt-offline_*_windows_amd64.zip) -DestinationPath .\ChatGPT-Offline
```

### Build from source

Requirements: Windows 10 (19041+) / Windows 11, Rust 1.85+ (MSVC toolchain), Node.js 22+.

```powershell
# 1. Build the frontend static assets
cd ui
npm ci
npm run build
cd ..

# 2. Run the Rust unit and contract tests
cargo test --workspace --locked

# 3. Build the single-file portable executable (x64)
cargo build --release --locked --target x86_64-pc-windows-msvc -p chatgpt-offline
# Output: target\x86_64-pc-windows-msvc\release\ChatGPT-Offline.exe
```

> Note: `src-tauri/Cargo.toml` enables the `custom-protocol` feature by default to embed the `ui/dist` static assets into the single-file portable build (so run `npm --prefix ui run build` first). To debug with frontend hot reload locally, start `npm --prefix ui run dev`, then use `cargo run -p chatgpt-offline --no-default-features` to connect to `http://localhost:1420`.
>
> Icons: after editing `src-tauri/icons/source/*.svg`, run `npm --prefix ui run icons` to regenerate `src-tauri/icons/*` (PNG and ICO), then rebuild.

## Usage

### Graphical interface (GUI)

Double-click `ChatGPT-Offline.exe`. The top status bar shows the installed version, Windows version and architecture, administrator rights, sideloading status and the language/theme switches; the bottom of the left sidebar keeps the portable mode card and the `./pkg` shortcut:

1. **Install & Migrate**: drag a `.msix`/`.msixbundle` package anywhere onto the window or browse for one; the OpenAI Authenticode signature, version relationship (fresh install/upgrade/reinstall/downgrade) and `CodexSandboxService` elevation requirement are checked automatically. Pick the target drive from the fixed NTFS drive cards, which have capacity bars and an "Installed Here" mark (a downgrade must be explicitly confirmed), and follow live progress and `HRESULT` error explanations in the expandable task drawer at the bottom.
2. **Download**: choose the `x64` or `arm64` architecture (the recommended one for this machine is marked) and an output directory. Shows the official CDN source and live download telemetry (downloaded, speed, estimated time remaining, verification phase); after verification it shows the MSIX and `ChatGPT-License.xml` paths and offers one-click "Go to Install".
3. **Uninstall & Cleanup**: a 4-item live inventory at the top shows the MSIX package, all-user provisioning, `CodexSandboxService` and owned running processes (retry is available if detection fails). Separate sections show sensitive data cleanup items that are unchecked by default (the actually detected `%LOCALAPPDATA%\OpenAI` and the `~/.codex` path marked as high risk) and the safety boundary notes.
4. **Logs & Diagnostics**: a full-height two-pane diagnostic workbench. The left pane has file name search and operation type tags (Install/Uninstall/Download); the right pane has `All`/`INFO`/`WARN`/`ERROR` level filters, keyword search in the log body, word wrap, line numbers and level coloring, one-click copy of the log body and the full diagnostic summary, and shortcuts to open `pkg/` and `log/`.

#### Screenshots

| Install & Migrate (Light) | Install & Migrate (Dark) |
|---|---|
| ![Install & Migrate (Light)](docs/screenshots/install.png) | ![Install & Migrate (Dark)](docs/screenshots/install-dark.png) |

| Download | Uninstall & Cleanup |
|---|---|
| ![Download](docs/screenshots/download.png) | ![Uninstall & Cleanup](docs/screenshots/uninstall.png) |

**Run Logs & Diagnostics**

![Run Logs & Diagnostics](docs/screenshots/logs.png)

### CLI

Call the same `ChatGPT-Offline.exe` from PowerShell / CMD (it attaches to the parent console automatically and supports `--json` output):

```powershell
# Show the local environment, install status, drive space and service status
.\ChatGPT-Offline.exe status --json

# Download the official package to the portable ./pkg directory
.\ChatGPT-Offline.exe download --arch x64 --out .\pkg

# Install or migrate to a specific NTFS drive (e.g. D:\)
.\ChatGPT-Offline.exe install --package .\pkg\ChatGPT-x64.msix --drive D

# In-place downgrade or forced reinstall
.\ChatGPT-Offline.exe install --package .\pkg\ChatGPT-x64.msix --allow-downgrade

# Safe uninstall (keeps user data and firewall rules by default)
.\ChatGPT-Offline.exe uninstall --force

# Full uninstall, also removing user data and CLI config
.\ChatGPT-Offline.exe uninstall --force --remove-user-data --remove-cli-config
```

## Portable directory layout

```text
ChatGPT-Offline-portable/
├── ChatGPT-Offline.exe   # Main program (no arguments starts the GUI, a subcommand runs the CLI)
├── pkg/                  # Offline package directory (auto-scans ChatGPT-<arch>.msix and License XML)
│   └── ChatGPT-License.xml
├── log/                  # Timestamped diagnostic log for each install/uninstall
└── config.json           # Portable preferences (language, theme, default drive and architecture)
```

## Troubleshooting

- **`0x80073D28` / service elevation failed**: the ChatGPT manifest declares `CodexSandboxService` (`windows.service`), which must be deployed with administrator rights; make sure you allowed elevation in the UAC prompt. Cancelling UAC shows "Administrator privilege required", but without this HRESULT.
- **Service status `1072` (Marked for Delete), leftover service registry entries or a pending Windows reboot**: the old `CodexSandboxService` has not been fully deleted yet, or Windows Servicing (`RebootPending` / `RebootRequired`) is waiting for a reboot. Installation stops before deployment with `DEPLOY_REBOOT_REQUIRED`; reboot Windows first, then install again. Ordinary `PendingFileRenameOperations` do not block installation.
- **`0x80073D02` / files in use**: close all ChatGPT / Codex windows and tray processes, then retry.
- **`0x80073D06` / a higher version is already installed**: to install an older version, check the in-place downgrade option or add `--allow-downgrade` in the CLI; if the system does not support in-place downgrade (`DEPLOY_DOWNGRADE_UNSUPPORTED`), uninstall first and then install.
- **`DEPLOY_UNVERIFIED` / package not found after deployment**: Windows reported a successful deployment but `OpenAI.Codex` could not be queried afterwards; reboot and retry, and check the install log under `log/`.
- **`0x80073CF9` / not enough space on the system or target drive**: the target fixed NTFS partition needs at least `3 GiB` (`3,221,225,472` bytes) free.
- **Running from read-only media**: when the directory containing `ChatGPT-Offline.exe` is not writable, `pkg/` is still read from next to the executable, and logs and config are written to `%TEMP%\ChatGPT-Offline\` automatically.

## Repository layout

```text
├── crates/
│   ├── chatgpt-core/   # Pure Rust domain logic (portable paths, MSIX parsing and trust policy, downloader, state machine, error codes)
│   └── chatgpt-win/    # Native Windows WinRT/Win32 adapter layer and SDDL named pipe UAC elevation worker
├── src-tauri/          # Tauri 2 desktop host, IPC commands and clap CLI entry point
├── ui/                 # React 19 + TypeScript + Tailwind v4 desktop workbench frontend (offline CSP with no external links)
└── .github/workflows/  # Windows x64 / arm64 automated test and portable package build/release pipeline
```

## Maintainers

[@laplacesc](https://github.com/laplacesc)

## Contributing

Ask questions in [GitHub issues](https://github.com/laplacesc/chatgpt-offline/issues). Pull requests are accepted; CI builds the frontend, runs `cargo test --workspace --locked` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, and builds the x64 and arm64 executables.

## License

[MIT](LICENSE) © laplacesc
