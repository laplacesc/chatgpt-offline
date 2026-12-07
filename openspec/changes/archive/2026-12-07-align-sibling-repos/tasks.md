# Tasks

## 1. 安全与正确性

- [x] 1.1 `read_log` 改为按文件名读取并拒绝路径分隔符和 `..`，前端 `App.tsx` 两处调用同步改为传 `name`；增加单元测试覆盖 `..\\x`、`a/b`、合法名，`cargo test --workspace --locked` 通过
- [x] 1.2 签名者 `CN` 精确匹配，在 `core_contracts.rs` 增加"子串伪造"用例；`cargo test -p chatgpt-core` 通过
- [x] 1.3 新增 `AppError::Structured` 并在 worker 通信、CLI JSON 输出中原样传递，增加 `win_protocol.rs` 用例验证往返不丢字段；`cargo test -p chatgpt-win` 通过
- [x] 1.4 `update_config` 总是保存并返回错误，`save` 去掉先删除；增加用例验证覆盖保存；`cargo test -p chatgpt-core` 通过
- [x] 1.5 部署后重新查询确认、安装前检查补 1072/孤立注册表/挂起重启、仅在需要时启用旁加载、`SetForceUpdateFromAnyVersion` 失败时报错、迁移卷强制关闭应用；`cargo test --workspace --locked` 与 `cargo clippy --workspace --all-targets` 通过
- [x] 1.6 下载连接超时、HEAD 可选、通用 HRESULT 提取与默认提示、`ElevationRequired` 的 HRESULT 修正、worker 中 `try_clone` 不再 `unwrap`；增加相应测试，`cargo test -p chatgpt-core` 通过
- [x] 1.7 WebView2 数据目录改用 `paths.webview2_udf_dir` 并保留已有环境变量；本地启动后确认 exe 目录下没有 `log/webview2-udf`

## 2. 删除无用内容

- [x] 2.1 删除 design 中列出的死代码与依赖，`msg` 改为枚举键，本地化 WebView2 对话框使用 `msg()`；`cargo clippy --workspace --all-targets` 无 dead_code 警告，`cargo test --workspace --locked` 通过
- [x] 2.2 `.gitignore` 删除 `pkg/*.download/`、`logs/*.log`，capability 删除 `core:event:default`，删除 `openspec/specs/.gitkeep`；`npm --prefix ui run build` 通过
- [x] 2.3 README 修正日志目录和临时目录路径，补"常见问题排查"和开发模式说明，构建命令加 `--locked`；逐条运行 README 里的命令验证可用
- [x] 2.4 CI 增加 `$ErrorActionPreference='Stop'` 已有，核对并补齐与 A 一致的缺失步骤；用 `actionlint` 验证

## 3. 整体验证

- [x] 3.1 `cargo test --workspace --locked`、`cargo clippy --workspace --all-targets`、`npm --prefix ui run build` 全部通过
- [x] 3.2 `cargo build --release --locked -p chatgpt-offline` 后本地启动，执行 `status --json`、`install --help`，并在 GUI 中查看日志视图验证 `read_log` 新参数可用

## Workflow follow-up

- 与 `adopt-workbench-ui`、`redesign-app-icon` 一并验证后归档；版本升到 `2.1.0`。
