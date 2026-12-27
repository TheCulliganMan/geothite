# Original Flurrit / Hareskift snowshoe hare Blender model
Source private 225-species handoff SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_323 FLURRIT runtime 574, 12in 6lb; MN_324 HARESKIFT 575, 35in 28lb.
Original approved native identity, typing, palettes, stats, physical
dimensions, animation ownership unchanged. Broad snow-clearing paws,
tapering hare skull, anatomically cupped long ears with recessed colored
lining and purple tips, adult wind-swept drift-shaped fur/tail plumes.
Exact source fore/hind owner relation, articulated original tail brush,
ear pivots and eye/jaw tracks. Studio material not used in native.
 
## Narrow desktop integration
Copy output/hare-family.json to crates/crystal-voxel-view/models/northstar_species/hare-family.json.
Add HARES same Asset LazyLock and matches!("flurrit" | "hareskift")
selection in regional_mesh/starter_sculpts.rs. Dynamic attachments
"jaw"=>JAW, "lid_0"=>EYES, "focus_0"=>EYES+1, "edge_0"=>EYES+2,
already added from ant. In regional_mesh/mammals/burrows.rs::hare replace
procedural geometry with:

```rust
fn hare(m: &mut Model, adult: bool) {
    let length = if adult { 38 } else { 27 };
    m.brush([0, 41, 7 - length]);
    m.eye_joints(HEAD, 45, 5);
    m.jaw([0, 33, length + 19]);
    for (s, joint) in [(-1, CREST), (1, RIGHT_CREST)] {
        m.hinge(joint, [s * 9, 49, length + 4]);
    }
    super::super::starter_sculpts::append(m, if adult { "hareskift" } else { "flurrit" });
}
```

Matches exact original brush, jaw chin helper, eye and ear pivots. Existing
native fore/hind bones unchanged, feet contact raw y=0 and native bounds
normalization by Model::finish. All geometry from evaluated Blender, no
replacement stat/scale or game logic. 
## verification
blender -b -t 3 --python-exit-code 1 -P build-hare-family.py
All closed sphere-topology parts, edge incidence two, positive volume,
finite unit normals, nondegenerate faces, normalized original pigment
weights and explicit y=0 rest contact. Native executable not tested in
cloud: desktop targeted normal/shiny model + gait, ear, jaw, blinking,
tail sweep; no full campaign.
