# Native Guide encounter release gate

Run on the **generated candidate explorer directory**, not a stale checked-in
fixture or the prior live Guide. The candidate pack is the hosted pack used by
that export, not the unmodified installer input.

```powershell
py -3.12 tools/native-northstar-guide-encounter-qa.py $guideDir `
  --source $fullSourceHash --version $hostedVersion --pack $hostedPack `
  --receipt "$qaDir/guide-encounters.json"
$env:NORTHSTAR_HABITAT_FIXTURE_DIR=$guideDir
py -3.12 tools/test_native_northstar_guide_encounter_qa.py
node --test web-client/explorer/*.test.mjs
```

The first command fails on source, release, pack, content, catalog, manifest or
room-grid mismatch; checks every roll denominator and the sum of the conditional
species weights; and reports the actual native method, condition, species, base
levels, raw fractions and joint odds for 16 representative sample scenarios.
The sample coordinates come from the real native 2603 export, not rendered tile
colors. If a later map intentionally changes a sample tile, review the native
map and update the fixture deliberately rather than selecting an arbitrary new
catchable tile to pass. The JSON receipt includes SHA-256 for both input artifacts
and records whether the actual pack file was verified. Omitting `--pack` cannot
prove the pack bytes, so supply it for release gates.

The tests reject mismatched identities and intentionally corrupted native
weights. This gate proves the generated data and arithmetic, not a live save,
actual encounter rolls, terrain artwork, input gestures or art quality. The
browser DOM tests separately cover exact cell hit testing and state/focus.
No game execution, full playthrough, asset generation or publishing is involved.
