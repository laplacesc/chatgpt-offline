# ChatGPT Offline (Portable)

一个基于 **Tauri 2 + Rust + WinRT/Win32 原生 API** 构建的 Windows 便携版 ChatGPT 桌面端离线安装、迁移、官方包下载与安全卸载工具。

无需安装、无需配置 PowerShell 执行策略，解压即可放进 U 盘或内网共享目录直接运行；同时保留完整的命令行（CLI）模式，方便静默部署与自动化运维。

> **相关项目**：需要 **Claude Desktop** 同款便携离线安装器？欢迎查看姊妹项目 [**Claude Offline**](https://github.com/laplacesc/claude-desktop-offline) —— 同样基于 Tauri 2 + Rust 原生 WinRT/Win32 架构的绿色单文件 Claude Desktop 离线安装、官方包下载、跨盘迁移与卸载清理工具（支持 `CoworkVMService` 管理与 Anthropic EV 签名校验）。

---

## 核心特性

- **真正便携（Portable-First）**：单文件 `ChatGPT-Offline.exe`，安装包、配置、日志默认存储在程序同级目录（`./pkg`、`./config.json`、`./logs`）；若所在介质只读（如只读 U 盘或光盘），自动降级到 `%TEMP%\chatgpt-offline\` 并在界面提示，不阻塞启动。
- **零外部脚本依赖**：纯 Rust 调用 Windows 原生 WinRT/Win32 API（`PackageManager`、`WinVerifyTrust`、`CryptQueryObject`、`OpenSCManagerW`、`ShellExecuteExW`），彻底告别 PowerShell 5.1/7 差异、控制台乱码与执行策略限制。
- **严格安全与信任基线**：
  - **发布者签名固定**：强制验证 Authenticode 有效且签名主题精确匹配官方 `CN=50BDFD77-8903-4850-9FFE-6E8522F64D5B`（`-Force` 不可绕过）。
  - **安全 UAC 提权通道**：仅在部署 `windows.service` 扩展或卸载清理时触发 UAC，通过 SDDL 限权命名管道通信并强校验 `OriginatingUserSid` 与子进程退出码。
  - **原地降级不丢数据**：使用 `ForceUpdateFromAnyVersion` 原地部署，绝不在降级失败时卸载用户现有版本。
  - **自定义 NTFS 盘符迁移**：支持在任意剩余空间 `>= 3.00 GiB`（未四舍五入精确字节判定）的固定 NTFS 盘符上安装或迁移，自动跳过全用户预置以保护非系统盘目标。
  - **精准进程与服务清理**：卸载仅终止位于已验证官方安装目录内的归属进程；通过 SCM `1060`（`ERROR_SERVICE_DOES_NOT_EXIST`）验证 `CodexSandboxService.OpenAI.Codex` 已彻底清除；用户对话数据（`%LOCALAPPDATA%\OpenAI`）与 CLI 配置（`%USERPROFILE%\.codex`）默认保留，防火墙规则默认不删。
- **官方包安全下载器**：直连 OpenAI 官方 CDN 流式下载 `ChatGPT-<arch>.msix` 与 `ChatGPT-License.xml`，支持取消、实时速度进度条、独立临时暂存目录、HEAD 大小预检及完整签名验证后的原子替换。
- **现代双语界面**：使用 Stitch 设计的 Windows 11 Fluent 极简工具界面，支持 `zh-CN` / `en-US` 切换、浅色/深色主题切换以及 MSIX 拖拽识别。

---

## 便携目录结构

```text
ChatGPT-Offline-portable/
├── ChatGPT-Offline.exe   # 主程序（无参启动 GUI，带子命令运行 CLI）
├── pkg/                  # 离线安装包目录（自动扫描 ChatGPT-<arch>.msix 与 License XML）
│   └── ChatGPT-License.xml
├── logs/                 # 每次安装/卸载的带时间戳诊断日志
└── config.json           # 便携偏好设置（语言、主题、默认盘符与架构）
```

---

## 图形界面（GUI）使用

双击运行 `ChatGPT-Offline.exe`：

1. **安装与迁移（Install & Migrate）**：查看系统版本、当前已装版本、侧载策略与沙盒服务状态；拖入或浏览 `.msix`/`.msixbundle` 安装包，选择目标 NTFS 盘符并一键安装、升级、迁移或原地降级。
2. **官方包下载（Download）**：选择 `x64` 或 `arm64` 架构，下载并校验官方 MSIX 与许可证文件到 `./pkg`，完成后可一键转入安装页。
3. **卸载与清理（Uninstall & Cleanup）**：查看当前安装包、全用户预置包与沙盒服务清单，可选勾选删除用户数据或 `.codex` 配置后执行安全卸载。
4. **日志与诊断（Logs & Diagnostics）**：查看便携上下文路径、搜索/按级别过滤历史日志、复制诊断内容或打开日志文件夹。


### 界面截图

| 安装与迁移（浅色） | 安装与迁移（深色） |
|---|---|
| ![安装与迁移（浅色）](docs/screenshots/install.png) | ![安装与迁移（深色）](docs/screenshots/install-dark.png) |

| 官方包下载 | 卸载与清理 |
|---|---|
| ![官方包下载](docs/screenshots/download.png) | ![卸载与清理](docs/screenshots/uninstall.png) |

| 日志与诊断 | |
|---|---|
| ![日志与诊断](docs/screenshots/logs.png) | |

---

## 命令行（CLI）模式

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

---

## 仓库架构

```text
├── crates/
│   ├── chatgpt-core/   # 纯 Rust 领域逻辑（便携路径、MSIX 解析与信任策略、下载器、状态机、错误码）
│   └── chatgpt-win/    # Windows 原生 WinRT/Win32 适配层与 SDDL 命名管道 UAC 提权 Worker
├── src-tauri/          # Tauri 2 桌面宿主、IPC 命令与 clap CLI 入口
├── ui/                 # React + TypeScript + Tailwind v4（零外链离线 CSP）前端界面
└── .github/workflows/  # Windows x64 / arm64 自动测试与便携包构建发布流水线
```

---

## 从源码构建

环境要求：Windows 10 (19041+) / Windows 11、Rust 1.85+（MSVC 工具链）、Node.js 22+。

```powershell
# 1. 构建前端静态资源
cd ui
npm ci
npm run build
cd ..

# 2. 运行 Rust 单元测试与契约测试
cargo test --workspace

# 3. 构建单文件便携版可执行文件（x64）
cargo build --release --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-msvc
# 产物位于: target\x86_64-pc-windows-msvc\release\ChatGPT-Offline.exe
```

---

## 许可证

详见 [LICENSE](LICENSE)。
