# Original Rustlebee / Patchebee / Rivetqueen native Blender family
Verified private 225-source bundle SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_022 RUSTLEBEE runtime273, 9in 5lb; MN_023 PATCHEBEE runtime274,
24in 26lb; MN_024 RIVETQUEEN runtime275, 44in 95lb. Existing native
types, identity, stats, palette, gameplay and physical dimensions unchanged.
True continuous striped ripe patch bee abdomen, hairy worker mantle,
increasing repair wax plates/raised rivets and forelimb shields, queen
crown, actual articulated four veined wings, six ground-contact legs.
Exact original native pigments, no external models or baked studio colors.

## Proposed narrow integration
Copy output/bee-family.json to crates/crystal-voxel-view/models/northstar_species/bee-family.json.
Add BEES Asset LazyLock and matches!("rustlebee" | "patchebee" | "rivetqueen")
selector in regional_mesh/starter_sculpts.rs. Existing ant dynamic joints apply.
Replace regional_mesh/wings/insects.rs::bee with:

```rust
pub(super) fn bee(m: &mut Model, name: &str) {
    let worker = name == "rustlebee";
    let queen = name == "rivetqueen";
    let span = if queen { 78 } else if worker { 57 } else { 65 };
    m.eye_joints(HEAD, 61, 7);
    m.jaw([0, 48, 42]);
    for (s, ear) in EARS {
        m.hinge(ear, [s * 7, 72, 28]);
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * 10, if worker { 71 } else { 69 }, 44]);
    }
    for (s, arm, tip) in WINGS {
        m.hinge(arm, [s * 12, 48, 2]);
        m.hinge(tip, [s * span * 2 / 3, 63, -14]);
    }
    super::super::starter_sculpts::append(m, name);
}
```

All exact original feelers, wing/wing-tip, eye, jaw, brow pivots and
six-legged native tripod ownership preserved. Original forelimb wax shield
parts on BODY owner; no rig invention. Native Model::finish normalizes
authoritative original source dimensions. Raw contact y=0 across all.

## Verification
blender -b -t 3 --python-exit-code 1 -P build-bee-family.py
All source members ≤16,500 evaluated vertices, exact closed sphere-topology
triangle rule, every edge twice, finite unit normals, nondegenerate
triangles, positive volume, normalized pigment weights. Actual front/rear
studio views of exact exported model. Native executable not run on cloud;
desktop focused actual normal/shiny, wings flight, face/brow, jaw/antenna
and gait. No full playthrough.


## Rivetqueen plate refinement

The queen-only finishing step in `tools/rivetqueen_plates.py` is applied
to the original evaluated mesh and the editable Blender preview. Broader
faceted steel cheek, side and forelimb plates with red inset chamfers,
silver crown/visor, dark club antennae and cool white wings match the
packed original front and back. No parts are added or removed; eye,
jaw, wing-tip, all six leg positions and species bounds stay exact.
Rustlebee and Patchebee records are unmodified. Source projection is
not a substitute for final native battle acceptance.
