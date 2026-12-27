# Original Owletch / Hollowl / Gloamowl cloud Blender models
Verified private source 225 bundle SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_325 OWLETCH runtime 576 (9 in, 3 lb), MN_326 HOLLOWL 577 (25 in,15 lb),
MN_327 GLOAMOWL 578 (43 in,39 lb). Original identity, typing, stats,
physical dimensions, palette, and existing native animations unchanged.
Actual modeled barred owl feather surfaces, two facial disks, layered
cheek/nape/mantle and short tail, separately articulated brows and hooked
beak, broad folded wings on earlier forms, genuinely separated ghost
branch wing feathers and four gripping digits on both feet.
 
## Proposed narrow desktop integration
Copy output/owl-family.json to crates/crystal-voxel-view/models/northstar_species/owl-family.json.
Add OWLS Asset LazyLock and selection matches!("owletch" | "hollowl" | "gloamowl")
in regional_mesh/starter_sculpts.rs. Dynamic original attachment mapping
"jaw"=>JAW, "brow_left"=>LEFT_BROW, "brow_right"=>RIGHT_BROW,
"lid_0"=>EYES, "focus_0"=>EYES+1, "edge_0"=>EYES+2 (already ant pass).
Replace regional_mesh/wings/birds.rs::owl old geometry with:

```rust
fn owl(m: &mut Model, name: &str) {
    let chick = name == "owletch";
    let ghost = name == "gloamowl";
    let y = if ghost { 59 } else { 69 };
    m.eye_joints(HEAD, y, if chick { 11 } else { 8 });
    m.jaw([0, y - 9, 33]); // exact bill helper anchor from original
    for (s, ear) in EARS {
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * 13, y + if chick { 14 } else { 10 }, 35]);
        if !chick {
            m.hinge(ear, [s * 12, y + 11, 4]);
        }
    }
    super::super::starter_sculpts::append(m, name);
}
```

Wing/wing tip and feet owners remain the original source's default pivots,
no added hinges, exact original raw source wing span. Native Model::finish
authoritative scale and normalized weights unchanged; no new gameplay code.
Palette interpolation weights are exported, studio material not used in game.

## Reproduce
blender -b -t 3 --python-exit-code 1 -P build-owl-family.py
All evaluated native part topology verified closed edge incidence two,
positive signed volumes, exact sphere topology triangle equation, unit
normals, normalized pigment weights, no nondegenerate failures. Studio
renders use these exact meshes. Native executable not run in cloud; desktop
focused species normal/shiny, eye/ear/jaw, folded wings, flying wings and
feet motion tests, no full campaign.
