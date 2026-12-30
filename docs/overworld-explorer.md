# Northstar Overworld Explorer

The **World overview** button opens `/#maps` inside the main app. The game stays
alive when switching sections. Use **Ely & North Shore** at
`/#maps?map=atlas&region=north-shore` to frame the portages and coast at one
walking-tile scale. **All maps** at `/#maps?map=all` fits every outdoor and
indoor view into a size-sorted grid. The grid shows relative sizes only.
**Find map** opens the searchable directory. A link such as
`/#maps?map=route-11&time=night&pins=off` opens the full route. Copy link
preserves a zoomed view in walk-tile coordinates. Green/snow cover preserves
one forecast sample across the whole region; add weather=green or weather=snow
to share the selected season. A clicked habitat also preserves its tile.

The checked-in manifest supplies composite origins. Production derives the
sections, dimensions, walking lanes and artwork from the installed game.
The atlas aligns outdoors using reciprocal walk connections. A staggered
section can fit another map beside it, as Grand Marais does on Route 11.
Dashed insets have separate coordinates. The map audit reports actual coverage,
including rooms reached by doors. Select any map for its people, exits,
landmarks and journey chapters.

## Refreshing the artwork

Use the verified external pack, a clean renderer checkout and the existing
native 2D build cache. Run the ignored fixture only when new images are needed.

```sh
export MN_BADGE_TRAILS_PACK=/absolute/path/to/minnesota-headwaters-v01.hosted.crystalpack
export NORTHSTAR_MAP_DIR="$PWD/target/explorer-capture"
export NORTHSTAR_MAP_SOURCE="$(git rev-parse HEAD)"
export RUST_MIN_STACK=67108864
cargo test --locked --offline -p crystal-bevy --lib --no-default-features \
  --features standalone,fullscreen-scaling \
  bevy_shell::tests::overworld_explorer::export_maps -- --exact --ignored --nocapture
```

The fixture reads the installed map definitions, samples noon and 10 pm on
a green summer date and an actual snow-cover winter date (both selected by
the native weather model), and composites native ground, bridge and priority textures after
the field paint pass. It clips overlapping camera interiors at the real
scroll origins and preserves transparent space outside the sections.
The native actor layer uses the same camera and tile offsets. It omits the
player, UI and screen precipitation. The [actor contract](guide-actors.md)
describes clock-dependent visibility, inspector frames and opponent animation.
The preserve uses temporary
ranger admission. No player files are loaded or written.

The manifest records the renderer revision, external pack digest, capture
builds, output hashes, dimensions and section origins. Terrain, people and
pose image filenames are content-addressed so a cached image from an older
map geometry can never masquerade as the new one. The stager checks the
PNG dimensions against every manifest view before publication. For a partial refresh
with the same renderer and pack, set `NORTHSTAR_MAP_ONLY=route-4,route-5`.
Use an empty output directory. Keep the generated PNGs, manifest and audit data together in the external build directory. Production Docker regenerates these from the accepted source and hosted archive, and the site stager rejects mismatched or incomplete output.

When the pack changes, update section bounds and offsets from the map
attributes and connections. Update exits and landmarks from the corresponding
warps, signs and entrance tiles. Coordinates start at zero in the northwest
corner of the combined view. Record the new hosted edition, version and
content hash from the pack identity. Keep new map IDs in the explicit
allowlist in `tools/stage-northstar-client.mjs`. The normal Northstar staging
script includes the page and assets without rebuilding the game.

### Ely Shore Pass and the eastern trails

The native guide reads the installed connections to locate both ends of the
pass. The pass spans 78 × 76 walking tiles. Boundary Waters spans 128 × 48
and the three Route 13 sections form a 128 × 128 view. The two lanes at the
east end of the pass enter Route 11 at (0,126) and (0,127) in the combined
view. The trail signs and visitor locations come from the same room events
that the player sees.

For a focused release preview, set `NORTHSTAR_ARROWHEAD_REVIEW` to an empty
directory separate from the published capture. Run the native fixture above
with `render_arrowhead` in place of `export_maps`. It measures dry walking
distances with the starting actors in place and renders the three views
under `guide/`. It uses no player save or campaign session.

### Ely League reception

The Ely doors link to `/#maps?map=room-mnleaguelobby`. Both views use
the installed runtime layout. The League guide places the PC and counters
from the room events and links both north doors and the side desk to the
first chamber through the registrar's script. The door pins omit the passive arrival squares.
The audit keeps all warp records, including those arrivals.

For a local visual review of just these two maps, the native fixture
`bevy_shell::tests::league_lobby_receipts::guide` uses the same 2D export path as
`export_maps`. With the hosted pack selected above, use an empty review
directory outside the release output.

```sh
export CRYSTAL_RENDER_TEST_PACK="$MN_BADGE_TRAILS_PACK"
export LEAGUE_LOBBY_REVIEW="$PWD/target/league-review"
export RUST_MIN_STACK=67108864
cargo test --locked --offline -p crystal-bevy --lib --no-default-features \
  --features standalone,fullscreen-scaling \
  bevy_shell::tests::league_lobby_receipts::guide -- --exact --ignored --nocapture
```

The `guide/` subdirectory contains day and night terrain, actors, pose
sheets and `-navigation.json` files with the exits and landmarks for
`ely` and `room-mnleaguelobby`. The `-preview-day.png` and
`-preview-night.png` files show terrain and actors together. For publication,
regenerate the complete guide from the accepted revision using the normal
map and trainer exports.

## Trainer guide contract

Use the accepted renderer commit and the exact hosted pack recorded in
`manifest.json`. The route author's handoff is that pack identity, the
accepted Git revision and the stable trainer IDs. Leave draft route tables
out of the published guide. The exporter loads the same runtime overrides as
the camera fixture, including adjusted approaches and Field Line invitations.

The map manifest owns view IDs, section offsets and image coordinates.
`trainers.json` schema 1 associates each post with a view, runtime section,
object script, source coordinates and a pin in view coordinates. The link
uses `#map=route-1&trainer=MN_R01_T01`. Each first battle carries the
exact request ID, trainer class and ordered party. Story variants share
their actor ID. Gym pins identify the exterior door and retain the leader's
indoor position separately. A patrol pin marks its starting square.
The badge itinerary follows the in-game Journal. Optional means a win
isn't a badge prerequisite. Sight lines may still start a battle.

Read level ranges from the game's battle setup for low and high party
levels. The list shows first battles. Cards show Journey levels when
both endpoints agree and scaled ranges when they differ. For example,
in hosted version `2026122007`, Route 5's Bird Keeper Owen opens with
a level 21 Boomruff even though his stored party lists level 23.
Keep variant teams separate, and distinguish a scripted rematch
from a Field Line invitation. A change to trainer placement, party, scripts
or route geometry requires a fresh export against that same accepted
revision. A party table alone cannot supply these fields.

With the same external pack and renderer revision selected above, generate
the guide into an ignored directory.

```sh
export NORTHSTAR_MAP_DIR="$PWD/target/explorer-capture"
cargo run --locked --offline -p crystal-bevy --no-default-features \
  --features standalone,fullscreen-scaling --example export_overworld_guide
```

Production staging takes the generated trainer files, world audit, map images
and private `review-input.json` from the same native export. Retain that
directory through release verification. Keep `guide-coverage.json` and
`review-input.json` outside the public site. See the [agent guide](agent-guide.md)
for the read-only, versioned indexes, spatial evidence and review workflow.
The exporter compares source IDs, classes and names against the pack after
applying the runtime map and trainer changes,
matches every outdoor trainer object to a post and compares ordered party
slots against both endpoints. Each endpoint calls the game's battle setup
with one temporary Kindlit. Josie's teams illustrate the three starter
variants and can adapt to the player's actual party. Field Line tiers show
the ace range returned by the phone directory. A fixed rematch party
would be misleading for these contacts.

The website defaults to Places. Trainers replaces the landmark pins with
numbered posts, groups nearby pins and opens a portrait on selection.
Search covers all maps. The spoiler setting reveals first battles reaching
level 30 and Josie's later appearances. Teams require a separate action.
Neither reveal state travels in a shared link. The badge selector follows
the Journal and can distinguish the two journeys through Route 4.

The NPC and story audit indexes map-local actors, interactions, authored text and semantic story dependencies. Dynamic text and branch destinations are labelled rather than invented. Reserve claims that a particular road battle is unavoidable for
a reviewed route and collision analysis.


## Habitat inspector

Click grass, water, cave floor or another native habitat to see the
encounter table for that exact runtime tile, or use the Wild encounters
button to browse the available habitats in the current map. The guide
export writes encounters.json from the installed runtime, with
release/catalog identity, local collision-selected habitat rows and
conditional variants for the three time periods, fixed forecast samples,
starter choice, swarm, fishing rods and field moves. Species percentages
are conditional on a successful encounter or bite, while the heading reports
the separate base native roll probability. Authored base level ranges include
Surf variance, not a fabricated live player level: party scaling, opening
caps and native-level refuges can alter the actual level, and scripted or
special contest encounters can differ from ordinary rolls. No player state
or save is read. The staging gate checks geometry and probabilities; the
browser uses the same map-section offset as actors and door pins.
