# Northstar Overworld Explorer

The home page’s Maps link opens `/explorer/` in a separate tab. The page
reads `web-client/explorer/manifest.json` and loads the selected PNG. All maps
can also show a lazy gallery. A link such as
`/explorer/#map=route-11&time=night&pins=off` opens the full route. Copy link
preserves a zoomed view in walk-tile coordinates.

The initial set contains 57 views from the hosted Minnesota pack. Routes
1–20 join 53 sections. The remaining views cover 18 towns and 37 sections
of trails and waterways. The featured path runs from St. Paul to Route 4,
Minneapolis, Route 5 and the Fairgrounds. Gate 5 connects St. Paul to
the entrance plaza when both maps have the paired warp lanes.

## Refreshing the artwork

One render owner runs the ignored fixture only when new images are needed.
Use the verified external hosted pack, the accepted game revision and the
existing native 2D build cache. In `tools/northstar-release.json`, set
`guideSource` to the full accepted game commit. This identifies the runtime
used to export the guide, including map and party overlays that can change
without a pack change. The website commit containing those exports comes
later. The browser and desktop release must share the same raw pack.

```sh
export MN_BADGE_TRAILS_PACK=/absolute/path/to/minnesota-headwaters-v01.hosted.crystalpack
export NORTHSTAR_MAP_DIR="$PWD/target/explorer-capture"
export NORTHSTAR_MAP_SOURCE="$(git rev-parse HEAD)"
export RUST_MIN_STACK=67108864
cargo test --locked --offline -p crystal-bevy --lib --no-default-features \
  --features standalone,fullscreen-scaling \
  bevy_shell::tests::overworld_explorer::export_maps -- --exact --ignored --nocapture
```

The fixture reads the tracked map definitions, checks the paired Gate 5
warps, exports the trainer data and art, and samples one Route 5 battle
before rendering. It fixes the clock to noon and
10 pm, and composites native ground, bridge and priority textures after
the field paint pass. It clips overlapping camera interiors at the real
scroll origins and preserves transparent space outside the sections.
Actors, UI and screen precipitation are omitted. The preserve uses temporary
ranger admission. No player files are loaded or written.

The manifest records the renderer revision, external pack digest, capture
builds, output hashes, dimensions and section origins. For a partial refresh
with the same renderer and pack, set `NORTHSTAR_MAP_ONLY=route-4,route-5`.
Use an empty output directory. Copy the new PNGs and manifest together
into `web-client/explorer/` after visual review.

When the pack changes, update section bounds and offsets from the map
attributes and connections. Update exits and landmarks from the corresponding
warps, signs and entrance tiles. Coordinates start at zero in the northwest
corner of the combined view. The fixture records the edition, version and
source, hosted and content hashes from the verified release plan. Keep new map IDs in the explicit
allowlist in `tools/stage-northstar-client.mjs`. The normal Northstar staging
script includes the page and assets without rebuilding the game.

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
The badge itinerary follows the in-game Journal. The Fair's entrance plaza
has two guarded paths. Kai covers the west path and Hugo the north.
Neither card alone describes the entire Fair as optional.

For reviewed walking routes, pin the SHA-256 of the accepted `first.json`
as `guidePathsSha256` in the release plan and set `NORTHSTAR_GUIDE_PATHS`
to its private directory before export. The adjacent `intercepts.json`
must identify the same accepted commit and raw pack. Use only the main
on-foot crossing. A required post needs both an all-path result and a
matching active sight probe. An optional post needs a witness crossing
that avoids it. Without reviewed data, leave the pin unset and use neutral
encounter labels. Keep the reports outside the site.

Read level ranges from the game's battle setup for low and high party
levels. The list shows first battles. Cards distinguish unchanged authored
parties, fixed Journey adjustments and scaled ranges. For example,
in hosted version `2026122007`, Route 5's Bird Keeper Owen opens with
a level 21 Boomruff even though his stored party lists level 23.
Keep variant teams separate, and distinguish a scripted rematch
from a Field Line invitation. A change to trainer placement, party, scripts
or route geometry requires a fresh export against that same accepted
revision. A party table alone cannot supply these fields.

The same invocation exports `trainers.json`, `trainer-portraits.png`
and `trainer-teams.png`. Copy these with the maps and manifest to
`web-client/explorer/`. Keep `guide-coverage.json` and `guide-owen.json`
private. The exporter compares IDs, classes and names against the
effective catalog after loading the game overlays,
matches every outdoor trainer object to a post and compares ordered party
slots against both endpoints. Each endpoint calls the game's battle setup
with one temporary Kindlit. Josie's teams illustrate the three starter
variants and can adapt to the player's actual party. Field Line tiers show
the ace range returned by the phone directory. A fixed rematch party
would be misleading for these contacts. A separate disposable controller
in the same fixture talks to `MN_R05_T02` and matches its visible tile,
class, portrait and active team to the selected card before either side acts.

The website defaults to Places. Trainers replaces the landmark pins with
numbered posts, groups nearby pins and opens a portrait on selection.
Search covers all maps. The spoiler setting reveals first battles reaching
level 30 and Josie's later appearances. Teams require a separate action.
Neither reveal state travels in a shared link. The badge selector follows
the Journal and can distinguish the two journeys through Route 4.

This edition covers exterior trainers, Josie's six outdoor battle stops and
the eight Gym Leaders at their entrance doors. It excludes other interior
trainers. Reserve claims that a particular road battle is unavoidable for
a reviewed route and collision analysis.

## Production

The client stage and release checker share the explicit asset list. The
policy generator includes the staged HTML and allowed resources. The
release checker compares the map manifest, both trainer sheets, the index,
all day and night PNGs and the signed desktop pack with the release plan.
Its private record includes the Route 5 trainer sample. During a coordinated
rollout the existing `browser-deployment-smoke.mjs` check stops the game at
the title, opens Maps from the header, finds Route 5 through All maps and
reveals that trainer's first team. It compares the responses from that
page load with the recorded asset digests.
