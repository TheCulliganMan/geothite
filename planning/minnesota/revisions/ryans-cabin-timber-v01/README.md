# Ryan and Adena’s North Shore cabin

[The main room](cabin.json) uses the existing `MnRyansHouse` footprint. Four windows light the wood floor. A blue sofa with a patterned and a striped cushion sits beside the dark lounge rug. The chandelier, stone firebox and flower painting lead into the compact range, red refrigerator and two woven stools. One indigo mat covers both exit triggers.

## Current source and integration

The shared [timber interior loader](../../../../crates/crystal-assets/src/timber_interiors.rs) now imports this room. It checks the native block addresses and the order of every split block. The room uses 227 of 256 glyphs, including its border. The [woodwork placements](../rooms-v01/woodwork.json) reuse its tile names across the region. Each room retains its own layout and palette. This supersedes the separate room and furniture hooks.

[Ryan and Adena](residents.json) each have six original 16 × 16 field poses. Ryan wears pine green and Adena wears cranberry. The art is stylized. The people retain the existing actor IDs, starting directions, positions, script labels and dialogue. Adena uses the second actor’s slot, so her original river dialogue does not name her.

Two **unapplied** patches are prepared against the current shared checkout, including other workers’ untracked Rust files.

- [residents-3d.patch](residents-3d.patch) adds two models after the existing 80 entries. In the graphical client, older packs resolve the exact two cabin scripts and original appearances to the custom models and pixel art. Explicit sprite changes still take priority. New pack artwork takes precedence over the embedded pixel fallback.
- [residents.patch](residents.patch) registers both custom field sprites for future Mothlight builds, including clients that only see the pack. It rebinds the two original object events through the native helper and republishes the split records. The existing map preservation check permits the exact appearance changes. This patch does not migrate saves or install a pack.

The separate [Everyday neighbors plan](../everyday-v01/neighbors.json) proposes different floor plans, including this cabin, with a different save namespace. The drawings here target the existing Mothlight layout. Keep the original door, passive arrival, porch and both exits intact during integration.

## Exterior design study

[The façade study](facade-study.json) fits a projecting gable, grouped green windows, dark siding and deck rails into the existing four blocks. Their first row of tree cells remains visible. It is a reference preview only. The current shore sheet already addresses 253 of its 256 glyphs and another map uses the same house blocks. Integrating the design will require a local exterior treatment that leaves shared shore tiles and collision untouched.

## Verification

Run from the repository root with Pillow and cbor2 available.

```powershell
$revision = "planning/minnesota/revisions/ryans-cabin-timber-v01"
git apply --check --whitespace=error "$revision/residents.patch" "$revision/residents-3d.patch"
python -B "$revision/review.py" content-packs/minnesota-mothlight-wilds.crystalpack
python -B "$revision/review.py" content-packs/minnesota-mothlight-wilds.hosted.crystalpack
```

[The review](review.py) uses the pack-backed source renderer. Its 1× and nearest-neighbor 4× previews stay in the ignored `review/` directory. It compares the original room art against packed pixels, checks the new residents’ poses and event bindings, and verifies the entrance, porch, sign, two exits, both conversation approaches and 54 reachable floor cells. It also checks tile placement in the Duluth Lookout Lodge, the Route 12 ranger hut, the Grand Marais artist’s house and the North Shore smokehouse.

The source review does not exercise a client. Native compilation, 3D capture and the isolated `ryans_house_controller_enters_talks_reads_sign_exits_both_carpets_and_continues` regression remain pending. Use separate test saves with a matching candidate for indoor and outdoor Continue.
