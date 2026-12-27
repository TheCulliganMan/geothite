# Original Bitterry — native berry shrub creature
Verified private original source 225 bundle SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_328 BITTERRY runtime579, 24in 21lb, standalone native lineage.
Original identity, native types/learnsets/stats, normal and shiny
palettes/physical height and gameplay unchanged. Living low woody shrub
conceals stern face beneath exactly five large original glossy
bright warning berries with actual calyx leaves and attached supporting
petioles, broad layered serrated leaf fans, planted root feet. Actual
original plant anatomy, no food/container/model replacement. Native
white/light/dark weights with black remainder.

## Native integration
Copy output/bitterry.json to crates/crystal-voxel-view/models/northstar_species/bitterry.json.
Add BITTERRY Asset LazyLock and species == "bitterry" selection in
regional_mesh/starter_sculpts.rs. Existing eye and jaw key mapping applies.
In regional_mesh/forest.rs::fruit add an early branch **before**
existing tree / sour logic, leaving Crispip and Cidermaw untouched:

```rust
if name == "bitterry" {
    m.eye_joints(HEAD, 31, 7);
    m.jaw([0, 24, 19]);
    super::starter_sculpts::append(m, name);
    return;
}
```

Original exact native tree eye track and jaw helper pivot. Original default
crest, arm, foot pivots unchanged. Five fruits and calyx/petioles on CREST
owner, broad original arms/leaf fans, default foot owner and exact y0.
Native Model::finish authoritative source scale. Existing apples completely
untouched. No duplicate geometry, no changes to gameplay.

## Verification
blender -b -t 3 --python-exit-code 1 -P build-bitterry.py
Actual evaluated Blender mesh, all parts closed manifold edges exactly two,
positive signed volume, exact native topology contract, finite unit
normals, valid original normalized palette weights, nondegenerate faces,
≤16,500 source vertices and native raw floor y=0. Actual front/rear
Studio render. Native executable not run cloud-side; desktop focused native
normal/shiny, crest fruit bob, leaf arms, eyes and walking, no full campaign.
