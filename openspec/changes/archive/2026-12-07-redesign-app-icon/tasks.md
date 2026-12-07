# Tasks

## 1. 矢量源文件

- [x] 1.1 按 design D1/D2 写 `src-tauri/icons/source/app-icon.svg`（100×100，含底块、高光、立方体大尺寸版、角标），用浏览器打开并与 Stitch 第 7 轮画板 256px 图并排比对，验证几何与配色一致
- [x] 1.2 按 design D1/D2 写 `src-tauri/icons/source/app-icon-small.svg`（无角标、立方体小尺寸版居中），用浏览器打开验证无角标且字形不贴边

## 2. 生成脚本

- [x] 2.1 在 `ui/package.json` 添加 devDependency `@resvg/resvg-js@2.6.2` 和 script `"icons": "node scripts/gen-icons.mjs"`，执行 `npm --prefix ui install` 验证 lockfile 更新且安装成功
- [x] 2.2 实现 `ui/scripts/gen-icons.mjs`：按 design D3 映射栅格化两个 SVG，写出 `32x32.png`、`128x128.png`、`128x128@2x.png`、`icon.png`，并封装 7 层 PNG 格式 `icon.ico`（32 在首层，256 的宽高字节写 0）；执行 `npm --prefix ui run icons` 验证全部文件生成
- [x] 2.3 再执行一次 `npm --prefix ui run icons`，用 `git status --porcelain src-tauri/icons` 验证工作区无差异（确定性）
- [x] 2.4 用 `file src-tauri/icons/icon.ico` 及一段读取 ICONDIR 的脚本验证 ICO 恰好含 16/24/32/48/64/128/256 七层且均为 RGBA PNG
- [x] 2.5 在 README.md「从源码构建」中加一句图标重新生成命令 `npm --prefix ui run icons` 及 SVG 源路径，验证命令可按原样运行

## 3. 配置

- [x] 3.1 按 design D5 新增 `src-tauri/tauri.conf.json` 的 `bundle.icon`，执行 `cargo check -p chatgpt-offline` 验证 tauri-build 能解析全部图标路径

## 4. 可读性与集成检查

- [x] 4.1 将 16/24/32/48 px PNG 层 1:1 放到 Windows 11 深色和浅色底上检查，验证六边形与 Y 形内线在 16px 下仍可辨认为立方体；若不满足按 design Risks 中的回退参数调整 SVG 并重跑 2.2-2.4
- [x] 4.2 与姊妹仓库 `claude-desktop-offline` 的生成结果并排渲染 128px（浅/深底），验证底块、圆角、高光、角标位置一致，满足 spec「Shared icon family grammar」
- [x] 4.3 执行 `npm --prefix ui run build` 与 `cargo build -p chatgpt-offline --release`，复制 exe 为新文件名后在资源管理器查看并启动 GUI，验证文件图标、标题栏和任务栏图标均为新图标

## Workflow follow-up

- 两个仓库的 `redesign-app-icon` 同步完成后再分别归档，保持家族参数一致。
