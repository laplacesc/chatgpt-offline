# ChatGPT Offline _(chatgpt-offline)_

<p align="center">
  <img src="src-tauri/icons/source/app-icon.svg" width="128" height="128" alt="ChatGPT Offline">
</p>

[![standard-readme compliant](https://img.shields.io/badge/readme%20style-standard-brightgreen.svg)](https://github.com/RichardLitt/standard-readme)

ChatGPT Desktop 的 Windows 便携版离线安装与管理工具

[English](README.md) | 简体中文

一个基于 **Tauri 2 + Rust + WinRT/Win32 原生 API** 构建的 Windows 便携版 ChatGPT 桌面端离线安装、迁移、官方包下载与安全卸载工具。

无需安装、无需配置 PowerShell 执行策略，解压即可放进 U 盘或内网共享目录直接运行；同时保留完整的命令行（CLI）模式，方便静默部署与自动化运维。

> **相关项目**：需要 **Claude Desktop** 同款便携离线安装器？欢迎查看姊妹项目 [**Claude Offline**](https://github.com/laplacesc/claude-desktop-offline) —— 同样基于 Tauri 2 + Rust 原生 WinRT/Win32 架构的绿色单文件 Claude Desktop 离线安装、跨盘迁移、官方包下载与安全卸载工具。

## 目录

- [背景](#背景)
- [安装](#安装)
- [使用](#使用)
- [便携目录结构](#便携目录结构)
- [常见问题排查](#常见问题排查)
- [仓库架构](#仓库架构)
- [维护者](#维护者)
- [贡献](#贡献)
- [许可证](#许可证)

## 背景

### 核心特性

- **真正便携（Portable-First）**：单文件 `ChatGPT-Offline.exe`，安装包、配置、日志默认存储在程序同级目录（`./pkg`、`./config.json`、`./log`）；若所在介质只读（如只读 U 盘或光盘），日志与配置自动降级到 `%TEMP%\ChatGPT-Offline\` 并在界面提示，不阻塞启动。WebView2 浏览器数据始终放在 `%TEMP%\ChatGPT-Offline\webview2`，不会写入便携介质。
- **零外部脚本依赖**：纯 Rust 调用 Windows 原生 WinRT/Win32 API（`PackageManager`、`WinVerifyTrust`、`CryptQueryObject`、`OpenSCManagerW`、`ShellExecuteExW`），彻底告别 PowerShell 5.1/7 差异、控制台乱码与执行策略限制。
- **严格安全与信任基线**：
  - **发布者签名固定**：强制验证 Authenticode 有效，且按 X.500 RDN 解析后签名者 `CN` 与官方 `CN=50BDFD77-8903-4850-9FFE-6E8522F64D5B` 完全一致（子串伪造会被拒绝）（`-Force` 不可绕过）。
  - **安全 UAC 提权通道**：仅在部署 `windows.service` 扩展或卸载清理时触发 UAC，通过 SDDL 限权命名管道通信并强校验 `OriginatingUserSid` 与子进程退出码；提权进程内的错误码、HRESULT 与提示原样回传到界面和 CLI。
  - **原地降级不丢数据**：使用 `ForceUpdateFromAnyVersion` 原地部署，绝不在降级失败时卸载用户现有版本。
  - **自定义 NTFS 盘符迁移**：支持在任意剩余空间 `>= 3.00 GiB`（未四舍五入精确字节判定）的固定 NTFS 盘符上安装或迁移；安装或迁移到所选盘符时都会通过全用户预置导入 `ChatGPT-License.xml` 离线许可证（缺少许可证时启动报 `0x80072EE2`）。
  - **精准进程与服务清理**：卸载仅终止位于已验证官方安装目录内的归属进程；通过 SCM `1060`（`ERROR_SERVICE_DOES_NOT_EXIST`）验证 `CodexSandboxService.OpenAI.Codex` 已彻底清除；用户对话数据（`%LOCALAPPDATA%\OpenAI`）与 CLI 配置（`%USERPROFILE%\.codex`）默认保留，防火墙规则默认不删。
- **官方包安全下载器**：直连 OpenAI 官方 CDN 流式下载 `ChatGPT-<arch>.msix` 与 `ChatGPT-License.xml`，支持取消、实时速度进度条、独立临时暂存目录、20 秒连接超时、可选的 HEAD 大小预检（服务器不支持 HEAD 时自动跳过）及完整签名验证后的原子替换。
- **桌面工作台双语界面与统一图标家族**：与姊妹项目 `Claude Offline` 共享桌面工作台布局（**ChatGPT Emerald 绿色 `#10A37F` / `#34C39F`**）——全局顶栏实时展示宿主机状态、左侧导航栏常驻便携模式卡片、窗口级 `.msix` / `.msixbundle` 拖放遮罩识别、底部固定操作栏与可展开任务进度抽屉；支持实时 `zh-CN` / `en-US` 与跟随系统/浅色/深色三态主题切换，零外部 CDN 字体依赖。应用图标与 `Claude Offline` 共享圆角方块与离线包角标家族语法，内嵌 16–256px 7 层 RGBA ICO 并由 SVG 源文件确定性生成。

## 安装

从 [GitHub Releases](https://github.com/laplacesc/chatgpt-offline/releases) 下载对应架构的便携包（`chatgpt-offline_<version>_windows_amd64.zip` 或 `chatgpt-offline_<version>_windows_arm64.zip`），用 `chatgpt-offline_<version>_checksums.txt` 校验后解压。以下为使用 GitHub CLI 获取 x64 版本：

```powershell
gh release download --repo laplacesc/chatgpt-offline --pattern 'chatgpt-offline_*_windows_amd64.zip' --pattern 'chatgpt-offline_*_checksums.txt'
Get-FileHash .\chatgpt-offline_*_windows_amd64.zip -Algorithm SHA256
Expand-Archive (Get-Item .\chatgpt-offline_*_windows_amd64.zip) -DestinationPath .\ChatGPT-Offline
```

### 从源码构建

环境要求：Windows 10 (19041+) / Windows 11、Rust 1.85+（MSVC 工具链）、Node.js 22+。

```powershell
# 1. 构建前端静态资源
cd ui
npm ci
npm run build
cd ..

# 2. 运行 Rust 单元测试与契约测试
cargo test --workspace --locked

# 3. 构建单文件便携版可执行文件（x64）
cargo build --release --locked --target x86_64-pc-windows-msvc -p chatgpt-offline
# 产物位于: target\x86_64-pc-windows-msvc\release\ChatGPT-Offline.exe
```

> 说明：`src-tauri/Cargo.toml` 默认启用 `custom-protocol` 特性以将 `ui/dist` 静态资源内嵌进单文件便携版（因此需先执行 `npm --prefix ui run build`）。若在本地调试前端热更新，可先启动 `npm --prefix ui run dev`，再用 `cargo run -p chatgpt-offline --no-default-features` 连接 `http://localhost:1420`。
>
> 图标：修改 `src-tauri/icons/source/*.svg` 后，执行 `npm --prefix ui run icons` 重新生成 `src-tauri/icons/*`（PNG 与 ICO），再重新构建。

## 使用

### 图形界面（GUI）使用

双击运行 `ChatGPT-Offline.exe`，顶部状态栏全局展示已安装版本、Windows 版本与架构、管理员权限、旁加载状态及语言/主题切换，左侧导航栏底部常驻便携模式与 `./pkg` 快捷入口：

1. **安装与迁移（Install & Migrate）**：支持窗口任意区域拖入或浏览 `.msix`/`.msixbundle` 安装包，自动校验 OpenAI Authenticode 签名、版本关系（全新安装/升级/重装/降级）与 `CodexSandboxService` 提权需求；在带容量进度条与「已安装于此盘」标识的固定 NTFS 盘符卡中选择目标盘符（降级须显式勾选确认），并通过底部可展开的任务抽屉实时查看进度与 `HRESULT` 错误说明。
2. **官方包下载（Download）**：选择 `x64` 或 `arm64` 架构（自动标注本机推荐架构）与输出目录，展示官方 CDN 源与实时下载遥测（已下载、速率、预计剩余、校验阶段），完成校验后展示 MSIX 与 `ChatGPT-License.xml` 路径并支持一键「前往安装」。
3. **卸载与清理（Uninstall & Cleanup）**：顶部 4 项实时资产清单展示 MSIX 应用包、全用户预置、`CodexSandboxService` 与归属运行进程（检测失败时可重试）；分区展示默认不勾选的敏感数据清理项（实际检测到的 `%LOCALAPPDATA%\OpenAI` 与标注高风险的 `~/.codex` 路径）与安全边界说明。
4. **日志与诊断（Logs & Diagnostics）**：满高左右分栏诊断工作台，左侧支持文件名检索与操作类型标签（安装/卸载/下载），右侧提供 `全部`/`INFO`/`WARN`/`ERROR` 级别过滤、日志正文关键词搜索、自动换行、行号与级别着色、一键复制日志正文与完整诊断摘要，以及快捷打开 `pkg/` 与 `log/` 目录。

#### 界面截图

| 安装与迁移（浅色） | 安装与迁移（深色） |
|---|---|
| ![安装与迁移（浅色）](docs/screenshots/install.png) | ![安装与迁移（深色）](docs/screenshots/install-dark.png) |

| 官方包下载 | 卸载与清理 |
|---|---|
| ![官方包下载](docs/screenshots/download.png) | ![卸载与清理](docs/screenshots/uninstall.png) |

**运行日志与诊断**

![运行日志与诊断](docs/screenshots/logs.png)

### CLI

在 PowerShell / CMD 中直接调用同一个 `ChatGPT-Offline.exe`（自动附加父控制台，支持 `--json` 输出）：

```powershell
# 查看本机环境、安装状态、盘符空间与服务状态
.\ChatGPT-Offline.exe status --json

# 下载官方安装包到便携 ./pkg 目录
.\ChatGPT-Offline.exe download --arch x64 --out .\pkg

# 安装或迁移到指定 NTFS 盘符（例如 D:\）
.\ChatGPT-Offline.exe install --package .\pkg\ChatGPT-x64.msix --drive D

# 原地降级或强制重装
.\ChatGPT-Offline.exe install --package .\pkg\ChatGPT-x64.msix --allow-downgrade

# 安全卸载（默认保留用户数据与防火墙规则）
.\ChatGPT-Offline.exe uninstall --force

# 彻底卸载并移除用户数据与 CLI 配置
.\ChatGPT-Offline.exe uninstall --force --remove-user-data --remove-cli-config
```

## 便携目录结构

```text
ChatGPT-Offline-portable/
├── ChatGPT-Offline.exe   # 主程序（无参启动 GUI，带子命令运行 CLI）
├── pkg/                  # 离线安装包目录（自动扫描 ChatGPT-<arch>.msix 与 License XML）
│   └── ChatGPT-License.xml
├── log/                  # 每次安装/卸载的带时间戳诊断日志
└── config.json           # 便携偏好设置（语言、主题、默认盘符与架构）
```

## 常见问题排查

- **`0x80073D28` / 服务提权失败**：ChatGPT 清单声明了 `CodexSandboxService`（`windows.service`），必须使用管理员权限部署；请确认 UAC 弹窗已允许提权。取消 UAC 时会提示“需要管理员权限”，但不会附带该 HRESULT。
- **服务状态 `1072`（Marked for Delete）、服务注册表残留或 Windows 待重启**：旧版 `CodexSandboxService` 尚未彻底删除，或 Windows Servicing（`RebootPending` / `RebootRequired`）处于挂起重启状态；安装会在部署前停止并提示 `DEPLOY_REBOOT_REQUIRED`，请先重启 Windows 再重新安装。普通的 `PendingFileRenameOperations` 不会阻止安装。
- **`0x80073D02` / 文件被占用**：请先关闭所有 ChatGPT / Codex 窗口与托盘进程后重试。
- **`0x80073D06` / 已安装更高版本**：如需安装旧版本，请勾选原地降级或在 CLI 中添加 `--allow-downgrade`；若系统不支持原地降级（`DEPLOY_DOWNGRADE_UNSUPPORTED`），请先卸载再安装。
- **`DEPLOY_UNVERIFIED` / 部署后找不到包**：Windows 报告部署成功但随后查询不到 `OpenAI.Codex`；请重启后重试，并查看 `log/` 下的安装日志。
- **`0x80073CF9` / 系统盘或目标盘空间不足**：目标固定 NTFS 分区至少需要保留 `3 GiB`（`3,221,225,472` 字节）可用空间。
- **只读介质运行**：当 `ChatGPT-Offline.exe` 所在目录不可写时，`pkg/` 仍从可执行文件旁读取，日志与配置自动写入 `%TEMP%\ChatGPT-Offline\`。

## 仓库架构

```text
├── crates/
│   ├── chatgpt-core/   # 纯 Rust 领域逻辑（便携路径、MSIX 解析与信任策略、下载器、状态机、错误码）
│   └── chatgpt-win/    # Windows 原生 WinRT/Win32 适配层与 SDDL 命名管道 UAC 提权 Worker
├── src-tauri/          # Tauri 2 桌面宿主、IPC 命令与 clap CLI 入口
├── ui/                 # React 19 + TypeScript + Tailwind v4 桌面工作台前端（零外链离线 CSP）
└── .github/workflows/  # Windows x64 / arm64 自动测试与便携包构建发布流水线
```

## 维护者

[@laplacesc](https://github.com/laplacesc)

## 贡献

有问题请在 [GitHub issues](https://github.com/laplacesc/chatgpt-offline/issues) 提出。欢迎提交 Pull Request；CI 会构建前端，运行 `cargo test --workspace --locked` 与 `cargo clippy --workspace --all-targets --locked -- -D warnings`，并构建 x64 与 arm64 可执行文件。

## 许可证

[MIT](LICENSE) © laplacesc
