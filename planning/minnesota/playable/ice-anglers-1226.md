# Seasonal ice anglers — Basin runtime

Eight ordinary, optional trainers on five lakes. Each is stationed at a plain
native WATER quadrant, faces east, and owns the adjacent WATER quadrant to the
east as its fishing hole. The frozen-water engine is responsible for hiding
the MN_ICE_FISHER_ actors and their holes when the basin thaws. The actors do
not replace ordinary fishing NPCs or use a flag to simulate weather. Winning a
battle changes the trainer's repeat dialogue, not their seasonal availability.
No automatic sight encounter is required: interact to challenge an angler.

| Map | Trainer | Actor / hole | Party |
|---|---|---|---|
| Mille Lacs | Ice Angler Gus | (29,15) / (30,15) | Pikeman 33, Keypout 32 |
| Mille Lacs | Ice Angler Beck | (35,23) / (36,23) | Crappeller 34, Rimefoil 36, Trollure 35 |
| Leech Lake | Ice Angler Holt | (34,23) / (35,23) | Pikeling 33, Jiglet 35, Scutlet 34 |
| Leech Lake | Ice Angler Inez | (50,40) / (51,40) | Reedraft 35, Clinklaw 36, Mudnip 37 |
| Lake Itasca | Ice Angler Nora | (25,16) / (26,16) | Tapduck 33, Leechimp 34, Reedraft 35 |
| Boundary Waters | Ice Angler Soren | (13,18) / (14,18) | Pikeman 46, Yodeloon 45 |
| Boundary Waters | Ice Angler Ruth | (17,10) / (18,10) | Clinklaw 45, Riceling 46, Mudnip 47 |
| Detroit Lakes | Ice Angler Owen | (11,26) / (12,26) | Jiglet 33, Trollure 35, Crappeller 36 |

Species and levels follow the actual lake Surf/Fishing groups, including the
higher-level northern Boundary Waters. All profiles have distinct greeting,
win/loss and defeated dialogue. Trainer classes MN_VAR_ICE_ANGLER and
MN_VAR_ICE_ANGLER_F receive wardrobe art in the later native wardrobe pass.

Source verification against candidate native Guide collision and objects:
all 16 actor/hole cells are WATER, disjoint from existing NPCs, doors, signs
and triggers. With both positions and all other authored objects excluded
from frozen walking, a flood from the native map-edge FLOOR ties each site
to its lake shoreline and reaches at least two adjacent choices for each
actor and hole. Reached cells: Mille Lacs 1,005; Leech Lake 1,205; Itasca 910;
Boundary Waters 1,122; Detroit Lakes 839. No forced battles or extra warp is
added. The runtime installer repeats the occupancy/collision/reachability
validation, then appends actor slots and victory flags; the class-local
trainer numbers 1–4 are allocated separately for each of the two new classes.

Call GameDataSet::materialize_ice_anglers() after the existing runtime
authoring flag allocations and before materialize_trainer_variety(). The
source intentionally does not alter the shared runtime catalog call order,
seasonal renderer, fishing engine or weather code. Frozen versus thawed
behavior and native player-scale art are integration checks, not claimed
by this source-only pass.
