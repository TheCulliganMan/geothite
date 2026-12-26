# Grand Arenas and regional gym architecture (source v1)

The original Ely League had four 10x18 near-identical narrow corridors,
followed by a 10x24 champion room and 14x14 record room. These redesigns
expand each **eastward**, deliberately retaining all of the earlier player
footing and warp coordinates. The existing public lobby registration
still arrives at (4,16). All original trainer, champion and recorder
scripts, order, team IDs, win requirements, door callback values and
save/defeat/recovery behavior are retained; no new battle or event flag.
New coordinate triggers only dispatch the existing challenge after an
automatic approach.

Walk-square dimensions and existing actor staging:

| Map | Before | After | Existing actor staging |
|---|---:|---:|---|
| Fern Conservatory | 10×18 | 24×18 | Fern (15,7) |
| Flint Forge | 10×18 | 22×18 | Flint (16,8) |
| Veil Observatory | 10×18 | 26×18 | Veil (18,6) |
| Halden Water Court | 10×18 | 28×18 | Halden (17,7) |
| Champion | 10×24 | 26×24 | Casey (15,7) |
| Hall of Fame | 14×14 | 24×14 | Recorder (17,6), other actor unchanged |
| Lake School | 18×14 | 18×14 | All retained |
| Pine House | 18×20 | 18×20 | All retained |

The native art in `art.json` uses original 16x16 four-ink cells, 8-pixel
quadrants and sixteen 5-bit theme/architectural palettes. A third visual
composition pass replaces the entire old-and-expanded room finish, not
only the east extension. One coherent ashlar or cedar floor runs through
each entrance, gallery, court, and return lane. A single dominant arena
has a carved insignia, gilded rim and matching inlaid processional route,
with no duplicate crest, abandoned altar or abrupt old/new material seam.
Original Ely architecture is reused for the attached cornices, arches and
pilasters. Custom themed stained-glass bays, fluted columns, sculpted
topiary, anvil and armillary displays, reflecting pools and archive
furnishings occupy actual blocked locations. Existing north gates and
their open states use a matched staircase/door finish at their exact
native scripted coordinates. Champion's redundant old altar is removed
visually; the retained gate, collision and victory script are unchanged.
The Hall of Fame is one cedar archive with a ledger focus and connected
processional path, rather than a separate hall appended to the old room.
Native tile references preserve installed scenery/animation in the gyms;
explicit tile references select existing original artwork and its matched
palette. Every new layout finish is indexed to the real movement grid.
The gyms retain the original rich scenic forest, wildflowers, natural
shoreline, pool, buoys and hedges. Their existing puzzles (shore trainers
and reverse buoy call, garden trainers and cuttable hedges) now occur at
a purpose-built lake pavilion with a plank landing and at a lush pine
glasshouse canopy with an entrance boardwalk, not anonymous indoor grids. Their existing text
labels now direct visitors to the next actual station.

Static authored checks were performed from the verified 2601 external pack
map/collision data, without a campaign playthrough. The old traversable
cells remain exactly their previous role. All current warp coordinates
remain unchanged. Occupied-cell flood checks reached all legal approach
and return lanes; the active north warp was inaccessible with the old
closed block and became reachable only with the existing open block.
Each gym's entire original block grid and actor placement is identical.
Every live block-change quadrant has an authored alternate tile. All
native text lines fit 18 columns, and art uses valid native palette indexes.

Previews were composed from this exact indexed tile source and the
original 2601 Guide actor atlas at the authored positions. They are
source-design visuals, not a new game build or runtime capture. The
quality-pass integration owner must invoke `data.materialize_grand_arenas()?`
in the Basin runtime overlay before snapshot export; the current 2601
release remains unchanged.


## Automatic League staging

The passive arrival lanes remain [4/5,16] in each Elite room and
[4/5,22] for Casey. New northbound gold arrows at (4,15)/(5,15)
or (4,21)/(5,21) indicate the prep-to-challenge threshold. The script
is inactive while the player stands on the passive arrival, so they
may open the party or item menu. At the E4 row only the two reachable
entry lanes trigger; the wider Champion entrance also covers the
remaining accessible first-row floor tiles (x1..24), so a side step
does not bypass the challenge.

Each step trigger checks the existing active-run event and exact
preceding win count; failed or already-defeated members return silently.
The accepted path is computed from the installed native collision,
avoiding every actor and warp, and uses ordinary native big_step
movement (four visible movement ticks per tile) to the existing
battle actor's front square. It sets the same talking object as manual
interaction and jumps to the unmodified original Challenge label. The
original challenge, rematch, party, door and defeat-recovery programs
do not change indices or flags. The old manual interaction stays
available from saves already within a room. No Hall of Fame challenge-trigger changes.

Static occupied-floor routes: Fern and Flint 17–18 brisk tiles, Veil
21–22, Halden 19–20, Casey 13–27 depending on which accessible
foyer tile is used. No arrival tile triggers, all routes are under the
28-step bound, and no movement traverses a warp or occupied square.
The registrar preserves the original run/recovery instructions and
adds a short gold-marker preparation hint.
