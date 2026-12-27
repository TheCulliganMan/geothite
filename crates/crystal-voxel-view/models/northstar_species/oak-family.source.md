# Original Burrbud & Burroot cloud Blender model source
Verified original 225 species input SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_293 BURRBUD runtime544, 10in 9lb; MN_294 BURROOT runtime545, 46in 295lb.
No species IDs, types, stats, physical heights, original palette or
native progression changes. True bur-oak fringed cup, raised cup scale
surfaces with independently closed curved bracts, acorn shell and broad
woody rooted mature guardian, articulated oak leaf fans. Original leaves,
arms, tips and feet owner assignments. Native pigment interpolation uses
exact installed normal/shiny palettes.
 
## Narrow desktop integration
Copy output/oak-family.json to crates/crystal-voxel-view/models/northstar_species/oak-family.json.
Add OAKS Asset LazyLock and selection matches!("burrbud" | "burroot") in
regional_mesh/starter_sculpts.rs matching existing family loaders. Exact
dynamic eyes: "lid_0"=>EYES, "focus_0"=>EYES+1, "edge_0"=>EYES+2,
already included from ant. In regional_mesh/forest.rs::acorn replace
the old procedural geometry with:

```rust
fn acorn(m: &mut Model, name: &str) {
    m.eye_joints(HEAD, 46, 5);
    super::starter_sculpts::append(m, name);
}
```

Original acorn source does not set explicit body, crest, arm, tip or foot
hinges; existing default native animation rig remains authoritative.
Preserve Model::finish normalization; native mesh contains raw authored
coordinates and exact joint names, no arbitrary post-scale. No duplicate
procedural geometry. Studio material is preview only; exact game palette
weights, not baked studio color, are exported.

## Repro/verify
blender -b -t 3 --python-exit-code 1 -P build-oak-family.py
All Blender evaluated geometry validated: closed edge incidence two,
positive winding volume, finite unit normals, nondegenerate triangles,
native triangle formula and pigment ranges/sum. Actual front/rear images
from exact exported geometry; original reference contact sheet included.
Native executable not run in cloud; desktop targeted actual normal/shiny
model build, blink, leaf crest, root limb movements, no full campaign.
