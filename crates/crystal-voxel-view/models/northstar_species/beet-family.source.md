# Original Zapsap / Tapacitor / Beetynamo — studio native art
Original verified source bundle SHA256 6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_218 ZAPSAP 469 (8 in, 7 lb); MN_219 TAPACITOR 470 (30 in, 58 lb);
MN_220 BEETYNAMO 471 (66 in, 245 lb). All native Electric/Grass identity,
statistics, progression and original palettes preserved. Root anatomy and
explicitly hollow final adult root ring. This is real Blender-model geometry,
not image-to-mesh. Native JSON uses normalized white/light/dark/black
interpolation same as original; Studio material is for proof only.
 
## Proposed narrow desktop integration
Copy output/beet-family.json to crates/crystal-voxel-view/models/northstar_species/beet-family.json.
Add BEETS Asset LazyLock and species selection matches!("zapsap" | "tapacitor" | "beetynamo")
in existing regional_mesh/starter_sculpts.rs. Dynamic attachments
"lid_0" => EYES, "focus_0" => EYES+1, "edge_0" => EYES+2, already in ant pass.
Existing arm, tip, crest and foot attachments unchanged.
Replace regional_mesh/forest.rs::beet function with

```rust
fn beet(m: &mut Model, name: &str) {
    if name == "beetynamo" {
        m.eye_joints(HEAD, 65, 4);
    } else {
        m.eye_joints(HEAD, 43, 6);
    }
    super::starter_sculpts::append(m, name);
}
```

Original beet does not establish specific crest/arm/foot hinges; default
native rig remains authoritative. No added pivots/geometry duplication or
manual normalization. Root contact raw bounds are normalized by native
Model::finish as before. Hollow adult ring is two independent continuous
closed root arches with lower bridge/head, not torus unsupported by native
closed topology contract; central negative space remains genuine.
 
## Verification
blender -b -t 3 --python-exit-code 1 -P build-beet-family.py
Actual evaluated Blender mesh export. Verify all edge incidence 2, positive
volume, finite unit normals, nondegenerate triangles, exact triangle
sphere-topology contract, original palette weights.
Native executable not run in cloud; desktop targeted preview tests for the
real model/skin, blink, leaf/arm/foot animation and actual see-through root
ring should verify each species normal/shiny. No full campaign.

## Juvenile original artwork revision
Zapsap alone now has two broad, rounded spoon-shaped leaf blades with dark
midveins, a paler root and taller white orbital windows. The original crest
owners, stem attachment, feet, eye owners, neutral bounds and mesh budget
remain unchanged. All 69 evolved source parts are unchanged. Reproduce the
editable mesh and evaluated JSON using the canonical build-beet-family.py
with an isolated output directory and --mesh-only; targeted native source
geometry checks are not a substitute for actual battle motion capture.

## Mature root and crown refinement
The exact packed adult is an open root ring with a small crooked crown
sprout. The two existing root arch parts now retain their end attachments
but open farther laterally across the midspan, and a shallower inner
throat keeps the cavity legible in real oblique projections. Six mature
leaf fronds were thinned and lower layers lifted/swept back with their
matching stalks. One small actual folded sprout is appended on the
existing crest-right owner, inside the prior whole-model extent. All
original anatomy record ordering, eyes, roots, feet and hinges retained.
Both preceding life stages remain exact. Actual native gameplay review
pending; source tests check real bounded projection through the opening.

## Exact0787 native side-view leaf canopy revision

Native controlled Beetynamo pairing (model-state evidence, not an
approved natural encounter arena) exposed narrow, overlapping bat-like
leaf shapes and a spherical yellow head. All six mature dark-purple
fronds now have broad, individually directed, physically folded and
scalloped surfaces, with real raised veins and three distinct splayed
depth planes. Each stalk is rooted using its own leaf's actual opposed
surface coordinates. The crown is a tapered growing root with original
bright cheek glint; its eye mesh and root supports remain unchanged.
Original global and head bounds and every skin owner remain exact,
as do both earlier evolutionary stages. All six mature stalks retain
at least 95 actual closed-volume contacts with their parent fronds.
Existing actual oblique clear-root aperture guard and added broad leaf,
rooted stalk and exact envelope guard pass. CPU neutral source
comparison only; native visible pose and motion must be reviewed.
