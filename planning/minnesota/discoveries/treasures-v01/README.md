# Northstar Treasures

Start at the Field Station sign in Winona. Read past the directions for a local
tip. Face the spot and press A to search. After you take the item, read
the sign again. Some signs have several tips, and each visit shows the
first one you still need. A full bag leaves the clue in place.

Keep an eye out for odd details along the banks. A lone bloom, a scuff in
fresh snow, or a break in a line of rocks can be worth a closer look.
If a sapling or a boulder stops you, come back with a partner who knows
the field move. All seven new paths are optional.

<details>
<summary>Where to try the seven new puzzles</summary>

| Area | What to try |
| --- | --- |
| Route 3 | Cut into the little clearing west of the trail. |
| Route 5 | Start west of the pier. Cut through, then follow the bend before jumping down. |
| Route 10 cave | Use Rock Smash to get into the west pocket. Search the stone there. |
| Route 11 | Cut past the bluff, then break the rock in the narrow passage. |
| Route 13 cave | Push the north boulder to its stop and turn west. |
| Route 17 cave | Push west until the south passage opens. |
| Route 19 | Push the first boulder west to make room to push the second north. Look for two ledges on the way out. |

</details>

## Building the local edition

Use the [standard and hosted Gyms v01 archives](../../GYMS.md#building-and-checking-the-gym-edition)
as parents. Run from the repository root with two fresh, ignored output
paths. The hosted archive retains its own settings. Publishing is separate.

```powershell
cargo build --locked --profile test -p crystal-assets --features test-fixtures --bin pack_northstar_treasures
$build = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
& "$build\debug\pack_northstar_treasures.exe" content-packs/minnesota-gyms-v01.crystalpack content-packs/minnesota-gyms-v01.hosted.crystalpack content-packs/minnesota-treasures-v01.crystalpack content-packs/minnesota-treasures-v01.hosted.crystalpack
```

Select the standard Treasures archive as the desktop client's
`--pack`. Use a client built with Treasures save compatibility to import a
Gyms checkpoint. Collected items keep their flags when a ball moves.

## Checking changes

`locations.json` places ordinary balls. `puzzles.json` specifies the
remaining moves, the old and new terrain blocks, and one solution per
detour. Positions are in walking tiles except the first two numbers of
each terrain edit, which are in 2×2 blocks. `boards.json` assigns the
notes in `hints.json` and `ball-hints.json` to existing signs in reading
order. Each dialogue page holds up to two lines of 18 characters.

```powershell
foreach ($suffix in @('', '.hosted')) {
    uv run --with cbor2 --with pillow python -B planning/minnesota/discoveries/treasures-v01/check-pickups.py "content-packs/minnesota-treasures-v01$suffix.crystalpack" --parent "content-packs/minnesota-gyms-v01$suffix.crystalpack"
}
cargo test --locked -p crystal-assets -p crystal-runtime --lib --features crystal-assets/test-fixtures -- treasure
```

The audit reads the compiled archives directly. It checks the 123 visible
balls and 59 hidden items against their original rewards and flags, tests
access with actors in place, follows each puzzle and its return path, and
checks every combination of collected items on each sign. The save test
uses a synthetic room and never opens a player's save.
