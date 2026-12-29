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

### Road trainers

The client installs the [new teams and dialogue](story.json) from
`route_recruits` after the fixed approaches and Rose Walk, before the phone
collects rematches. A template supplies class, sprite, battle music and AI.
Each recruit has its own party, victory flag and four conversations. Write
the challenge in `seen`, the trainer's concession in `won`, the trainer's
victory in `lost` and the return visit in `after`. The build folds these
lines into the same set of native pages as the anglers, miners and rangers.
Edit those three groups directly in `scene_dialogue`. Keep the event order
of returning trainers intact when adding someone.

[Movement](routes/trainer-movement.json) uses local walking tiles. A line
begins at its west or north endpoint. Clockwise loops start at the upper
left corner. Travel is the distance to the opposite corner, excluding the
starting tile. Reserve the entire perimeter, including turn stops. Sight
follows the live facing, stops at obstructions and never crosses a map seam.
Standing posts keep a fixed direction. The street invitation rules and
the Fair remain separate.

* Routes 1–4 keep the two bluff crossings and leave the young bug catcher
  in the side grass. Rose Walk's four visitors share the crossing with Cole
  and the original park trainer.
* Routes 5–8 give the middle badges more experience through short teams.
  The east fork on Pine Country trades fixed crossings for moving trainers.
  The long detour around the mire still costs a substantial walk.
* Routes 9–13 stagger the quarry, descent, landing, lighthouse and northern
  bends. The shore's southern approach reaches Leif before Dale. The last
  bend has room to slip past Greta while she's looking the other way.
* Routes 14–20 cover the bridge approaches, prairie bends, portage trails
  and lakeshore. Leave the southern meadow on Route 19 open and keep the
  connecting gate free of trainers.

#### First journey pacing

These are design estimates for a healthy level 5 Medium Slow starter and
a level 2 Medium Fast catch. The starter handles three of four knockouts
and averages seven eighths of a trainer award. The reserve gets half.
Use the short story and Gym sequence from `northstar_route_budget`, the
first Capitol and beach student, the KINDLIT farm matchup and the Headwaters
trip between badges seven and eight. Count the opening two road wins once.
Apply the opening caps, journey teams and shore's diminishing awards. Omit
extra wild training, moving challengers, rematches and repeat road visits.

| Before | Road wins, direct / detour | Direct starter / reserve | Detour starter / reserve | Opposing peak |
| --- | ---: | ---: | ---: | ---: |
| Badge 1 | 2 / 2 | 10 / 6 | 10 / 6 | up to 10 |
| Badge 2 | 5 / 3 | 14 / 9 | 13 / 9 | up to 14 |
| Badge 3 | 8 / 5 | 19 / 14 | 19 / 13 | 22 |
| Badge 4 | 11 / 6 | 22 / 16 | 21 / 16 | 24 |
| Badge 5 | 15 / 10 | 26 / 20 | 25 / 19 | 30 |
| Badge 6 | 19 / 11 | 29 / 22 | 28 / 21 | 32 |
| Badge 7 | 28 / 15 | 35 / 28 | 33 / 25 | 38 |
| Badge 8 | 38 / 22 | 42 / 33 | 39 / 31 | 42 |
| Champion | 50 / 31 | 48 / 42 | 47 / 39 | 48 |

The direct walk uses one shortest dry path across each road. The detour
minimizes distinct fixed sightlines first and distance second, with moving
trainers out of the way. Both assume open story gates and exclude water
travel and ledge jumps. Timing, item use and fainted partners can change
the result. Badges five through seven are the tightest stretch. Keep the
extra battles there available before each Gym.

## Trails revision

The [Trails drawing](routes/trails-v01.json) applies to the Lake Country v02
map chunks. Each row gives the first block column, block row, expected old
block ID and a horizontal array of replacement IDs. Coordinates start at zero.
Use the [paired pack recipe](../../docs/game-content.md#minnesota-trails)
to include the matching event and save changes.

The 22 former checkpoints now have off-road day and night shifts. Each
worker has a separate interaction script. In [story.json](story.json),
`trail_shifts` stores the post and facing by original object ID. The pages
for both new and existing packs live under the map and `MnShift` text
label in `character_dialogue`. Give each worker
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

Each gated path names a local `speaker`. In [the story](story.json),
`character_dialogue` holds two conversations for that speaker. Use
`MnR04TrailRumorText` for the gardener's clue and `MN_R04_GARDENERText`
for the new row of roses after the bottle is found. Either can be the
player's first conversation. The item receipt chooses between them.
Keep observation flags on both branches, especially the meadow report
on Route 18 and the prairie report on Route 19. The Trails section after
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
