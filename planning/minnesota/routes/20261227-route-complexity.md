# Route complexity: preserve the battles, improve the journey

Ryan rejected the earlier shortcut and encounter-reduction pass. The correction
removes every earlier trainer post change, shortcut cut, and new shortcut sign.
The published 2603 trainer roster and mandatory encounter pressure are protected
by a native golden receipt (53 sections, 198 original trainers). Seven optional
off-road care stops remain, with no old trainer sight cell or mandatory crossing
affected. This recovery does not create a shortcut, auto-heal, or new Fly point.

## Original map design, inspired by Crystal

Crystal's Route 32 winds along a shoreline and ledges; Route 38 uses distinct
branches and fences; Route 45 has a long descent and useful one-way choices.
The aim is that kind of spatial rhythm, not a copy of the original game maps.
Our Minnesota geography remains distinct.

| Route | Exact 2603 shortest walk | New native-mask projection | Required battles preserved | Design |
|---|---:|---:|---|---|
| 1 Driftless | 67 | 91 | T01 both ways; T02 Rochester→Winona | A continuous forest belt turns the main road through the north meadow by the pond and limestone bluff. Keep caves, farm, trees/pond and all original trainer posts. |
| 2 Prairie | 77 | 103 | T02 both ways | Orchard windbreak connects the existing shelterbelt; the trail bends around its south end through the tool-shed yard. A wider field lane is visible; the existing one-way ledge is still a valid return shortcut. |
| 4 River park | 55 | 67 | T01 both ways; same 4 sightline battles on each projected shortest path | Connected planted beds and a paved garden promenade of stone on both shores, with the sculpture pond, main bridge and rose garden preserved. |

These are directed-grid projections against the exact released native masks;
they are not substitute gameplay or final art receipts. All resident, trainer,
item, door, sign, coord trigger and old sight-cell footprints were protected.
The three native room widths/heights and connections are unchanged. All old
landmark approaches remain reachable in the projection. Native image samples
and the ignored focused route-complexity test are required before distribution.

## Verification contract

* route_pacing_native_geometry_receipt compares all original terrain masks
  and original trainer posts/rays to 2603, except named intentional terrain or
  trainer-specific exceptions recorded in the sibling JSON files. New unique
  trainers do not violate this contract; original ones may not be removed.
* route_complexity_original_crossings_longer_and_required_sight_preserved
  checks both old edge lanes, actual directed walking lengths 91/103/67, then
  closes each original mandatory trainer's complete native sight area and
  requires the crossing to be impossible even with ledge jumps.
* route_pacing_original_bridge_trainer_starts_unavoidable_battle uses a short
  checkpoint on the original Route 7 crossing and the actual native battle.
* route_pacing_aid_is_native verifies consent, health restoration, and staying
  on the same map.
* Inspect actual green/snow day/night through the selective native Guide
  renderer for route-1, route-2, route-4, route-7 and route-11.
* No full game playthrough, no blanket encounter reduction and no alternate
  path that accidentally bypasses the Badge story.
