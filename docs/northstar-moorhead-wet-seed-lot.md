# Moorhead: The Wet Seed Lot

One optional local investigation in the actual expanded grain yard. It turns the existing decorative south district into an activity without adding a map, moving an actor, or altering the main eight-badge story.

| Beat | Actual interaction | Gameplay consequence |
|---|---|---|
| A farmer's seed at risk | Scale clerk (29,33) offers help. Decline returns to his old line. | Start only after consent. |
| Witness | Dock worker (12,29) reports the east cart's torn tarp but equal weight. | One real evidence receipt; clear next location. |
| Physical exhibit | Grain Sorter (5,3) inside the existing exchange, entry (19,31), existing sign retained. West flows; east clumps. | Evidence only after the witness; clerk directs return. |
| Deduction | Clerk offers WEST/EAST. Wrong choice explains why, cancellation is harmless. | Correctly hold East; visible clerk reaction, loading resumes. |
| Field test | Scientist Nell (8,9) offers a friendly consented native battle, local Riceling32 (Moorhead actual Surf day at32), Crowscare31 (Route16 actual native night grass at29). | Winning earns one TM SUNNY DAY; full pack retries gift, not fight. Refusal never blocks the town. |
| Return | Existing dock and scientist conversations now acknowledge the saved crop. | Preserve all six local flags, reward once, native save Continue. Existing shop and exhibit remain intact. |

Source evidence: authentic 2801 native Guide objects/warps/visible exhibit labels and exact generated 624f Dex sources. The native runtime checks the two positive catch tables before registering the scientist, uses actual registered Scientist class/art and legal level-up moves, and appends new event IDs after the prior campaign and Fair flags. No new scene gate, map dimensions, route triggers, badge flags, prior quest reward or shop stock change.

Targeted regression `moorhead_grain_lot_actual_dock_sorter_choice_and_consensual_native_battle` follows one real local actor/door lineage, no synthetic quest flags; a legal synthetic high-level party isolates victory/reward (not balance). Tests refusal, incomplete hints, wrong/cancel, actual victory, reward and Continue. Native execution pending.
