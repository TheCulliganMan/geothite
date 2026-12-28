# Original Minnesota branch-marten evolution

Editable Blender 4.5.17 source, separate named Crookit and Crookveil collections.
Each has 30 closed anatomical parts, 13,164 authored vertices and 26,208
triangles. Original native bound gait, four paws, brush pivot, animated eyes,
nose, jaw and whiskers remain unchanged. Pigments are native four-ink coverage
for normal/shiny palettes, not baked RGB. Studio-only eye/nose proxies appear
in CPU renders only; editable source and evaluated native meshes contain the
actual authored anatomy, not the proxies.

The orange juvenile has a round head and ears, broad dark shoulder/haunch
pigment marks extending over the raised back, two visible dark tapered dorsal crests, pale cheek and separate rounded twin fork-tail lobes with dark genuine terminal pelt patches. The juvenile shape retains the exact former neutral bounds and native brush root. The
mature navy-purple stage is longer and has a low sharply angled skull,
slender hindquarters, sharp ears, pointed fork-tail branches and two sculpted
swept dorsal fur crests. Native source extent about 122→147 depth units,
99→107 height units. No invented extra motifs or colors.

Reference SHA-256 receipts from installed Northstar 2603:

- `gfx/pokemon/crookit/front.png`: `23be47c4ba4cc92253c6fb141ea07755d870e5230fd7c8aca61a8387d9355ca5`
- `gfx/pokemon/crookit/back.png`: `1478c9c4e1afc5fcad87e5d46546f5e1d6c87f3e3e202470bd55be913c5e41f9`
- `gfx/pokemon/crookveil/front.png`: `e719a649ec916266eed4e2ac09388c228cbd8ac83abc2711e890f543a1aae827`
- `gfx/pokemon/crookveil/back.png`: `3cab8110abe817abfe3a48a060d29820d576985289f6d0a7ab260fc6116c6b9b`

Rebuild from repository root:

```
blender -b --threads 4 --python tools/build-northstar-crook.py -- target/crook-family
```

Offline source audit validates finite/unit normals, closed two-manifold edges,
bounded pigments and stage-specific anatomy/owner/extents. CPU front/rear
studio previews are source review; actual native gameplay screenshots provide
final visual verification.
