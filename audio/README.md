# Native Crystal audio

Audio synthesis and export use `crystal-audio` in this repository. The Rust
exporter reads the programs already embedded in the user-supplied local content
pack (see [Game content setup](../docs/game-content.md)). Once that pack is
available, no separate disassembly checkout, extracted command catalog, TypeScript,
Node.js, or JavaScript synthesizer is required. The wave and drum tables were
moved from the previously bundled website runtime into the Rust renderer.

```sh
cargo run --release -p crystal-assets --bin export_audio
cargo run --release -p crystal-assets --bin export_audio -- --check
cargo test -p crystal-audio --lib
cargo test -p crystal-assets --test native_audio_corpus
```

Export updates only the existing content pack. `--check` renders every asset and
rejects stale PCM hashes, frame counts, or loop ranges without writing artifacts.
Shared calls, jumps, and loop bodies are linked from other programs in the pack;
missing references are errors. Loop discovery follows actual control flow.

The corpus test verifies all 1,130 shipped clips and all 102 music loop ranges.
The initial fix preserved the exact PCM hashes of 1,109 unaffected assets and
repaired 21 source-linkage or stale-metadata cases. Safari/WebKit also verified
all 1,130 clips against native PCM and repeated both repaired music loops twice.
A physical iPhone was not used for that check.

The website's thin worker loads Rust WASM and transfers PCM. Docker builds it
with Rust and wasm-bindgen, with TypeScript output disabled. The module and
worker use content-addressed URLs to keep cached versions consistent.

## 3D field ambience

The voxel view mixes [seven CC0 loops](../crates/crystal-bevy/ambience/README.md)
on the existing audio output. Water follows the shoreline and grows louder
near falls. In stereo, the sound follows the camera. Daytime birds and nighttime
crickets respond to tree cover, snow and rain. Caves have their own background.
Master volume and mute apply to the mix. Switching to classic view stops it.
These effects stay outside the pack's music and scripted sound queues.

## Northstar Cry & Music Explorer

The `crystal-assets` example `sound_explorer` takes a local Minnesota pack and
a new HTML filename outside the checkout. The destination directory must exist.
An optional final argument names an earlier pack. Only active cries whose
recordings differ get **Before** and **After** controls. See the
[Chorus listening notes](../planning/minnesota/pokemon/CRIES.md#chorus)
for a comparison build.

```sh
cargo run --locked -p crystal-assets --example sound_explorer -- content-packs/minnesota-wildrice-v04.crystalpack ../Northstar.html
```

Open the HTML file in a browser. It works offline and includes the active
regional cries in Pokédex order and every music track in the supplied pack.
Wild Rice v04 includes the twelve Minnesota themes. Search music by place,
select **Play line** to hear a family's calls in order, or use the download
button for the original stereo WAV. Repeat plays the introduction once when
the pack supplies a loop. Favorites stay in the browser on this device.
