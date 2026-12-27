# Original Pipcorn / Pufflare / Popummel — native popcorn family
Verified private original 225 source bundle SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_230 PIPCORN runtime481, 5in 3lb; MN_231 PUFFLARE runtime482, 22in 11lb;
MN_232 POPUMMEL runtime483, 46in 39lb. Existing game identity, typing,
stats, original palette and physical dimensions unchanged. Distinct
hard polished asymmetric kernel → one popped starch fist/one tough husk
→ mature expanded five crown florets and two solid tough split hull
fists. Actual carved texture and closed pop anatomy, not generic
appliances or an unrelated humanoid. Native pigment weights only.

## Proposed native integration
Copy output/popcorn-family.json to crates/crystal-voxel-view/models/northstar_species/popcorn-family.json.
Add POPCORN Asset LazyLock and matches!("pipcorn" | "pufflare" | "popummel")
selection in regional_mesh/starter_sculpts.rs. Existing ant dynamic eye,
jaw/brow mapping applies. Replace regional_mesh/festival.rs::popcorn with:

```rust
fn popcorn(m: &mut Model, name: &str) {
    let stage = match name { "pipcorn" => 0, "pufflare" => 1, _ => 2 };
    m.eye_joints(HEAD, 49, 6);
    m.jaw([0, 41, 22]); // exact original face(m,49,25) -> smile pivot
    for (s, _, tip, _) in SIDES {
        if stage > 0 { m.hinge(tip, [s * 28, 43, 6]); }
        if stage == 2 {
            let brow = if s < 0 {
                crate::regional_species::LEFT_BROW
            } else {
                crate::regional_species::RIGHT_BROW
            };
            m.hinge(brow, [s * 11, 57, 23]);
        }
    }
    starter_sculpts::append(m, name);
}
```

Use super::starter_sculpts::append if not already in scope via super::*.
Native default CREST, arm and foot joints retained, tip hinges exact
stage 1/2 original, y49/6 eye and [0,41,22] jaw original, stage 2 brow
pivots exact. Rest floor y=0 and native Model::finish authoritative
normalization. No duplicate old geometry or changes to game stats.

## Verification
blender -b -t 3 --python-exit-code 1 -P build-popcorn-family.py
All source ≤16,500 vertices, actual evaluated Blender closed manifold
parts, edge incidence two, exact native sphere topology triangle
equation, finite unit normals and nondegenerate faces, positive
signed volumes, normalized native pigment weights, all y0.
Six actual Studio renders. Native executable not run cloud-side;
desktop targeted normal/shiny, jaw, pupil, crest, hull punch and
walk/idle tests, no full campaign.
