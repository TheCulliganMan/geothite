# Northstar Trainers

This Minnesota edition builds on Northstar Keepsakes v1. It covers all
337 trainer records, including rematches. It leaves teams, trainer
classes, encounters, dialogue, maps outside Minnesota and audio intact.
Use a client built from this checkout for checkpoint import and the
authored field colors in the painted terminal.

## Character art

Each [cast file](cast) contains one 56×56 portrait, six 16×16 field
poses and a shared four-color RGB555 palette. Down, up and left have idle
and step frames. The engine mirrors the left poses for right-facing
movement. Edit the native pixel rows directly. A dot represents the
portrait background or a transparent field pixel. Digits 1–3 select
the remaining palette entries.

- The eight leaders keep the same designs for rematches. Fern, Flint,
  Veil, Halden, Champion Casey, Reed and Tavel have individual designs.
- Professor Tamarack appears in the opening and at both the Winona and
  Grand Marais field stations. The opening uses the portrait slot.
- Trainers of a class share art. The 18 Minneapolis cyclists now use
  two dedicated portraits instead of Camper and Picnicker. They retain
  their field sprite names. Casey gets a new field sprite of her own.

The [earlier cast](../portrait-cast-v01/cast-v1.json) supplied the
starting portraits and palettes for 49 characters. The new drawings
refine faces, silhouettes, clothing and props. The two cyclist portraits
started with the built-in image generator's [source sheet](cyclists.png)
and [prompt](cyclists-prompt.txt). The left and right halves went through
`trainer_portrait_palette` with `--native 0.5 0.5` and middle inks
`21375 23977` and `21375 13960`, respectively, followed by native pixel
edits. Only the JSON drawings are required at build time.

## Build and verify

Run from the repository root with the pinned Rust toolchain and the two
external Keepsakes archives. Choose fresh ignored output paths for a repeat
build. Keep all packs outside version control. Trainers, Grandstand and
Battles are separate successors to Keepsakes.

```sh
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864
bin="${CARGO_TARGET_DIR:-target}/debug"
cargo build --locked -p crystal-assets --bin pack_northstar_trainers --bin verify_crystalpack
"$bin/pack_northstar_trainers" \
  content-packs/minnesota-keepsakes-v01.crystalpack \
  content-packs/minnesota-keepsakes-v01.hosted.crystalpack \
  content-packs/minnesota-northstar-trainers-v01.crystalpack \
  content-packs/minnesota-northstar-trainers-v01.hosted.crystalpack
cargo test --locked -p crystal-assets --lib northstar_trainers
for ext in '' .hosted; do
  export CRYSTAL_TRAINERS_PARENT="$PWD/content-packs/minnesota-keepsakes-v01$ext.crystalpack"
  export CRYSTAL_TRAINERS_PACK="$PWD/content-packs/minnesota-northstar-trainers-v01$ext.crystalpack"
  export CRYSTAL_CANOE_TEST_PACK="$CRYSTAL_TRAINERS_PACK"
  "$bin/verify_crystalpack" "$CRYSTAL_TRAINERS_PACK" --desktop --audio
  cargo test --locked -p crystal-tui-view -p crystal-runtime --lib -- \
    --ignored painted_minnesota_field_cast painted_canoe_hull trainers_preserves
done
```

The builder verifies both parents and reads each output back. The tests
check all 51 portraits and 306 field poses for duplicates, compare the
painted field views with native pixels in four directions and exercise
eligible Keepsakes checkpoints and inherited sources using temporary saves.
