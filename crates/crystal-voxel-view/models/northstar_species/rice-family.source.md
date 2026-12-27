# Original native wild-rice family — cloud Blender asset handoff
Original verified bundle SHA256 6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_013 Riceling (RICELING 264; Grass; 8 in, 3 lb); MN_014 Reedraft (REEDRAFT 265;
Grass; 28 in, 26 lb); MN_015 Zizalith (ZIZALITH 266; Grass/Water; 72 in, 142 lb).
No species, palette, stats, types, native armature or game logic edits.
Approved native normal/shiny RGB555 colors remain the authoritative palette
bank. Editable .blend includes the exact source color weights. JSON encodes
blended four-ink weights and raw native coordinates using same regional
skin binding as existing studio-authored families. All original panicle,
arm, foot, eye and HEAD owner assignments retained.
  
## Proposed desktop integration
Copy output/rice-family.json to crates/crystal-voxel-view/models/northstar_species/rice-family.json.
Add RICE Asset LazyLock in regional_mesh/starter_sculpts.rs in same pattern
as BUNTINGS; append selection matches!("riceling" | "reedraft" | "zizalith").
If not already present from the ant integration, add exact eye attachments:
"lid_0"=>EYES, "focus_0"=>EYES+1, "edge_0"=>EYES+2.
Replace the procedural geometry body of regional_mesh/forest.rs::rice with:

```rust
fn rice(m: &mut Model, name: &str) {
    let small = name == "riceling";
    let adult = name == "zizalith";
    m.eye_joints(HEAD, if adult { 50 } else { 42 }, 5);
    m.hinge(CREST, [if small { 5 } else { -5 }, 48, -8]);
    if !small {
        m.hinge(RIGHT_CREST, [5, 48, -8]);
    }
    super::starter_sculpts::append(m, name);
}
```

No duplicate old geometry, no force-rescale. Model::finish remains authoritative.
Native all eye and crest pivot calculations exactly as original. The walking
feet maintain floor y=0. The cloud script creates closed sculpted plank
surfaces, broad shaped leaf paddles, raised weave relief, seed grain and
folded suspended kernels. Adult has an authentic returned/inward turned
entry rim with dark recessed opening (not a flat decal).

## Verification
blender -b -t 3 --python-exit-code 1 -P build-rice-family.py  
Real evaluated Blender geometry, manifold edge incidence exactly two, positive
signed volume, nondegenerate triangles, finite unit normals, four pigment
weights semantically normalized, native topology equation, floor contact.
Six actual Studio renders and original reference contact sheet.
No native executable run in cloud; desktop should run targeted skin/preview
for all species normal/shiny, eye, arm, foot, crest, not a full campaign.
