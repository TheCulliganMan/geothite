# Verdigrim at the Boundary Intake

Verdigrim is a Steel/Poison guardian. His howl guides miners home. His
copper coat naturally holds poison. He keeps both traits after the rescue.
His defining choice is to hold back his own poison while the player works
the controls.

## Story audit

The [published guide](https://geothite.ryanculligan.com/guide/v1/index.json)
at source `984cb6f16872f6893f1f9bb51d2d7789818882d7`, pack
`dd083bf8db3812f941e6205b7c1d7f0770875f405f1a317a0901e709fb326a04`,
showed the pipe breaking just after the paw movement. Finn credited the
wolf for blocking the drain, but the Pokédex described a continuous leak.
The combination made him look responsible for a spill he was trying to stop.

These are static script steps from the published rooms. The final column
describes the revised [story source](../../../story.json). No controller
session or walking route was used.

| Room and actor | Script and step | What the player learns |
| --- | --- | --- |
| [MnBoundaryWaters](https://geothite.ryanculligan.com/guide/v1/rooms/MnBoundaryWaters.json) · dockhand | `MN_BOUNDARY_DOCKHAND` @2 | The family recognizes a howl through a canoe hull. It once led a miner out after he lost his lamp. |
| [MnBoundaryWatersSurveyShelter](https://geothite.ryanculligan.com/guide/v1/rooms/MnBoundaryWatersSurveyShelter.json) · Hale | `MN_SURVEY_CHIEFOnAir` @6 | A lined wash pond takes six weeks. Hale knows the risk and orders the crew to use the lake intake. |
| [MnBoundaryIntake](https://geothite.ryanculligan.com/guide/v1/rooms/MnBoundaryIntake.json) · Finn and foreman | `MnVerdigrimExposure` @1, @6 | Lode hauled the wolf out of a dry cave. The foreman hears Finn's warning and orders the drop anyway. |
| Intake · Verdigrim, Ivy, Kettlurk and Finn | `MnVerdigrimExposure` @24, @35, @40 | The drill splits the pipe before the wolf appears. The wash strips his coat. He plugs the drain with his tail to protect spawning beds. |
| Intake · Reed and player | `MnArcIntakeStop` @15, `MnVerdigrimOutlet`, `MnVerdigrimBypass` @23 | Beat Reed, stop the drive, close the sump outlet, then open the clean bypass. |
| Intake · Verdigrim, Kettlurk and crew | `MnVerdigrimBypass` @30, @47, @75 | Verdigrim heads for dry rock. Kettlurk swims free. Finn remembers copper lighting the mine and nickel steel bringing the crew home. He commits to cleanup and annual sampling. |
| Boundary Waters · dockhand | `MN_BOUNDARY_DOCKHANDJourneyAftermath` @0 | The family takes samples from the inlet and bay each spring. This conversation works whether Verdigrim remains wild or travels with the player. |
| Intake · Verdigrim | `MN_VERDIGRIM_INTAKE` @4, @16 and `MnVerdigrimCaught` @2 | On dry rock he answers the player's taps and bows. A battle is optional. The same two taps come from inside the Ball after capture. |

## Implementation

Use `character_dialogue` for the dockhand and intake, `ice_broadcast` for
Hale and `scene_dialogue` for the crew count. The [scene contract](../../verdigrim-story.json)
maps those pages to existing events. The [scene builder](../../../../../crates/crystal-assets/src/verdigrim_scene.rs)
and [runtime update for earlier packs](../../../../../crates/crystal-assets/src/cinematic_late.rs)
put the broken joint before the wolf's entrance.

Keep the green water local to the intake. The containment flag refers to the
spill. Preserve the controls, water and actor positions through Continue.
The optional level 60 encounter in the northeast cut stays available until
capture, including after a retreat and return. Kettlurk has its own later
encounter at Devil's Kettle.

Verdigrim uses species MN_319, family MN_F145, [battle art](manifest.json),
[walking art](../../overworld/20261027-v1/sources/mn_f145/verdigrim.manifest-v3-eye-registration.json),
field sprite `SPRITE_VERDIGRIM` and cry `CRY_MN_319`.
