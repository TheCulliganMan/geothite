# Eight-city transition audit (next held story pass)

Most of the mandatory choreography already works through native scene scripts.
Do not remove unavoidable scenes, battles, or simply add a new interrupt to
every town. The actual native 2801 Guide geometry and existing receipt tests
identify one remaining discontinuity in the river-to-lake journey.

| City / chapter | Existing real staged beat | Assessment |
| --- | --- | --- |
| Winona | Mom sends player to field station; aide/Tamarack act at the recorded gauge, then Route 1 witness and Rochester handoff. | Keep. |
| Rochester (badge 1) | Ivy examines the clinic casualty; unavoidable in-person Tamarack report before Varel, then Varel's victory handoff to Mankato. | Keep. |
| Mankato (badge 2) | Torven confronts Ice freight; both north road lanes blocked until badge, convoy visibly runs after gym; compulsory tail on Route 3. | Keep earlier held motive refinement. |
| Minneapolis (badge 3) | Jo approaches from actual seams, returns to home, gets Ellis shift papers; Dispatch guarded; Avrin reacts to railway load after actual victory. | Keep earlier held missing-person refinement. |
| Saint Paul (badge 4) | Depot runner introduces Mina; Mina walks to timetable for the actual accepted mission; gym/rail handoff already clear. | Keep. |
| Saint Cloud (badge 5) | Sera/Reed scene, actual Wind victory FLY machine gift teaches use. | Gap: last victory page now names ROUTE 6 north to BRAINERD and the east-pier ranger directly, preserving FLY and existing first/retry flows. |
| Brainerd (badge 6) | Ranger/Josie act on crisis entry; on post-badge entry ranger and Sivren appear, then both hidden. | Actual dead-end wording "Talk to me for SURF" pointed at a temporary actor about to vanish. The verified real regular officer is at (49,20), east pier just north of the outfitter door (51,23), with the native HM SURF gift. Main fallback text now names that post. When both cameo actors fit on camera, Sivren turns toward the ranger, reacts, turns to player, and explicitly points the player to the real donor for HM SURF, then ROUTE 7 north to LEECH LAKE. Existing stage placement, field footprint checks, receipt timing and actor dismissal retained. |
| Bemidji (badge 7) | Elle at Leech arrival reports fallen water; Mina's mandatory Itasca and Orlis gym permit sequence. | Gap: Elle now names ROUTE 8 north and Officer MINA at BEMIDJI rather than dumping a town name. Existing mandatory sequence and mine access remain. |
| Duluth (badge 8) | Harbor restoration reopens actual Gym; Norek's victory clears northern League checkpoint. | Keep eight-badge and existing final journey. |

Native map source facts: prior authenticated 2801 Guide world-audit object
`MN_BRAINERD_RANGER` at (49,20); Brainerd outfitter door (51,23), main Route 7
north seam (32,0), Leech Lake Route 8 north seam (32,0), Saint Cloud Route 6
north seam (24,0). Source `northstar_leech_return` validates ranger's real
pier position and native terrain. Therefore the guide is not invented and
does not require a player to inspect coordinates or code.

Targeted seam test keeps both proper Brainerd arrivals and both Leech Lake
direction lanes, real local cast, flag unset until dialogue, native directional
input blocked by text, Continue and no-replay. It now explicitly verifies
Sivren's local reply while both cameo actors remain on camera, the real
Surf giver still at pier, and actual next-route words. No changes to battle,
badge, HM award, placement, routes, event IDs or optional notebooks.
