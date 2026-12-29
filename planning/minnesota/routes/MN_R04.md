# Route 4 · Rose Walk

The active Headwaters park is one 28 × 18 block map, `MnR04C00R00`.
The [garden plan](../revisions/wayfinding-v01/rose-walk.json) is applied
by `crystal-assets/src/rose_walk.rs` to the original River Park layout.
The route JSON and layout JSON describe the underlying pack, before the
runtime overlay. A dash preserves the original block, including the river,
its rails, both approaches, the old formal beds and the rock garden.

## Walkways and seating

The limestone avenue runs east to St. Paul and west to Minneapolis on
walking rows 18–19. Arrows point out at both ends. Paired rose borders frame
the walk. A compass rose in the paving marks each end of the timber bridge.
The upper pond has open water (`~`) and wooden fishing piers at (24–25,10–11)
and (32–33,10–11). Both piers support Surf access. The lower sculpture
pond keeps its solid perimeter, with wooden fencing returning from the
bridge rails. The spoon and cherry are visible from the south bridge lane.

In the plan, `=` is paving or deck, `.` is low lawn, `*` is low planting,
`+` is encounter grass, `H` is a clipped bed and `B` is the half-height
bed behind Lin. The two `S` seats on the west edge face east. Their backs
occupy only the blocked column. Three south-facing seats overlook the
terraces and picnic nook. The hidden item at (47,30) stays on its bench.

## Visitors

Coordinates are 16-pixel walking squares from the northwest corner.
Cole and Mica retain their original teams, positions and battle flags.
The new visitors use reserved trainer numbers 03–06 and two-square sight.
Their four responses live in [story.json](../story.json) under
`scene_dialogue`, from `MN_R04_T03Seen` through `MN_R04_T06ReturnText`.
Keep their parties and placement in the garden plan.

| Trainer | Position | Facing | Party |
| --- | --- | --- | --- |
| Lin | 14,20 | North | Pinit 16 |
| Bea | 8,15 | West | Pouchid 15, Sodcalf 16 |
| Roy | 35,11 | North | Tapduck 16, Chorip 17 |
| Nels | 40,16 | South | Vanechick 17 |

A traveler avoiding all six sightlines can cross with two steps in
encounter grass. The paved route through trainer sight is dry. The
128 grass squares use the existing encounter tables. Neither direction
requires clearing the rock leading to the hidden riverside cache.
