#!/usr/bin/env bash
# Build the WASM trial into web/dist (WebGL2 baseline, PWA shell).
# Needs: rustup target wasm32-unknown-unknown, wasm-bindgen-cli matching
# Cargo.lock, optional wasm-opt (binaryen) for size.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
DIST=web/dist
cargo build --release -p game-client --target wasm32-unknown-unknown
rm -rf "$DIST"
mkdir -p "$DIST/pkg" "$DIST/assets"
wasm-bindgen --target web --out-name game_client --out-dir "$DIST/pkg" \
  target/wasm32-unknown-unknown/release/game-client.wasm
if command -v wasm-opt >/dev/null; then
  wasm-opt -Os --enable-bulk-memory --enable-nontrapping-float-to-int \
    -o "$DIST/pkg/game_client_bg.wasm.opt" "$DIST/pkg/game_client_bg.wasm"
  mv "$DIST/pkg/game_client_bg.wasm.opt" "$DIST/pkg/game_client_bg.wasm"
else
  echo "wasm-opt not found; skipping size optimization"
fi
cp web/index.html web/manifest.webmanifest web/icon.svg web/sw.js "$DIST/"
# Cache-busting build id: commit short SHA in CI (GITHUB_SHA) or local git.
if [ -n "${GITHUB_SHA:-}" ]; then
  BUILD_COMMIT="$(printf '%s' "$GITHUB_SHA" | cut -c1-7)"
elif BUILD_COMMIT="$(git -C .. rev-parse --short=7 HEAD 2>/dev/null)"; then
  :
elif BUILD_COMMIT="$(git rev-parse --short=7 HEAD 2>/dev/null)"; then
  :
else
  BUILD_COMMIT="dev-$(date +%Y%m%d%H%M%S)"
fi
BUILD_COMMIT="$(printf '%s' "$BUILD_COMMIT" | tr -cd 'A-Za-z0-9._-')"
echo "build commit: $BUILD_COMMIT"
# Inject into resource URLs (?v=<commit>), SW cache name and version badge.
for f in "$DIST/index.html" "$DIST/sw.js" "$DIST/manifest.webmanifest"; do
  sed -i.bak "s/__BUILD_COMMIT__/$BUILD_COMMIT/g" "$f" && rm -f "$f.bak"
done
printf '{"commit":"%s"}\n' "$BUILD_COMMIT" > "$DIST/version.json"
# Only assets the trial scene actually loads (keeps download small).
SRC=crates/game-client/assets
# CI checkout has no binary assets under client; models live in repo root.
MODELS="$SRC/models"; [ -d "$MODELS/buildings_art" ] || MODELS=../models
mkdir -p "$DIST/assets/models/buildings_art" "$DIST/assets/models/characters" \
  "$DIST/assets/models/props" "$DIST/assets/models/monsters" \
  "$DIST/assets/portraits" "$DIST/assets/fonts"
for b in bld_01_guild_hall bld_02_tavern bld_03_hotspring_ryokan \
    bld_04_shrine_torii bld_06_smithy_workshop bld_07_farm_cottage \
    bld_08_mine_entrance bld_09_apothecary bld_14_restaurant \
    bld_15_warehouse_market bld_16_bamboo_path; do
  cp "$MODELS/buildings_art/$b.glb" "$DIST/assets/models/buildings_art/"
done
cp "$MODELS/characters/female_lika_slim.glb" \
   "$MODELS/characters/tiger_beastman_baru.glb" "$DIST/assets/models/characters/"
cp "$MODELS/props/hotspring_pool.glb" "$MODELS/props/bath_bucket_towel.glb" \
   "$MODELS/props/wooden_lantern.glb" "$MODELS/props/mana_crystal_node.glb" \
   "$DIST/assets/models/props/"
cp "$MODELS/monsters/slime_water.glb" "$DIST/assets/models/monsters/"
cp "$SRC/portraits/"*.jpg "$DIST/assets/portraits/" 2>/dev/null || echo "portraits missing in repo; skipping (dialogue portrait blank)"
# Use the shipped subset only if it covers every i18n glyph; a stale
# subset silently blanks new button labels (e.g. 營/繼續).
FONT_OK=0
if [ -f "$SRC/fonts/noto-sans-tc-subset.ttf" ] && python3 -c 'import fontTools' 2>/dev/null; then
  if python3 - "$SRC/i18n/zh-TW.json" "$SRC/fonts/noto-sans-tc-subset.ttf" <<'PYEOF'
import json, sys
from fontTools.ttLib import TTFont
chars = set()
def walk(x):
    if isinstance(x, str): chars.update(x)
    elif isinstance(x, dict):
        for v in x.values(): walk(v)
    elif isinstance(x, list):
        for v in x: walk(v)
walk(json.load(open(sys.argv[1])))
cmap = TTFont(sys.argv[2]).getBestCmap()
sys.exit(0 if all(ord(c) in cmap for c in chars if ord(c) > 127) else 1)
PYEOF
  then FONT_OK=1; fi
fi
if [ "$FONT_OK" = 1 ]; then
  cp "$SRC/fonts/noto-sans-tc-subset.ttf" "$DIST/assets/fonts/"
else
  # CI has no binary subset. Do NOT ship the variable font as-is: its
  # default instance is Thin (wght=100) and Bevy/Parley renders the UI
  # text invisibly. Instantiate wght=400 and subset to the i18n glyphs.
  echo "font missing; building static Noto Sans TC subset (OFL)"
  FONT_TMP="$(mktemp -d)"
  curl -fsSL -o "$FONT_TMP/NotoSansTC-var.ttf" \
    "https://github.com/google/fonts/raw/main/ofl/notosanstc/NotoSansTC%5Bwght%5D.ttf"
  python3 -c 'import fontTools' 2>/dev/null || \
    python3 -m pip install --quiet --break-system-packages fonttools
  python3 - "$SRC/i18n/zh-TW.json" "$FONT_TMP/chars.txt" <<'PYEOF'
import json, sys
chars = set()
def walk(x):
    if isinstance(x, str): chars.update(x)
    elif isinstance(x, dict):
        for v in x.values(): walk(v)
    elif isinstance(x, list):
        for v in x: walk(v)
walk(json.load(open(sys.argv[1])))
chars.update('0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz'
             ' .,;:!?()[]{}<>+-*/=%_#@|~^&\'"✓○✗→·—…')
open(sys.argv[2], 'w').write(''.join(sorted(chars)))
PYEOF
  python3 -m fontTools.varLib.instancer "$FONT_TMP/NotoSansTC-var.ttf" \
    wght=400 -o "$FONT_TMP/NotoSansTC-400.ttf" >/dev/null
  python3 -m fontTools.subset "$FONT_TMP/NotoSansTC-400.ttf" \
    --text-file="$FONT_TMP/chars.txt" \
    --output-file="$DIST/assets/fonts/noto-sans-tc-subset.ttf" \
    --layout-features='*' --name-IDs='*' \
    --notdef-glyph --notdef-outline --recommended-glyphs
  rm -rf "$FONT_TMP"
fi
echo "dist size:"; du -sh "$DIST"; find "$DIST" -type f | sort
echo "serve: python3 -m http.server --directory $DIST 8000"
