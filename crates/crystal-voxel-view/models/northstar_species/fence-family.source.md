# Original Driftpeg / Fencicle / Rimeguard native snow fence models
Verified private source bundle SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_128 DRIFTPEG runtime379, 12in 11lb; MN_129 FENCICLE runtime380, 38in
88lb; MN_130 RIMEGUARD runtime381, 74in 260lb. Native approved identity,
stats, typing, palettes and physical dimensions unchanged. Actual sculpted
beveled ice peg, snow-covered slats and arched shelter, 1/2/3 authentic
open-span rails, cornices and icicles, powerful planted feet and native
moving arm posts. Native original palette weights (white, light, dark,
black remainder), not baked studio material colors.

## Desktop integration
Copy output/fence-family.json to crates/crystal-voxel-view/models/northstar_species/fence-family.json.
Add FENCES Asset LazyLock and matches!("driftpeg" | "fencicle" | "rimeguard")
selector in regional_mesh/starter_sculpts.rs. Existing ant dynamic eyes,
jaw and brow attachment mappings apply. Replace the procedural body
of regional_mesh/foundry/frost.rs::fence with:

```rust
pub(super) fn fence(m: &mut Model, name: &str) {
    let rails = match name { "driftpeg" => 1, "fencicle" => 2, _ => 3 };
    let span = 23 + 8 * rails;
    let neck = 36 + 3 * rails;
    m.eye_joints(HEAD, neck + 2, 6);
    m.jaw([0, neck - 9, 40]);
    for (s, arm, _, _, _) in SIDES {
        m.hinge(arm, [s * span, 32 + 6 * rails, 0]);
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * 11, neck + 10, 43]);
    }
    super::super::starter_sculpts::append(m, name);
}
```

Original arm, eye, jaw and brow pivots exactly sourced. Default foot
ownership original. Native Model::finish normalizes rest bounds; planted
ice feet y=0 verified. No new gameplay/state/palette or physical scale.
Old frost_head helper may become unused if no other references: inspect
before removing, not necessary for geometry. Existing Zig and other frost
sculpts untouched. 
 
## Verification
blender -b -t 3 --python-exit-code 1 -P build-fence-family.py
All 3 authored family members below strict 16,500 vertex cap (including
native-authored eyes/face, prior runtime dynamic registration only).
Actual Blender evaluated geometry: all closed manifold topology,
positive volumes, nondegenerate faces, unit normals and normalized
original palette weights. Six real studio views. Native actual game
execution not run cloud-side; desktop targeted normal/shiny model,
arm post pivot, jaw/blink/brow, foot tests, no full campaign.
