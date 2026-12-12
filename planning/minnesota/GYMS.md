# Minnesota gym guide

Northstar Gyms has eight badge challenges. All 18 gym trainers can spot you when you cross their line of sight. To challenge a leader, face them and press A. Varel checks that you delivered Ivy’s parcel in Rochester. Each later leader checks the preceding badge. A win lights the badge crest in the room.

Open **Gym Circuit** in the journal for your next step and any unclaimed TM. Read the eight banners from left to right in badge order. Each mint light marks a trainer you beat, including optional opponents. A gold star above a banner means you won that leader’s Champion rematch. After the last badge, the journal points you to unfinished challenges.

| Gym | Leader | Type | Badge | Prize TM |
| --- | --- | --- | --- | --- |
| Rochester | Varel | Normal | Care | Headbutt |
| Mankato | Torven | Ground | Prairie | Mud-Slap |
| Minneapolis | Avrin | Electric | Current | ThunderPunch |
| St. Paul | Brannic | Steel | Capitol | Steel Wing |
| St. Cloud | Saven | Flying | Wind | Swift |
| Brainerd | Sivren | Water | Lake | Rain Dance |
| Bemidji | Orlis | Grass | Pine | Giga Drain |
| Duluth | Norek | Ice | Harbor | Icy Wind |

Each leader uses the move on their prize TM. If your Pack cannot take the TM, the badge is still yours. Make room and talk to that leader again to collect the prize. Return after becoming Champion to challenge all eight leaders to five-partner rematches.

## Puzzle Gyms

In the Puzzle Gyms edition, face a wall mark and press **A** to use it.
Watch the floor as well as the lights. A barrier can move on the other
side of the room. The journal checks the current positions of the switches.
Cross a trainer's gaze and they'll approach you from up to four spaces away.
Leaders still wait for you to speak to them.

| Gym | First visit |
| --- | --- |
| Rochester | Start the lobby Sun clock and beat Tavel. Finish a lap at the Moon on the long way around or take the east stairs past Elvik to the Star. The center rail drops. There's no time limit. |
| Mankato | Beat Caldren. Load the Moon basket on the high bluff before jumping into the pit. Put enough stones in the Star to bring the total to five. A wrong weight leaves the first basket intact. Defeat Jorel to take the east stairs. |
| Minneapolis | Defeat Lenvi and power the west bridge. Cross it and tap the Moon to isolate the line. Beat Jossa, power the east bridge and reconnect at the Moon. The service drop lets you return even if both bridges are down. |
| St. Paul | Get a vote from either trainer. The back lifts connect the wings through the middle hall. Take the die from the archive Moon and the steel blank from the workshop Star to the lobby Sun press. |
| St. Cloud | Beat Wyrel, set the low fan east and ride it. At the far Moon, cross the belts so the high fan blows west. Hallen's catwalk gives you another way across. |
| Brainerd | Each buoy shines across the lake. Beat Lorla in the west and catch her signal at the east Star, or beat Bravel in the east and use the west Moon. The channel drains so you can wade up the middle. Both wins earn a rest at the guide. |
| Bemidji | Use Cut to reach both keepers. Each outside lamp flips the Moon too. The Moon works alone. Get all three glowing together to open the garden path. Beat Moslen and Elvren to face Orlis. |
| Duluth | Slide west to Livra. After winning, skate north to the Moon just left of the east launch and press A. Beat Tordel to raise the last amber stop. Use the east wall, slide south, turn west and head north. |

Once you win a badge, that course stays open. The marks switch to the
independent Master Trials. Challenge progress doesn't count as trial answers.
When upgrading a compatible save, a player inside a changed gym returns
to its foyer. The new floor is rebuilt from earned progress.

### Build the Puzzle Gyms edition

Start with the standard and hosted Masters v01 files from the build below.
Use unused output names in the ignored content directory. The Rust command
checks both parent identities and reads both outputs back.

```sh
cargo run --locked --profile test -p crystal-assets --bin pack_northstar_puzzle_gyms -- content-packs/minnesota-masters-v01.crystalpack content-packs/minnesota-masters-v01.hosted.crystalpack content-packs/minnesota-puzzle-gyms-v01.crystalpack content-packs/minnesota-puzzle-gyms-v01.hosted.crystalpack
uv run --with cbor2 --with pillow python -B planning/minnesota/gyms/audit_courses.py content-packs/minnesota-puzzle-gyms-v01.crystalpack --masters-parent content-packs/minnesota-masters-v01.crystalpack
just desktop content-packs/minnesota-puzzle-gyms-v01.crystalpack
```

The audit checks that each room can be cleared with every trainer battle
starting on sight. A second pass allows manual challenges and checks arrivals
with earlier Masters switch settings. Both assume victories and a Cut user.
The city-by-city notes below describe the earlier Gyms and Masters editions.

## Master Trials

After winning a badge, press **A** facing the Sun, Moon or Star painted on a wall in that Gym. The leader tells you where to start. **Start → Journal → Master Trials** shows the next landmark for each town. Press Up or Down to change towns. If you check a mark out of order, it points you to the right one.

Each mark puts you in the coach’s seat. In St. Cloud, for instance, the other team just passed two Speed boosts to its anchor. How do you take that lead away? Pick a move, ask for a hint or press B to leave. A correct answer lights that mark for good. Light all three to earn a medal and a held item.

| Gym | First mark | Prize | Master team | Watch for |
| --- | --- | --- | --- | --- |
| Rochester | Sun on the lobby trim | Pink Bow | Lv. 60–63 | Greytag can hang on at 1 HP and hit back with Reversal. |
| Mankato | Moon high on the west bluff | Hard Stone | Lv. 61–64 | Thundraze can catch Flying types with Thunderbolt. |
| Minneapolis | Star at the east end of Avrin’s hall | Quick Claw | Lv. 62–65 | Cascavolt has Surf for Ground types. |
| St. Paul | Sun on the left in the lobby | Focus Band | Lv. 63–66 | Latchquill can power up Rollout with Defense Curl. |
| St. Cloud | Star above Saven | Scope Lens | Lv. 64–67 | Dakotaskip can pass Agility to a teammate. |
| Brainerd | Moon in the west trees below Lorla | King’s Rock | Lv. 65–68 | Rain strengthens Surf and helps Thunder land. |
| Bemidji | Sun on the west lobby wall | Lucky Egg | Lv. 66–69 | Sun lets Cyprielle fire SolarBeam immediately. |
| Duluth | Moon on the left wall of the east launch | Leftovers | Lv. 67–70 | Whitewhirl slows you with Icy Wind and can clear boosts with Haze. |

To turn a medal **gold**, beat every trainer in that Gym, including anyone you bypassed. Collect the badge TM, become Champion, then win the leader’s regular rematch and collect the gift. Talk to the leader again. Choose **Yes** for the six-partner Master team, or **No** to hear the regular rematch offer. You can repeat either fight.

Eight gold medals earn **one Master Ball**. If a pocket is full, you keep your progress. Once you’ve made room, check a mark in the Gym that owes you a held item, or any completed Gym for the Master Ball. If both are waiting there, check the mark twice. Ask the leader directly for a missing TM or regular rematch gift.

## Rochester

Walk north from the entrance into Tavel’s sight. Beating him opens both ends of the court. The west stairs take you around to Varel. The shorter east stairs pass Elvik if you want a second fight. [Court and sightlines](gyms/floorplans-20261117/rochester-contract.json)

Watch for Quick Attack when your partner is low on HP. Elvik shows how Protect can buy a turn.

## Mankato

Beat Caldren at the foot of the west stairs, then climb and drop off the marked ledge into the central quarry. Beating Jorel below opens the east stairs to Torven. To retreat from the quarry, take the lower ledge back toward the lobby. [Terraces, drops and stair gates](gyms/overhaul-20261117/mankato_notes.md)

Torven can lower your accuracy with Mud-Slap. If a partner digs underground, switch in a Flying type before it comes back up.

## Minneapolis

Beat Lenvi on the west approach and switch on the feeder there. Cross its bridge into the middle gallery. Beat Jossa, then face north at the console and switch on the east feeder. Both control panels turn green when powered. Leave both on to reach Avrin. If you switch a bridge off while exploring, the one-way service drop on the east side leads back to the entrance. [Feeder positions and bridge states](gyms/overhaul-20261117/minneapolis_notes.md)

Try physical attacks when Light Screen goes up. Bring a way to cure paralysis.

## St. Paul

Choose a lift from the lobby. The left lift leads to Belva in the archives. The right lift leads to Orven in the workshop. One victory opens Brannic’s court. Take the back lift in your wing, or return to the lobby and walk north through the open center hall. The pads work in both directions if you want to visit the other wing. [Lift and court contract](gyms/floorplans-20261117/st-paul-contract.json)

Look for matching lift emblems at the two ends of each trip. Belva teaches Defense Curl and Orven teaches Rollout. Brannic brings the two moves together.

## St. Cloud

Beat Wyrel on the lower west bank. Set the fan east and ride the lower lane across. From the far bank, set it west and take the upper lane back to Saven. There’s also a battle route. Beating Hallen on the far bank opens the central catwalk and qualifies you once Wyrel is beaten. The Wind Badge opens the catwalk too. Use it to walk from Saven’s deck back to the lobby. [Relay and catwalk contract](gyms/continuation-20261117/st-cloud-contract.json)

Saven can use Swift against evasive partners. A Rock type can take a Flying attack, but watch for Steel Wing.

## Brainerd

Beat **either Lorla on the west shore or Bravel on the east shore** to light a buoy. One light qualifies you. Light both before beating Sivren and the guide at the entrance can heal your team. Wade north through the pale shallows to the sandbar. No canoe or Surf is needed. The direct wade to Sivren remains open if you want to ask about the course first.

Rain strengthens Water moves. Lorla’s Aqua Jet shows why speed alone won’t save a weakened partner.

## Bemidji

The entrance guide offers HM Cut if you need it. Teach it from the TM/HM pocket. The south hedge leads to Moslen in the west clearing. The north hedge leads to Elvren. Cut the trees and beat both keepers in either order to reach Orlis. Walking through a cut opening keeps it clear on return. Brindel is optional. His defeat opens a trail between the clearings. [Hedges and connecting trail](gyms/continuation-20261117/bemidji-contract.json)

Orlis uses sunshine to fire SolarBeam without a charging turn. Change the weather or take advantage of the sun with a Fire move.

## Duluth

Take the west ice course to Livra. Her defeat opens the east launch. Aim for the rough patch at the top of the east course to reach Tordel. **Livra and Tordel are the two required wins.** Anver watches a side stop. To reach Norek from Tordel’s course, touch the east wall, slide south to rough ice, turn west, then go north. After winning the Harbor Badge, use the newly opened west return to skate back to the city doors. The harbor crew’s signal is a separate story step. [Ice routes, sightlines and victory exit](revisions/return-visits-v01/check-harbor-gym.py)

The amber studs stop a slide. Norek uses Icy Wind to slow your team before hitting with Floe Ram.

## Building and checking the Gym edition

The two local Battles v01 packs supply the maps, roster, audio and previous save identities. From the repository root, use fresh, ignored output names for the two Gym editions. The builder checks both parent identities and reads each new archive back before reporting its content hash.

```sh
cargo run --locked --profile test -p crystal-assets --bin pack_northstar_spotlight -- content-packs/minnesota-battles-v01.crystalpack content-packs/minnesota-battles-v01.hosted.crystalpack content-packs/minnesota-gyms-v01.crystalpack content-packs/minnesota-gyms-v01.hosted.crystalpack
uv run --with cbor2 --with pillow python -B planning/minnesota/gyms/audit_courses.py content-packs/minnesota-gyms-v01.crystalpack
```

Run the same audit on the hosted output. It reads compiled collision, trainer positions, scripts and map changes directly. It checks both exits from every reachable state and verifies that you can beat any skipped trainers after getting a badge. The route search assumes victories and a Cut user in Bemidji.

Use the new pack with a [client built from this checkout](../../docs/game-content.md#northstar-gyms) for the raised scenery, Gym Circuit records and Battles save upgrades.

### Building the Masters edition

Supply both Gyms v01 archives from the step above. Keep the originals and choose unused, ignored output names.

```sh
cargo run --locked --profile test -p crystal-assets --bin pack_northstar_masters -- content-packs/minnesota-gyms-v01.crystalpack content-packs/minnesota-gyms-v01.hosted.crystalpack content-packs/minnesota-masters-v01.crystalpack content-packs/minnesota-masters-v01.hosted.crystalpack
uv run --with cbor2 --with pillow python -B planning/minnesota/gyms/audit_courses.py content-packs/minnesota-masters-v01.crystalpack
uv run --with cbor2 --with pillow python -B planning/minnesota/gyms/audit_courses.py content-packs/minnesota-masters-v01.hosted.crystalpack
```

The audit checks station approaches, every answer menu, lighting and collision, the leader’s offer and one-time rewards. It also checks the original badge routes. The layout and order are in [trials.json](gyms/trials.json), answers and prizes in [lessons.json](gyms/lessons.json), and parties in [master_teams.json](gyms/master_teams.json). The questions, hints and conversations live in `gym_masters_dialogue` in [story.json](story.json).

### Focused regression checks

Set the paths below from the repository root in PowerShell. For the hosted checks, select the hosted parent and hosted Gym pack together. The save test creates its own checkpoints in the temporary directory.

```powershell
$env:RUST_MIN_STACK = "67108864"
$env:CRYSTAL_GYMS_PARENT = (Resolve-Path content-packs/minnesota-battles-v01.crystalpack).Path
$env:MN_GYM_TACTICS_PACK = (Resolve-Path content-packs/minnesota-gyms-v01.crystalpack).Path
$env:MN_BADGE_TRAILS_PACK = $env:MN_GYM_TACTICS_PACK
$env:CRYSTAL_RENDER_TEST_PACK = $env:MN_GYM_TACTICS_PACK
cargo test --locked -p crystal-assets --lib -- --include-ignored canonical_dialogue_fits_native_pages northstar_gym_art northstar_gym_tactics
cargo test --locked -p crystal-runtime --lib -- --include-ignored gym_spotlight_restores_all_eight
cargo test --locked -p crystal-voxel-view --lib -- --include-ignored northstar_gyms
cargo test --locked -p crystal-bevy --features desktop-app --lib -- --include-ignored --test-threads=2 gym_walk_ gym_circuit_marks gym_hints_follow brainerd_guide:: badge_trails_all_eighteen_trainers badge_trails_leaders_answer cliff_crowns_and_gym_rails cached_priority_matches_every_external_pack_collision_quadrant
```

For the Masters checks, point the variables at the next pair of archives. These tests use disposable saves and the actual scripts in the pack.

```powershell
$env:RUST_MIN_STACK = "67108864"
$env:MN_MASTERS_PARENT = (Resolve-Path content-packs/minnesota-gyms-v01.crystalpack).Path
$env:MN_MASTERS_PACK = (Resolve-Path content-packs/minnesota-masters-v01.crystalpack).Path
$env:MN_GYM_TACTICS_PACK = $env:MN_MASTERS_PACK
$env:MN_BADGE_TRAILS_PACK = $env:MN_MASTERS_PACK
$env:CRYSTAL_ECHOES_PACK = $env:MN_MASTERS_PACK
cargo test --locked -p crystal-assets -p crystal-runtime --lib -- --include-ignored --test-threads=1 northstar_master northstar_gym_art northstar_gym_tactics canonical_dialogue_fits_native_pages
cargo test --locked -p crystal-voxel-view --lib -- --include-ignored northstar_gyms
cargo test --locked -p crystal-bevy --lib --features location-tester -- --include-ignored --test-threads=1 master_trials northstar_journal::masters northstar_journal::medals echoes_journal_moves_both_ways
```
