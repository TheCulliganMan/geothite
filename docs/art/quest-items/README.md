# Minnesota quest items

The Route 1 dock has a blue kite at (17, 35). The small ball farther down the dock is a separate supply pickup.

| The kid in Winona | The Route 1 dock |
| --- | --- |
| ![The kid says they lost a blue kite.](winona.png) | ![A blue kite lies on the lower row of boards.](dock.png) |
| **Picking it up** | **Opening Pack → Key Items** |
| ![The pickup message names the Blue Kite.](pickup.png) | ![The Blue Kite in Key Items with return directions.](key-items.png) |

The dock, pickup and pack frames come from one session on `MnR01C00R00`. The dock scene starts with the kid's request and the net mender's directions already recorded. The player interacts with `MnSouthKiteBundle`, closes the message, then opens the pack. The kite enters the bag through the pickup script.

## Other field objects

| Location | What to look for |
| --- | --- |
| Route 9, `MnR09Cave1F` | ![The empty survey case near the drill site.](survey-case.png) |
| Boundary Waters, `MnBoundaryWaters` | ![Orange floats mark the survey net on the dock.](survey-net.png) |
| Layered Fen, `MnLayeredFen` | ![The green flag and east cord stand beside the pool.](east-cord.png) |

The [native 2D camera](../../../crates/crystal-bevy/src/bevy_shell/tests/world_quests_south.rs) rendered these PNGs from isolated map checkpoints using the external Minnesota pack. The rescue scenes start after each briefing. The camera uses no player saves.
