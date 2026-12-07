# Design

## Context

- 动机见 proposal.md - Why；行为契约见本变更的 specs。
- 与 `claude-desktop-offline` 的同名变更配对。B 的缺陷以安全和正确性为先：`read_log` 任意读、签名者子串匹配、错误结构丢失、配置不保存、部署后不确认。
- B 在包管理边缘情况（包卷、预置回退、真实进度、Unicode 参数、WebView2 判定）上比 A 更稳，这些保持不动。

## Goals / Non-Goals

**Goals:**
- 移植 A 中已验证的实现，修复上述缺陷。
- 删除确认无调用者的代码和依赖。

**Non-Goals:**
- 不统一两个仓库的字段名和错误码家族，那会造成 IPC 不兼容。
- 不改动 B 已优于 A 的部分。
- GUI 工作台的对齐在 `adopt-workbench-ui` 变更中做。

## Decisions

- **`read_log`**：参数从 `path` 改为 `name`，拒绝 `/`、`\\`、`..`，拼接到 `log_dir`。这是 IPC 破坏性变更，前端同批修改。备选方案是校验路径位于 `log_dir` 下，但规范化路径在 Windows 上有符号链接和大小写陷阱，按文件名更简单也更严格。
- **签名者校验**：解析 X.500 RDN，只比较 `CN` 的值，不用 `contains`。
- **`AppError::Structured`**：新增变体承载 `StructuredError`；worker 协议已经传输结构化结果，调用端不再 `to_string`。保留 B 现有的"退出码与载荷不一致"检查。
- **配置保存**：`update_config` 总是保存并返回错误；`PortableConfig::save` 去掉先删除再重命名，直接 `fs::rename` 覆盖。
- **部署后确认**：`add_package` 之后重新查询已安装包，没有则返回错误；非致命警告并入结果。
- **下载**：reqwest 加 20 秒连接超时；HEAD 失败降级为未知大小。
- **HRESULT 提取**：从任意错误消息提取 `0x........`，用字节比较避免多字节字符 panic；每个错误变体有默认提示；`ElevationRequired` 不再固定 `0x80073D28`。
- **安装前检查**：补 1072、孤立注册表项、挂起重启三项，与 A 一致，并忽略例行的 `PendingFileRenameOperations`。
- **WebView2 数据目录**：使用 `paths.webview2_udf_dir`，并在 `WEBVIEW2_USER_DATA_FOLDER` 已设置时保留。
- **死代码**：删除 `PackageInspection`、`parse_version_tuple`、`inspect_msix_package`、`LogEntryMeta`、`portable::list_logs`（`commands.rs` 改为调用 core 的版本）、`from_tag`/`as_tag`、3 个未用词条（本地化的 WebView2 对话框改用 `msg()`）、`APP_DISPLAY_NAME`、`WEBVIEW2_EVERGREEN_URL`（`PIPE_PREFIX` 改为被使用）、从不构造的 `ElevationFailed`/`SidMismatch`/`WorkerProtocolError`（由 Structured 取代）、`verify_package_contract` 的 `_force` 参数；`msg` 的字符串键改为枚举。
- **依赖**：删除 `thiserror`（chatgpt-win）和 `uuid`（src-tauri）。

## Risks / Trade-offs

- [`read_log` 改名参数会让旧前端失效] → 前后端同一提交修改，只在仓库内调用。
- [重新查询包在某些宿主上有延迟] → 最多重试数次，每次短暂等待。
- [删除"无调用者"项漏掉仅测试使用的符号] → 以 `cargo clippy` 和测试结果为准。

## Migration Plan

- 单仓库原子改动，回滚即 revert。版本升到 `2.1.0`。
