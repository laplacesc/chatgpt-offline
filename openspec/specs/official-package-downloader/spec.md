# official-package-downloader Specification

## Purpose

定义从 OpenAI 官方源流式下载 ChatGPT 桌面版安装包与离线授权文件的完整性控制、原子替换机制、本地复用规则及进度与取消语义，防止断线拼接或损坏包污染本地包库。

## Requirements

### Requirement: Official CDN endpoint and target selection
The downloader SHALL fetch `ChatGPT-x64.msix`, `ChatGPT-arm64.msix`, and `ChatGPT-License.xml` from OpenAI's official `persistent.oaistatic.com/codex-app-prod` endpoints, supporting both automatic host-architecture detection and explicit `x64`/`arm64` selection for offline transfer.

#### Scenario: Cross-architecture offline download
- **WHEN** a user on an `x64` machine requests downloading the `arm64` package
- **THEN** the downloader fetches `ChatGPT-arm64.msix` and validates it against the `arm64` architecture expectation

#### Scenario: Unsupported 32-bit host in automatic mode
- **WHEN** automatic architecture detection resolves to `x86`
- **THEN** the downloader aborts immediately with an unsupported architecture error

### Requirement: Atomic temp-directory download without cross-run resume
The downloader SHALL write incoming bytes to an isolated temporary directory without cross-run byte-range resumption, verify expected `Content-Length` (when available from `HEAD`), manifest identity, target architecture, and Authenticode signature before atomically replacing the destination file, and preserve any existing valid local file on failure.

#### Scenario: Interrupted transfer or failed validation leaves existing package intact
- **WHEN** an existing valid `ChatGPT-x64.msix` is present and a forced re-download fails mid-stream or fails size/signature verification
- **THEN** the temporary download directory is cleaned up, the operation returns an error, and the original local `ChatGPT-x64.msix` remains untouched

#### Scenario: Content-Length mismatch after download
- **WHEN** the remote `HEAD` response reports a positive `Content-Length` that differs from the downloaded temporary file size
- **THEN** the downloader rejects the file before signature validation and deletes the temporary artifact

### Requirement: Verified local package reuse
When the destination MSIX already exists and force re-download is not requested, the downloader SHALL reuse the local file only if its size matches the remote `Content-Length` (when known) and it passes full manifest, architecture, and signature verification.

#### Scenario: Corrupted local file of identical size
- **WHEN** a local `ChatGPT-x64.msix` has the exact same byte length as the remote file but fails signature or manifest verification
- **THEN** the downloader refuses to reuse it and performs a fresh full download

#### Scenario: Valid local file with matching size
- **WHEN** a local `ChatGPT-x64.msix` matches the remote byte length and passes full trust verification without `--force`
- **THEN** the downloader reuses the local file and skips re-downloading the MSIX payload

### Requirement: License file atomic refresh and cancellation
The downloader SHALL download `ChatGPT-License.xml` to a temporary file, validate XML structure and `License` root element before replacing the local file, preserve existing valid license files on error, and support user-initiated cancellation with full temporary cleanup.

#### Scenario: User cancels an in-progress download
- **WHEN** the user cancels an active MSIX download from the GUI or interrupts the CLI
- **THEN** the HTTP stream aborts promptly, temporary files are removed, and no partial `.msix` appears in the output directory
