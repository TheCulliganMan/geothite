# Northstar authored architecture

Rochester Mobility Lab: original editable Blender 4.5 file, true dimensional
12 x 8 source-cell lot (actual native warped entry at x=7, south edge).
All meshes/materials authored locally; no downloaded geometry or textures.

- `mobility-lab.blend` contains the complete editable building and separate
  studio collection. The GLB contains ONLY model collection geometry.
- `mobility-lab-preview.png` is the actual Blender Eevee authoring render,
  not a screenshot of the game.
- Canonical runtime asset: `crates/crystal-voxel-view/models/northstar_architecture/mobility-lab.glb`.
- Rebuild from source: `blender -b -P tools/build-northstar-mobility-lab.py -- <glb> <preview.png> <editable.blend>`
- Native runtime authenticates the asset bounds and fits its smooth corner
  normals and authored materials to the existing source footprint. Existing
  glass/stone/scenery shader domains and snow roof treatment are used in
  the live field renderer; the GLB retains its full PBR materials for authoring.
  No new gameplay collision, entrance, actor, or warp coordinates are added.

## Minneapolis medical technology family

- Pulse Lab: actual 16x8 source footprint, x=11 south entry, asymmetric
  glass circulation tower, copper circular canopy, standing-seam roof and
  genuine entrance sash, not a recolor of Rochester.
- Device Works: same 16x8 source footprint, x=11 south entry; three
  physically modeled north-light manufacturing shed roofs, cleanroom
  insulated steel siding, distinct glass reception and actual paired doors.
- `pulse-lab.blend`, `device-lab.blend` and the paired previews are editable
  authoring assets and actual rendered Blender previews. Repeated mullion,
  trim, HVAC and panel primitives share native linked meshes: Pulse 420
  nodes/122 unique GLB meshes; Device 278 nodes/90 unique GLB meshes.
- Rebuild using `blender -b -P tools/build-northstar-minneapolis-campus.py -- pulse|device <glb> <preview.png> <editable.blend>`.
- GLBs are compiled through the same canonical binary model pipeline as
  Mobility. The native decoder authenticates unchanged exact plot and
  entrance dimensions, with independent model caches for all three.
