# Castorock / Castoroar original regional sculpts

Authored with Blender 4.5.17 from the installed Northstar 2603 portrait bank.
The editable source contains separate original collections, with local mesh
coordinates and studio-only side-by-side transforms. Evaluated runtime data
contains 38 closed anatomical parts per creature, 14,620 vertices and 29,088
triangles each. No studio eye proxies are in the `.blend` or runtime JSON.
Original native eyes, brow, nose, articulated chin, brush and four feet retain
their original joint identities and motion. Normal/shiny colors derive only
from native four-ink weights; previews use the original normal palette.

Native reference files (SHA-256):

- `gfx/pokemon/castorock/front.png`: `ccabac432ddf6b1288af07d3e5e816f0ce8d9dc364a3acecb9e9f08e2031602b`
- `gfx/pokemon/castorock/back.png`: `4b85d8cf921bea7f72e33fcb04e4e375358b8300a790ef7a5d1b6cc04cc95598`
- `gfx/pokemon/castoroar/front.png`: `ef15928bbbf587894671fd80021198b2dd65594115fc3cbe8571a3c19cb4fc06`
- `gfx/pokemon/castoroar/back.png`: `4c24f966be21fa1a84390ecc4ad9f3313b07931c0911a0f2692b9bce6037e50d`

The 3D sculpts retain paired long chisel incisors, asymmetric flat stone-scaled
paddle, low four-foot fossil anatomy, six broad overlapping dorsal shields and
three weathered centerline ridge blocks. The older stage has broader shoulders,
taller more angular ridges, larger paddle and longer incisors, matching both
portrait directions and native identity; no invented dam equipment or extra
colors. The final source audit verifies finite vertices, unit normals, closed
manifold edge usage, bounded pigment sums, and preserved original height scale.

Rebuild and CPU front/rear studio proofs:

```
blender -b --threads 4 --python tools/build-northstar-beavers.py -- target/beaver-family
```

The CPU proofs include labelled studio approximations of the retained animated
eyes and nose only. Native runtime screenshots are the authoritative gameplay
verification, not these studio images.

Castoroar's exposed shield surfaces now have actual recessed transverse mineral
faults and contrasted pale slate planes; the four angular palms and twelve
stone toes retain their exact native sole and joint owners. The incisors have
a weathered chisel flank with a subtle shallow mineral notch, preserving the
original terminal tip and head bounds. Castorock is byte-for-byte unchanged.
