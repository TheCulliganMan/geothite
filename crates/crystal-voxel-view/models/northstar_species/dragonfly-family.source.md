# Original Skimnymph / Rimefoil — native ice-running dragonfly models
Verified private 225 original source SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_342 SKIMNYMPH runtime593, 11in 6.5lb; MN_343 RIMEFOIL runtime594,
39in 37lb. Ice/Dragon, existing original identity, palettes, stats,
physical dimensions, game logic unchanged. Compact juvenile paddle-wing
dragonfly becomes mature taut white foil-wing adult, distinct compound
eye facets, articulated head ice crests, four true membrane foil surfaces
with spar/cross veins, segmented narrow arched boom abdomen, six
articulated blade-edge runner feet. Original green/cyan and blue/purple
native pigment bank, true palette weights not Studio colors.

## Narrow desktop integration
Copy output/dragonfly-family.json to crates/crystal-voxel-view/models/northstar_species/dragonfly-family.json.
Add DRAGONFLIES Asset LazyLock and matches!("skimnymph" | "rimefoil")
selection in regional_mesh/starter_sculpts.rs. Existing dynamic ant
mapping jaw/brow_left/right/lid_0/focus_0/edge_0 applies.
Replace regional_mesh/wings/insects.rs::dragonfly old procedural geometry:

```rust
pub(super) fn dragonfly(m: &mut Model, name: &str) {
    m.eye_joints(HEAD, 37, 9);
    m.jaw([0, 29, 29]);
    for (s, crest) in EARS {
        m.hinge(crest, [s * 3, 40, 18]);
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * 14, 46, 32]);
    }
    super::super::starter_sculpts::append(m, name);
}
```

Exact native dynamic track and pivots. Original wings on arm for juvenile
and tip for adult, original default wing/feet joints preserved, no added
hinges. Six native tripod-owned feet and original ice runner pads.
Native Model::finish authoritative original scaling. Raw rest y0.
 
## Verification
blender -b -t 3 --python-exit-code 1 -P build-dragonfly-family.py
Actual evaluated Blender meshes, every edge incidence two, closed
sphere-topology triangle contract, positive volumes, finite unit
normals, nondegenerate faces, valid native pigments, ≤16,500 source verts.
Four real Studio images from exact meshes. Native executable not run in
cloud; desktop focused actual model normal/shiny, face, foil flight,
leg/ice running animation tests. No full campaign.

## Adult Rimefoil broad membrane correction
Exact F155 original features four broad pale ice sails with dark leading edges. Actual native gallery 210 rendered four narrow mostly edge-on paddles, especially at the actual oblique camera. Four organic wider swept sails now have upper/lower blade planes rotated 40/72 degrees in opposite directions and real two-sided dark edge and spar/crossveins. Double-sided physical area per membrane rose 4,092–4,600 to 7,242–7,287 native square units; worst oblique projected surface area 762 to 2,170, both sides. Four existing source wing roots/tip joints unchanged, all other Rimefoil records exact and Skimnymph byte-identical. Same 61 parts / 16,352 vertices, width about186 vs184, height92.37 vs91.47, ground and z extents unchanged. Strict Blender manifold/winding/normal/4-ink tests pass. CPU source front/rear/side proof; actual native capture pending.
