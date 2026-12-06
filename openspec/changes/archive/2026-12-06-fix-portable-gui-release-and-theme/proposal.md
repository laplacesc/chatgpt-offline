# Proposal

## Why

本地真实运行 Windows 便携版 GUI 时发现两个影响开箱可用性的缺陷：一是现有 `src-tauri/Cargo.toml` 与 CI 发布流水线未启用 Tauri 2 的 `custom-protocol` 特性，导致按 CI 命令构建出的独立 Release `ChatGPT-Offline.exe` 启动后访问 `http://localhost:1420` 并直接报错 `ERR_CONNECTION_REFUSED`；二是默认配置 `theme: "system"` 在 Windows 深色系统主题下，侧栏主题按钮错误显示为“浅色”且首次点击无视觉变化。同时工作区存在 6 条 `cargo clippy` 风格警告，应一并清理以保证构建零警告。

## What Changes

- 为 `src-tauri` 显式声明并启用 Tauri 2 `custom-protocol` 特性支持（`src-tauri/Cargo.toml` 与 `.github/workflows/ci-release.yml`），确保 Release 便携版可执行文件内嵌并加载 `../ui/dist` 静态前端资源，不再依赖本地 Vite 开发服务器，同时保留 `dev` 模式连接 `devUrl` 的开发体验。
- 修复桌面 GUI 侧栏主题状态展示与切换逻辑（`ui/src/App.tsx`），使 `system`（跟随系统）主题在亮色/深色系统环境下均能准确反映当前生效主题、正确展示图标与标签，并支持单次点击立即切换与持久化到 `config.json`。
- 清理 `crates/chatgpt-core`、`crates/chatgpt-win` 与 `src-tauri` 中的 6 条 `cargo clippy` 警告，确保 `cargo clippy --workspace --all-targets --locked` 零警告通过。

## Capabilities

### New Capabilities

（无新增能力）

### Modified Capabilities

- `portable-runtime`: 明确单文件 Release 便携可执行程序在无外部开发服务器环境下必须加载内嵌前端资产（启用 Tauri `custom-protocol`），确保离线/便携双击启动可直接渲染桌面 GUI。
- `desktop-ui-and-cli`: 补充桌面 GUI 主题模式（`system` / `light` / `dark`）的实时同步、状态显示与单次点击切换契约，消除 `system` 模式在系统深色主题下显示与交互错位的问题。

## Impact

- **构建与 CI**：`src-tauri/Cargo.toml`、`.github/workflows/ci-release.yml`（以及 `Cargo.lock` 如有 feature 拓扑变化，需保持 `--locked` 可构建）。
- **前端界面**：`ui/src/App.tsx`（及按需复用 `ui/src/i18n.ts` 中已有的 `themeSystem` 词条）。
- **Rust 工作区代码质量**：`crates/chatgpt-core/src/msix.rs`、`crates/chatgpt-core/src/portable.rs`、`crates/chatgpt-win/src/native.rs`、`src-tauri/src/cli.rs`、`src-tauri/src/commands.rs`。
- **兼容性**：不改变 CLI 子命令、JSON 输出契约、MSIX 安全验签规则及 `config.json` 数据结构（仍兼容 `system` / `light` / `dark`）。
