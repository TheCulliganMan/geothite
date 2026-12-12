# Minnesota music and cries

## Chorus

All 225 active calls have new performances across 99 families. Each uses
two independently timed pulse voices and a noise part. The 114 music tracks
and their loop points are unchanged from Resonance.

The comparison explorer opens on Pouchid in Pokédex order. Select **Play
line** to hear the falling drop turn into Slipperina's two steps and then
Cyprielle's dance. Try Trailpup next. Its second yap returns as a distant
answer to Waywolf's howl. Bristub and Latchquill now have pitched voices
underneath the sound of their quills catching and peeling away.

**Before** plays the recording from the supplied earlier pack. **After**
plays the new one. The **Legendaries** filter groups the five active legends.
Choose a fresh destination outside the checkout for each file below. Use
the previous Resonance pack for this comparison, or substitute Wild Rice
v04 to hear the changes across both revisions.

```sh
base=../minnesota-resonance-v01.crystalpack
new=../minnesota-chorus-v01.crystalpack
cargo run --locked -p crystal-assets --bin pack_minnesota_cries -- \
  "$base" planning/minnesota/pokemon "$new"
cargo run --locked -p crystal-assets --example sound_explorer -- \
  "$new" ../Chorus.html "$base"
```

## Resonance

Resonance revised 45 of the 225 Wild Rice calls. The other 180 stayed
byte-identical, including Rivetqueen.

The Resonance comparison opened on Sludgeski. These seven calls retain
their signature gestures in Chorus.
Use **Play line** on Gloamowl to hear its faint echo grow into a separate
voice over three stages.

| Featured voice | Listen for |
| --- | --- |
| Sludgeski | Two wet gulps, a rising tooth squeal against a falling bass, and a tiny bubble after the impact |
| Babehemoth | Two hoofbeats, a calf call breaking into a deep bellow, then the horns answering across the lake |
| Kettlurk | Twin streams spiraling down, a sudden hollow, and a second current climbing back out |
| Verdigrim | A snarl, two pitched barks and a second howl turning into a copper ring |
| Bunjant | A wooden knock, three uneven laughs, an intake of breath and a tumbling chuckle |
| Vergloom | A bird whistle copied an octave lower, then cut off by a closing jaw |
| Mosquitan | The larval gulp, two beating wing tones, a dive and the valve snapping shut |

## Wild Rice edition

The current [score book](cry-designs.json) gives all **225 active species
in 99 families** individual performances. Match stable IDs against
[the roster](roster.json) and [its curation](roster-curation.json). A donor
pack may retain additional archived cries. The publisher preserves them.

Wild Rice brings seven new map themes and 163 new vocal performances.
It retains the five Headwaters themes and 62 cries unchanged. Start with
`one-day-in-minnesota.wav`, a minute of music with twelve calls timed to
the phrases. The mix lowers the music briefly under each call. Only the
listening room uses this arrangement. The individual recordings preserve
the game's full levels.

### Twelve map themes

Two knocks open **Screen Door Morning** in Winona. The pickup runs down
D–B–G, three notes that return at the fair and at Lake Itasca. **Grass
Stains** tosses a quicker tune between the two pulse channels on Route 1.
The bass keeps running when the drums fall to half time.

Two brushes mark the steps of the Rochester waltz, **Windows at Dawn**.
In St. Paul the parade takes a turn into a minor-key canon in **Capitol
Steps**. Three signals from the mine cage start **Third Shift**. The
drums group the twelve ticks into 3+3+2+2+2. Count three beats and two
in **Five Skips** as a stone skims the water at Grand Marais. **Crown
of Winter** opens with a minor sixth. Listen for the warmer major sixth
halfway through, just before the bells start climbing.

In **One More Ride** the
second pulse climbs behind those falling notes, takes the melody through
the minor section and trades short calls with the lead. The fast two-step
plays outdoors at the State Fairgrounds. **The First Mile** stretches the
same three notes across the bar at Lake Itasca. Listen for the descending
bass under the second phrase and the high answer coming back over the water.

**Lift Bridge Shuffle** opens with a boat's long call and two short ones.
The bridge answers over two twelve-bar blues choruses. In **Lights Beyond
the Pines**, listen for the Boundary Waters echo. The two voices trade
places after the brighter middle section. The chime at the start of
**Green Line Express** comes back between phrases of a fast Minneapolis
bass line.

| Map | Source | Opening | Loop in 22,050 Hz stereo frames |
| --- | --- | --- | --- |
| Winona | [Screen Door Morning](../../../crates/crystal-assets/src/minnesota_music/screen_door.score) | 1 bar | [35441, 1169552) |
| Route 1 | [Grass Stains](../../../crates/crystal-assets/src/minnesota_music/grass_stains.score) | 1 bar | [29534, 974627) |
| Rochester | [Windows at Dawn](../../../crates/crystal-assets/src/minnesota_music/windows_at_dawn.score) | 1 bar | [48731, 1608134) |
| St. Paul | [Capitol Steps](../../../crates/crystal-assets/src/minnesota_music/capitol_steps.score) | 1 bar | [41348, 1695260) |
| Iron Haulage | [Third Shift](../../../crates/crystal-assets/src/minnesota_music/third_shift.score) | 1 bar | [26581, 1089810) |
| Grand Marais | [Five Skips](../../../crates/crystal-assets/src/minnesota_music/five_skips.score) | 1 bar | [44301, 1461940) |
| Champion’s room | [Crown of Winter](../../../crates/crystal-assets/src/minnesota_music/crown_of_winter.score) | 1 bar | [47255, 1937440) |
| State Fairgrounds | [One More Ride](../../../crates/crystal-assets/src/minnesota_music/midway.score) | 1 bar | [22151, 730970) |
| Lake Itasca | [The First Mile](../../../crates/crystal-assets/src/minnesota_music/first_mile.score) | 1 bar | [44301, 1107530) |
| Duluth | [Lift Bridge Shuffle](../../../crates/crystal-assets/src/minnesota_music/lift_bridge.score) | 1 bar | [39871, 996777) |
| Boundary Waters | [Lights Beyond the Pines](../../../crates/crystal-assets/src/minnesota_music/northwind.score) | 1 bar | [35441, 886024) |
| Minneapolis | [Green Line Express](../../../crates/crystal-assets/src/minnesota_music/green_line.score) | 1 bar | [35441, 886024) |

Each row of notes is a bar. The columns are two pulse parts, a wave bass and noise
percussion. Five Skips has ten ticks in a bar.
Count twelve ticks in two groups for the two-step and 6/8,
three for the waltz or four for the shuffle. The train uses sixteen
ticks in four groups. Write pitches in scientific notation. `F#4:3` lasts three ticks,
`-` rests one tick. End a pulse note with `!` for an accent, `~` for a softer
answer, `=` for a held tone, `^` for a swell or `.` for a clipped ending.
`@pulse 1 2` sets each pulse's duty cycle for the following section. Both
values range from 0 to 3. The opening plays once. All four parts return to
`@loop`, which restores the tune's initial pulse settings.

The percussion grid uses `k` for kick, `s` for snare, `t` for tick, `b` for
brush, `o` for open hi-hat, `r` for a low drum fill and `.` for silence.
Capital `K` and `S` give the drums a heavier attack with different noise
settings. Listen for the short fills between the phrases of Green Line Express.

### Listening notes

* Listen to Kindlit's tiny crackle after the mew, then to the same upward
  turn in Rimepelt and Borealynx. The purr keeps going beneath the yowl.
* Latchusk and Bankmaw used to share a low gurgle. Latchusk now taps
  the ice twice and hums through the gap. Bankmaw's beak closes on the
  second rising bubble. Try the four water voices in `contrast-water.wav`.
* Pailbaron has a sales call, two chuckles and a clack from the handle.
  Paddarray's two pings beat against each other and then settle into one note.
  Verdigrim gives two warnings before the long howl. Listen to the high
  copper ring after the voice fades.
* All pitches are scored directly with a zero species offset. Earlier
  offsets could push high notes outside the intended range. The tests
  check the effective register on every sounding pulse, including glides.

The Grandstand reel pairs Pouchid, Birchit, Kindlit, Mesablast, Borealynx
and Mosquitan. In `seven-places.wav` and `original-themes.wav`, each pair
plays the original Grandstand map cue first, then Wild Rice. The first
reel covers the first seven rows above and the second covers the last
five. Both use six seconds from each loop with 20 ms fades at the cuts.
`wildrice-preview.wav` collects just the seven new excerpts. The nine
Crystal references use each species' effective pitch and length.
The optional **Before and after** reel compares ten revised calls with
Headwaters. Individual comparisons appear under every changed voice.

The overlapping pulses add a shared rough texture to some growls. The
coarse spectrum and energy check flagged 1,532 of 25,031 cross-family
pairs at 0.95 or above, down from 2,579 in Headwaters. Use the results to
choose pairs to audition. Listen for the rhythm and order of gestures
as well as the tone.

### Build and listen

Use a separate local Minnesota MIDI pack with all twelve maps and the active
species. Wild Rice was verified with the Headwaters donor. Choose fresh
pack filenames and an output directory outside the repository for the WAVs.
The two builders can be used independently. Running the music builder first
puts the twelve tracks and the complete `wildrice-suite.wav` in the same
gallery as the cries. The suite plays in table order with one second
between tracks.

```sh
root=planning/minnesota/pokemon
listen="$HOME/Music/Geothite/Wildrice/Listen"
base=content-packs/minnesota-headwaters-v03.crystalpack
music=content-packs/minnesota-wildrice-music.crystalpack
final=content-packs/minnesota-wildrice-v04.crystalpack

cargo run --locked -p crystal-assets --bin pack_minnesota_music -- \
  "$base" "$music" "$listen"
cargo run --locked -p crystal-assets --bin pack_minnesota_cries -- \
  "$music" "$root" "$final"
cargo run --locked -p crystal-assets --example compare_minnesota_audio -- \
  content-packs/minnesota-grandstand-v01.crystalpack "$final" "$listen"
cargo run --locked -p crystal-audio --example cry_gallery -- \
  "$root/cry-designs.json" "$listen" "$root/roster.json"
cargo run --locked -p crystal-assets --bin verify_crystalpack -- \
  "$final" --audio --desktop
```

Open `index.html` in the listening directory. The comparison example is
optional and needs the original pack. To also include per-species comparisons,
append the path to an earlier local score book and an optional revision label
to the gallery command. The individual recordings contain the exact exported
PCM. Each theme plays through the introduction and one complete loop.

```sh
export CRYSTAL_MN_MUSIC_BASE="$base" CRYSTAL_MN_MUSIC_PACK="$music"
export CRYSTAL_MN_CRY_BASE="$music" CRYSTAL_MN_CRY_PACK="$final"
export CRYSTAL_MN_CRY_WAV_DIR="$listen"
cargo test --locked -p crystal-assets --test minnesota_music \
  --test minnesota_cries -- --include-ignored
```

These checks use isolated audio and map data. They cover the effective
species registers, all four channel clocks, loop transitions, movement
music priority, gallery PCM, repeated publication and preservation of
unrelated content. The local Wild Rice pack changes no player saves or public
release. The release notes below describe earlier versions.

## Historical revision 8

The [score book](cry-designs.json) covers **224 active Pokémon in 101 lines**,
including explicit replacement scores for every evolved form. Revision 8 rewrites
all six active legendaries, both mythicals, and the three-stage pseudo-legendary
line. These are eleven individual scores; the other **213 species retain exact
revision-7 WAV bytes**, including the loon and noise-only Velcro refinements.

The revision 8 gallery opened with comparisons of
Wrigglet → Pupump → Mosquitan, legendary land voices, and water/ice/memory voices.
Every species and evolution sequence remains available. Previous version now
means revision 7, held in an external snapshot. Nothing autoplays.

**The agent has not heard these renders.** Authored construction and verified
playback do not establish artistic acceptance. Earlier structural and numerical
checks did not resolve the user's perceptual complaint. Listening is the test.

## Developed rare voices

The rare adults last **2.71–3.48 seconds**. Longer duration comes from individually
scored development, rather than a global tempo change, repeated loop, or silent
padding. All new species length registers remain 256. Early forms stay short;
the larval feeding gulp becomes the final creature's abdominal swallow.

| Pokémon | Duration | Authored performance |
| --- | ---: | --- |
| Wrigglet | 0.452 s | Wet pinched feeding gulp, trapped needle squeal, swallowed click. |
| Pupump | 1.205 s | The gulp loads a ribbed bellows; pressure gathers below a needle whine, then a valve blows open. |
| Mosquitan | 3.148 s | Unequal tearing serrations above a separately swelling tank drone; wing overload, recovery, then the old feeding gulp swallows the drill. |
| Babehemoth | 3.164 s | One immense gentle nasal ox bellow; separating horn resonances remain over a deep descending chest. |
| Kettlurk | 3.248 s | A falling current crosses a rising return current; a dry torso cavity opens and leaves a remote vortex. |
| Pepivern | 3.482 s | Submerged foghorn opens a strained split steam whistle; hoarse paddle shudders subside while the water pressure continues. |
| Bunjant | 2.712 s | Wooden KRAH, uneven enormous open-throated laugh, rough oath and splintered pine-beard exhale. |
| Vergloom | 2.963 s | Nearly stationary moss-choked scrape; branch catch, hollow break, remote narrow scream over a dragging hidden chest. |
| Icemyth | 3.265 s | A suspended frozen face and a lower misremembered face tighten into dissonance, fracture in unequal cuts, then leave a displaced face. |
| Strandrak | 3.349 s | Stone impact unlocks three differently voiced shoreline chambers; a basalt bellow resolves through a diverging split outlet. |
| Flarkindle | 2.763 s | A fragile questioning breath folds time: its answer arrives early, leaves a gap, then returns lower after the first voice has faded. |

The previous full-roster revision replaced the shared bouncing articulation.
Gillpup has a steady closed-mouth coo; Mudmender has a noise-led nursery fan
breath; Velvawn has a forward nasal bleat; Shedstag has a hoarse flat rut-call.
Bristub and Latchquill are entirely unpitched irregular Velcro peels. These and
the refined loon wails/yodels are unchanged in revision 8.

## Crystal study

Original assembly was inspected at the commit pinned in `pret-source.lock.json`:
[cry programs](https://github.com/pret/pokecrystal/blob/3bc8daa4173e96a7f4011dad3922eb6fa5dad5c6/audio/cries.asm),
[species registers](https://github.com/pret/pokecrystal/blob/3bc8daa4173e96a7f4011dad3922eb6fa5dad5c6/data/pokemon/cries.asm),
and [audio engine](https://github.com/pret/pokecrystal/blob/3bc8daa4173e96a7f4011dad3922eb6fa5dad5c6/audio/engine.asm).
The Rust inspector reads programs directly from the user-supplied local pack.
No disassembly, copied commands, or second source catalog enters this repository.

Effective species renders of Lugia, Ho-Oh, Tyranitar and Suicune are included in
the gallery. They are synthesized references, not hardware recordings. Their
PCM hashes, frame counts and finite loop ranges were verified against the pack.

| Crystal reference | Effective duration | Useful construction |
| --- | ---: | --- |
| Lugia / Typhlosion base | 1.808 s | 41 main-pulse attacks against 7 companion attacks; only 3 shared onset frames. A fractured foreground can live over an independently sustained voice. |
| Ho-Oh / Aipom base | 1.122 s | Bright response phrases, cycling duty, independently ending voices; effective length 384. |
| Tyranitar / Raikou base | 1.122 s | Contrasting registers, growing envelopes and hard decays; only 3 shared pulse onsets across 12 distinct onsets. |
| Suicune / Magcargo base | 0.871 s | Nearly fixed main register against a more mobile companion; only 2 shared pulse onsets across 12 distinct onsets. |

Crystal's legendary cries are not uniformly its longest. Internal articulation,
register contrast, independent noise and different roles for the two pulse
voices create scale. Our longer rare performances use those principles without
copying the reference programs or assigning every rare creature a bass roar.

## Implementation and reproduction

Synthesis, score compilation, WAV export and pack publication use Rust. The
compiler is `crystal-audio/src/original_cry.rs`. Revision 8 extends its finite
part budget from 120 to **240 score frames**; notes remain limited to 60 frames,
entry delays to 60, and note lists to 96 entries. Exported cries must last
0.15–4.5 seconds. A boundary test renders and round-trips a full 240-frame
performance and rejects 241 frames. Shared synthesis kernels are unchanged.

Pulse notes are `[frames, Hz, volume, envelope pace]`; noise uses an NR43 register
instead of Hz. Optional note-indexed `contours` hold an envelope while changing
register and level; `duties` change mouth texture at a note boundary. These are
original authoring controls, not a hardware-sweep emulation claim. Original
scores retain their opt-in 2 ms attack, 45 ms final release and 75% output gain.
Legacy source programs retain exact PCM.

WAVs and comparison books stay outside the checkout; packs remain ignored. The
completed revision-7 donor already contains all active species and source art.

```sh
CARGO_TARGET_DIR=target/cry-audit-gallery cargo run --locked -p crystal-audio \
  --example cry_gallery -- planning/minnesota/pokemon/cry-designs.json \
  "$HOME/Music/Geothite/minnesota-cries/crafted-v8/listen" \
  planning/minnesota/pokemon/roster.json \
  "$HOME/Music/Geothite/minnesota-cries/crafted-v8/before-designs.json" \
  'Rare voices and Mosquitan line · revision 8'

CARGO_TARGET_DIR=target/cry-audit cargo build --locked -p crystal-assets \
  --bin pack_minnesota_cries --bin verify_crystalpack

target/cry-audit/debug/pack_minnesota_cries \
  content-packs/minnesota-cries-v7.crystalpack \
  planning/minnesota/pokemon content-packs/minnesota-cries-v8.crystalpack

target/cry-audit/debug/verify_crystalpack \
  content-packs/minnesota-cries-v8.crystalpack --audio
```

Reference WAVs are exported with, for example:

```sh
target/cry-audit/debug/study_pokemon_cries \
  content-packs/core-modular.browser.crystalpack LUGIA \
  "$HOME/Music/Geothite/minnesota-cries/crafted-v8/listen/references"
```

Export the other three species before rendering the gallery to include their
players. The local static server uses Python only to serve Rust-exported files:

```sh
python3 -m http.server 8937 --bind 127.0.0.1 \
  --directory "$HOME/Music/Geothite/minnesota-cries"
```

The native campaign packs remain separate from the review candidate. All 224
revision-8 WAVs are now published in web release `20261027-cries-v8-20`; see the
[publication runbook](../../../docs/pokedex-web.md). No new runtime opcode
requires rebuilding a client.

## Verification

The 37 audio library tests pass, including the extended finite-score boundary.
The unchanged 213 WAVs match revision 7 byte for byte. Each of the nine rare
adults has audible energy in 100 ms samples across its opening, development,
climax and late resolution. This rejects silent padding without pretending to
measure musical character.

The external-pack regression checks exact gallery/runtime PCM for every species,
metadata hashes and frame counts, finite loop ranges, clean endpoints, headroom,
species-register decoding, corruption rejection, slow playback, idempotent
publication and exact preservation of unrelated donor content. Run it with:

```sh
CRYSTAL_MN_CRY_BASE="$PWD/content-packs/minnesota-cries-v7.crystalpack" \
CRYSTAL_MN_CRY_PACK="$PWD/content-packs/minnesota-cries-v8.crystalpack" \
CRYSTAL_MN_CRY_WAV_DIR="$HOME/Music/Geothite/minnesota-cries/crafted-v8/listen" \
CARGO_TARGET_DIR=target/cry-audit cargo test --locked -p crystal-assets \
  --test minnesota_cries -- --include-ignored --nocapture
```

Scoped rustfmt passes. Workspace `cargo fmt --all -- --check` reports existing
unrelated formatting differences beginning in `crates/offset-allocator`.
Audio all-target Clippy passes with nine existing library warnings.

Full revision-8 pack verification passes: **693 maps, 475 species, 251 moves,
601 audio programs**, with every PCM hash, frame count and loop range matching.
Assets all-target Clippy is blocked by the existing denied `bad_bit_mask` at
`crystal-core/src/multiplayer/mod.rs:1332`; it does not reach the affected assets
targets. No new audio Clippy warnings were introduced. Logs and comparison
snapshots remain outside the repository under the revision-8 listening workspace.

All **four focused cry regressions pass** (6.33 seconds), including the full
224-species runtime/WAV comparison and unrelated-content preservation. Cargo
compiled the current libraries, then began rebuilding unrelated auto-discovered
exporter binaries. That invocation was interrupted. The focused test source was
compiled with the pinned `rustc --test`, linking those fresh Cargo libraries, and
executed as `target/cry-audit/debug/minnesota-cries-v8-tests --include-ignored
--nocapture` with the three pack/gallery variables above. The successful build
and test logs are `crafted-v8/focused-test-build.log` and
`crafted-v8/runtime-tests.log` in the external listening workspace. The normal
Cargo command above remains the reproducible frontend; its binary discovery can
make the build much broader than this test target.

## Web publication

All 224 revision-8 WAVs are live in `20261027-cries-v8-20` under
`/pokedex/media/cries/20261027-crafted-v8/`. The Rust publication exporter decoded
every cry through the runtime integrity path and produced exact gallery bytes.
All 224 public HTTPS downloads and all 2,192 remote static files match the local
outputs. The prior site's profiles, sprite/animation bytes, TM/HM learnsets and
starter signature content remain exact after URL normalization. Full app/media
regressions and public root/health checks pass. See the
[web runbook](../../../docs/pokedex-web.md) for deployment commands and build/lint
limitations.
