# Tasks

## 1. Release Embedded Frontend & CI Packaging

- [x] 1.1 Add `[features]` with `default = ["custom-protocol"]` and `custom-protocol = ["tauri/custom-protocol"]` to `src-tauri/Cargo.toml`
- [x] 1.2 Update `.github/workflows/ci-release.yml` release build steps for `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc` to pass `--locked --features custom-protocol`

## 2. GUI Theme Synchronization & Toggle

- [x] 2.1 Track live OS dark-mode preference (`prefers-color-scheme: dark` media query + `change` listener) and derive `effectiveDark` in `ui/src/App.tsx`
- [x] 2.2 Update the sidebar theme toggle button in `ui/src/App.tsx` to render icon by `effectiveDark`, display `dict.themeSystem` when `theme === "system"`, and toggle immediately to `effectiveDark ? "light" : "dark"` with `update_config` persistence

## 3. Clippy Warnings Cleanup

- [x] 3.1 Remove redundant `AuthenticodeVerifier` supertrait bound in `src-tauri/src/commands.rs:68` (`current_adapter`)
- [x] 3.2 Replace manual checked division in `src-tauri/src/cli.rs:279` with `saturating_mul(100).checked_div(tot).unwrap_or(0)` and manual ceiling division in `crates/chatgpt-win/src/native.rs:170` with `(bytes as usize).div_ceil(2)`
- [x] 3.3 Replace manual reverse `sort_by` closures with `sort_by_key(|...| std::cmp::Reverse(...))` in `crates/chatgpt-core/src/msix.rs:251`, `crates/chatgpt-core/src/portable.rs:188`, and `src-tauri/src/commands.rs:384`

## 4. End-to-End Local Verification

- [x] 4.1 Run `npm --prefix ui run build`, `cargo test --workspace --locked`, and `cargo clippy --workspace --all-targets --locked` and verify zero errors and zero warnings
- [x] 4.2 Build standalone release binary with plain `cargo build --release --manifest-path src-tauri/Cargo.toml --locked`, launch `target/release/ChatGPT-Offline.exe` with no Vite dev server, and visually verify `http://tauri.localhost/` loads, initial `"system"` theme label matches active OS dark/light mode, and first theme toggle click immediately flips the visible theme and persists `config.json`
