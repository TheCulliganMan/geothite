# Beacon streets and crossings

These are the final outdoor edits in the [Beacon build](../../../../../docs/game-content.md#northstar-beacon).
Each file follows the map from northwest to southeast, one row per block row.
Each cell covers two by two walking squares. Use `..` to keep the block
already on the map or two lowercase hex digits for a block on that map's
own tileset.

| Map | Landmarks to check |
| --- | --- |
| Grand Rapids | The depot apron opens onto the mill run. Follow the snow tracks to the bell and flour sack. Keep the entire delivery path clear. |
| International Falls | The ski grooves turn east toward the guide. The road past the sign leads south out of town. |
| Brainerd | The crossroads connect the ranger station, the docks and the southern return path. |
| St. Cloud | The station forecourt and Gym approach face opposite ends of the river crossing. |
| Rochester | The brick path bends around the flowerbeds between the clinic and Gym. |
| Mankato | The quarry wall sits behind the Gym. The pond path leads toward the notebook. |
| Lake Itasca | The west trail bends toward the exit sign. A shoreline path links the gauge and bridge. |
| Mille Lacs | The wind sign marks the turn toward the judge and pier. The grass crossings stay in place. |

The builder protects map edges and blocks changed by scripts. New ground
can replace solid pines. Existing walking squares must stay walkable.
The two winter maps use private art for block `06` (planks) and `07`
(tracks). Both blocks keep their original collision.

With the archive variables in the build guide set, run the
`beacon_streets_keep_gates_approaches_and_return_paths` test to compare
the compiled maps with Beacon v2. It checks walks and Surf crossings both
with and without the authored actors in place.
