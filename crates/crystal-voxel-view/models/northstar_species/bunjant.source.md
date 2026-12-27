# Original legendary Bunjant living-wood giant

Editable Blender 4.5.17 source plus evaluated native closed geometry. 50
independent anatomical parts, 15,982 authored vertices and 31,764 triangles.
The original Northstar 2603 front and back portraits establish its large
living bark body, green moss beard and shoulder cloak, five broken stump
crown prongs, oversized root fists and planted root feet. Broad moss shading
follows longitudinal physically carved bark flutes; normal/shiny native
four-ink pigment coverage only, no baked alternate colors or props.

Canonical native arm hinges at ±23,54,1 and fist pivots at ±43,37,10,
original two side crest owners, head, body and two feet are retained.
Native animated eye and brow surfaces remain in the renderer; CPU studio
proofs use temporary illustrative eye/brow proxies which are absent from
both the editable source and evaluated native JSON. Source extents are
approximately [-64,63] × [0,113] × [-32,28] in native units, preserving the
original large legendary scale.

Authorized source reference file SHA-256 receipts:

- `gfx/pokemon/bunjant/front.png`: `5b878dbf94b798b42b009c7d1c196f183ebdb3c8a0a98fa5bf02ef6886da3d00`
- `gfx/pokemon/bunjant/back.png`: `96a4f953d7b0dd580e989a7d254211c66dcb63356b3a4dfc04fe9f19b512c2e3`

Rebuild from repository root:

```
blender -b --threads 4 --python tools/build-northstar-bunjant.py -- target/bunjant
```

Closed manifold topology, finite/unit normals, bounded pigment proportions,
native owner and canonical hinge regression tests are included. Studio CPU
front/rear proofs are source review; actual native renders remain the final
visual gameplay authority.
