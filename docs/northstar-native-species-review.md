# Native 225-species review

This runs the actual compiled battle renderer sequentially against the
canonical roster, in a disposable native battle fixture. It never starts a
campaign, uses an existing player save, builds anything, modifies the pack,
or deploys. It is intentionally separate from source Blender previews.

Use the *final* native build receipt containing the exact `source` commit
and `battle` executable SHA-256, the same actual pack, and its native Dex
export (`records.json` + `provenance.json` with exact pack SHA-256). Example
PowerShell, with actual paths supplied by the release owner:

```powershell
py -3.12 tools/native-northstar-225-review.py `
  --exe "$build/immersive_battle_3d.exe" --build-receipt "$build/receipt.json" `
  --source $commit --pack $pack --dex-dir $nativeDex `
  --cwd $checkout --out "$build/species-225" --timeout 120
```

The renderer's `--catalog` preflight must report exactly 225 regional
pack-backed models. Each subsequent invocation is the existing verified
`--wild-species` fixture with a first real 3D screenshot and second real 2D
comparison screenshot from the same held native state. Both must have
native visible-image verification; the paired-state receipt must literally
include the requested species in `modeled` and no `source` art fallback.
A scenery-camera fallback is a separate diagnostic reported in each
receipt, not silently treated as a creature model fallback.

Every ID gets a receipt (including failure reason/observed files), and each
successful receipt records SHA-256/length of both PNGs, raw native log and
same-state proof. PNG structure and CRCs are validated. The folder has a
source/executable/pack/roster/harness/settings identity manifest. Resume
only accepts exactly matching identities and complete, hash-verified
images/log/proof. A changed build, pack or harness requires a new directory.
Failed or damaged attempts are archived per-ID before retry; no global
deletion. A lock prevents overlapping GPU jobs in the same folder. If the
parent process is forcibly killed, inspect that no renderer child or review
is running before manually removing the stale `.native-review.lock`.

A run can be paused between invocations or bounded by `--start N --end M`
for staged review. `summary.json` revalidates every receipt, distinguishes
success, failure and pending across all 225, and should report 225 successes
and zero pending/failed before claiming full coverage. Native render status
is not an aesthetic approval: inspect the actual pairs for posing, faces,
scale, texture and evolution family fidelity. Do not substitute mockups.

Tool-only test (no native renderer execution):
`py -3.12 tools/test_native_northstar_225_review.py`
