# Original Tussnip / Silksod / Dakotaskip — Dakota skipper models
Original private 225-species bundle SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_107 TUSSNIP runtime358, 5in 1.5lb; MN_108 SILKSOD runtime359,
12in 7.5lb; MN_109 DAKOTASKIP runtime360, 32in 16lb. Existing identity,
typing, stats, palettes, physical dimensions and game logic unchanged.
Continuous segmented leaf-cutting larva, real crossed silk stitches and
folded sod hood chrysalis, fully developed six-legged adult with four
separate courier-arrow-patterned wings and articulated curved antennae,
feeding proboscis. Approved original native eyes/brows, jaw, crest,
legs / wing joints and exact inherited native default flight owners.
Native colored pigment weights, no studio baked color.

## Desktop integration
Copy output/skip-family.json to crates/crystal-voxel-view/models/northstar_species/skip-family.json.
Add SKIPPERS Asset LazyLock and matches!("tussnip" | "silksod" | "dakotaskip")
selection in regional_mesh/starter_sculpts.rs. Existing ant dynamic
attachment keys jaw, brow_left/right, lid_0/focus_0/edge_0.
Replace regional_mesh/wings/insects.rs::skipper with the following:

```rust
pub(super) fn skipper(m: &mut Model, name: &str) {
    let (eye_y, eye_radius, brow_y, brow_z) = match name {
        "dakotaskip" => (68, 9, 77, 23),
        "silksod" => (54, 6, 61, 26),
        _ => (41, 7, 49, 39),
    };
    m.eye_joints(HEAD, eye_y, eye_radius);
    if name == "dakotaskip" { m.jaw([0, 60, 22]); }
    if name == "tussnip" { m.jaw([0, 28, 35]); }
    for (s, ear) in EARS {
        if name == "dakotaskip" { m.hinge(ear, [s*6, 77, 11]); }
        if name == "tussnip" { m.hinge(ear, [s*4, 54, 16]); }
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * if name == "dakotaskip" { 9 } else { 10 }, brow_y, brow_z]);
    }
    super::super::starter_sculpts::append(m, name);
}
```

Exact original feelers helper base anchors, eye/gaze track and jaw/brow
pivots. Silksod has no native jaw/crest. Earlier larva original pair()
mirrors left foot/hind to right, and this sculpt matches that contract.
Adult original six-legged tripod ownership exact, native default wing and
feet pivots unchanged. Native Model::finish normalizes source rest
bounds; all three have explicit floor contact y=0.
 
## Verification
blender -b -t 3 --python-exit-code 1 -P build-skip-family.py
Closed manifold parts, exact native topology equation, finite unit
normals, positive volumes, normalized pigment weights, no degenerate
faces, all ≤16,500 source vertices. Actual studio normal-palette
front/rear. Native executable not run cloud-side; desktop actual
normal/shiny, blink/jaw, crest and flight motion target, no full campaign.
