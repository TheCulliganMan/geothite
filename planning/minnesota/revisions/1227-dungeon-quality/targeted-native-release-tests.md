# Future release targeted native receipt (not a campaign playthrough)

Source audit: `27fede75` through `bf815749` (2026-12-27 working series), including the seven exact failures in `27fede75/targeted-tests-fail.txt`. The CSV/TSV manifest lists each exact test by owning crate, ignore mode, required pack environment, proof output, and scope. It includes all tests added or directly edited in that source range, adjacent strict geometry assertions, and the most relevant already-existing trigger/route regressions. It intentionally does not list any full-campaign or long traversal test.

## Run with immutable binaries only

Build/copy the exact source-pinned `crystal_assets-tests.exe`, `crystal_bevy-tests.exe`, `crystal_core-tests.exe`, and `crystal_voxel_view-tests.exe` into the same immutable candidate receipt directory. The core test executable is new to this manifest; the earlier three-executable build does not include it. Use normal native library test builds with `crystal-bevy/location-tester` and `crystal-voxel-view/people-review` as in the prior 27fede75 receipt. The runner does not call Cargo, launch the game, perform GPU work, or use an existing player save. Native fixtures explicitly seed only the local checkpoint.

Set `-Pack` to the exact integrated verified candidate pack (not a production player save). This sets every required pack alias listed in the manifest. Alternatively set those aliases yourself if separate authored/raw and hosted input fixtures are necessary; use `-OutputDir` distinct for each run. For raw/hosted parity, run pack-backed tests against both verified forms independently. `CRYSTAL_FAIR_TEST_PACK` requires a verified pack compatible with the authored Headwaters/city harness; the other aliases use the installed Minnesota candidate. `NORTHSTAR_LIGHTHOUSE_REVIEW_DIR` and `NORTHSTAR_ART_PROOF_DIR` are mandatory render-output directories for their selected tests, automatically created per test. Other proof dir variables in the manifest are optional in source but always populated by the runner for evidence. `CRYSTAL_NORTHSTAR_EVENTS_SAVE_DIR` is set automatically for relevant cold-read proofs. All pack readers depend on companion files in the pack's actual parent directory, so do not copy a bare archive away from its verified asset context.

Example:

```powershell
.\run-targeted-native-release-tests.ps1 -BinaryDir D:\candidate\receipts -OutputDir D:\candidate\review -Pack D:\candidate\pack.crystalpack -Scope correction
```

For complete coverage omit `-Scope`; to stage only art or seasons use `-Scope art,season`, or choose `-Crate crystal-voxel-view` for the source rig and GPU-independent geometry checks. `-InventoryOnly` resolves exact names from the actual binary without running tests. It refuses zero or multiple suffix matches, invokes only the resulting fully qualified `--exact` test, and requires both `running 1 test` and a single successful result (a zero-test/ignored success is a failure). Each run writes actual binary SHA-256, exact inventory, per-test native log and summary CSV. Missing tests, missing pack, wrong test mode, failed tests and incomplete results are blockers, never recorded as passes.

The seven predecessor failure tests were verified to resolve uniquely with inventory-only mode against their actual frozen test executables (not executed). New test names are source-audited against the referenced candidate but have not been compiled here. No native pass claim is made until the root runs the new exact binaries.