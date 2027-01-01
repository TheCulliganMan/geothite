# Ryan's House on the Baptism River

## Ryan's post-League challenge

Take Route 11 to the east bank of the Baptism River. Ryan's door stays
open before the League. He invites you back and can tell you where to
find a Super Rod. Once you enter the Hall of Fame, speak to him again.
Choose **Yes** for a full singles match, or **No** to go fishing instead.
The challenge uses your party and bag, pays normal trainer winnings and
uses the usual blackout rules. You can challenge Adena in the same room.
Fight them in either order. After a win or a loss, talk to that trainer
again and choose **Yes** when they ask “Another round?” You can decline
and come back later. Each trainer remembers their own matches and wins.

Ryan brings six level 100 partners with maximum stat experience, DVs
and PP Ups. His sets are exclusive to this battle. He has two Full Restores.

| Partner | Type | Held item | Moves |
| --- | --- | --- | --- |
| Bankmaw | Water / Ground | MiracleBerry | Tip-Up Strike, Sacred Fire, Earthquake, ExtremeSpeed |
| Mosquitan | Bug / Poison | MiracleBerry | Bog Siphon, Poison Jab, Earthquake, ExtremeSpeed |
| Taconarch | Steel / Dragon | MiracleBerry | Bog Siphon, Sacred Fire, Iron Head, ThunderPunch |
| Shawlter | Ghost / Fairy | MiracleBerry | Spore, Leech Seed, Loon Echo, Moonblast |
| Torrout | Water / Fighting | MiracleBerry | Spore, Drain Punch, Waterfall, Swords Dance |
| Inverveil | Dark / Flying | MiracleBerry | Ice Beam, Tip-Up Strike, Aeroblast, Destiny Bond |

Bankmaw leads with Earthquake and two priority attacks in its moveset.
Grass hits it for quadruple damage. Both Mosquitan and Taconarch take a
quarter of normal Grass damage and can recover HP with Bog Siphon.
Inverveil can also take Grass attacks, dodge Ground attacks and threaten
a trade with Destiny Bond.

Shawlter can force a switch with Leech Seed or put the opponent to sleep.
Torrout can use that opening for Swords Dance, then recover with Drain
Punch. Every partner carries a MiracleBerry to cure its first major status
condition, including sleep.

Ryan predicts replies from revealed moves and public learnsets. A healthy
partner is more likely to stay in against a new opponent or one that has
boosted its stats. That puts pressure on a player trying to get a free
Swords Dance. Ryan also values burns more against physically strong
opponents, especially while they still have plenty of HP. He can still
switch to avoid a knockout.

Ryan tends to save his two Full Restores while his active partner is
healthy. He is more willing to use one if sleep would cost him a turn.
On his last partner, he spends a Full Restore whenever healing scores
higher than his chosen move.

Matches already in progress against the Paddarray or Inverveil lineup
keep the entire original party. Every new challenge starts with all six
partners above.

## Adena's post-League challenge

Speak to Adena at the cabin after entering the Hall of Fame. She taps
twice on the table. One of her partners taps back. **The Third Tap** opens
with the same exchange and plays on every rematch.

| Partner | Type | Held item | Moves |
| --- | --- | --- | --- |
| Gloamowl | Ghost / Flying | Mint Berry | Energy Ball, Gale Arc, Thunderbolt, Cold Snap |
| Waywolf | Ground / Fairy | Mint Berry | Bonemerang, Reed Lash, Rail Spike, Rimebrand |
| Reverloon | Water / Ghost | Mint Berry | Dusk Chorus, Shadow Ball, Sugar Surge, Psychic |
| Hareskift | Ice / Fairy | Mint Berry | Bank Shot, Ice Shard, Play Rough, Snow Fence |
| Crappeller | Steel / Water | Leftovers | Sky Ferry, Pike Drill, Belly Drum, Aqua Jet |
| Pyropine | Grass / Fire | Mint Berry | Spikes, Sleep Powder, Flamethrower, Giga Drain |

Adena brings six level 100 partners with maximum stat experience, DVs and
PP Ups. She has two Full Restores. Her team shares no species, moves or
held items with Ryan's. Battles saved with Polarisma in the lead keep
their original lineup.

Gloamowl is immune to Ground and Normal attacks. It can threaten a Water
or Ground lead with Energy Ball, then use Cold Snap to finish a weakened
target or catch a Flying partner switching in. Waywolf has Reed Lash for
a second Grass attack. Pyropine sets Spikes and both Ghost partners can
block Rapid Spin.

Five partners carry Mint Berries. Once Adena sees a sleep move, she values
protection more and is less willing to expose a teammate by switching.
She saves her cures when a slower partner risks going straight back to
sleep. Reverloon can protect the team with Dusk Chorus and recover HP
with Sugar Surge.

Hareskift can cut incoming physical damage with Snow Fence. Crappeller
can spend half its HP on Belly Drum and start recovering with Leftovers.
Its two priority attacks cover different targets. Sky Ferry hits Bug and
Fighting types hard, while Aqua Jet handles Fire, Rock and Ground types.

The runtime adds both matches to the existing cabin and records victories
separately in trainer win memory. The room, door, seat positions and pack
identity stay the same. Dialogue lives in `story.json`. Teams and scripts
live in `crates/crystal-assets/src/ryans_house/`.

## How the team was selected

The genetic search considered 94 active, fully evolved regional species
outside the legendary and mythical families. It varied partners, order,
moves and held items. A fast approximation scored wins, remaining health
and performance in the weakest quarter of matchups. Later generations
faced rotating opponents, including earlier winners. They also lost
access to individual partners, moves or berries in simulated battles.
This made a team that depended on one opener or six copies of Spore
less attractive. None of those handicaps apply in the game.

The finalists played level 100 singles with the game's turn resolver and
Ryan's competitive planner. In the original team comparison, the Bankmaw
team won 89 of 96 battles and the Inverveil team won 75 against the same
72 opposing teams and seeds.

The subsequent AI comparison kept the Bankmaw team fixed. Against 96
fresh opponents, the tuned AI won 84 battles and the previous AI won 77.
On turns when the opponent chose Belly Drum or Swords Dance, Ryan
switched or healed 45 times, down from 69. He used Full Restores on
consecutive turns three times, down from 16.

In a 20-match subset with the tuned AI, six MiracleBerries won 18 battles.
Giving Leftovers to Bankmaw, Mosquitan or Taconarch individually yielded
14, 17 and 17 wins respectively. Giving all three Leftovers won 12.
Six Itasca Pies won 16. These scripted opponents used held items and
custom moves, including frequent sleep attacks. They had no bag. Players
can use their bags and choose different counters.

### Adena's team comparison

The Gloamowl lineup won 83 of 96 level 100 singles against scripted teams
and 38 of 48 against a fresh group. The Polarisma lineup won 79 and 41
against the same opponents with the same seeds. Both won about 84%
overall. The new team also won seven of twelve games with one partner
left out, up from six. Each partner sat out twice in that exercise.

Against Ryan, the Gloamowl lineup won 81 of 200 battles with each seed
played from both sides. Both trainers used their usual AI and had two
Full Restores. A player's bag and battle choices can change these odds.

## Original map publication

The original cabin publication is `content-packs/minnesota-northstar-ryans-house.crystalpack`:
510 maps,251 species,251 moves,377 audio programs. SHA-256:
`c0c15e1193c816bcf6e5272af5c3dc716deed588d5b0d2070c01a59e723e2dc5`.
Its exact input is the509-map drainage/ICE candidate documented in
[duluth-links.md](duluth-links.md). The story, both Duluth links and expanded
Northwoods are retained. Generated packs and all render outputs remain ignored.

The integrated 515-map story successor retains this entire house/river module.
Its native cabin case was replayed successfully on that exact pack; see
[the current combined build and matching waterfall save](minneapolis.md).

## Place and physical contract

The small native wooden cabin is on the east bank beside the existing three-block
Baptism cascade in `MnR11C00R00`. Its full facade uses original Johto blocks
2c/2d above2e/2f, at metatile origin `(11,9)`. A short lawn porch joins the
existing waterfall viewing shelf and winding walking branch. It is an optional
home with no badge, field-move, Safari fee or story requirement.

The actual DOOR is `(23,21)`; its safe FLOOR return is `(23,22)`. Exterior warp1
enters `MnRyansHouse` at passive FLOOR record3 `(5,6)`. Exterior record2 is the
nontriggering return destination. The5×4 traditional-house interior has a wood
floor, complete table/seating, cupboards, shelves and a wall picture. Ryan stands
at `(6,3)`, talks through native pages and welcomes the player to the river.
Both actual carpet exits `(5,7)` and `(6,7)` return to the same safe porch.
The readable sign is at `(26,22)`, approached from `(26,23)`.

Only seven original metatiles change: four facade pieces, two porch lawn blocks
and the sign. Every river/cascade tile, water edge, existing actor, regional
connection, story command and original room stays exact. The original map
has no badge, item or healing service. Native map identity is
North Shore group41/map10; lighthouse4 and all eight exterior IDs remain stable.
HOME, Fly and blackout destinations are preserved; no house recovery is added.

The canonical dossier/layout, `playable/ryans-house.json`, `interiors.json` and
world route reference agree. The previous native terrain/dossier are the frozen
`revisions/northwoods-expansion/after/MN_R11.*.json` files. New publication must
compose the cabin after the expansion and Duluth connections, rather than
claiming the older northern expansion alone includes it.

## Evidence

- The full-route source check passes walking endpoints, door/porch reachability,
  water boundaries and ledges. The plan now contains158 planned maps.
- The external-pack preservation case passes: exactly the seven declared bank
  blocks and additional sign/warp records, plus the one new room and native
  registration, change. Every other original data field, all art and all audio
  remain exact. Split map payloads reconstruct both actual modules. Duplicate
  publication and an active-carpet arrival substitution are rejected.
- The production-controller case passes: real door entry, Ryan's dialogue with movement ownership, sign reading, both carpet exits, indoor/outdoor Continue and unchanged semantic event/engine flags, badges, party, bag and money. Map transitions may materialize false temporary flag entries; logical flag values are checked across both key sets.
- Actual stdio MCP passes the door, Ryan dialogue, both real carpet exits and START on the written510-map pack; stderr remains byte-empty.
- Whole current North Shore, cabin detail, complete room and160×144 approach
  views were rendered and inspected. Actual headless noon/down-facing2D images
  were inspected too. Source/native porch comparison is0/1,024,000 pixels;
  the complete interior is0/327,680. The latter uses the renderer's indoor
  palette and full-room4× framing; initial day-palette/3× assumptions were
  corrected in the reference tool, with every earlier image retained.
- All377 PCM hashes, frame counts and loop ranges pass on the written pack.
  Scoped Rust formatting passes. Workspace formatting and Clippy retain the
  unrelated blockers documented in `duluth-links.md`; no broad green claim.

All original images, conversions, crops and rejected comparisons remain under
`renders/ryans-house/`. These are local visual checks; user visual approval is
still open. Earlier story milestones in the review save are explicit setup,
not an earned new-game journey.

## Executed build and publication

```sh
CARGO_TARGET_DIR=target/northstar-story cargo build --profile wasm-dev --locked \
  --config 'profile.wasm-dev.package.crystal-assets.opt-level=0' \
  -p crystal-assets --bin pack_ryans_house
target/northstar-story/wasm-dev/pack_ryans_house \
  content-packs/minnesota-northstar-drainage-ice.crystalpack \
  planning/minnesota/revisions/northwoods-expansion/after/MN_R11.layout.json \
  planning/minnesota/routes/MN_R11.layout.json \
  planning/minnesota/revisions/northwoods-expansion/after/MN_R11.json \
  planning/minnesota/routes/MN_R11.json \
  planning/minnesota/playable/ryans-house.json \
  content-packs/minnesota-northstar-ryans-house.crystalpack
.local/minnesota-review-env/bin/python planning/minnesota/tools/review_ryans_house.py \
  --pack content-packs/minnesota-northstar-ryans-house.crystalpack --verify-published
target/northstar-story/wasm-dev/verify_crystalpack \
  content-packs/minnesota-northstar-ryans-house.crystalpack --audio --desktop
```

The asset case is `cargo test --locked -p crystal-assets --test ryans_house -- --ignored`.
Controller build/run uses the same pinned toolchain/profile and two package
optimization settings as `duluth-links.md`, filter `ryans_house_controller_`,
`RUST_MIN_STACK=33554432`, `CRYSTAL_DULUTH_STORY_TEST_PACK` set to the absolute
510-map pack, and `CRYSTAL_DULUTH_STORY_SAVE_DIR` set to
`$PWD/.local/ryans-house-review-saves`. The shared fixture helper supplies an
initial legal partner and position, with all eight badges false. Every action
thereafter uses production input and Continue.

A retained production save starts on the waterfall approach:

```sh
target/northstar-story/wasm-dev/geothite play \
  content-packs/minnesota-northstar-ryans-house.crystalpack \
  --load .local/ryans-house-review-saves/ms10-ryans-house-porch-15703-1793067017364132000.crystalsave
```

Walk up to enter. `mcp` in place of `play` starts the checked production stdio
client. The same directory retains the actually visited interior save. Every
render remains available, including the first mismatched reference generations.
