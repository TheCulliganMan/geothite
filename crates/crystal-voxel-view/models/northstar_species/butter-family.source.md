# Original Chislet / Buttermuse — Minnesota fair butter carving family
Verified private native original 225 source SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_213 CHISLET runtime464, 12in 19lb; MN_214 BUTTERMUSE runtime465,
48in 157lb. Original game identity, typing, palettes, stats and
physical dimensions unchanged. Distinct original animated butter
carvings (not a real person's likeness), child beveled chip/wedge and
mature hand-carved pleated butter princess skirt, white sash with true
raised five-point star, actual carved tiara points, solid scalloped cuffs,
curled butter shavings and animated native smile/eyes.
Native palette weights use the original normal/shiny pigments; studio
subsurface is preview only, not required in runtime.

## Native desktop integration
Copy output/butter-family.json to crates/crystal-voxel-view/models/northstar_species/butter-family.json.
Add BUTTER Asset LazyLock and matches!("chislet" | "buttermuse")
selection in regional_mesh/starter_sculpts.rs. Existing ant mapping of
jaw, lid_0/focus_0/edge_0 applies. Replace original
regional_mesh/festival/crafts.rs::butter geometry with:

```rust
pub(super) fn butter(m: &mut Model, name: &str) {
    m.eye_joints(HEAD, 60, 5);
    m.jaw([0, 52, 22]); // original festival::smile helper pivot
    super::super::starter_sculpts::append(m, name);
}
```

Original butter function has no explicit crest, arm or foot hinges.
Existing default native CREST, arm and foot articulation retained. Both
curled shaving sides intentionally CREST owner matches original.
Model::finish authoritative scale, no rescaling or gameplay changes.
Raw feet y=0.
 
## Verification
blender -b -t 3 --python-exit-code 1 -P build-butter-family.py
Actual evaluated native closed meshes all manifold edge incidence two,
positive volume, unit normals, nondegenerate triangles, exact native
topology equation, normalized four native pigment weights and ≤16,500
source verts. Four actual Studio views. Native executable not run in
cloud, desktop focused normal/shiny actual model, eye blink/jaw/crest and
arm animation tests only, no full campaign.
