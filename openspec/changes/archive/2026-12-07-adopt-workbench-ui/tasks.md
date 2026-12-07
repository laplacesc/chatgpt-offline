# Tasks

## 1. 外壳与主题

- [x] 1.1 复制 A 的 `index.css`、`ActionBar`、`CheckboxCard`、`TaskProgressDrawer`、`Icons`，把强调色改为 ChatGPT 绿，`index.html` 加 `color-scheme`；`npm --prefix ui run build` 通过
- [x] 1.2 重写 `App.tsx`：顶栏、导航、三态主题、整窗口拖放遮罩、按操作路由进度事件、启动失败错误面板；`npm --prefix ui run build` 通过
- [x] 1.3 `tauri.conf.json` 窗口改为 1080×760，最小 920×660；本地启动确认窗口大小

## 2. 视图

- [x] 2.1 `InstallView`：盘符卡片、安装状态判断、降级必须显式确认、迁移时的按钮文案；GUI 中验证非 NTFS 盘禁用、降级场景按钮禁用
- [x] 2.2 `DownloadView`：遥测、错误提示与 HRESULT、下载后直接载入刚下载的包；GUI 中验证取消和完成后的跳转
- [x] 2.3 `UninstallView`：清单加载失败横幅与重试、勾选框只渲染一次、安全边界提示、实际路径显示；GUI 中验证
- [x] 2.4 `LogsView`：分栏、级别过滤、内容搜索、折行、行号、复制诊断摘要、打开 `pkg/` 和 `log/`，`read_log` 传 `name`；GUI 中验证

## 3. 清理与文档

- [x] 3.1 删除未使用的旧组件代码、`langToggle`/`dlDownloading`/`logsTitle` 词条、未用 `@theme` 变量；`npm --prefix ui run build` 通过
- [x] 3.2 本地运行后重新截图，替换 `docs/screenshots/*` 并更新 README 的界面截图小节
- [x] 3.3 `package.json` 依赖版本核对，`npm ci` 后构建通过

## 4. 整体验证

- [x] 4.1 `cargo build --release --locked -p chatgpt-offline` 后启动 GUI，切换四个视图、三种主题、两种语言，拖放一个 MSIX，查看日志；无白屏、无控制台错误

## Workflow follow-up

- 与 `align-sibling-repos`、`redesign-app-icon` 一并验证后归档；版本升到 `2.1.0`。
