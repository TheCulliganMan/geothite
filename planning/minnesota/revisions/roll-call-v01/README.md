# Roll Call

> IVY: I heard IVER say, 'Count us again.'

Reed brings an egg to Winona wrapped in the lining of his coat. He wants
pay for himself and Crookit. In Minneapolis, Voss offers one line on a blue
slip. Reed takes it. Mina already has a man on that line.

## Following the two records

- **The reports.** Both routes to the Itasca gauge show six at dawn and
  seven an hour later. The Bemidji officer puts two reports side by side.
  Hold the pages to the light or feel the grooves in the paper. Both lead
  to the same signed report. The Mankato notebook still adds corroboration.
- **The shift.** The crew can use names or 12A and 12B. At the drill, Finn
  calls up from the ladder. The player hears Reed give the all-clear.
  The pressure strip in Grand Rapids supplies the two times the harbor
  engineer and skipper recognize.
- **The stairs.** After the drive, outlet and bypass, Iver cannot see his
  next step. Tap the rail or reach down. Either answer rescues him, even
  without a list. In Minneapolis, Ellis can play back the sound or the torn
  cuff story. Older saves past the rescue keep their original recording.
  Broadcasting still requires a separate decision.
- **Home.** The Ely recorder has space for every partner. In Winona the
  cousin has finished the drawing they couldn't get right when you left.

[The script](story.json) contains the final replacements and eight new text
blocks. [The installer](../../../../crates/crystal-assets/src/northstar_roll_call.rs)
applies the dialogue revision to Battles, then these scenes. Two new flags
record the rescue only after its reply. Neither the investigation nor the
rescue grants a new item, badge or battle result.

## Build locally

Use the verified standard and hosted Battles v01 packs. Keep output names
fresh and ignored. Build the client with the Roll Call save parser in this
checkout. The paired publisher checks both parent identities, rebuilds the
hosted edition two ways and reads the archives back.

```powershell
$env:RUST_MIN_STACK = '67108864'
cargo run --locked -p crystal-assets --bin pack_northstar_roll_call -- `
  content-packs/minnesota-battles-v01.crystalpack `
  content-packs/minnesota-battles-v01.hosted.crystalpack `
  content-packs/minnesota-roll-call-v01.crystalpack `
  content-packs/minnesota-roll-call-v01.hosted.crystalpack
```

## Isolated checks

```powershell
$env:CRYSTAL_ROLL_CALL_PARENT = (Resolve-Path content-packs/minnesota-battles-v01.crystalpack).Path
$env:CRYSTAL_ROLL_CALL_PACK = (Resolve-Path content-packs/minnesota-roll-call-v01.crystalpack).Path
$env:CRYSTAL_KEEPSAKES_PACK = $env:CRYSTAL_ROLL_CALL_PACK
cargo test --locked -p crystal-bevy --lib keepsakes_story::roll_call_ -- --ignored --test-threads=1
cargo test --locked -p crystal-runtime --lib roll_call_preserves_battles -- --ignored
```

The save check uses temporary checkpoints. For the hosted check set both
Roll Call variables to the matching hosted archives. The schema 18 policy
accepts the Battles pair and its inherited sources. Keep parallel editions
in separate slots.
