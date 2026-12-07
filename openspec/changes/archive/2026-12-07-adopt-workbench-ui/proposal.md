# Proposal

## Why

`chatgpt-offline` 的 `desktop-ui-and-cli` 规格已经要求顶部状态栏、权限状态和日志诊断导出，但 GUI 没有做到。`claude-desktop-offline` 已经完成工作台式重设计，两边界面差距很大：

- 没有权限和旁加载状态栏。
- 主题只能在两种状态间切换，无法回到"跟随系统"。
- 盘符选择列出所有盘，空列表时凭空造出 C 盘，也没有容量条。
- 任务进度完成后即消失。
- 下载和卸载页丢失错误提示与 HRESULT。
- 卸载页的强制勾选框重复出现。
- 安装和卸载的进度事件会串到对方视图。

## What Changes

- 把 `claude-desktop-offline` 的工作台外壳移植到本仓库，保留 ChatGPT 绿色品牌 `#10A37F`、本仓库的 IPC 和产品文案：
  - 固定顶栏：品牌、已安装版本、系统版本与架构、权限与旁加载状态、语言和三态主题。
  - 左侧导航底部显示便携模式与 `pkg/` 状态，并带"打开目录"入口。
  - 底部固定操作栏，加可展开的任务进度抽屉。
  - 整窗口拖放安装包，带悬停遮罩。
  - 固定 NTFS 盘卡片：容量条、总容量与可用空间、已安装标记、不满足条件时显示原因。
  - 下载页显示版本、速度、ETA 和校验阶段。
  - 卸载页清单加载失败时显示横幅和重试。
  - 日志页分栏，支持级别过滤、内容搜索、折行、行号、复制诊断摘要、打开 `pkg/` 和 `log/`。
- 修复进度事件串视图：按当前操作路由事件。
- 降级必须显式勾选 `allow_downgrade`，`force` 不再绕过。
- 窗口默认尺寸改为 1080×760（最小 920×660），与规格一致。
- 删除被替换的旧组件代码、重复勾选框和未使用的 i18n 词条（`langToggle`、`dlDownloading`、`logsTitle`）与未用 `@theme` 变量。
- `index.html` 加 `color-scheme` 元标签，避免深色模式白屏闪烁。

## Capabilities

### New Capabilities

### Modified Capabilities
- `desktop-ui-and-cli`：新增工作台外壳、盘符卡片、操作栏与进度抽屉、下载遥测、卸载清单错误重试、日志工作台等需求，并把主题要求改为三态选择。

## Impact

- 代码：`ui/src` 全部组件、`ui/index.html`、`ui/package.json` 中与 A 对齐的依赖版本、`src-tauri/tauri.conf.json` 窗口尺寸。
- 不改 Tauri 命令名和参数（`read_log` 的 `name` 参数由 `align-sibling-repos` 修改）。
- 截图 `docs/screenshots/*` 需要重新生成。
- 与 `claude-desktop-offline` 的 `redesign-desktop-ui`（已归档）保持视觉一致。
