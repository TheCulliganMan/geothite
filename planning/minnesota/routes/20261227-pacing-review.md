# Trail pacing review (release 2026122603)

**SUPERSEDED:** The candidate reductions below were rejected by the owner. Do not reintroduce the encounter bypasses. The correction restores all original unavoidable sightlines and route topology; only optional care remains. See 20261227-route-complexity.md for the replacement design.
 
The shipped guide geometry and route-path receipts were the starting point, source
16b31c9a70f3a70235c55b5585f7d62dceffe847. All 20 numbered route views were checked
for through-road length in both directions, ordinary trainer encounters, minimum
distinct opponents, optional branches, and midway recovery. The following table
compares shipped shortest on-foot paths with candidate geometry projected from
native directed tile masks, authored cut footprints, and stationary sight rays.
These candidate figures are **projections**, not fresh native export receipts.
The new runtime export and two focused gameplay fixtures are the release gate.
 
| Route | Through-road steps (released → projected) | Shortest-path sightline battles (released → projected, both directions) | Minimum battle count (released → projected) | Decision |
|---|---:|---:|---:|---|
| 1 | 67 unchanged | 2/2 | 1/2 unchanged | Keep early training |
| 2 | 77 unchanged | 2/3 | 1/1 unchanged | Keep |
| 3 | 145 unchanged | 6/6 → 2/2 | 2/2 unchanged | Optional riverside/cave-side trainers; river aid |
| 4 | 55 unchanged | 4/4 → 1/1 | 1/1 unchanged | Short city crossing; keep one anchor |
| 5 | 160 unchanged | 4/6 → 3/3 | 4/2 → 3/2 | Reduce crowded plateau; valley aid |
| 6 | 134 unchanged | 5/5 → 2/2 | 1/1 unchanged | Preserve existing Needle Camp cabin |
| 7 | 159 → 125 | 4/4 → 0/1 | 2/2 → 0/0 | New west-bank portage, bridge loop optional; two field aid posts |
| 8 | 148 unchanged | 3/3 | 0/0 unchanged | Existing optional mire route |
| 9 | 158 unchanged | 5/4 → 3/3 | 3/3 unchanged | Keep quarry challenge; ridge aid |
| 10 | 110 unchanged | 6/6 → 2/2 | 2/2 unchanged | Keep cliffs and mine side visit; first-aid post |
| 11 | 273 → 245 | 8/11 → 3/3 | 5/5 → 3/3 | Direct footpaths by pie shop and basalt overlook; existing coast, lighthouse, Split Rock Center retained; new overlook aid |
| 12 | 65–91 | 0–2 unchanged | 0 unchanged | Preserve approach and Boundary Waters access |
| 13 | 34–175 | 0–1 unchanged | 0–1 unchanged | Preserve |
| 14 | No two exterior endpoints | n/a | n/a | Optional spur; do not flatten |
| 15 | 46–97 | 0–2 unchanged | 0–2 unchanged | Preserve rail junction/water |
| 16 | 32–120 | 0–2 unchanged | 0–1 unchanged | Preserve agricultural branches |
| 17 | 152 unchanged | 4/4 → 2/2 | 2/2 unchanged | Preserve International Falls branch |
| 18 | 81 unchanged | 2/2 | 1/1 unchanged | Preserve Mille Lacs detour |
| 19 | No two exterior endpoints | n/a | n/a | Optional spur |
| 20 | 135 unchanged | 4/5 → 3/3 | 3/3 unchanged | Keep Rainy River Icefields challenge |
 
Route 11's alternate Ely Shore Pass to Grand Marais run projects 248 → 220 steps,
six/nine sightline battles → one in either direction. Duluth to Ely Shore Pass
is unmodified at 117 steps. No landmark building or outward connection was
moved or removed. Route 7's actual gate connections stay in place; the interior
west-bank opening adds two new floor lanes to the existing seam between chunks.
The established bridges remain on a longer optional loop with water, tall grass,
fishing and their original trainers/items. New wayfinding text describes the
portage, lake loop and coastal forest cuts.
 
## Content contract
 
57 existing ordinary trainer posts change direction or sight radius, instead
of removing or downgrading trainers. The native programs, reward/defeat flags,
class/art, parties, coordinates and object IDs remain unchanged. Posts that were
forcing through-traffic now look along short side lanes; one becomes talk-only.
Existing training and rematch opportunities are not deleted. There are seven
reusable field care opportunities with a yes/no prompt. They restore party
health without changing the last registered Center/checkpoint and are positioned
off the main path. No new event IDs are allocated. Old mid-route Continue states
retain all prior slots and script receipts; the compatibility hook only realigns
idle changed posts when their original anchors are clear, and defers a new care
actor if its placement would overlap the saved player or another live actor.
 
## Verification
 
* Run the two ignored fixtures matching `route_pacing_` with
  `CRYSTAL_GYM_TEST_PACK` pointing at the 2603 published native pack.
* Export new guide views and paths; compare actual R7/R11 shortest paths and
  minimum battle counts in both directions against the shipped receipts.
* Inspect fresh render crops (green and snow), the new route footprints,
  native aid actor visibility and the R7 seam. No full campaign run.
* Any mismatch between the projection and native receipts must be reported as
  such, and fixed or accepted explicitly against the actual native path.

## Actual native verification

The exact integration source 2e3bf93c sampled all numbered route grids, seams,
jump edges and actor sight through the production Guide geometry sampler.
The native receipt SHA-256 was $sha.
Recomputed paths matched the table's candidate figures across all 20 routes.
All 62 ordered exterior crossing pairs remained reachable, with no exterior
seam lost or added; 22 pairs improved and the other 40 were unchanged.
The sum of distinct trainer encounters on each shortest crossing fell from
177 to 102 (42.4%); the worst shortest crossing fell from 11 to 3, and the worst
minimum-battle crossing from 5 to 3. These are per-crossing counts, not removed
trainers.

The earlier exact adf89555 native gameplay fixtures independently passed on
both raw and hosted 2603 packs: walk the new Route 7 cross-chunk path in both
directions, decline and accept field aid, walk the Route 11 forest cut, and
check retained optional battle bindings. Hosted native day/night and snow
day/night composites for Routes 7 and 11 were byte-identical to the raw-pack
renders and visually reviewed. No full campaign traversal was used.
