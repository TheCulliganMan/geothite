# Native Brook identity and side-stride review (candidate QA, not a rendering receipt)

Frozen baseline: `dd67d3ea65c9e1a7fccac650735b80199304a741`. This procedure adds no game content or player-save changes. Verify the candidate source, renderer executable and explicitly selected hosted pack hashes before running. Do not use a campaign save, change an actor's movement data, force an actor's sprite, or play through the game.

## Identity and bank checks

Run the targeted ignored runtime test with `CRYSTAL_WINONA_TEST_PACK` set to the verified hosted candidate:

```powershell
$env:CRYSTAL_WINONA_TEST_PACK = '<verified hosted candidate.crystalpack>'
cargo test -p crystal-runtime runtime_catalog::northstar_pack_boot_smoke::actual_brook_trainer_identities_keep_their_distinct_native_field_banks -- --ignored --exact
```

Use the production materialized runtime, not raw pack coordinates or artist JSON guesses:

| Identity | Map / final local post | Sprite | Class / portrait | Normal movement |
| --- | --- | --- | --- | --- |
| `MN_R01_T01` BROOK | `MnR01C00R00` (40,25) | `SPRITE_MN_VAR_YOUNGSTER_CEDAR` | `YOUNGSTER`, `mn_var_youngster_cedar` | standing up, range 5 |
| `MN_RIVER_FUN_LOWER_BROOK` BROOK | `MnMississippiLowerWoodsC00R02` (33,23) | `SPRITE_COOLTRAINER_F` | `COOLTRAINERF`, `mn_portrait_cooltrainer_f` | standing left, range 2 |
| `MN_R06_T05` ELI | `MnR06C00R00` (27,23) | `SPRITE_MN_VAR_FORAGER` | forager | normal left/right walking (not a moved Brook) |

These identities were observed in the actual deployed dd083 Guide `world/manifest.json` actor sources and `trainers.json` (pack SHA `dd083bf8db3812f941e6205b7c1d7f0770875f405f1a317a0901e709fb326a04`). Raw packs have pre-materialization coordinates (e.g. (45,27) for Route 1 Brook) and earlier movement strings. The candidate test must re-confirm the actual current runtime. The lake Cooltrainer wardrobe is not Lower Woods Brook. Do not “fix” the latter's original Crystal bank if a weaker derivative was the actual complaint.

The test checks native bank size (16×96 pixels and 384 native bitplane bytes), cedar standing/step bob, exact sole positions, and the unchanged original Lower Woods PNG checksum. For native render selection independently generate the existing CPU cast atlas with `export_cast` under `MN_BADGE_TRAILS_PACK`, `NORTHSTAR_CAST_DIR` (new empty directory) and verify the output `cast.json` actor records by exact `script`, not the duplicate displayed name. Match atlas SHA to receipt. The atlas `frames.left`/`frames.right` provide native renderer art; these are still static pose receipts, not movement evidence.

## Actual native 2D movement review (do not substitute 3D)

1. Use the freshly copied exact candidate `render_at_location.exe` binary and a verified hosted pack. Run in the native interactive 2D window, no saves and no preview flags. Example:

    ```powershell
    & '<copied build>/render_at_location.exe' --pack '<pack>' --map MnR06C00R00 --x 27 --y 21 --view 2d --date 2026-07-01 --hour 12
    ```

    Camera point `(27,21)` was visually checked on the dd083 Route 6 terrain (open gravel), off ELI's horizontal trainer ray row 23. If changed in the candidate or unwalkable, choose `(27,25)` after checking walkability and visibility. Keep the player still; abort if a trainer challenge, map transition or cutscene replaces the scene. Do not change ELI's normal `WALK_LEFT_RIGHT` behavior. A fresh fixture has no campaign save. The existing CLI `--record` is deliberately 3D-only, so use the OS native window capture or a validated 2D ECS frame sampler; do not claim 3D model recordings validate 2D sprite stride.
2. Record the window at native steady 60 fps until both travel directions and stationary poses are witnessed (up to 45 seconds; fail/inconclusive if not all states are visible). Use full unmodified window capture, exact pack/source/exe hashes, date/map/camera coordinate and timestamps. Retain sequence of consecutive frames spanning at least one complete tile's horizontal move left and right including the actor's stop, turn and restart. If the actor cannot complete its natural range in the candidate, report that blocker instead of animating a replacement.
3. Inspect underlying runtime identity by exact object ID and actual location. Compare the original full-frame sequence at 1x and nearest-neighbor 4x actor crops; crop rectangle follows actor position with identical tile-ground reference, no interpolation. Witness side idle -> moving -> opposite direction -> idle (keep intermediate frames; reject isolated pose previews). Compare the recorded direction against OG reference frames, not player-only movement or a synthetic walking GIF. Check idle compact overlapping foot, downward 1px bob on the stride, leading and trailing visible feet with soles connected to legs, original role face/hat stable, grounded stance on stop, right facing correctly mirrored, no extra sliding or collision displacement. Save before/after source+runtime output clearly labelled.
4. Capture separate actual native stationary views of Route 1 Brook and Lower Woods Brook with `--view 2d --screenshot <newfile.png>` on the exact maps, with a nearby safe camera point off their respective sightline; no approach battle. Confirm both actor bank identities using the cast receipt and actual displayed actor. Their original behavior is stationary, so do not claim they traversed horizontally. The actual moving forager above verifies the same revised side stride geometry under the native walking scheduler.
5. Reject if any identity, palette, geometry or animation state is missing/mismatched. This is targeted visual work, never a full playthrough.

## Original Crystal comparison sources (authorized native pack)

Use the exact local OG 16×96 grayscale sprite banks from verified dd083 pack, unchanged. The down/up/left idle frames are indices 0/1/2; down/up/left walking frames are indices 3/4/5. Side right is mirrored by native rendering. The real OG Chris and Youngster have a compact side-idle sole, one-pixel downward upper-body shift and two distinct grounded step soles. Compare native pixels at 1x/4x. Do not copy their skins into the regional character.

- `gfx/sprites/chris.png`: SHA256 `6dc9c88d2dc9d5300fb66367fc654aef58aa4c60fddb33ae7e5fe77ff70e0612`.
- `gfx/sprites/youngster.png`: SHA256 `76bf594a43cd3b287ef26859f5c402e125dfc46a4fca4cc6ba3903b410a6fe07`.
- `gfx/sprites/cooltrainer_f.png`: SHA256 `7b537b4dbc3a3555df0ab78bb2ae8ea2a3085874dbebc15752542e9f2f802764`.
- `gfx/sprites/fisher.png`: SHA256 `e884a2b4da41666a207ef80f20197e3ac2ff6aab85e6dd4829b3a72bfe10b762`.
- `gfx/sprites/scientist.png`: SHA256 `43f37a0ecad4a7b5681f40ff55b98446735b2578c904847d88489f5639fb051c`.

Source review sheets/animation loop are not an actual rendered moving actor. The candidate runtime test and visual capture are planned; no execution or pass claim is recorded here.
