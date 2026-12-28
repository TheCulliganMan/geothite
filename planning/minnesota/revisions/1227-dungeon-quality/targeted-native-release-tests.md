# Future release targeted native receipt (not a campaign playthrough)

Source audit: `27fede75` through `2ffbc16c`, plus nominated Fair quiz `f2f90841` and Castanake `06ad69ff` (2026-12-27 working series), including the seven exact failures in `27fede75/targeted-tests-fail.txt`. The CSV/TSV manifest lists each exact test by owning crate, ignore mode, required pack environment, proof output, and scope. It includes all tests added or directly edited in that source range, adjacent strict geometry assertions, and the most relevant already-existing trigger/route regressions. It intentionally does not list any full-campaign or long traversal test.

## Run with immutable binaries only

Build/copy the exact source-pinned `crystal_assets-tests.exe`, `crystal_bevy-tests.exe`, `crystal_core-tests.exe`, and `crystal_voxel_view-tests.exe` into the same immutable candidate receipt directory. The core test executable is new to this manifest; the earlier three-executable build does not include it. Use normal native library test builds with `crystal-bevy/location-tester` and `crystal-voxel-view/people-review` as in the prior 27fede75 receipt. The runner does not call Cargo, launch the game, perform GPU work, or use an existing player save. Native fixtures explicitly seed only the local checkpoint.

Set `-Pack` to the exact integrated verified candidate pack (not a production player save). This sets every required pack alias listed in the manifest. Alternatively set those aliases yourself if separate authored/raw and hosted input fixtures are necessary; use `-OutputDir` distinct for each run. For raw/hosted parity, run pack-backed tests against both verified forms independently. `CRYSTAL_FAIR_TEST_PACK` requires a verified pack compatible with the authored Headwaters/city harness; the other aliases use the installed Minnesota candidate. `NORTHSTAR_LIGHTHOUSE_REVIEW_DIR` and `NORTHSTAR_ART_PROOF_DIR` are mandatory render-output directories for their selected tests, automatically created per test. Other proof dir variables in the manifest are optional in source but always populated by the runner for evidence. Every pack-backed test receives fresh per-test `CRYSTAL_NORTHSTAR_EVENTS_SAVE_DIR` and `CRYSTAL_WINONA_SAVE_DIR`; these are required by shared native `save()` and used by `continued()`. Earlier runner missed transitive event saves in Boundary tests. Story screenshots/page JSON, character receipts, radio art, Manor, town and expedition proof variables are set exactly where the capture helpers read them. All pack readers depend on companion files in the pack's actual parent directory, so do not copy a bare archive away from its verified asset context.

Example:

```powershell
.\run-targeted-native-release-tests.ps1 -BinaryDir D:\candidate\receipts -OutputDir D:\candidate\review -Pack D:\candidate\pack.crystalpack -Scope correction
```

For complete coverage omit `-Scope`; to stage only art or seasons use `-Scope art,season`, or choose `-Crate crystal-voxel-view` for the source rig and GPU-independent geometry checks. `-InventoryOnly` resolves exact names from the actual binary without running tests. It refuses zero or multiple suffix matches, invokes only the resulting fully qualified `--exact` test, and requires both `running 1 test` and a single successful result (a zero-test/ignored success is a failure). Each run writes actual binary SHA-256, exact inventory, per-test native log and summary CSV. Missing tests, missing pack, wrong test mode, failed tests and incomplete results are blockers, never recorded as passes.

The seven predecessor failure tests were verified to resolve uniquely with inventory-only mode against their actual frozen test executables (not executed). New test names are source-audited against the referenced candidate but have not been compiled here. No native pass claim is made until the root runs the new exact binaries.
## Incremental receipt update

The later frozen 674 targeted reruns passed the Manor, Depot headset, Waterfall, northern seam, Rowe and Route 12 corrections per root QA. The city-consent test has a later dairy failure under investigation and remains a release gate. These are historical reruns, not evidence that the new master has passed. Added exact R18 reciprocal park seam (native Winona pack), Rainy River native 2D seasonal backdrop (unit), Fair quiz U-shaped counter geometry (unit), and four exact Castanake source/native rig tests from the nominated additional patch. The last five must exist in the selected final candidate or the inventory refuses to pass.
## Environment audit / further receipt

Source inspection against 42b6d317 verified all test ignore attributes and active loader helpers (not just similar file names). Corrected the normal source-only `ice_broadcast_notes_respect_old_passage_and_reset_switches` Journal test and the Minneapolis pond test's actual `MN_BADGE_TRAILS_PACK` alias. All remaining rows' modes match the test definitions. Added native 3D Rainy battle weather phase unit test from `ff8a628e`. There are 89 tests: 39 actual pack-backed ignored fixtures and 50 ordinary source/unit tests; the latter require no external pack. Required Falls and lighthouse art proof directories remain explicit. Root subsequently verified frozen 674 Boundary paired and Route12, Split Rock exact optical exhibit cold-read and actual stair, R3 seasonal bridge (114s), and International Falls four climate conditions as passing. The dairy correction remains a separate candidate gate; historical passes never imply the next immutable build passed.
## 58a5b661 follow-up

94 exact library tests (40 pack-backed fixtures, 54 source-only). Add core `fair_dairy_fixed_ray_loads_at_authored_eight_tile_range_only`, Bevy `cinematic_optional_entrances_remain_optional` (`CRYSTAL_CINEMATIC_STORY_PACK`), Parafloss three-lobe silhouette and native animation attachment, plus updated `milkweed_family_preserves_closed_valves_and_distinct_sail_canopies`. All three Parafloss source-unit rows belong to `crystal-voxel-view`.

Separate example test, not in the lib runner: `crystal-bevy`, example `render_at_location`, **source-only / normal** `tests::native_fishing_requires_disposable_pair_and_actual_select_inputs`. Requires `location-tester` feature. Compile as a test target (`cargo test --locked --offline -p crystal-bevy --features location-tester --example render_at_location --no-run`), not the normal example renderer. Use the emitted immutable test binary with `--list` to prove exact name, then `--exact tests::native_fishing_requires_disposable_pair_and_actual_select_inputs --nocapture --test-threads=1` and require exactly one pass. It checks opt-in fixture argument policy only; no actual fishing or player save input is executed in that unit test.
## 8f55667e future candidate additions

103 exact library tests (43 pack-backed and 60 source-only). The six researcher identity rows were independently checked against the installed wardrobe assignments, exact native actor test, talking crop and all seven 3D source palette swatches (three portrait banks, two separate stable trainer IDs per bank). Added the two researcher asset/source tests, updated 3D native wardrobe identity test, and actual Bevy talking controller test (optional `MN_LEAGUE_RENDER_DIR` proof generated by the runner). Added Scraplow exact native Steel lesson and existing neighboring nursery/profile receipts; Thundraze source bison anatomy and native clip attachment.

`Scraplow_native_steel_lesson_survives_first_form_refuge_and_old_partner` (exact lowercase test name in TSV) intentionally reads the **pre-overlay verified pack** with its historical Lv16 RAIL_SPIKE lesson before applying the new materializer. An already-rewritten pack with only Lv24 cannot satisfy that old-partner fixture. Run it against the authenticated old/predecessor data source matching the candidate's runtime materializer; do not interpret that deliberate preimage assertion as failure of a hosted pack that already contains the correction. The manifest's existing `CRYSTAL_CINEMATIC_STORY_PACK` alias is still the exact loader name, so a separate source-pack invocation is appropriate if necessary. The updated fishing example parser additionally requires explicit authenticated bank coordinates `--x` and `--y`; its existing example-only receipt remains unchanged in name.
## 81fc9cdc future candidate additions

113 exact library tests (45 pack-backed, 68 source-only). New R3 shore actual four-climate Guide (`MN_BADGE_TRAILS_PACK`, proof `NORTHSTAR_R03_SHORE_PROOF_DIR`), R16 windscoured fields actual four-climate Guide (`MN_BADGE_TRAILS_PACK`, proof `NORTHSTAR_R16_WINTER_FIELD_PROOF_DIR`), new craft bridge and stubble source tests, adjusted prior western floor source test, Split Rock exact whole deck projection and original all-six-tower projection, Recallisk seven primary paper face/pose attachment plus original family receipt. Existing exact R3/R16 bridge and Split Rock live staircase/optic controller tests already in manifest and now stricter.

The historical 13a core/assets native Fair, city, Scraplow and Split Rock source tests passed. The two researcher asset tests failed the mandatory RGB555 black endpoint; fix `d9d6c1ad` preserves all full-color art and native indexed rows but writes the mandated native palette[3]=0. Their exact rerun remains required on the next candidate; no historical pass claim is made.
## 71b5ad0c future candidate additions

117 exact library tests (45 pack-backed, 72 source-only). Add both Reverloon native profile/wing/resonator tests (`77921fea`) and both North Pool authored wet/dry role/geometry tests (`6039ceb6`), all four ordinary `crystal-voxel-view` tests. No extra external pack or proof directory. Existing North Pool residual shelf and full native geometry receipts remain in the manifest.
## Champion wall-only finish

119 exact library tests (46 pack-backed and 73 source-only). Add `champion_recessed_sconces_own_only_exact_blocked_wall_and_preserve_axis` (assets, normal) and the actual `champion_ceremonial_court_native_review` (Bevy, ignored, `CRYSTAL_WINONA_TEST_PACK`, required `NORTHSTAR_CHAMPION_REVIEW_DIR` automatically created). The latter is a local declared four-wins checkpoint and exact straight walk-up, not a campaign playthrough. It renders Champion and the protected original Hall of Fame and checks actual original blocked alcoves as well as retained north gate and former pillar floor.

## Held future Grand Marais harbor deck

120 exact library tests (46 pack-backed and 74 source-only) **only if** held production source `848f526f` has been integrated. Add ordinary assets source unit `grand_marais_harbor_deck_owns_only_exact_native_footprints`. It asserts all 49 original blocks, all ten preserved stair/optic/telescope cells, 186 authored draw cells and wrong-preimage rejection. Prior native optical panel and northern lighthouse quest fixture entries remain unchanged. The frozen 4957f269 candidate deliberately excludes this later wave and should continue using its 119-test manifest.

## Held future Cedar Portage checkpoint

Add ordinary assets source unit `cedar_portage_checkpoint_preserves_exact_native_passage_and_exhibits` **only if** held source `abf83ccd` is integrated. It checks all 30 native metatiles, both exact opposed warp mat art pairs, six original title cells, the existing blocked canoe/locker/exhibit coordinates, complete native projection and changed-preimage rejection. This is one additional source test (120 total if used alone with frozen 4957f269; 121 if the independent held Grand Marais harbor deck is also integrated). No native pass claim or extra pack requirement.

## Held future fifth-floor TM showroom

Add ordinary assets unit `tm_showroom_uses_exact_native_counter_and_blocked_merchandise_ownership` **only if** held source `5d0bdb0b` is integrated. It checks exact 84 native metatiles, 134 authored cells limited to original blocked merchandise, established U-counter and flat runner regions, retained 20 prior fallback cells and projection rejection on wrong source. Independent addendum to frozen 4957f269 (120 tests if alone; 122 if both held Marais and Cedar source additions are also integrated). No extra pack dependency; native pass not yet claimed.

## Consolidated held landmark candidate

The three independent exact source tests are now combined in a 122-test manifest (46 pack-backed, 76 source-only) only after integrating the combined source. This is the same three source receipts, not a change to the frozen 4957f269 test count.

## Integrated whole-interior and cave art family wave

129 exact tests after three consolidated landmark additions and seven interior/cave rows. Actual household source and pack ownership, geologically distinct cave rock, sparse frozen reflections, mixed blocks and native stair/ice controls. No native execution claim yet.
