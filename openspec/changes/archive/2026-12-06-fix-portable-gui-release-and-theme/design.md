# Design

## Context

动机与问题背景参见 `proposal.md`。本地实测 `target/release/ChatGPT-Offline.exe` 暴露了三类问题：

1. `src-tauri/Cargo.toml` 以 `tauri = { version = "2", features = [] }` 引入 Tauri，未声明或启用 `custom-protocol`；`.github/workflows/ci-release.yml` 直接调用 `cargo build --release --manifest-path src-tauri/Cargo.toml --target ...`。在 `tauri-macros` v2 中，`generate_context!()` 按 `dev = cfg!(not(feature = "custom-protocol"))` 决定使用 `devUrl` (`http://localhost:1420`) 还是内嵌 `frontendDist` (`../ui/dist`)，导致独立 Release 产物启动报错 `ERR_CONNECTION_REFUSED`。
2. `PortableConfig::default()` 将 `theme` 设为 `ThemeMode::System`（`"system"`），而 `ui/src/App.tsx` 仅在 `useEffect` 内一次性计算 `isDark`，侧栏按钮按 `theme === "dark"` 渲染图标与标签，且 `handleToggleTheme` 写为 `theme === "dark" ? "light" : "dark"`。在 Windows 深色系统主题下，启动时按钮误显示“浅色”，首次点击仅将 `"system"` 写为 `"dark"`，视觉完全无变化。
3. 工作区 `cargo clippy --workspace --all-targets --locked` 存在 6 条风格警告（冗余 supertrait 约束、手写除零/向上取整、手写反向比较排序）。

## Goals / Non-Goals

**Goals:**
- 使默认 `cargo build --release` 及 CI Release 构建自动启用 `tauri/custom-protocol`，独立便携 exe 无需任何本地 HTTP 服务即可直接渲染内嵌前端。
- 修复 `ui/src/App.tsx` 中 `system` / `light` / `dark` 主题计算、OS 主题实时监听、侧栏状态展示与单次点击切换行为。
- 消除全部 6 条 `cargo clippy` 警告，确保工作区静态检查零警告。

**Non-Goals:**
- 不改动 `config.json` Schema（保留既有 `"system" | "light" | "dark"` 枚举）。
- 不引入第三方前端状态库或主题框架，保持轻量 React + Tailwind CSS v4 实现。
- 不修改 MSIX 校验、安装/卸载状态机、提权 IPC 协议及 CLI 子命令语义。

## Decisions

### 1. 在 `src-tauri/Cargo.toml` 声明 `custom-protocol` 并设为默认特性，同时在 CI 显式传入

- **决策**：在 `src-tauri/Cargo.toml` 增加：
  ```toml
  [features]
  default = ["custom-protocol"]
  custom-protocol = ["tauri/custom-protocol"]
  ```
  并在 `.github/workflows/ci-release.yml` 的 x64 / arm64 构建命令中显式追加 `--locked --features custom-protocol`。
- **理由**：
  - 无论开发者本地直接运行 `cargo build --release --manifest-path src-tauri/Cargo.toml`，还是通过 CI 发布，都不会再次遗漏 `custom-protocol` 而打出连接 `localhost:1420` 的坏包。
  - 已验证现有 `Cargo.lock` 已完整包含 `tauri-macros/custom-protocol` 所需依赖，开启该特性兼容 `--locked`。
  - 本地使用 Vite 热更新调试时，可通过 `cargo run --manifest-path src-tauri/Cargo.toml --no-default-features` 连接 `devUrl`（`http://localhost:1420`）。
- **备选方案**：仅修改 CI 传 `--features tauri/custom-protocol` 而不改 `Cargo.toml` 默认值。该方案在本地直接 `cargo build --release` 时仍会复现白屏/连接失败，风险高，故不采用。

### 2. 基于实时 `effectiveDark` 驱动主题展示与单次切换

- **决策**：在 `ui/src/App.tsx` 中：
  - 使用 `useState` + `window.matchMedia("(prefers-color-scheme: dark)")` 的 `change` 监听器实时维护 `systemDark`。
  - 派生 `effectiveDark = theme === "dark" || (theme === "system" && systemDark)`，并在 `useEffect` 中同步 `document.documentElement.classList.toggle("dark", effectiveDark)`。
  - 侧栏按钮图标依据 `effectiveDark` 显示（深色时显示太阳图标提示可切浅色，浅色时显示月亮图标提示可切深色）；徽章文字按 `theme === "system" ? dict.themeSystem : effectiveDark ? dict.themeDark : dict.themeLight` 显示（直接复用 `ui/src/i18n.ts` 既有的 `themeSystem` 词条）。
  - `handleToggleTheme` 改为 `const next: ThemeMode = effectiveDark ? "light" : "dark"`，确保从 `system`（无论亮/暗系统主题）首次点击都立即翻转当前实际外观并写入 `config.json`。
- **备选方案**：三态循环 `system -> light -> dark -> system`。在浅色系统下 `system -> light` 首次点击同样无视觉变化，不符合用户点击主题按钮的直觉，故采用按 `effectiveDark` 立即翻转方案。

### 3. 逐项定点消除 6 条 Clippy 警告

- `src-tauri/src/commands.rs:68`：移除 `current_adapter` 返回类型中冗余的 `+ chatgpt_core::downloader::AuthenticodeVerifier`（已作为 `PlatformAdapter` 的 supertrait 存在）。
- `src-tauri/src/cli.rs:279`：将 `if tot > 0 { ev.downloaded_bytes * 100 / tot } else { 0 }` 改为 `ev.downloaded_bytes.saturating_mul(100).checked_div(tot).unwrap_or(0)`，消除 `clippy::manual_checked_ops` 且防止乘法溢出。
- `crates/chatgpt-win/src/native.rs:170`：将 `(bytes as usize + 1) / 2` 改为 `(bytes as usize).div_ceil(2)`，消除 `clippy::manual_div_ceil`。
- `crates/chatgpt-core/src/msix.rs:251`、`crates/chatgpt-core/src/portable.rs:188`、`src-tauri/src/commands.rs:384`：使用 `sort_by_key(|...| std::cmp::Reverse(...))` 替代 `sort_by(|a, b| b.cmp(&a))`，消除 `clippy::unnecessary_sort_by`。

## Risks / Trade-offs

- **前提约束（`ui/dist` 必须先于 `src-tauri` 编译存在）**：当 `default = ["custom-protocol"]` 启用后，直接对空白克隆运行 `cargo test --workspace` 前需先完成 `npm --prefix ui run build` 以生成 `ui/dist`。CI 工作流已按此顺序编排；如需在无 `ui/dist` 时仅测 Rust 逻辑，可运行 `cargo test -p chatgpt-core -p chatgpt-win` 或 `--no-default-features`。
- **首次切换主题后离开 `system` 状态**：一旦用户点击侧栏主题按钮，配置会显式保存为 `"light"` 或 `"dark"`（不再随系统切换），与原 UI 单按钮交互模型保持一致；若未来需要重新切回“跟随系统”，可在后续迭代中提供三项分段选择器。
