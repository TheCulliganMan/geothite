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
