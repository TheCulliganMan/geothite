# Northstar Battles

Battles is a local Minnesota edition based on Northstar Keepsakes v1.
It keeps the original campaign, maps, encounters and audio. Use a client
built from this checkout for the new party icons, battle movement and
checkpoint handling. Other editions remain separate.

## Open a local pack in PowerShell

With the standard pack already in `content-packs`, run the graphical client
from the repository root. Minnesota opens in 3D. F3 switches to classic
graphics without leaving the session.

```powershell
cargo run --locked --release -p crystal-bevy --features desktop-app --bin crystal-bevy -- --pack content-packs/minnesota-battles-v01.crystalpack
```

For a minimal client compiled without the 3D renderer, use the explicit
feature list below.

```powershell
cargo run --locked -p crystal-bevy --no-default-features --features desktop-app,fullscreen-scaling --bin crystal-bevy -- --pack content-packs/minnesota-battles-v01.crystalpack
```

## Battle entrances

In both 3D and classic view, the last step lands before the field gives
way to a short pixel-art scene. The scene follows the encounter in this order.

| Encounter | Scene |
| --- | --- |
| Josie | Tapduck jumps into a farm photo just before the shutter closes. |
| Fern | Hatchrush races through the tape under the stadium lights. |
| Flint | One raised finger signals a sandstorm at the mine. |
| Veil | Gloamowl follows a hummed tune over snowy tracks. |
| Halden | A canoe races a thunderstorm across the lake. |
| Gym challenge or Team Ice assignment | The location or relay opens onto a portrait card. |
| Other trainers | Four animated VS scenes rotate throughout the session. |
| Static wild | A solar eclipse forms over the pines. |
| Fishing or surfing | A lighthouse beam sweeps across the lake. |
| Cave or dungeon | Amethyst and quartz grow in from the ceiling and floor. |
| Other wild opponent at least four levels above your lead | The eclipse returns. |
| Other wild encounters | A comet crosses the northern lights. |

Ordinary trainer battles open with the VS letters skipping across a moonlit
lake, riding a hockey puck to center ice, rising with the Duluth lift bridge,
or meeting over a gold compass and racing stripes. Each group of four uses
all four scenes, even on the same route. The animation finishes before the
trainers slide onto the battlefield with their names and party counts.

Gym leaders, Team Ice, Josie and the Elite Four have separate VS cards
that appear after their signature animations. Josie and the Elite Four
keep their scenes on rematches. These encounters and wild battles leave
the four-scene rotation unchanged.

Set `GEOTHITE_REDUCED_MOTION=1` on desktop or enable reduced motion in
the browser for a still illustration or the settled VS card. These
effects ship with the graphical client and
work with existing Minnesota packs and saves.

## Art and movement

In classic 2D, the 48×48 trainer backsprite carries the character creator's
hairstyle, outfit, expression and glasses into battle. The trainer turns
at the waist, pulls the ball across the chest and pitches it overhand.
The shoulder follows through as the ball arcs toward the send-out ring.
Both trainers settle into place on the existing intro clock.

Each of the 225 regional species has a front and a back
entrance. Pouchid opens its hood, Kindlit flares its ear tufts and Birchit
flicks its tail. Each partner in a double battle starts on its own release.
Wild opponents begin after the slide and any shiny stars. The animation
can finish while you read the encounter text.

The client assembles a 20-frame sprite sheet from the installed portrait,
the [joint positions and travel](../planning/minnesota/pokemon/sprites/northstar-v01/entry.txt)
and pixel drawings for expressions and accents. Seven entrance poses return
to the original drawing. Idle poses shift weight around planted feet.
Wings, fins and other moving parts follow the rhythm of each partner.
Attacks move through anticipation,
contact and recovery. Each successive hit can trigger a fresh flinch.
Fainting sprites buckle and drop behind the platform. The sheet respects
reduced motion and the battle scene setting. Existing packs and saves work
without conversion.

All 225 active species have updated front and back portraits. Normal and
shiny forms use the same drawing with their original four-color palettes.
New highlights and shadows follow the original silhouettes. The
[portrait details and party drawings](../planning/minnesota/pokemon/sprites/northstar-v01)
add individual markings and two poses for each of the 43 species missing
party art. Those drawings are menu icons only. The other 182 species keep
their six walking poses and use their front two poses in the party. Field
palette adjustments separate shadows and highlights on 114 species.

The original 251 moves use ten short gestures, including a brace for
Protect, a rising motion for Recover and a windup for kicks. Contact stars
can push the target back. Mirror Move now shows two reflections closing
into a glint. The 28 regional moves have separate effect sequences. For
example, Reed Lash bends back before it extends, and Gale Arc sends two
curved blades along diverging paths that meet at the target.

## Battle progression

Cyprielle, Borealynx and Voyagear learn Slipper Waltz, Rimebrand and
Paddle Sweep respectively at level 36. Seven additional attacks give
physical and special attackers more ways to use their own types.
The [learnset table](../planning/minnesota/pokemon/BALANCE.md#northstar-battles)
lists all 46 changed species, including the two restored starter lessons.
Base stats, evolution levels, machines and the mechanics of existing
moves are unchanged.

The checkpoint importer accepts eligible idle Keepsakes checkpoints and
their inherited sources. It updates the stored secondary type of Hissip,
Crosspout and Contrakett to Water. Pokémon keep their levels, current
moves and spent PP. Newly available lessons follow normal level-up rules.

## Build the two local editions

Run the shell commands below from the repository root with the pinned Rust
toolchain, Git and the two external Keepsakes v1 files. The builder checks both parent identities
and writes only to fresh, ignored paths. Choose different output names
for a repeat build. Keep all four packs outside version control.

```sh
export CARGO_INCREMENTAL=0
bin="${CARGO_TARGET_DIR:-target}/debug"
cargo build --locked -p crystal-assets --bin pack_northstar_battles \
  --bin verify_crystalpack --bin audit_pokemon_balance
"$bin/pack_northstar_battles" \
  content-packs/minnesota-keepsakes-v01.crystalpack \
  content-packs/minnesota-keepsakes-v01.hosted.crystalpack \
  content-packs/minnesota-battles-v01.crystalpack \
  content-packs/minnesota-battles-v01.hosted.crystalpack
for ext in '' .hosted; do
  pack="content-packs/minnesota-battles-v01$ext.crystalpack"
  "$bin/verify_crystalpack" "$pack" --desktop --audio
  "$bin/audit_pokemon_balance" "$pack" planning/minnesota/pokemon --check-active
done
```

Use the native 2D client with the standard edition. The first invocation
checks the installation and exits. The last command opens the game.

```sh
cargo build --locked -p crystal-bevy --no-default-features \
  --features desktop-app,fullscreen-scaling --bin crystal-bevy
pack=content-packs/minnesota-battles-v01.crystalpack
"$bin/crystal-bevy" --pack "$pack" --check-installation
"$bin/crystal-bevy" --pack "$pack"
```

## Isolated regression checks

These checks use temporary checkpoints and a single battle fixture. The
catalog check compiles all 279 moves with parameters 0 through 4 for both
sides. The render check draws the 28 regional moves on both sides with
normal and shiny actors. Set `NORTHWOODS_ANIMATION_RENDER_DIR` to a fresh
ignored directory only when retaining local frames for inspection.

```sh
export RUST_MIN_STACK=67108864
for ext in .hosted ''; do
  export CRYSTAL_BATTLES_PARENT="$PWD/content-packs/minnesota-keepsakes-v01$ext.crystalpack"
  export CRYSTAL_BATTLES_PACK="$PWD/content-packs/minnesota-battles-v01$ext.crystalpack"
  cargo test --locked -p crystal-runtime --lib -- --ignored battles_preserves_keepsakes
done
export CRYSTAL_KEEPSAKES_PACK="$CRYSTAL_BATTLES_PACK"
export CRYSTAL_NORTHSTAR_TITLE_PACK="$CRYSTAL_BATTLES_PACK"
cargo test --locked -p crystal-bevy --lib -- --include-ignored northstar_transition
export CRYSTAL_ANIMATION_BASE_PACK="$CRYSTAL_BATTLES_PARENT"
export NORTHSTAR_PORTRAIT_PARENT="$CRYSTAL_BATTLES_PARENT"
cargo test --locked -p crystal-assets --lib --bin audit_pokemon_balance \
  --bin export_minnesota_pokedex_web -- --include-ignored northstar_portraits northstar_field_sprites \
  northstar_party_icons northstar_move_balance minnesota_signature_animations \
  starter_signature_animations northwoods_move_animations web_moves::tests::
cargo test --locked -p crystal-bevy --no-default-features \
  --features bevy-shell,fullscreen-scaling --lib -- --include-ignored --test-threads=2 \
  northstar_battles_ northstar_battle_motion northstar_moves_execute \
  northwoods_moves_render_native_frames_both_sides_and_cleanup \
  northwoods_animation_filter keepsakes_tactics_ pokemon_overworld_art::
```
