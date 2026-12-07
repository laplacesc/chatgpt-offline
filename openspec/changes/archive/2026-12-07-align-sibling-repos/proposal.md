# Proposal

## Why

`chatgpt-offline` 与姊妹项目 `claude-desktop-offline` 架构相同，但两边各自修过的缺陷没有互相同步。交叉审查发现，本仓库仍有以下问题：

- `read_log` 可以读取任意路径的文件。
- 签名者校验用子串匹配，可被构造的证书主题绕过。
- 提权 worker 返回的结构化错误被压平成字符串，丢失错误码和 HRESULT。
- 配置在只读回退模式下从不保存。
- 部署后不确认包是否真的已安装。
- 下载既无连接超时，HEAD 请求失败也会直接中止。

此外还有一批无调用者的类型、函数、i18n 词条，以及与代码不符的 CLI 规格。

## What Changes

- 从 `claude-desktop-offline` 移植已验证的实现：
  - `read_log` 改为只接收文件名，并拒绝路径分隔符和 `..`。
  - 签名者 `CN` 按 X.500 RDN 解析后精确比对。
  - 新增 `AppError::Structured`，让 worker 的结构化错误原样传回前端和 CLI。
  - `update_config` 总是保存配置并返回保存错误；`save` 不再先删除旧文件。
  - 部署后重新查询包，确认已安装。
  - reqwest 设置 20 秒连接超时；HEAD 请求改为可选，失败不中止下载。
  - 从任意错误消息中提取 HRESULT，并为各错误类型提供默认提示。
  - `ElevationRequired` 只在需要提权的服务场景下附带 `0x80073D28`。
  - worker 中的 `try_clone().unwrap()` 改为返回退出码。
  - 迁移卷时使用 `ForceApplicationShutdown`。
  - `SetForceUpdateFromAnyVersion` 失败时报告 `DowngradeUnsupported`，不再静默忽略。
  - 仅在已提权且旁加载未开启时才写入旁加载策略。
  - 安装前检查补齐三项：沙盒服务标记删除（1072）、孤立注册表项、挂起的系统维护重启。
- WebView2 用户数据目录改用 `paths.webview2_udf_dir`（位于 `%TEMP%`），不再把浏览器缓存写到便携介质上。
- 删除无用内容：
  - Rust：未使用的 `PackageInspection`、`parse_version_tuple`、`inspect_msix_package`、`LogEntryMeta`、`portable::list_logs`、i18n 的 `from_tag`/`as_tag` 及 3 个未用词条、未使用的常量、从不构造的错误变体、被忽略的 `_force` 参数。
  - 依赖：`thiserror`（win crate）、`uuid`（src-tauri）。
  - 配置：`.gitignore` 中的失效条目，capability 中重复的 `core:event:default`。
- 文档对齐：
  - README 修正日志目录和临时目录路径。
  - 补上"常见问题排查"和开发模式说明。
  - 构建命令加 `--locked`。
- 规格校正：CLI 规格中 `--out-dir` 改为实际的 `--out`，删除不存在的 `--lang`。

## Capabilities

### New Capabilities

### Modified Capabilities
- `desktop-ui-and-cli`：校正 CLI 参数清单。
- `msix-package-trust`：签名者主题必须按 `CN` 精确匹配，并补充"子串伪造"场景。
- `native-desktop-deployment`：新增"部署后确认包已安装"和"安装前检查挂起删除与重启状态"两条需求。
- `portable-runtime`：
  - 新增"日志读取限定在日志目录内"需求。
  - WebView2 用户数据目录固定使用临时目录。
  - 只读回退模式下配置仍需保存。

## Impact

- 代码：`crates/chatgpt-core`、`crates/chatgpt-win`、`src-tauri/src`，以及 `ui/src` 中调用 `read_log` 的地方。
- IPC 不兼容变更：`read_log` 的参数由 `path` 改为 `name`，前后端同时修改。
- 依赖：删除 `thiserror`（chatgpt-win）和 `uuid`（src-tauri）。
- 与 `claude-desktop-offline` 的同名变更 `align-sibling-repos` 配对实施；GUI 层面的对齐见本仓库的 `adopt-workbench-ui` 变更。
