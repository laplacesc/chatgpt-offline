# Design

## Context

- 动机见 proposal.md - Why；行为契约见 specs。
- A 的 UI 约 2.5K 行，B 的约 1.4K 行，两者技术栈相同（React 19、Tailwind 4、Vite 6）。A 的组件拆分为 `ActionBar`、`CheckboxCard`、`TaskProgressDrawer`、`DownloadView`、`InstallView`、`LogsView`、`UninstallView`、`Icons`。
- IPC 形态与 A 不同：请求参数名为 `req`，`read_log` 取文件名（本变更依赖 `align-sibling-repos`），语言由服务端配置读取，配置对象字段为 `default_drive`/`last_download_arch`，类型名 `BootstrapState`/`LogEntrySummary` 等也不同。

## Goals / Non-Goals

**Goals:**
- B 的 GUI 与 A 在布局、交互和状态处理上一致，只在品牌色、文案和产品特有项（`~/.codex`、`ChatGPT-License.xml`）上不同。
- 不改后端 IPC。

**Non-Goals:**
- 不为 B 增加 A 才有的概念：`CoworkVMService`、Squirrel、`ANTHROPIC_*` 环境变量。
- 不新增 GUI 下载目录选择器之外的功能；B 现有的输出目录选择保留。

## Decisions

- **移植方式**：以 A 的组件为基础复制到 B，然后做三类替换：品牌色变量（`--accent` 系列改为 `#10A37F`、`#0D8A6A`，深色用 `#34C39F`），产品文案，IPC 适配层。不是逐文件 diff 合并，因为 B 的组件已落后太多。
- **IPC 适配层**：在 `App.tsx` 内用一组小函数把 B 的返回值映射到组件所需形状，不修改组件内部。差异表：

  | 组件期望（A） | B 实际 |
  |---|---|
  | `user_sid`、`squirrel_status`、`servicing_status` | 无，隐藏相应卡片 |
  | `installed_packages[].architecture` | B 的 `processor_architecture` 在检查结果里 |
  | 卸载清单 `user_data_dirs[]` | B 的 `user_data_dir` 加 `user_data_exists` |
  | `detected_env_vars` | 无，不渲染 |
  | 下载结果无 `license_path` | B 另有 `license_path`，保留显示 |

- **事件路由**：采用 A 的 `activeDeployOpRef` 方案，进度事件只写入当前操作的步骤列表。
- **降级**：`canInstall` 要求 `relation !== "downgrade" || allowDowngrade`，`force` 不参与。
- **主题**：三态分段按钮，`system` 时监听 `matchMedia` 变化。
- **图标**：UI 内的品牌图标改为与应用图标同形的小尺寸立方体，沿用 `IconBrand` 的接口，放在 `Icons.tsx`；属于视觉统一，不改 `redesign-app-icon` 的范围。
- **截图**：改版后在本地真实运行并重新截图，替换 `docs/screenshots/*`。

## Risks / Trade-offs

- [适配层隐藏的字段在 B 的后端以后补上时容易被遗忘] → 适配函数集中在一个文件里并加注释说明每个缺口。
- [体积增加] → 没有新依赖，仅增加组件代码。
- [A 与 B 以后再次分叉] → 两个仓库的 `ui/src/components` 除品牌色、文案和适配层外保持逐字一致，便于以后 diff。

## Migration Plan

- 单仓库原子改动，回滚即 revert。
