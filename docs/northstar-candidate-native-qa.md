# Native Northstar candidate QA (Windows)

This is a local, disposable QA gate, **not deployment**. It never builds, installs,
pushes, signs or rolls out anything, and uses targeted native exports rather than
a campaign playthrough. Run only after the root coordinates compilation.

## Choose the correct identity

- **Base2603Diagnostic**: candidate source is newer, but the committed plan and
  accepted raw/hosted archives remain 2603. Raw SHA e682f447…; hosted SHA
  dd083bf8…; internal hosted content 43246225…. The result is new-source QA
  against that archive, not a new release. Much Northstar content is materialized
  by the native runtime, so a source change does not require a changed pack hash.
- **ReleaseCandidate**: a separate frozen worktree must contain the new committed
  release version, raw/hosted/archive content hashes, and matching desktop plan
  version/raw. Same-archive releases remain possible. Guide export reads the
  plan from the compile-time worktree at runtime. Do **not** edit the plan or
  source files in a checkout referenced by an active test executable. Commit
  the candidate plan in a new worktree, then compile and export from that
  precise worktree. A later signing/renderer-pin operation is separate and
  must retain exact source/tree provenance; this gate cannot approve deployment.

The accepted raw source is the previous authorized regional input archive, not
a generic core export and not the hosted archive. The server and native
`materialize_northstar_hosted` use the same all-Pokémon, default battle, real-time
clock, and player-customization modpack chain. Do not bake native runtime
materializers back into the archive; their authored IDs and save identity are
separately owned. A new offline pack-authoring edit outside those runtime
materializers needs its own reviewed raw source artifact before the gate.

## Exact executable receipt

From the **clean frozen worktree**, with an approved Cargo target directory:

```powershell
cargo build --locked --offline -p crystal-assets --bin materialize_northstar_hosted --bin verify_crystalpack
cargo test --locked --offline -p crystal-bevy --lib --no-default-features --features standalone,fullscreen-scaling --no-run
cargo build --locked --offline -p crystal-bevy --example export_overworld_guide --no-default-features --features standalone,fullscreen-scaling
```

Copy the exact printed test executable and three other binaries into a private
ignored candidate directory. Do not pick a stale test executable from a shared
target glob. Register the receipt immediately after these builds (the gate
verifies receipt contents, not a compiler attestation):

```powershell
# Set these absolute paths to the copied exact binaries and receipt destination.
# $testExe, $guideExe, $materializeExe, $verifyExe, $receipt
function Hash($path) { (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash.ToLowerInvariant() }
$source = (git rev-parse HEAD).Trim()
$tree = (git rev-parse 'HEAD^{tree}').Trim()
@{source=$source;tree=$tree;worktree=(Get-Location).Path;
  plan=(Hash tools/northstar-release.json);
  nativeTest=(Hash $testExe);guideExe=(Hash $guideExe);
  materializeExe=(Hash $materializeExe);verifyExe=(Hash $verifyExe)} |
  ConvertTo-Json | Set-Content -Encoding utf8 $receipt
```

## Run the gate

Before running, choose an unused ignored output directory and assign absolute
paths to the accepted raw archive, expected hosted archive (existing or fresh),
and new output. Node and Python 3 are required. Use Node version compatible with
the repository's locked dependencies and native staging scripts.

```powershell
# Existing verified hosted package:
& tools/verify-northstar-native-candidate.ps1 -Mode Base2603Diagnostic `
  -ExpectedSource $source -ExpectedMaps 409 -RawPack $raw -HostedPack $hosted -Output $output `
  -BuildReceipt $receipt -NativeTest $testExe -GuideExe $guideExe -VerifyExe $verifyExe

# Or independently reproduce the hosted archive from the exact raw source:
& tools/verify-northstar-native-candidate.ps1 -Mode ReleaseCandidate `
  -ExpectedSource $source -ExpectedMaps 409 -RawPack $raw -HostedPack $newHosted -Output $newOutput `
  -BuildReceipt $receipt -NativeTest $testExe -GuideExe $guideExe -VerifyExe $verifyExe `
  -GenerateHosted -MaterializeExe $materializeExe
```

Both modes require the committed plan's actual archive digests and independently reviewed expected map count (409 for the December 27 overhaul). Every declared terrain PNG is decoded and each view must point to a native exporter witness matching the frozen source and exact executable. The second
command needs a previously reviewed plan and a fresh ignored hosted destination.
If an offline authoring change yields an unknown digest, first materialize in a
separate scratch directory, inspect/hash, and commit the reviewed plan in its
new worktree *before* compiling its exact export binaries. Never change the
plan during a run to make a mismatch disappear.

The gate checks raw and hosted checksums, verified pack readback, native map
render and Guide index, effective habitat table QA, full staged Guide navigation
and exact native Dex records (225 distinct active species). It verifies source,
tree, plan, executable hashes and matching Guide/Dex archive/content identity
before writing `candidate-native-qa.json` (including output hashes). No
`NORTHSTAR_MAP_ONLY` partial export is accepted. Current map count may change;
the native output, staged coverage and encounter verifier are authoritative.

Dex **web media** still requires the authorized pre-existing site/media/sounds
directory. The native gate deliberately doesn't fetch or stage that whole site.
On a fresh local site copy, reconcile actual native records and verify parity:

```powershell
node tools/sync-northstar-dex.mjs "$output/dex" "$site/pokedex" "$output/dex-delta" "$output/dex-report.json"
# Overlay the generated delta into the disposable site's Pokédex directory.
node tools/sync-northstar-dex.mjs "$output/dex" "$site/pokedex" --check
```

A native PASS is not a browser renderer, installer, signed-feed or deployment
approval. The separate release checks and fresh native/visual targeted regressions
remain required.
