# Original Minnesota haunted knit evolution sculptures

Editable Blender 4.5.17 source with separate named Mitwist, Mispair, Shawlter
collections. Authenticated Northstar 2603 portrait banks and native four-ink
palettes define the garment shapes and colors. Gold/blue wool roles remain
native normal/shiny palette weights, not baked RGB. Each mitten retains its
original independent animated eye and thumb-joint pivot; the shawl has only an
embroidered U-shaped fold, not a third face.

- Mitwist: 3 closed parts, 4,862 authored vertices, 9,712 triangles.
- Mispair: 6 closed parts, 9,724 authored vertices, 19,424 triangles.
- Shawlter: 11 closed parts, 16,042 authored vertices, 32,040 triangles.

Physical knitted loop relief, subtly shaded seams and ribs, rounded thumb
and cuff silhouettes, contrasting gold/blue cuffs, clean diagonal blue
course, and the final draping white cloth with blue woven diamond and gold
trim and three attached hanging tabs. Thin cloth shell is closed and retains
original hover motion and silhouette bounds. No additional face, props or
real-world organization marks. Studio-only animated-eye proxies appear solely
in CPU proof images, not in the editable anatomy source or native mesh.

Reference SHA-256 receipts from installed Northstar 2603:

- `gfx/pokemon/mitwist/front.png`: `d99521063ae6bcd463d427e67e3676989c5cb85212071dae78e04f0bc28e2b28`
- `gfx/pokemon/mitwist/back.png`: `b8e2208d0669c3f934c4b6a291434bacacf6d1018893a5df33325470658383d0`
- `gfx/pokemon/mispair/front.png`: `b09972c24f93404b86390d0f78c50eb95fe19f623cad4bc82d4ea53461f9d006`
- `gfx/pokemon/mispair/back.png`: `ebf93f926cc6312a9735a5218839faa4cae039da8b7de0bdf0f5207362b518d3`
- `gfx/pokemon/shawlter/front.png`: `80a2f7938706f6d012feeaf6544b8be4a39ea7b1eb10f67d22a66a68ba86e6d4`
- `gfx/pokemon/shawlter/back.png`: `069cccc697f696fabbad731ecd33d5df107f47b617bc21dec04383966fceacb4`

Rebuild from repository root (CPU front/rear and detailed textile proof):

```
blender -b --threads 4 --python tools/build-northstar-mittens.py -- target/mittens-family
```

Mesh audit validates finite vertices, unit normals, closed two-manifold edge
use, bounded native pigments, and stage-specific anatomy and joint ownership.
Native runtime screenshots remain the authoritative final game proof.
