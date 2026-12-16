#!/bin/sh
# Build the current dialogue candidate with the production Rust 2D browser client.
# Outputs, content packs and server state remain ignored. No deployment occurs.
set -eu
cd "$(dirname "$0")/.."
. tools/preview-assets.sh
PACK=${CRYSTAL_PACK:-content-packs/minnesota-dialogue-overhaul-v27.crystalpack}
OUT=${CRYSTAL_WEB_OUT:-target/dialogue-overhaul-2d-web}
TARGET=${CARGO_TARGET_DIR:-target/northstar-story}
BINDGEN=${WASM_BINDGEN:-wasm-bindgen}
export CARGO_TARGET_DIR=$TARGET
[ -f "$PACK" ] || { echo "Missing content pack: $PACK" >&2; exit 1; }
[ "$("$BINDGEN" --version)" = 'wasm-bindgen 0.2.129' ] || {
    echo 'Set WASM_BINDGEN to the official wasm-bindgen-cli 0.2.129 executable.' >&2
    exit 1
}
git check-ignore --quiet --no-index "$OUT/core-modular.browser.crystalpack" || {
    echo 'Browser output must remain ignored.' >&2; exit 1;
}
cargo web-renderer --profile wasm-dev
cargo web-audio --profile wasm-dev
cargo web-server
mkdir -p "$OUT"
stage_preview_bindings "$OUT" crystal-bevy "$TARGET/wasm32-unknown-unknown/wasm-dev/crystal-bevy.wasm"
stage_preview_bindings "$OUT" crystal-audio "$TARGET/wasm32-unknown-unknown/wasm-dev/crystal_audio.wasm"
cp web-client/*.js web-client/*.css web-client/index.html "$OUT/"
node tools/stage-northstar-icons.mjs "$OUT"
copy_preview_file "$PACK" "$OUT/core-modular.browser.crystalpack"
copy_preview_file "$PACK" "$OUT/realtime-clock.browser.crystalpack"
printf 'Built native Rust 2D browser review in %s\n' "$OUT"
