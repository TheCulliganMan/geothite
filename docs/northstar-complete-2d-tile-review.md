# Northstar complete 2D tile review

This is an all-bank, all-map review, not a handful of screenshots or an art
quality score. Use the effective runtime archive and the exact source revision.
Capture the previous release / candidate separately; never call a different
source's tile or map counts the current candidate.

## Produce the evidence

Build the ordinary native library test target in the frozen candidate worktree,
copy and hash the exact executable, then run only:

```powershell
$env:MN_BADGE_TRAILS_PACK = $verifiedHostedArchive
$env:NORTHSTAR_MAP_SOURCE = (git rev-parse HEAD).Trim()
$env:NORTHSTAR_TILE_INVENTORY_DIR = $newInventoryDirectory
& $exactNativeTestExe --exact bevy_shell::tests::overworld_explorer::native_tile_inventory::export_complete_native_tile_inventory --ignored --nocapture
py -3 tools/northstar-tile-review-ledger.py "$newInventoryDirectory/native-tile-inventory.json" $newReviewDirectory --guide-dir $exactNativeGuideDirectory --contact-sheets
```

The one ignored test requires no player save, walk-through, GPU, deploy, or
player progress. It loads the actual verified archive in the native runtime;
its Guide view expansion is the same as the native overworld exporter.
The inventory witnesses all effective map block grids, scripts that can replace
blocks, border references, declared tile banks, logical glyphs, raw physical
cells (including cells with no logical users), palette maps, collision roles,
and native rendered base-bank day and night glyph sheets. Missing active bank
art is an explicit error, not a placeholder or pass.

The bank atlas is the **base art**. Map-specific room and field painters, local
overlays, animated effects, foregrounds, and seasonal ground substitutions must
also be judged against **actual native map previews**. Full Guide must render
each known view, all sections, and all applicable climates. Use the companion
interior owner ledger, outdoor animated/priority ledger, and climate raster
audit for those exact witnesses. Do not call the stock-archive baseline an
effective runtime inventory; authored runtime overlays may change many rooms.

## Review all rows

The CSV includes four independently enumerated scopes: physical glyph,
logical glyph, metatile assembly, and every map's distinct used, dynamic, or
border metatile. Counts within scopes are useful; never sum overlapping scopes.
Inactive bank errors also remain unresolved until checked.

Record the review disposition and concise source/visual evidence:
- `upgraded`: actually improved, with source and native evidence.
- `retained_quality`: inspected and coherent with the game's chosen art direction.
- `intentional_blank`: required transparent/flat/mask backing, not unfinished art.
- `duplicate_verified`: same verified art/roles and equivalent rendering, not just
  a repeated hash. Cite the equivalent reviewed tile.
- `needs_work`, `pending`, `unresolved`: not approved.

Pass a previously reviewed CSV using `--decisions` to carry only decisions with
unchanged fingerprints. Any changed source glyph/layout invalidates its earlier
review. Matching pixels and repeated shapes alone never approve art. Actual map
placement quality and local overrides have separate rows and require an
applicable map or source witness. Prioritize active, visually weak high-frequency
families, but iterate until the complete inventory has a real disposition.
No blanket palette filter, collision replacement, or generation of placeholder
assets just to increase an "upgraded" count.

The exact matching Guide terrain hash for every applicable climate is part of
the map placement review fingerprint. No complete result is possible without
that Guide witness. The cross-bank repeated-motif CSV and per-view base-visual
family mix identify concentration for manual inspection; they are deliberately
not approval scores because many surfaces are supposed to repeat.
