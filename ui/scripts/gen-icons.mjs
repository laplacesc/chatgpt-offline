// Regenerates every raster icon under src-tauri/icons/ from the SVG sources in
// src-tauri/icons/source/. Run with `npm --prefix ui run icons`.
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { Resvg } from "@resvg/resvg-js";

const iconsDir = join(dirname(fileURLToPath(import.meta.url)), "../../src-tauri/icons");
const sources = {
  large: readFileSync(join(iconsDir, "source/app-icon.svg"), "utf8"),
  small: readFileSync(join(iconsDir, "source/app-icon-small.svg"), "utf8"),
};

// Sizes of 64 px and below use the simplified glyph without the offline badge.
const sourceFor = (size) => (size >= 128 ? sources.large : sources.small);

function render(size) {
  return new Resvg(sourceFor(size), { fitTo: { mode: "width", value: size } }).render().asPng();
}

const pngFiles = { "32x32.png": 32, "128x128.png": 128, "128x128@2x.png": 256, "icon.png": 256 };
for (const [name, size] of Object.entries(pngFiles)) {
  writeFileSync(join(iconsDir, name), render(size));
}

// 32 px first so development builds pick a sharp layer; PNG-compressed layers.
const icoSizes = [32, 16, 24, 48, 64, 128, 256];
const layers = icoSizes.map((size) => ({ size, data: render(size) }));
const header = Buffer.alloc(6 + 16 * layers.length);
header.writeUInt16LE(0, 0);
header.writeUInt16LE(1, 2);
header.writeUInt16LE(layers.length, 4);
let offset = header.length;
layers.forEach(({ size, data }, i) => {
  const entry = 6 + 16 * i;
  header.writeUInt8(size >= 256 ? 0 : size, entry);
  header.writeUInt8(size >= 256 ? 0 : size, entry + 1);
  header.writeUInt8(0, entry + 2);
  header.writeUInt8(0, entry + 3);
  header.writeUInt16LE(1, entry + 4);
  header.writeUInt16LE(32, entry + 6);
  header.writeUInt32LE(data.length, entry + 8);
  header.writeUInt32LE(offset, entry + 12);
  offset += data.length;
});
writeFileSync(join(iconsDir, "icon.ico"), Buffer.concat([header, ...layers.map((l) => l.data)]));

console.log(`icons written to ${iconsDir}`);
