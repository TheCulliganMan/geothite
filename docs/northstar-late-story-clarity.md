# Late-story clarity pass (next candidate, not a release)

The existing controller scenes remain required. This pass does not add another
forced interruption, alter battle teams, change routes or make a witness optional.
The story needs to tell the player what they are trying to achieve, rather than
expecting them to search the Guide or a notebook.

| Scene the player actually sees | Stakes and next destination | Native receipt |
| --- | --- | --- |
| Brainerd/Leech ranger witness, then MINA's Bemidji arrival | The dawn reading and Elle's pump report do not match the official timeline. Follow Route 14 to the Itasca keeper, take the reading back to Mina. | Existing `MnN2NorthRequest`, witness and report gates. |
| Return through Bemidji | The registered noon survey cannot explain a dawn fall and an already-running pump. Mina compares testimony; Orlis grants the route to the mine after the actual Pine badge victory. | `MnN2NorthSigned`, `MnSurveyWitnesses` and the existing badge 7 handoff. |
| Grand Marais false-alarm aftermath | Radios are returning, but the Boundary Waters station is silent. Take the NORTH exit on the existing Cedar Approach (town seam x18/19,y0), then confront Hale in Cedar Tackle at the east side of the camp lake. | `MnN2LateGaleHandoffScene`; original alert/clear/restore flags and combat gates. |
| Optional International Falls ranger welcome | Explicitly distinguish registration with seven badges from traversal with eight and Duluth harbor signal. Northeast weather station handles registration; no mandatory campaign detour implied. | Original `MnN2OptionalFallsEntry`, weather yes/no and native border guard. |
| Duluth Aldercrest optional mansion | Heirs intend to close the house; the player seeks proof to keep the refuge open. Existing unavoidable hall briefing leads to the NW organ; gallery tells where key actually is; attic tells player to face the toy boat's lock. The will visibly resolves the threat. | Original hall/gallery/attic entries, mitten/key/reunion/Spell Tag flags and two actor appearances. |
| Ely after badge eight | Already strong: Eino meets north-trail arrivals, gives the SOUTH road into town, Center/Mart/League directions, four members then Casey. Leave it intact. | Existing `MnN2LateEinoArrival` with actual registration checks. |

## Focused verification

* `canonical_dialogue_fits_native_pages`: all Duluth landmark text now uses the
  same checked 18-column, one/two-line compiler in the regression.
* `falls_optional_circuit_dialogue_has_distinct_registration_and_crossing_requirements`:
  compile the exact runtime source arrays, not substitute dialogue.
* Existing native manor controller test now asserts the actual hall briefing
  includes the closure threat and urgent objective; unchanged apparition,
  stairs, native ghost ecology, flags, Save/Continue and reward checks remain.
* Existing native Grand Marais cold-reading test now requires the north-road
  handoff and confirms the player cannot bypass text by directional input.
* Existing Bemidji signed-report controller test still requires the public
  witness and route permit ceremony, while proving the optional notebook is
  not required. Existing eight-badge and League checkpoints remain authoritative.
