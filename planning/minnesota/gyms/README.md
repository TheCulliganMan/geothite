# Minnesota gym interior implementation

## Northstar Halls

Halls carries the eight gyms into the Curtain and Lifeline story. The city
entrances and badge order stay put. Each city sign names the venue, leader
and ace level. Inside, the Sun and Moon light for the first and second
trainer. The Star lights when the leader awards the badge. All three marks
have inscriptions, even before they light.

| City | Course |
| --- | --- |
| Rochester | Beat Tavel at the gate, then race Elvik on the east stairs. Varel opens the center return. |
| Mankato | Climb the quarry stairs, drop into the pit and earn the east ascent. The ledges lead back to the lobby. |
| Minneapolis | Power the west feeder to cross the mill. Leave both feeds live for the bridge to Avrin. |
| St. Paul | Win one battle. Earn the other wing’s vote by winning there or passing its wall test. |
| St. Cloud | Beat Wyrel, ride the low fan east and defeat Hallen to lower the catwalk. |
| Brainerd | Win on one bank and return the float, or win on both banks for a heal. |
| Bemidji | Beat both keepers and tend the plant at the Sun or beat Brindel. Only Brindel opens the shortcut. |
| Duluth | Use the rough ice to change direction. Wins over Livra, Tordel and Anver raise a stop on the upper rink. Norek opens the west chute. |

[halls.json](halls.json) uses hexadecimal block IDs. Each block is two
walking steps square. Actor coordinates and the drawings in
[hall-inlays.json](hall-inlays.json) use individual steps from the top left.
The builder checks each floor drawing against collision and moving gates.
[teams.json](teams.json) sets the 18 trainer parties. The final
[course scripts](../../../crates/crystal-assets/src/northstar_polish/world/halls.rs)
add held items and the alternate qualifications. Leaders and gates share
the same check. Only trainer victories light their marks. An existing
badge still grants access to the TM and rematches on an imported save.
Edit the `gym_halls_dialogue` section in [story.json](../story.json) for
the base guides, trainers, leaders, wall marks, controls and city signs.
The new wall tests and their directions use `polish_world_dialogue`.

### Build and inspect the halls

From the repository root, use the matching pair of local Lifeline archives
and two unused, ignored output paths. The same builder accepts the matched
Curtain pair for a branch without the Lifeline story.

```sh
cargo run --locked --profile test -p crystal-assets --bin pack_northstar_dialogue_revision -- --halls content-packs/minnesota-lifeline-v01.crystalpack content-packs/minnesota-lifeline-v01.hosted.crystalpack content-packs/minnesota-halls-v01.crystalpack content-packs/minnesota-halls-v01.hosted.crystalpack
uv run --with cbor2 --with pillow python -B planning/minnesota/gyms/audit_courses.py content-packs/minnesota-halls-v01.crystalpack --sheet target/halls.png
uv run --with cbor2 --with pillow python -B planning/minnesota/gyms/audit_courses.py content-packs/minnesota-halls-v01.hosted.crystalpack
```

The audit reads the compiled maps and event programs directly. It checks
the native text, wall lights, movement, trainer approaches, qualification,
reward branches and both exits. The sheet shows the rooms at entry with the
trainers at their posts. Eligible older saves enter a rebuilt gym at its
lobby with victories and switches preserved. A save outside a gym keeps its
location. The source slot stays intact.
