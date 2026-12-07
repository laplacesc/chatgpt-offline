# Design

## Context

- 动机见 proposal.md - Why；行为契约见 `specs/app-icon/spec.md`。
- Windows 构建中，`tauri_build::build()` 取 `bundle.icon` 里第一个 `.ico`（缺省时取 `icons/icon.ico`）嵌入 exe 资源。窗口和任务栏图标由 `default_window_icon_from_app_icon_resource()` 从同一个资源读取，因此 `icon.ico` 是 Windows 上唯一生效的图标来源。
- 本仓库的 `tauri.conf.json` 目前没有 `bundle.icon`，靠缺省路径生效。
- 非 Windows 目标的窗口图标取 `bundle.icon` 里的第一个 `.png`，缺省时取 `icons/icon.png`。
- `bundle.active=false`，没有安装包，所以不涉及 MSI/NSIS 或 Store 的 Logo 资产。
- 设计稿：Stitch 项目 `9915987151027802556` 第 7 轮画板（screen `e9e23cca6e874354a198dec064d6a5f2`）。立方体字形从第 3 轮起没有再变，本设计按它定稿。
- 姊妹项目 `claude-desktop-offline` 的同名变更 `redesign-app-icon` 使用完全相同的家族参数和生成脚本，两边必须同步修改。

## Goals / Non-Goals

**Goals:**
- 用两份 SVG 源文件（大尺寸版、小尺寸版）确定性地生成全部 PNG 和 ICO。
- 生成命令零系统依赖，在 Windows 开发机和 CI 上都能跑。

**Non-Goals:**
- 不改 UI 内的 `IconBrand`；网页内品牌标记的统一另开变更。
- 不生成 macOS `.icns`、iOS、Android 或 Store Logo 资产。
- CI 不重新生成图标，只构建已提交的产物。

## Decisions

### D1 家族几何（100×100 viewBox，与 claude-desktop-offline 完全一致）

| 元素 | 参数 |
|---|---|
| 底块 | `rect 0,0,100,100 rx=22`，竖向线性渐变 `#10A37F` → `#0D8A6A` |
| 内高光 | `rect 0.5,0.5,99,99 rx=21.5`，描边 1，渐变白 0.30 → 白 0.06（30%）→ 黑 0.08 |
| 角标（仅大尺寸版） | `translate(70,70)`；`rect 24×24 rx=6`，填 `#FFFFFF`，描边 `#0D8A6A` 宽 2；内部下载到托盘标记，描边 `#0D8A6A` 宽 2.6，圆头圆角 |
| 字形色 | `#FFFFFF` |

两个仓库的高光起始不透明度不同（0.32 与 0.30），这是 Stitch 为了在亮暗两种底色上取得相同视觉强度而做的补偿，保留不改。

### D2 ChatGPT 立方体字形

- 大尺寸版（128 和 256 使用）：`translate(47,47)`；描边宽 10，圆头圆角，`fill=none`。
  - 六边形 `0,-30 26,-15 26,15 0,30 -26,15 -26,-15`。
  - 三条内线从 `0,0` 分别连到 `-26,-15`、`26,-15`、`0,30`。
  - 字形整体偏左上 3 单位，给角标留出间隙。
- 小尺寸版（64 及以下）：`translate(50,50)`，描边宽 10。
  - 六边形 `0,-27 23.4,-13.5 23.4,13.5 0,27 -23.4,13.5 -23.4,-13.5`，内线同理。
  - 不放角标，字形居中。
- 立方体由直线组成，本身就是"安装包"的隐喻，与 OpenAI 的曲线交织结拓扑不同。备选的"交织六边形结"在第 1 轮就因为太接近官方标志而被否决。

### D3 尺寸到源文件的映射

| 输出 | 源文件 |
|---|---|
| ICO 16/24/32/48/64 层 | `app-icon-small.svg` |
| ICO 128/256 层，`128x128.png`，`128x128@2x.png`(256)，`icon.png`(256) | `app-icon.svg` |
| `32x32.png` | `app-icon-small.svg` |

- 角标分界取"128 及以上"，原因是 48px 时角标会糊成一个色点。
- ICO 层顺序：32 放第一层，其余按 16、24、48、64、128、256 排列。
- 每层都以 PNG 格式内嵌、32 位 RGBA。
- 新增 `128x128@2x.png`，使输出文件集合与 `claude-desktop-offline` 一致。

### D4 生成工具：`ui/scripts/gen-icons.mjs` + `@resvg/resvg-js`

- 源文件放在 `src-tauri/icons/source/app-icon.svg` 和 `app-icon-small.svg`。
- 新增 npm script `icons`，执行方式为 `npm --prefix ui run icons`。脚本依次完成：
  1. 用 resvg 按目标像素直接栅格化 SVG。不从大图缩小，小尺寸边缘因此保持清晰。
  2. 写出各个 PNG。
  3. 手写 ICO 封装：6 字节 ICONDIR，每层 16 字节 ICONDIRENTRY，后接各层 PNG 数据。宽高为 256 时写 0。
- `@resvg/resvg-js` 只作为 devDependency，不进入运行时包。它的预编译二进制覆盖 win32-x64 和 arm64，不需要 Cairo 或 ImageMagick。
- 备选：
  - `tauri icon <svg>`：只接受单一输入，无法给小尺寸换用简化版字形。
  - ImageMagick 或 Inkscape：增加系统依赖。
  - 手工导出：违反 spec 中"Vector source of truth"一条。
- 确定性：固定 resvg 版本，并由 lockfile 锁定；字形不依赖字体。

### D5 配置

- 在 `tauri.conf.json` 的 `bundle` 中新增 `"icon": ["icons/32x32.png", "icons/128x128.png", "icons/128x128@2x.png", "icons/icon.png", "icons/icon.ico"]`。
- 改为显式声明，而不是继续依赖缺省路径，从而与 `claude-desktop-offline` 保持一致，图标来源一目了然。

## Risks / Trade-offs

- [两个仓库各持一份家族参数，容易漂移] → 两份 design 的 D1 表格保持一致；`gen-icons.mjs` 与源 SVG 的结构在两仓库间逐字一致，只有颜色和字形不同。修改任一方时需在另一仓库开同名变更。
- [16px 时六边形内的三条内线可能糊在一起] → 先在实际像素下检查；如果不可读，只在 16 和 24 层把描边减到 9，而不是删掉内线。
- [Explorer 图标缓存导致新图标不生效] → 验证时改名复制 exe，或执行 `ie4uinit.exe -show` 刷新缓存后再看。

## Migration Plan

- 直接替换 `src-tauri/icons/` 下的文件，并新增 `128x128@2x.png`，不涉及数据迁移。回滚就是 git revert 本次提交。
