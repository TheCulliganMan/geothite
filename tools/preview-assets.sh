# Shared by local browser previews. Run from the repository root.
copy_preview_file() {
    if ! cmp -s "$1" "$2"; then
        cp "$1" "$2"
    fi
}

preview_digest() {
    if command -v sha256sum >/dev/null; then
        sha256sum "$@"
    else
        shasum -a 256 "$@"
    fi
}

# Record the two installed files and both dependency inputs after npm has
# verified the lock. A different lock, missing file or local edit reinstalls.
stage_preview_painter() (
    set -eu
    base=tools/tui-ascii
    painter=$base/node_modules/ascii.rest
    receipt=$base/node_modules/.geothite-painter
    mkdir -p "$1"
    mount="$painter/dist/mount.js"
    license="$painter/LICENSE"
    painter_digest() {
        preview_digest "$base/package.json" "$base/package-lock.json" "$mount" "$license"
    }
    if ! { test -s "$receipt" && test -s "$mount" && test -s "$license" &&
        current=$(painter_digest) && test "$current" = "$(cat "$receipt")"; }; then
        npm ci --prefix "$base" --ignore-scripts --no-audit --no-fund
        painter_digest > "$receipt"
    fi
    copy_preview_file "$mount" "$1/ascii-mount.js"
    copy_preview_file "$license" "$1/ASCII-LICENSE.txt"
)

# WebGPU and WebGL share a Cargo output filename. Compare the actual WASM
# while each variant is active and keep separate receipts outside the site.
stage_preview_bindings() (
    set -eu
    dest=$1
    stem=$2
    raw=$3
    cli=$(command -v "${WASM_BINDGEN:-wasm-bindgen}")
    js="$dest/$stem.js"
    wasm="$dest/${stem}_bg.wasm"
    cache="${CARGO_TARGET_DIR:-target}/preview-bindings"
    receipt="$cache/$stem.sha256"
    mkdir -p "$cache" "$dest"
    if test -s "$receipt" && test -s "$js" && test -s "$wasm" &&
        current=$(preview_digest tools/preview-assets.sh "$cli" "$raw" "$js" "$wasm") &&
        test "$current" = "$(cat "$receipt")"; then
        return 0
    fi
    "$cli" --target web --no-typescript --remove-name-section --out-dir "$dest" --out-name "$stem" "$raw"
    preview_digest tools/preview-assets.sh "$cli" "$raw" "$js" "$wasm" > "$receipt"
)
