# Original Loomlet / Inverveil — Superior mirage native Blender family
Verified private 225 species source SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_174 LOOMLET runtime425, 18in 3.5lb; MN_175 INVERVEIL runtime426,
62in 15lb. Original typing, game identity, physical dimensions and palettes
unchanged. True two-level optical inversion: displaced faceted reflected
face with slanted spectral gaze, thin wavy refraction link and small
separate dark lower body. Adult three stepped reflected strata, dark
undersides, broad lower curled current arms, exact native joint anchors.
Original native pigments interpolated, no external model or baked Studio
RGB, no unrelated Kettlurk geometry changes.

## Narrow desktop integration
Copy output/mirage-family.json to crates/crystal-voxel-view/models/northstar_species/mirage-family.json.
Add MIRAGES Asset LazyLock and matches!("loomlet" | "inverveil") selection
in regional_mesh/starter_sculpts.rs. Existing ant dynamic eye/brow keys apply.
Replace regional_mesh/forest/sky.rs::mirage while preserving distinct
Kettlurk route:

```rust
pub(super) fn mirage(m: &mut Model, name: &str) {
    if name == "kettlurk" {
        kettlurk(m);
        return;
    }
    let upper = name == "inverveil";
    m.eye_joints(HEAD, 78, 5);
    if upper {
        for (s, arm, tip, _, _) in SIDES {
            let brow = if s < 0 {
                crate::regional_species::LEFT_BROW
            } else {
                crate::regional_species::RIGHT_BROW
            };
            m.hinge(brow, [s*11, 84, 13]);
            m.hinge(arm, [s*12, 20, -3]);
            m.hinge(tip, [s*34, 21, 2]);
        }
    }
    super::super::starter_sculpts::append(m, name);
}
```

Original exact eye and adult brow/low arm/wrist pivots; crest/foot
default native joints retained, no jaw originally. Model::finish remains
native authoritative scale and resting minimum y.
 
## Verification
blender -b -t 3 --python-exit-code 1 -P build-mirage-family.py
All evaluated closed parts manifold, positive volumes, unit normals,
nondegenerate triangles, native topology equality, normalized pigments,
≤16,500 source verts. Actual two angles each species, original front/rear
source reference, editable Blender model. Native executable not run in
cloud; desktop targeted native normal/shiny eyes/crests/current arms and
rest motion, no full campaign.
