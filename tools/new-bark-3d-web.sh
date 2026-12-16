#!/bin/sh
# Build the actual production game with New Bark's modeled renderer locally.
# Requires the repository's Rust toolchain, wasm32 target and wasm-bindgen 0.2.129.
# Content remains external/ignored. No downloads or deployment are performed here.
set -eu
cd "$(dirname "$0")/.."
. tools/preview-assets.sh
PACK="${CRYSTAL_PACK:-content-packs/core-modular.browser.crystalpack}"
OUT="${CRYSTAL_WEB_OUT:-target/new-bark-3d-web}"
TARGET="${CARGO_TARGET_DIR:-target}"
PROFILE="${CRYSTAL_WEB_PROFILE:-wasm-dev}"
# Workers activate only when 3D is used. Keep explicit controls for profiling
# and preserve the earlier per-worker QA environment names for callers.
CPU_WORKERS="${CRYSTAL_CPU_WORKERS:-1}"
TERRAIN_WORKER="${CRYSTAL_TERRAIN_WORKER:-${CRYSTAL_TERRAIN_WORKER_QA:-$CPU_WORKERS}}"
ACTOR_WORKER="${CRYSTAL_ACTOR_WORKER:-${CRYSTAL_ACTOR_WORKER_QA:-$CPU_WORKERS}}"
WEBGPU="${CRYSTAL_WEBGPU:-1}"
case "$PROFILE" in
    wasm-dev|web-release) ;;
    *) echo 'CRYSTAL_WEB_PROFILE must be wasm-dev or web-release.' >&2; exit 1 ;;
esac
[ -f "$PACK" ] || { echo "Missing compatible content pack: $PACK" >&2; exit 1; }
BINDGEN="${WASM_BINDGEN:-wasm-bindgen}"
command -v "$BINDGEN" >/dev/null 2>&1 || { echo 'Install official wasm-bindgen-cli 0.2.129.' >&2; exit 1; }
[ "$("$BINDGEN" --version)" = 'wasm-bindgen 0.2.129' ] || {
    echo 'This Cargo.lock requires wasm-bindgen-cli 0.2.129; set WASM_BINDGEN to its executable.' >&2
    exit 1
}
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-1}"
# One native tool graph. No graphical executable, TUI or authoring tools.
cargo build --locked --no-default-features -p crystal-web-server -p crystal-assets -p crystal-voxel-view \
    --bin crystal-web-server --bin verify_crystalpack --bin bundle_open_models --bin bundle_open_people
"$TARGET/debug/verify_crystalpack" "$PACK" --desktop
FEATURES=fullscreen-scaling,voxel-view
# Keep the New Bark inspection build separate from the Northstar campaign.
if [ -z "${CRYSTAL_NORTHSTAR_ASSETS:-}" ]; then
    FEATURES=$FEATURES,location-tester
fi
set --
if [ "$TERRAIN_WORKER" = 1 ]; then
    FEATURES=$FEATURES,terrain-worker-qa
    set -- "$@" -p crystal-terrain-worker
fi
if [ "$ACTOR_WORKER" = 1 ]; then
    FEATURES=$FEATURES,actor-worker-qa
    set -- "$@" -p crystal-actor-worker
fi
if [ "$#" -gt 0 ]; then
    if [ "${CRYSTAL_SCENERY_FULL_DETAIL:-0}" = 1 ]; then
        set -- "$@" --features crystal-voxel-view/scenery-full-detail
    fi
    cargo build --locked --profile "$PROFILE" "$@" --target wasm32-unknown-unknown
fi
if [ "${CRYSTAL_ALLOCATIONS:-0}" = 1 ]; then
    FEATURES=$FEATURES,allocation-tester
fi
if [ "${CRYSTAL_SCENERY_FULL_DETAIL:-0}" = 1 ]; then
    FEATURES=$FEATURES,crystal-voxel-view/scenery-full-detail
fi
cargo build --locked --profile "$PROFILE" -p crystal-bevy --bin crystal-bevy \
    --features "$FEATURES" --target wasm32-unknown-unknown
cargo web-audio --profile "$PROFILE"
mkdir -p "$OUT"
wasm="$TARGET/wasm32-unknown-unknown/$PROFILE"
if [ "$TERRAIN_WORKER" = 1 ]; then
    stage_preview_bindings "$OUT" crystal-terrain-worker "$wasm/crystal_terrain_worker.wasm"
fi
if [ "$ACTOR_WORKER" = 1 ]; then
    stage_preview_bindings "$OUT" crystal-actor-worker "$wasm/crystal_actor_worker.wasm"
fi
stage_preview_bindings "$OUT" crystal-bevy "$wasm/crystal-bevy.wasm"
# Keep separate modern and WebGL artifacts: their uniform layouts differ.
if [ "$WEBGPU" = 1 ]; then
    cargo build --locked --profile "$PROFILE" -p crystal-bevy --bin crystal-bevy \
        --features "$FEATURES,browser-webgpu" --target wasm32-unknown-unknown
    stage_preview_bindings "$OUT" crystal-bevy-webgpu "$wasm/crystal-bevy.wasm"
    printf '%s\n' '{"webgpu":{"module":"./crystal-bevy-webgpu.js","binary":"./crystal-bevy-webgpu_bg.wasm"}}' > "$OUT/renderer-bundles.json"
else
    rm -f "$OUT/renderer-bundles.json"
fi
stage_preview_bindings "$OUT" crystal-audio "$wasm/crystal_audio.wasm"
cp web-client/*.js web-client/*.css web-client/index.html "$OUT/"
if [ -n "${CRYSTAL_NORTHSTAR_ASSETS:-}" ]; then
    sh tools/stage-northstar.sh "$CRYSTAL_NORTHSTAR_ASSETS" "$OUT"
else
    node tools/stage-northstar-icons.mjs "$OUT"
fi
# The renderer chooser loads the painted TUI integration on demand.
if [ -d web-client/tui ]; then
    mkdir -p "$OUT/tui"
    cp -R web-client/tui/. "$OUT/tui/"
    stage_preview_painter "$OUT/tui"
fi
# The server derives its clock/customization pack from the core-named input;
# the browser-named copy also makes a static disposable preview self-contained.
copy_preview_file "$PACK" "$OUT/core-modular.browser.crystalpack"
copy_preview_file "$PACK" "$OUT/realtime-clock.browser.crystalpack"
# Character artwork is required. Bundling rejects missing/invalid rigs.
CRYSTAL_OPEN_MODEL_ROOT="${CRYSTAL_OPEN_MODEL_ROOT:-assets/open-models}"
GEOTHITE_VALIDATE_ART_ONLY=0 "$TARGET/debug/bundle_open_models" "$CRYSTAL_OPEN_MODEL_ROOT" "$OUT/open-models.json"
GEOTHITE_VALIDATE_ART_ONLY=0 "$TARGET/debug/bundle_open_people" "$CRYSTAL_OPEN_MODEL_ROOT" "$OUT/open-people.json"
entry='/?multiplayer=off&preview=new-bark'
if [ -n "${CRYSTAL_NORTHSTAR_ASSETS:-}" ]; then
    entry='/#play'
fi
printf '\nBuilt %s. Run:\nCRYSTAL_DATA_DIR=target/new-bark-3d-data "%s/debug/crystal-web-server" --dir "%s" --port 3003\nOpen http://localhost:3003%s\n' "$OUT" "$TARGET" "$OUT" "$entry"
