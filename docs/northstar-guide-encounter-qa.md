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


## Fresh candidate checklist: all four climates, no blank maps

Use exact source and plan from the final compiled candidate. Do not infer the
expected source, version, pack, or content from the generated manifest under
test. The retained 2603 baseline has 398 map views, of which 58 are genuine
outdoor four-climate views: 398 day, 398 night, 58 snow-day, 58 snow-night
images (912 total). Indoor rooms intentionally have only day/night; require
the actual approved map count if the campaign gains a new room.

1. On the already-produced candidate build, set
   `MN_BADGE_TRAILS_PACK=$hostedPack`, `NORTHSTAR_MAP_DIR=$guideDir`,
   `NORTHSTAR_MAP_SOURCE=$fullSourceHash`. Clear `NORTHSTAR_MAP_ONLY`.
   Run the exact native test exe
   `--ignored --exact bevy_shell::tests::overworld_explorer::export_maps --nocapture`
   and then the same-build native Guide exporter.
2. Run the read-only existing verifier against the full output and candidate
   release plan (not its old predecessor):

   ```powershell
   $env:NORTHSTAR_MAP_DIR=$guideDir
   $env:NORTHSTAR_MAP_SOURCE=$fullSourceHash
   $env:NORTHSTAR_RELEASE_PLAN=$candidateReleasePlan
   node --input-type=module -e "import {readFile} from 'node:fs/promises'; import {verifyWorldGuide} from './tools/stage-northstar-client.mjs'; const plan=JSON.parse(await readFile(process.env.NORTHSTAR_RELEASE_PLAN)); const files=await verifyWorldGuide(process.env.NORTHSTAR_MAP_DIR,plan,process.env.NORTHSTAR_MAP_SOURCE); console.log(JSON.stringify({result:'PASS',verifiedArtifacts:files.length}));"
   ```

   This proves every terrain image and actor layer SHA/dimensions, atlas,
   actor source coverage, intended weather preview selection, trainer and
   dialogue links. Run after export; it is already part of production staging.
3. Decode every terrain PNG to detect even a correctly hashed empty or
   uniform-color map. Run in a Python QA environment with Pillow installed
   (the existing gallery QA dependency directory is suitable):

   ```powershell
   py -3.12 tools/native-northstar-guide-encounter-qa.py $guideDir `
     --source $fullSourceHash --version $hostedVersion --pack $hostedPack `
     --expected-maps 398 --receipt "$qaDir/guide-encounters.json"
   $env:NORTHSTAR_HABITAT_FIXTURE_DIR=$guideDir
   $env:NORTHSTAR_HABITAT_FRESH_PONDS='1'
   py -3.12 tools/test_native_northstar_guide_encounter_qa.py
   node --test web-client/explorer/*.test.mjs
   ```

   Require zero failures and **no skip** for fresh pond parity. The receipt
   records every native table denominator plus actual weather/time fractions;
   decoded image counts and absence of blank/dimension failures. Fresh DOM
   checks include Minneapolis (5,36), (15,41), (23,58) and Leech Lake
   (32,22) (rod-only, exact unchanged odds in snow), solid frozen sample
   cells with no encounter, Minneapolis river (34,30) still Surf, Mille
   Lacs/Leech named anglers hidden in both clear periods and visible in both
   snowy periods. No native rows are fabricated. Retained 2603 can test all
   legacy assertions, but must not enable the fresh-pond flag.
4. After candidate site is locally staged and served on localhost, use the
   existing actual desktop/mobile CPU browser test (no shared GPU):

   ```powershell
   node tools/guide-habitats-browser.mjs $localStageUrl "$qaDir/browser"
   ```

   Require its actual click/tap assertions and screenshot/JSON receipt. This
   checks grass, water, caves, blank/ice cells, rod-only hole, species filter
   canvas, all four preview switches and permanent Stillroot. The previous
   diagnostic also passed occupied grass/water clicks under actors, exact
   Fen rod odds, keyboard and reload state; DOM tests rerun those data/focus
   contracts against the fresh export.
5. If staged `guide/v1` resources have been built, use the existing
   `NORTHSTAR_AGENT_SITE=$localStageDir`, `NORTHSTAR_MAP_DIR=$guideDir`,
   `NORTHSTAR_MAP_SOURCE=$fullSourceHash` and
   `node --test tools/agent-guide.test.mjs` for atlas and review navigation.
   That test reads the repository release plan; make sure it is pinned to
   the candidate used to stage this directory.

The gates prove exact export consistency and selected actual UI behavior,
not a judgment that every map looks good. A correctly decoded room can
still have bad art. No full playthrough or live upload is part of this
checklist.
