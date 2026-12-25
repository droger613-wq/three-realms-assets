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
if [ -f "$SRC/fonts/noto-sans-tc-subset.ttf" ]; then
  cp "$SRC/fonts/noto-sans-tc-subset.ttf" "$DIST/assets/fonts/"
else
  echo "font missing; downloading Noto Sans TC (OFL) from Google Fonts"
  curl -fsSL -o "$DIST/assets/fonts/noto-sans-tc-subset.ttf" \
    "https://github.com/google/fonts/raw/main/ofl/notosanstc/NotoSansTC%5Bwght%5D.ttf"
fi
echo "dist size:"; du -sh "$DIST"; find "$DIST" -type f | sort
echo "serve: python3 -m http.server --directory $DIST 8000"
