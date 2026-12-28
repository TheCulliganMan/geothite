#!/bin/sh
# Media and the audio library are supplied locally, outside the source tree.
set -eu
cd "$(dirname "$0")/.."
source_dir=${1:?Pass a Northstar media directory}
out=${2:?Pass a web output directory}
dex=${CRYSTAL_NORTHSTAR_POKEDEX:-"$source_dir/../pokedex"}
sounds=${CRYSTAL_NORTHSTAR_SOUNDS:-"$source_dir/sounds/index.html"}
test -s "$dex/index.html" || { echo "Missing Northwoods Pokédex export: $dex" >&2; exit 1; }
test -s "$sounds" || { echo "Missing Northstar Explorer: $sounds" >&2; exit 1; }
for file in 0.webp 1.webp 2.webp 3.webp minnesota.mp4; do
    test -s "$source_dir/$file" || { echo "Missing Northstar media $source_dir/$file" >&2; exit 1; }
done
mkdir -p "$out/northstar"
node tools/stage-northstar-client.mjs "$out"
for file in 0.webp 1.webp 2.webp 3.webp minnesota.mp4; do
    cp "$source_dir/$file" "$out/northstar/$file"
done
node tools/stage-northstar-sounds.mjs "$sounds" "$out/northstar/sounds"
# Keep the game beside its WASM and workers. A pre-versioned web root already
# has their content hashes in the game document, including on a second run.
player=web-client/index.html
for page in "$out/index.html" "$out/player.html"; do
    if [ -s "$page" ] && grep -Fq 'id="game-client"' "$page"; then
        player=$page
        break
    fi
done
if [ -n "${CRYSTAL_NORTHSTAR_DOWNLOADS:-}" ]; then
    node tools/stage-northstar-downloads.mjs "$out" "$CRYSTAL_NORTHSTAR_DOWNLOADS"
elif [ -n "${CRYSTAL_NORTHSTAR_LINUX:-}${CRYSTAL_NORTHSTAR_MAC:-}${CRYSTAL_NORTHSTAR_WINDOWS:-}" ]; then
    node tools/stage-northstar-downloads.mjs "$out" "${CRYSTAL_NORTHSTAR_LINUX:-}" \
        "${CRYSTAL_NORTHSTAR_MAC:-}" "${CRYSTAL_NORTHSTAR_WINDOWS:-}"
elif [ -f "$source_dir/../downloads/SHA256SUMS.txt" ]; then
    node tools/stage-northstar-downloads.mjs "$out" "$source_dir/../downloads"
elif [ "${CRYSTAL_NORTHSTAR_RELEASE:-0}" = 1 ]; then
    echo "Release requires verified North Star desktop downloads" >&2
    exit 1
fi
node tools/stage-northstar-pages.mjs "$source_dir" "$out" "$player"
mv "$out/player.html.next" "$out/player.html"
mv "$out/index.html.next" "$out/index.html"
node tools/clean-northstar-web.mjs "$out"
node tools/stage-northstar-dex.mjs "$dex" "$out/pokedex"
if [ -n "${CRYSTAL_NORTHSTAR_MOVE_GALLERY:-}" ]; then
    node tools/stage-northstar-move-gallery.mjs "$out" "$CRYSTAL_NORTHSTAR_MOVE_GALLERY"
fi
if [ -n "${CRYSTAL_NORTHSTAR_DEX_RECORDS:-}" ]; then
    node tools/sync-northstar-dex.mjs "$CRYSTAL_NORTHSTAR_DEX_RECORDS" "$out/pokedex" "$out/pokedex"
fi
node tools/refresh-northstar-dex-shell.mjs "$out" --check
cp web-client/northstar/redirect.html "$out/northstar/index.html"
if [ "${CRYSTAL_NORTHSTAR_RELEASE:-0}" = 1 ]; then
    mkdir -p "$out/tui"
    printf '%s' '<!doctype html><meta charset="utf-8"><meta http-equiv="refresh" content="0;url=/#play/2d"><title>Northstar</title><a href="/#play/2d">Play Northstar</a>' > "$out/tui/index.html"
fi
for page in "$out/index.html" "$out/player.html" "$out/northstar/index.html" \
    "$out"/explorer/*.html "$out"/explorer/*.js "$out"/explorer/*.css "$out"/explorer/*.json \
    "$out"/northstar/*.js "$out"/northstar/*.css "$out"/pokedex/*.js "$out"/pokedex/*.css "$out"/northstar/*/index.html \
    "$out"/pokedex/*.html "$out"/pokedex/species/*.html; do
    if [ -f "$page.gz" ]; then gzip -9 -c "$page" > "$page.gz"; fi
done
printf '%s\n' "North Star ready at / and /#play"
