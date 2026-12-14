# app-icon Specification

## Purpose

定义 ChatGPT Offline 可执行文件、窗口与任务栏图标的视觉身份契约：多分辨率位图集合、小尺寸可读性、与姊妹项目 `claude-desktop-offline` 共享的图标家族语法，以及以矢量源文件为唯一来源的再生成方式。

## Requirements

### Requirement: Multi-resolution executable icon
The portable ChatGPT Offline executable SHALL embed one icon resource containing dedicated 32-bit RGBA images at 16, 24, 32, 48, 64, 128 and 256 pixels, so that Windows shell surfaces (Explorer, taskbar, Alt+Tab, Start, desktop shortcuts) select a native image instead of rescaling a neighbouring size.

#### Scenario: Inspecting the embedded icon sizes
- **WHEN** the icon resource of a release build of the ChatGPT Offline executable is extracted
- **THEN** it contains exactly one image for each of 16, 24, 32, 48, 64, 128 and 256 pixels, each with an alpha channel

#### Scenario: Window and taskbar icon match the executable icon
- **WHEN** the user launches the executable in GUI mode on Windows
- **THEN** the window title bar and taskbar button show the same ChatGPT Offline icon as the executable file in Explorer

### Requirement: Shared icon family grammar
The icon SHALL use the family grammar shared with `claude-desktop-offline`: a full-bleed rounded-square tile with 22% corner radius, a subtle vertical tile gradient, a hairline edge, and a single bold glyph centered on the tile. ChatGPT Offline SHALL follow the official ChatGPT app icon look in a warmer, layered rendering: a warm ivory `#FFFDF9` to `#EEEAE3` tile lit from the top left, a top-light/bottom-dark hairline edge, and a warm charcoal `#34312D` to `#121110` glyph whose over/under gaps reveal the tile, with a soft drop shadow on images at 128 pixels and above. Images at 64 pixels and below SHALL use a heavier, larger knot without the drop shadow so the strands stay legible.

#### Scenario: Side-by-side family check
- **WHEN** the ChatGPT Offline and Claude Offline icons are rendered next to each other at the same size on light and dark backgrounds
- **THEN** both show identical tile shape, corner radius, highlight treatment, glyph stroke weight class and badge placement, differing only in tile color and glyph

### Requirement: Offline package badge on large sizes only
Icon images at 128 pixels and above SHALL carry the shared offline-package badge: a solid circular chip with a down-arrow-onto-baseline mark, separated from the tile by a ring in the tile color and docked inside the lower-right corner of the tile. Images at 64 pixels and below SHALL NOT carry the badge.

#### Scenario: Badge presence by size
- **WHEN** the 256 and 128 pixel images are compared with the 64, 48, 32, 24 and 16 pixel images
- **THEN** only the 256 and 128 pixel images show the badge, and the glyph never overlaps or touches it

### Requirement: Small-size legibility
Icon images at 64 pixels and below SHALL use a simplified glyph variant that is centered on the tile and enlarged relative to the large variant, so that the glyph remains distinguishable from the tile at 16 pixels.

#### Scenario: Taskbar at 100% scaling
- **WHEN** the 16 and 24 pixel images are viewed at actual pixel size on a Windows 11 dark taskbar background
- **THEN** the hexagon outline and its inner Y strokes remain recognizable as a cube and are not reduced to a single blurred blob

### Requirement: Official-style interlaced glyph
The ChatGPT Offline glyph SHALL follow the visual language of the official ChatGPT app icon: six identical rounded links rotated 60° apart and woven over and under each other into one closed knot with no loose ends. It SHALL be drawn from repository geometry rather than traced from the OpenAI logo artwork.

#### Scenario: Glyph review
- **WHEN** the 256 pixel image is inspected
- **THEN** all six links are complete, every crossing alternates over and under, and no link is cut by a visible seam

### Requirement: Vector source of truth
All committed raster icon files SHALL be generated from committed SVG source files by one documented repository command, without manual pixel editing, so that any future change edits only the SVG sources.

#### Scenario: Regenerating icon assets
- **WHEN** a developer runs the documented icon generation command on a clean checkout
- **THEN** every PNG and ICO file under `src-tauri/icons/` is rewritten from the SVG sources and the working tree shows no differences
