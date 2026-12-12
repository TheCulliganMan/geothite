#!/bin/sh
# Media and the audio library are supplied locally, outside the source tree.
set -eu
cd "$(dirname "$0")/.."
source_dir=${1:?Pass a Northstar media directory}
out=${2:?Pass a web output directory}
dex=${CRYSTAL_NORTHSTAR_POKEDEX:-"$source_dir/../pokedex"}
sounds=${CRYSTAL_NORTHSTAR_SOUNDS:-"$source_dir/sounds/index.html"}
guide=${CRYSTAL_NORTHSTAR_GUIDE:-"$source_dir/guide.pdf"}
if [ ! -s "$guide" ] && [ -z "${CRYSTAL_NORTHSTAR_GUIDE:-}" ]; then
    guide=output/pdf/Minnesota-Geothite-Players-Guide.pdf
fi
test -s "$guide" || { echo "Missing Northstar player's guide: $guide" >&2; exit 1; }
test -s "$dex/index.html" || { echo "Missing Northwoods Pokédex export: $dex" >&2; exit 1; }
test -s "$sounds" || { echo "Missing Northstar Explorer: $sounds" >&2; exit 1; }
for file in 0.webp 1.webp 2.webp 3.webp minnesota.mp4 atlas/index.html studio/index.html; do
    test -s "$source_dir/$file" || { echo "Missing Northstar media $source_dir/$file" >&2; exit 1; }
done
mkdir -p "$out/northstar/atlas" "$out/northstar/studio" "$out/pokedex"
cp web-client/northstar/*.js web-client/northstar/*.css "$out/northstar/"
cp web-client/audio-unlock.js "$out/"
for file in 0.webp 1.webp 2.webp 3.webp minnesota.mp4; do
    cp "$source_dir/$file" "$out/northstar/$file"
done
cp "$guide" "$out/northstar/guide.pdf"
node tools/stage-northstar-sounds.mjs "$sounds" "$out/northstar/sounds"
node tools/stage-northstar-dex.mjs "$dex" "$out/pokedex"
# Keep the game beside its WASM and workers. A pre-versioned web root already
# has their content hashes in the game document, including on a second run.
player=web-client/index.html
for page in "$out/index.html" "$out/player.html"; do
    if [ -s "$page" ] && grep -Fq 'id="game-client"' "$page"; then
        player=$page
        break
    fi
done
node tools/stage-northstar-pages.mjs "$source_dir" "$out" "$player"
mv "$out/player.html.next" "$out/player.html"
cp web-client/northstar/index.html "$out/index.html"
cp web-client/northstar/redirect.html "$out/northstar/index.html"
for page in "$out/index.html" "$out/player.html" "$out/northstar/index.html" \
    "$out/northstar/home.js" "$out/northstar/home.css" "$out"/northstar/*/index.html \
    "$out"/pokedex/*.html "$out"/pokedex/species/*.html; do
    if [ -f "$page.gz" ]; then gzip -9 -c "$page" > "$page.gz"; fi
done
printf '%s\n' "North Star ready at / and /#play"
