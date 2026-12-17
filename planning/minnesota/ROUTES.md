# Minnesota route authoring index

Use the [world](world.json), [story](story.json), route dossier and explicit
layout together. The table records design proposals. Later pack revisions
can change the footprint, exits and placement of actors.
[STATUS.md](STATUS.md) and each linked runbook distinguish current native checks
from superseded captures and unfinished regional progression.

## Headwaters

The [Headwaters drawing](routes/headwaters-v01.json) uses the same block
coordinates as Trails and starts from the Voucher maps. The
[paired pack recipe](../../docs/game-content.md#northstar-headwaters)
includes two discoveries on the new walks.

* Winona has stepping stones in the garden and a clearer river path.
* Route 1 has paths below the bluff and through the farmyard. Nelson Farm's
  barn and silo mark the turn. Route 2 carries the track to the tool shed.
* In Rochester, pink brick outlines a heart garden. Walk around the clock
  tower for a hidden Potion or follow the path east to the pond.
* Mankato's path follows the foot of the ledge toward the prairie lab.
  A second path skirts the eastern pond.
* St. Cloud uses brick and planting beds to distinguish the station and Gym.
* Ely's snowy loop behind the clinic leads to a pool with a hidden Revive.

## Trails revision

The [Trails drawing](routes/trails-v01.json) applies to the Lake Country v02
map chunks. Each row gives the first block column, block row, expected old
block ID and a horizontal array of replacement IDs. Coordinates start at zero.
Use the [paired pack recipe](../../docs/game-content.md#minnesota-trails)
to include the matching event and save changes.

The 22 former checkpoints now have off-road day and night shifts. Each
worker has a separate interaction script and a `trail_shifts` entry in
[story.json](story.json) keyed by the original object ID. Give each worker
a clear floor tile and an open approach in the direction they face. The
map chooses a shift on entry. Neither worker controls passage.

| Route | Change |
| --- | --- |
| 06 | The bank below the Fishing Guru now rejoins the lake road across the south seam. |
| 08 | Tracks lead across Birch Bank to a clear landing at the two-way stairs. |
| 09 | A trail around the quarry trees ends at a quartz outcrop with a hidden Nugget. |
| 12 | The Max Repel moves from between two people to the western snow pocket. Its collection flag stays the same. |
| 13 | A grassy arc and scattered stones mark the eastern pond detour. Check the flat rock for an Elixir. |
| 16 | The bridge leads past the trainer. Tall grass marks the way around the low bank. |
| 19 | The trainer watches all three dry steps above the rail. The southern meadow offers a second crossing. |
| 20 | Tracks mark the gap back up the ridge and the path to the split boulder. |

Lake Country's North Shore Trail occupies eight chunks within a 56×96
bounding box. The northeast chunk is only four blocks wide. Gunflint Trail
occupies two chunks totaling 32×32 and connects east to the Cedar Approach.
Use these installed connections when placing the new drawings.

### Single-file paths

Every route has a [short gated path](routes/gated-paths.json) with a side
branch and a hidden item. Cut opens the entrances on Routes 1, 2, 3, 5, 6,
8, 11, 12, 15, 17 and 19. Rock Smash opens the other nine. All entrances
are off the main trail. Approach the obstacle from the road and use the
field move. The same square leads back out.

Each letter of `steps` or `branch` moves one 16px square north, east, south
or west. The first step from `entry` holds the gate. The last holds the
reward. Start the branch after taking `fork` steps from the road. Each
new square must touch exactly one earlier step, counting the entrance as
the first step's predecessor. This keeps the bends one square wide.

Floor, wall and Cut drawings use a native block ID and a quadrant index
from 0 to 3 in reading order. The compiler assembles graphics and
collision together. Clearing a tree restores the matching open block.
Rocks use the standard smashable object and field script.

### Hidden clearings and shortcuts

All step numbers count from the gate as step one. Obstacles, ice and
ledges use the same walking squares as the path.

| Routes | Path feature |
| --- | --- |
| 03, 09, 13 | Push the boulder straight into the spur with Strength. Take the turn where it stood. |
| 12, 13, 17 | Slide on ice between dry stops. The fork and the last two steps stay clear. |
| 02, 10, 13, 14, 19 | Six one-way drops lead to an earlier path or the original road. The hedgerow has two. |
| 06, 08, 11, 17, 19 | A gap in the branches leads into a two-by-two grass clearing. |

Each clearing has one walkable opening. Keep its other neighbors solid.
The 2D canopy covers that opening using the installed encounter zone.
Inside the clearing, the route's rarest grass slot trades places with the
10% slot at each time of day. Levels and the frequency of encounters stay
the same. The rest of the route keeps its original table.

One resident per route adds a [rumor](story.json) to their ordinary
conversation until the player collects the path item. Keep observation
flags on both branches of these conversations. The Trails section after
Field Notes reads the same item receipts for its 20 stamps. Its seven
bonus caches and 12 regional goals use their own existing flags.

### Side mazes

The [five wider mazes](routes/side-mazes.json) have separate entrances
without gates. Each drawing starts at a local metatile `origin`. A `#` keeps the
parent terrain. Other characters use the local tileset legend, with `X`
marking the reward landmark. The compiler only carves solid terrain and
requires all new paths to meet the existing trail at one entrance block.
The `entry`, `approach` and `tile` positions use 16px walking squares.

| Route | Landmark | Hidden reward |
| --- | --- | --- |
| 02 | Stones at the eastern end of the farm windbreak | Super Potion |
| 05 | Flower bed above the bluff switchbacks | Ether |
| 07 | Rock at the north end of the cove | Great Ball |
| 10 | Fossil in the wall west of the spring | Escape Rope |
| 17 | Cairn inside the snowy pines | PP Up |

The 2D client shows a six-pixel buried ball within two steps of an
unclaimed Minnesota hidden item. Face the square and press A to search.
The Itemfinder uses the same event and collection flag. Ordinary field
pickups use a nine-pixel ball on the standard sheet.

## Route dossiers

The [outdoor contour revision](revisions/outdoor-contours-v01/README.md) records the
current low public piers, cliff faces and stair landings. Its compiled layouts
supersede older route captures and descriptions of fences around fishing piers.

Each dossier has a matching `routes/MN_Rxx.layout.json` for its base layout.
One metatile is four 16px gameplay tiles. Clipped chunks are at most
32×24 metatiles. Read native collision quadrants before placing actors or
claiming a fence/rail/tree blocks travel.

| Route / exact runbook | Planned regional connection | Dossier extent | Story / required conditions |
| --- | --- | --- | --- |
| [MN_R01 Driftless Trail](routes/MN_R01.md) | WINONA → ROCHESTER | 32×20; 1 chunks; 2 rooms | Q01 / EVENT_MN_STARTER_RECEIVED |
| [MN_R02 Prairie Farm Road](routes/MN_R02.md) | ROCHESTER → MANKATO | 30×22; 1 chunks; 2 rooms | Q02 / BADGE_1 |
| [MN_R03 Minnesota River Valley](routes/MN_R03.md) | MANKATO → MINNEAPOLIS | 24×32; 2 chunks; 1 rooms | Q02 / BADGE_2 |
| [MN_R04 Twin Cities River Crossing](routes/MN_R04.md) | MINNEAPOLIS → ST PAUL | 28×18; 1 chunks; 0 rooms | Q03 / BADGE_3 |
| [MN_R05 River Bluffs North](routes/MN_R05.md) | MINNEAPOLIS → ST CLOUD | 32×56; 3 chunks; 1 rooms | Q03 / BADGE_3, BADGE_4 |
| [MN_R06 Pine Country Road](routes/MN_R06.md) | ST CLOUD → BRAINERD | 32×44; 2 chunks; 1 rooms | Q04 / BADGE_5 |
| [MN_R07 Leech Lake Approach](routes/MN_R07.md) | BRAINERD → LEECH LAKE | 32×48; 2 chunks; 0 rooms | Q04 / BADGE_6 |
| [MN_R08 Northern Lake Circuit](routes/MN_R08.md) | LEECH LAKE → BEMIDJI | 40×48; 4 chunks; 0 rooms | Q05 / BADGE_6 |
| [MN_R09 Iron Range West](routes/MN_R09.md) | BEMIDJI → GRAND RAPIDS | 64×36; 4 chunks; 1 rooms | Q06 / BADGE_7 + EVENT_MN_HEADWATERS_REPORT |
| [MN_R10 Iron Range Descent](routes/MN_R10.md) | GRAND RAPIDS → DULUTH | 48×20; 2 chunks; 1 rooms | Q06 / BADGE_7 + EVENT_MN_DEPOT_CLEARED |
| [MN_R11 North Shore Trail](routes/MN_R11.md) | DULUTH → GRAND MARAIS | 32×72; 3 chunks; 1 rooms | Q07 / all eight badges + EVENT_MN_LIGHTHOUSE_SIGNAL |
| [MN_R12 Gunflint Trail](routes/MN_R12.md) | GRAND MARAIS → BOUNDARY WATERS | 64×56; 6 chunks; 2 rooms | Q07 / all eight badges + EVENT_MN_LIGHTHOUSE_SIGNAL |
| [MN_R13 League Approach](routes/MN_R13.md) | BOUNDARY WATERS → ELY | 32×64; 3 chunks; 1 rooms | Q08 / all eight badges + EVENT_MN_SURVEY_RESTORED |
| [MN_R14 Headwaters Trail](routes/MN_R14.md) | BEMIDJI → LAKE ITASCA | 48×32; 4 chunks; 0 rooms | Q05 / BADGE_6 |
| [MN_R15 Central Lakes West](routes/MN_R15.md) | BRAINERD → DETROIT LAKES | 32×18; 1 chunks; 1 rooms | SQ02 / BADGE_6 |
| [MN_R16 Red River Prairie](routes/MN_R16.md) | DETROIT LAKES → MOORHEAD | 48×24; 2 chunks; 0 rooms | SQ02 / BADGE_6 |
| [MN_R17 Border Pines](routes/MN_R17.md) | BEMIDJI → INTERNATIONAL FALLS | 32×56; 3 chunks; 2 rooms | SQ03 / BADGE_7 |
| [MN_R18 Mille Lacs Shore](routes/MN_R18.md) | BRAINERD → MILLE LACS | 40×24; 2 chunks; 0 rooms | SQ04 / BADGE_6 |
| [MN_R19 Prairie Forest Link](routes/MN_R19.md) | LAKE ITASCA → DETROIT LAKES | 32×30; 2 chunks; 0 rooms | SQ01 / BADGE_6 |
| [MN_R20 Voyageurs Border Loop](routes/MN_R20.md) | INTERNATIONAL FALLS → BOUNDARY WATERS | 64×32; 4 chunks; 1 rooms | SQ03 / all eight badges + EVENT_MN_LIGHTHOUSE_SIGNAL |

The Boundary Waters preserve is a separate [Safari proposal](playable/boundary-waters-safari.md),
with a free story basecamp. Its four candidate preserve chunks are excluded from
the registered world inventory. R12/R13/R20 route access must remain independent
of paid expedition budgets.

Current worthwhile route features include directional ramp/drop returns,
necessary protected crossings, grass that changes route choice, distinct shore
turnouts, real rooms/services and Cut gates that seal an actual target or useful
link. No quota requires every route to contain each feature. Keep the varied
sizes and identities; inspect the weakest through camera as well as landmarks.

The [connected progress atlas](renders/atlas/minnesota-current-connected.png)
composites actual maps at one scale. Teal requires exact current source/native
terrain and actor agreement. Amber includes source revisions whose older pack
is historical. Dashed hub links reserve travel that remains to be implemented.
