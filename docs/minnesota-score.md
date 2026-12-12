# Minnesota music, cries and sound effects

Open **Music and Cry Explorer.html** in a browser. The linked edition reads its
**Recordings** folder on demand. Keep the two together when moving the player.
No local server is needed.

Choose **Sound Effects** to browse the sounds used by Northstar. Search for a
move such as **Magnetic Rail**, a place such as **Fair Grandstand**, or a
sound such as **Enter Door**. Filter by category to hear related effects.
**Play category** leaves a short pause between sounds. The heart saves a
favorite, and the download button saves the selected sound as a WAV.

The regional album opens on **Headwaters**, the title music after the
opening film. Choose **MN · Routes** for all twenty roads in number order.
**Route Reel.wav** plays the opening and the first eight bars of each theme.
Try **Up Past the Orchard** on Route 1, **Along the Fence Line** on Route 2
and **Last Light on the Steps** on the League approach.
Try **Lake Street Saturday** in **MN · Towns**
and **Tuck In** in **MN · Interiors**. **Play category** continues through
the other tracks in the selected group. **Town Reel.wav** opens with
**Harbor Lights** in Grand Marais, **River Lights** in International Falls
and **After Hours** in Minneapolis.

The explorer lists only music used by Northstar. It includes Minnesota map
music, the active regional title and the battle, travel and victory cues.
Shared pack music from other regions stays out of the player. The opening
film has its own one-shot music in the graphical client.

**Score** shows eight bars at a time. Select a bar number or scrub through the
notes. The four part buttons isolate each instrument at the current position.
The player disables parts that rest throughout the piece. **Loop start** skips
the pickup. Use the main player's repeat control to loop the refrain.

## Rebuilding a listening copy

The Rust example `prairie_score` installs the regional music in a new external
pack and writes an album, journey, route, town and battle samplers and individual WAVs to an empty
directory outside the checkout. Use the Wild Rice Minnesota pack as the base
to retain its cries, original Crystal music and other game data. The twelve
regional Wild Rice pieces receive the current arrangements. Keep both packs ignored.

```sh
cargo run --locked -p crystal-assets --example prairie_score -- "$BASE" "$PACK" "$LISTEN"
cargo run --locked -p crystal-assets --example sound_explorer -- --linked "$PACK" "$LISTEN/Music and Cry Explorer.html"
CRYSTAL_PRAIRIE_BASE="$BASE" CRYSTAL_PRAIRIE_PACK="$PACK" cargo test --locked -p crystal-assets --test prairie_score -- --ignored
cargo test --locked -p crystal-assets --example sound_explorer -- --include-ignored
```

The single-file export omits `--linked` and embeds all recordings in the HTML.
The complete score with isolated parts is about a gigabyte. Both editions
decode the same pack and verify PCM hashes, lengths and loop points. The
notation appears only when the source matches the published program.

## Editing the music

Each bar in `crates/crystal-assets/src/minnesota_music/*.score` contains two
pulse parts, a wave part and a noise grid. The grid fixes the duration. Each
pitched part must fill that duration exactly. For example, `G4:3` lasts three
subdivisions and `-:2` rests for two. Put `@loop` at the start of the refrain.
`@drive` before the first bar keeps the unmarked pulses at full sustain without
vibrato. `@pulse` selects the two duty cycles. `@mix` sets the two pulse levels,
wave volume and wave instrument. The wave volume codes are 1 for full,
2 for half and 3 for quarter volume. Use `@master 3` before the first bar
to leave room for a full-volume bass and a louder drum part. The drum grid
uses `d` and `u` for strong and soft kicks, `n` and `g` for snare accents
and ghost notes, `c` for closed hat and `a` for cymbal.

Keep road titles, credits and clocks in `examples/prairie_score/routes.rs`
in route-number order. Route 2 uses the shared Grass Stains slot and its clock
in `src/minnesota_music/score.rs`. Other cue descriptions live in
`examples/prairie_score/catalog.rs` and map assignments in
`examples/prairie_score/placement.rs`. Minnesota encounter
and travel music also requires the matching client code. Older packs fall
back to their previous music. A regenerated pack has its own identity.
