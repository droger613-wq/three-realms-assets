#!/usr/bin/env bash
# Build the WASM trial into web/dist (WebGL2 baseline, PWA shell).
# Needs: rustup target wasm32-unknown-unknown, wasm-bindgen-cli matching
# Cargo.lock, optional wasm-opt (binaryen) for size.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
DIST=web/dist
cargo build --locked --release -p game-client --target wasm32-unknown-unknown
rm -rf "$DIST"
mkdir -p "$DIST/pkg" "$DIST/assets"
wasm-bindgen --target web --out-name game_client --out-dir "$DIST/pkg" \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/game-client.wasm"
if command -v wasm-opt >/dev/null; then
  wasm-opt -Os --enable-bulk-memory --enable-nontrapping-float-to-int \
    -o "$DIST/pkg/game_client_bg.wasm.opt" "$DIST/pkg/game_client_bg.wasm"
  mv "$DIST/pkg/game_client_bg.wasm.opt" "$DIST/pkg/game_client_bg.wasm"
else
  echo "wasm-opt not found; skipping size optimization"
fi
cp web/index.html web/manifest.webmanifest web/icon.svg web/sw.js web/offline.js "$DIST/"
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
# Inject into resource URLs (?v=<commit>), the update check and version badge.
for f in "$DIST/index.html" "$DIST/offline.js" "$DIST/manifest.webmanifest"; do
  sed -i.bak "s/__BUILD_COMMIT__/$BUILD_COMMIT/g" "$f" && rm -f "$f.bak"
done
printf '{"commit":"%s"}\n' "$BUILD_COMMIT" > "$DIST/version.json"
# Exactly the models named in the client and village data, checked to exist.
# Characters lose the ~70 animation clips the game never plays.
cp -r crates/game-client/assets/ui crates/game-client/assets/sounds crates/game-client/assets/music crates/game-client/assets/effects "$DIST/assets/"
python3 web/copy_models.py ../models "$DIST/assets/models"
# What each file holds, so players only fetch what a new version changed.
python3 web/list_files.py "$DIST" "$BUILD_COMMIT"
echo "dist size:"; du -sh "$DIST"; find "$DIST" -type f | sort
echo "serve: python3 -m http.server --directory $DIST 8000"
