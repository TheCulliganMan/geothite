# Original painted lure family cloud Blender source
Verified private 225 species input bundle SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_044 TROLLURE runtime 295 (32 in, 64 lb); MN_318 CRAPPELLER runtime 569
(48 in, 112 lb). Steel/Water; no species metadata, palette, type/gameplay
or animation changes. Jiglet remains existing original geometry.
Normal pigment RGB and shiny RGB555 are authoritative from installed species
palettes. Geometry JSON contains only native white/light/dark weights,
black residual. Original palette on editable mesh Studio color attribute.
  
## Desktop integration
Copy output/lure-family.json to crates/crystal-voxel-view/models/northstar_species/lure-family.json.
Add LURES LazyLock Asset and selection matches!("trollure" | "crappeller")
in regional_mesh/starter_sculpts.rs exactly same existing pattern.
Required original attachment lookup "jaw" => JAW, "lid_0" => EYES,
"focus_0" => EYES+1, "edge_0" => EYES+2 (already present if ant integrated).
In regional_mesh/aquatic/fish.rs::lure add this early branch, before current
procedural construction (leave stage 1 original unchanged):

```rust
if stage > 1 {
    let species = if stage == 2 { "trollure" } else { "crappeller" };
    m.eye_joints(HEAD, 46, 8);
    m.jaw([0, 35, 30]);
    // original fin() hinge = root.lerp(tip,0.24).round()
    for (s, joint) in FINS {
        let x = if stage == 2 { 21 } else { 23 };
        let y = if stage == 2 { 35 } else { 34 };
        m.hinge(joint, [s*x, y, 3]);
    }
    m.hinge(CREST, [0, 58, 3]);
    m.tail_pivots([4, 42, -19], [32, 45, -49]);
    super::super::starter_sculpts::append(m, species);
    return;
}
```

The explicit hinges and tail pivots match exact source. Native Model::finish
normalizes hovering bounds and physical game scale; no artificial floor or
scale override. Original pectoral articulation, eye tracks, jaw, swivel and
hook motion remain. Runtime part owners are exactly those already used.
No unrelated source changes. Studio preview uses painted chitin/enamel
material to show true metallic-looking dimensional highlights; game colors
are native palette interpolation.

## Verify
blender -b -t 3 --python-exit-code 1 -P build-lure-family.py
Exact Blender evaluated mesh export; manifold edges two, closed sphere
topology triangle contract, positive volumes, nondegenerate tri, unit
normals, normalized pigments. Crown spoon, curved stamping, split eyelet,
two/three separate curved hook tines/returns, native stage-specific jaw and
fin ownership. Actual studio front/rear views included. Native executable not
run cloud-side; desktop should target skin build, normal/shiny, swimming,
attack, crest/spinner pivot, tail and hook sweep, eye and jaw.
