# Native story proof capture

The existing two independent local native fixtures (not a playthrough) now optionally record every actually displayed page from these labels, at its real input boundary:

- `01-winona-reading`: `MnN2SouthAideReadingText` (aide and professor at the new south aisle scene).
- `02-winona-debrief`: `MnN2SouthDebriefText` (Tamarack's actual conclusions and Varel/Mankato route).
- `03-mankato-convoy`: `MnN2SouthConvoyDepartureText` (two convoy actors and Torven at the real gym exit).
- `04-minneapolis-papers`: `MnN2SouthJoFetchText` (Jo holds the copied orders near the player, off her original shelf tile).
- `05-minneapolis-ellis`: `MnN2SouthJoPromiseText` (the subsequent Ellis rescue directions).

Each `*-pNN` is a PNG from the production controller's native Bevy 2D sprite/LCD composition, an exact same-pack `.crystalsave` before input advances the page (including the real actor positions and active text cursor), and a JSON receipt with the displayed native text, label, map, player tile, and watched actor visibility and runtime coordinates. The local fixture supplies only prior chapter access flags; the actual doorway, staged actor movement and new story receipts are earned via native input. The ordinary targeted tests are unaffected when no proof directory is set. Use a fresh folder for each run.

## Windows targeted test commands

```powershell
$pack = 'D:/path/to/the/exact/candidate.crystalpack'
$test = 'D:/path/to/the/exact/compiled/story-native-test.exe'
$proof = 'D:/path/to/new-story-proof'
$env:CRYSTAL_WINONA_TEST_PACK = $pack
$env:CRYSTAL_WINONA_SAVE_DIR = "$proof/continues"
$env:NORTHSTAR_STORY_PROOF_DIR = "$proof/pages"
& $test cinematic_early_native_reading_and_freight_papers_are_acted --ignored --nocapture --test-threads=1
& $test cinematic_convoy_gym_exit_permit_and_dispatch_witness --ignored --nocapture --test-threads=1
```

Inspect `pages/*.json` and select actual PNGs showing the desired dialogue, not a newly authored mockup. Each named file is generated only when the native capture succeeds. If a test fails, do not present its unverified output as successful QA.

## GPU 3D from the same authoritative scene

The `render_at_location.exe` example in the 3D candidate supports `--save`, loading the entire saved runtime scene. The 3D binary and pack must use the same compatible story scripts/identity as the native test; do not load a previous 3D candidate missing these scripts, and do not synthesize actor locations with `--map`, `--x`, `--y`, `--hour`, or `--preview-flag`. `--save` specifically rejects mismatched positioning and preview overrides. The saved clock is preserved. For each selected page:

```powershell
$renderer = 'D:/path/to/exact/3d/render_at_location.exe'
$receipt = Get-Content -Raw "$proof/pages/01-winona-reading-p01.json" | ConvertFrom-Json
$env:CRYSTAL_RENDER_TEST_HEADLESS='1'
$env:CRYSTAL_RENDER_TEST_CAPTURE_TARGET='image'
$env:CRYSTAL_RENDER_TEST_CAMERA='0 0 35 0'
$env:GEOTHITE_REDUCED_MOTION='1'
& $renderer --pack $pack --save "$proof/pages/$($receipt.save)" --view 3d --screenshot "$proof/01-winona-reading-native-3d.png"
```

Use `--view 2d` for a GPU LCD capture, or `--view both --screenshot <comparison.png>` for the renderer's matched paired views. The exact controller checkpoint is the source of truth, not a location-only preview. Keep the individual native 2D PNG and 3D render separate from any comparison layout. No full playthrough or production deployment is involved.

## Actual Jo arrival / one-shot witness / 3D world pose

The later witness fixture exercises the two real south, north and east street seam lanes; additional native door returns explicitly cover the Center, Bridge Home (tight one-step sidewalk), and Cedar Home (same x-coordinate as the Center, but a different y). Native input sets only the prior convoy/second-gym checkpoint and crosses the actual tile edge or doorway. Each approach must place Jo within three movement cells of the player, facing the local player rather than a remote lookalike. The original next-step text must visibly name Ellis, Rail Dispatch, home and west bank. Receipt remains unset until the native acknowledgement, and Continue may not replay it.

```powershell
# Use the same pack/test/renderer and fresh output settings above.
& $test cinematic_jo_actual_city_seam_approach_once_and_world_pose --ignored --nocapture --test-threads=1
& $test cinematic_jo_real_city_door_returns_never_speak_across_town --ignored --nocapture --test-threads=1
# With voxel-view compiled, the tests also publish the actual scene to the 3D
# VisualWorldFrame and compare local object slot, role, facing, and world tile.
# These are still local tests; no full playthrough.
```

`06-jo-south-west` through `14-jo-cedar-home-return` use the same exact native page PNG + save + JSON receipt format. Select the real `*-pNN.json` and use the saved checkpoint with the renderer above. For example:

```powershell
$receipt = Get-Content -Raw "$proof/pages/06-jo-south-west-p01.json" | ConvertFrom-Json
& $renderer --pack $pack --save "$proof/pages/$($receipt.save)" --view both --screenshot "$proof/jo-south-native-comparison.png"
```

The actual Ellis and Jo reunion regression `cinematic_ellis_reunion_jo_thanks_player_after_real_rescue` additionally resolves both live world actors through the same optional 3D publication path (Jo `mn_story_jo`, Ellis `mn_local_dispatcher`), at the actual Dispatch exit. It must retain the original receipt until player acknowledgement. Set `NORTHSTAR_CHARACTER_ART` to an isolated path for native 2D capture.
