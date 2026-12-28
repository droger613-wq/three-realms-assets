#!/usr/bin/env node
// Pick the frames of pixelfx effects the game shows and pack them into sheets.
//
// usage: node tools/build_effects.mjs <checkout of github.com/patch-gg/pixelfx>
//
// Writes crates/game-client/assets/effects/<name>.png and effects.json. The
// colours are premultiplied: what glows adds to the picture behind it, which
// also looks right on the bright grass.
import { copyFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const lib = resolve(process.argv[2] ?? "");
const { canvas, loadEffect, renderFrames } = await import(pathToFileURL(join(lib, "tools/lib/fxlib.mjs")));
const out = join(dirname(fileURLToPath(import.meta.url)), "../crates/game-client/assets/effects");
mkdirSync(out, { recursive: true });

// Seconds are short on purpose: many skills go off at the same time.
const PICK = [
  { name: "fire", from: "fire/flame-pillar", frames: [20, 22, 24, 26, 28, 32, 36, 40, 44, 68, 72, 76, 80, 84, 92] },
  { name: "water", from: "water/geyser", frames: [36, 38, 40, 42, 44, 48, 52, 56, 60, 88, 92, 96, 100, 104, 110] },
  { name: "light", from: "holy/smite", frames: [13, 15, 17, 19, 20, 21, 22, 23, 25, 27, 29, 32, 36, 42] },
  { name: "dark", from: "shadow/dark-explosion", frames: [14, 17, 19, 21, 23, 25, 28, 31, 35, 42, 49, 56, 60, 63, 68, 74, 80, 88] },
  { name: "crit", from: "impacts/crit-hit", frames: [0, 1, 2, 3, 4, 5, 6, 8, 10, 12] },
  // Grey, so the game can give it the colour of the element. Turns around the hero.
  {
    name: "slash", from: "melee/scythe-reap", frames: [7, 8, 9, 10, 12, 14, 24, 27, 30, 34, 38], pivot: [85, 58],
    palette: ["#5a5a5a", "#747474", "#8e8e8e", "#a8a8a8", "#c4c4c4", "#e8e8e8", "#ffffff", "#ffffff"],
  },
];

const list = {};
for (const p of PICK) {
  const fx = await loadEffect(p.from);
  const r = renderFrames(fx, { actor: false, options: p.palette ? { palette: p.palette } : undefined });
  const pics = p.frames.map((n) => {
    const { raw, light } = r.frames[n], px = new Uint8ClampedArray(r.w * r.h * 4);
    for (let i = 0; i < raw.length; i++) {
      const a = raw[i] >>> 24;
      for (let k = 0; k < 3; k++) px[i * 4 + k] = ((raw[i] >>> (k * 8)) & 255) * (a / 255) + ((light[i] >>> (k * 8)) & 255);
      px[i * 4 + 3] = a;
    }
    return px;
  });
  // The part of the picture that is ever used, and an empty edge around it.
  let [x0, y0, x1, y1] = [r.w, r.h, 0, 0];
  for (const px of pics) for (let y = 0; y < r.h; y++) for (let x = 0; x < r.w; x++) {
    const i = (y * r.w + x) * 4;
    if (Math.max(px[i], px[i + 1], px[i + 2], px[i + 3]) < 10) continue;
    [x0, y0, x1, y1] = [Math.min(x0, x), Math.min(y0, y), Math.max(x1, x + 1), Math.max(y1, y + 1)];
  }
  const [w, h] = [x1 - x0 + 2, y1 - y0 + 2];
  const cols = Math.min(pics.length, Math.ceil(Math.sqrt((pics.length * h) / w)));
  const rows = Math.ceil(pics.length / cols);
  const sheet = canvas(cols * w, rows * h, [0, 0, 0, 0]);
  pics.forEach((px, n) => {
    // Copied as it is: pasting would dim what only glows.
    const left = (n % cols) * w + 1, top = Math.floor(n / cols) * h + 1;
    for (let y = 0; y < h - 2; y++) {
      const at = ((y + y0) * r.w + x0) * 4;
      sheet.data.set(px.subarray(at, at + (w - 2) * 4), ((top + y) * cols * w + left) * 4);
    }
  });
  const png = sheet.png(), pivot = p.pivot ?? fx.meta.origin;
  writeFileSync(join(out, `${p.name}.png`), png);
  list[p.name] = { frames: pics.length, cols, rows, size: [w, h], pivot: [pivot[0] - x0 + 1, pivot[1] - y0 + 1] };
  console.log(p.name, `${cols * w}x${rows * h}`, `${Math.round(png.length / 1024)} KB`);
}
writeFileSync(join(out, "effects.json"), JSON.stringify(list, null, 1) + "\n");
copyFileSync(join(lib, "LICENSE"), join(out, "LICENSE.txt"));
