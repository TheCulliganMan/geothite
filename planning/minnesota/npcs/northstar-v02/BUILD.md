# Northstar Cast

Cast adds the full-color trainer portraits and field poses to the
[Gyms edition](../../GYMS.md), including its Battles content. The builder
uses both external Gyms v01 archives. It checks their exact identities,
applies the [native four-ink banks](../northstar-v01/cast) and trainer
bindings, then adds the new art. It recreates the hosted overlays and
compares the result with the independently updated hosted parent.

## Artwork

Each portrait ID has a [portrait](portraits) and [field sheet](field).
The JSON rows use a dot for transparent pixels. The remaining characters
`1` through `9` and `a` through `z` index the palette, reserving index zero
for transparency. A visible white pixel can use any opaque palette entry.
Each portrait is 56×56. Each field sheet has six 16×16 frames in this order.

| Pose | Front | Back | Left |
| --- | --- | --- | --- |
| Standing | 1 | 2 | 3 |
| Stepping | 4 | 5 | 6 |

The client mirrors left poses for right-facing movement. In the pack,
`gfx/trainers/<id>.color.png` and `gfx/sprites/<stem>.color.png` sit
beside each native bank. The stems match the portrait IDs except for
Casey (`mn_casey`) and the city cyclists (`mn_city_cyclist_m` and
`mn_city_cyclist_f`). Their portrait IDs stay unchanged.

The sheets in this directory show the original Cast designs. See the
[current portrait revisions](../northstar-v03/README.md) for Cole and the
other updated trainers.

Review the archive portraits over a colored background. The Firebreather's undershirt,
the Juggler's sash, the cyclist's jersey and the Pokéfan's emblem use visible
white ink. Spaces between spokes, cage bars and limbs use transparent dots.
The graphical and painted clients also apply the corrected drawings to exact
matches of earlier Cast portraits and native trainer banks in memory. This
keeps existing archives and saves intact. A custom color companion takes
precedence, including its own transparency.

## Build both editions

Run from the repository root using the pinned Rust toolchain and Git.
Keep all archives ignored. Use fresh output paths for repeat builds.

```powershell
$env:CARGO_INCREMENTAL = "0"
$env:RUST_MIN_STACK = "67108864"
cargo build --locked -p crystal-assets --bin pack_northstar_cast --bin verify_crystalpack
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
$bin = Join-Path $target "debug"
& "$bin/pack_northstar_cast" `
    content-packs/minnesota-gyms-v01.crystalpack `
    content-packs/minnesota-gyms-v01.hosted.crystalpack `
    content-packs/minnesota-cast-v01.crystalpack `
    content-packs/minnesota-cast-v01.hosted.crystalpack
```

## Check the artwork and save compatibility

The sprite tests decode the PNGs and check that all portraits and poses
are distinct. The save test creates temporary Gyms checkpoints in all
eight halls, imports them into Cast and confirms the sources stay intact.
Cast accepts eligible Gyms saves and their inherited sources. The earlier
standalone Trainers release has a separate save history.

Both archives contain 51 portraits and 306 field poses alongside the
original four-ink versions. There are 303 direct trainer encounters and
34 scripted battles. The field bindings change 291 actors on 107 maps.
Teams and gym course layouts stay as authored in Gyms. The optional
course audit uses `uv`, `cbor2` and Pillow to check all eight halls
directly from each archive.

```powershell
cargo test --locked -p crystal-assets --lib northstar_cast
foreach ($ext in "", ".hosted") {
    $env:CRYSTAL_CAST_PARENT = (Resolve-Path "content-packs/minnesota-gyms-v01$ext.crystalpack").Path
    $env:CRYSTAL_CAST_PACK = (Resolve-Path "content-packs/minnesota-cast-v01$ext.crystalpack").Path
    & "$bin/verify_crystalpack" $env:CRYSTAL_CAST_PACK --desktop --audio
    cargo test --locked -p crystal-runtime --lib northstar_cast_preserves -- --ignored
    uv run --with cbor2 --with pillow python -B planning/minnesota/gyms/audit_courses.py $env:CRYSTAL_CAST_PACK
}
```

## Check the client artwork

These focused tests read each mounted archive. They check the portrait
alpha masks, the silhouettes used during battle introductions, the
professor's welcome, and the walking poses in all four directions. The
3D checks cover both camera orientations and verify that a matching
model takes precedence over a second portrait. No player save is needed.

```powershell
foreach ($ext in "", ".hosted") {
    $env:CRYSTAL_CAST_PACK = (Resolve-Path "content-packs/minnesota-cast-v01$ext.crystalpack").Path
    $env:CRYSTAL_TRAINERS_PACK = $env:CRYSTAL_CAST_PACK
    cargo test --locked -p crystal-bevy --lib northstar_cast -- --include-ignored
    cargo test --locked -p crystal-tui-view --lib painted_cast_portraits -- --ignored
    cargo test --locked -p crystal-tui-view --lib painted_minnesota_field_cast -- --ignored
}
```
