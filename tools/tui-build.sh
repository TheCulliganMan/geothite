#!/bin/sh
# Build only the shared Rust terminal client; generated output stays ignored.
set -eu
cd "$(dirname "$0")/.."
. tools/preview-assets.sh
command -v wasm-bindgen >/dev/null 2>&1 || { echo "Install wasm-bindgen-cli matching Cargo.lock before building the TUI" >&2; exit 1; }
TUI_WEB_ROOT="${TUI_WEB_ROOT:-target/tui-web}"
mkdir -p "$TUI_WEB_ROOT/tui"
stage_preview_painter "$TUI_WEB_ROOT/tui"
# Large Minnesota packs need more stack during the standalone TUI's decode.
cargo rustc --locked -p geothite --lib --target wasm32-unknown-unknown --profile web-release -- -C link-arg=-zstack-size=16777216
wasm-bindgen "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/web-release/geothite.wasm" --target web --no-typescript --out-dir "$TUI_WEB_ROOT/tui"
cp web-client/tui/index.html web-client/tui/browser.js web-client/tui/bridge.js web-client/tui/session.js web-client/tui/browser.css web-client/tui/ascii-frame.js "$TUI_WEB_ROOT/tui/"
cp web-client/game-gestures.js "$TUI_WEB_ROOT/"
sh tools/version-tui-bundle.sh "$TUI_WEB_ROOT/tui"
TUI_LOCAL_PACK="${TUI_LOCAL_PACK:-content-packs/realtime-clock.browser.crystalpack}"
if test -s "$TUI_LOCAL_PACK"; then
    copy_preview_file "$TUI_LOCAL_PACK" "$TUI_WEB_ROOT/realtime-clock.browser.crystalpack"
fi
