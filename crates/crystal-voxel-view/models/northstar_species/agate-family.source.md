# Original Lake Superior agate evolution sculptures

Editable Blender 4.5.17 source, three separately named collections. The source
uses the installed Northstar 2603 portrait identity and exact four-ink normal
palette. Its evaluated geometry retains the original active native face, gaze,
chin and final visor, with original body/head/arm/foot/crest ownership. Source
normal/shiny pigments remain runtime palette weights. No studio facial proxies
are exported into editable source or evaluated game meshes.

- Agatot: 7 closed parts, 4,226 vertices, 8,424 triangles.
- Bandrake: 21 closed parts, 11,566 vertices, 23,048 triangles.
- Fortigard: 22 closed parts, 14,990 vertices, 29,892 triangles.

The polished agate courses use physically tilted mesh parallels and continuous
vertex-domain pigments wrapping both directions; no sticker/decal or arbitrary
new hues. Bandrake has its longer quadrupedal torso and attached slate nodules.
Fortigard has two distinct shaped cut faces with a broad dark rear crystal core
(1,711 dark-dominant vertices vs 880 on front) and two flowing white front bands.
Its original visor, shoulder minerals, striped arms, slate fists and grounded
boots remain recognizable.

Authorized source reference file SHA-256 receipts:

- `gfx/pokemon/agatot/front.png`: `1d068339d653bf67f39dc104b2c6d56f6e727c9a59e5e26bd7b6478c0e94fede`
- `gfx/pokemon/agatot/back.png`: `885cf2c7b14f5b340a261ffa670ad1b03679120e401507a924b003145e26e4be`
- `gfx/pokemon/bandrake/front.png`: `60e5256f5ace25ef77d62372463a1fd7bd1e9d0d87f505f60f39e5384340fe0b`
- `gfx/pokemon/bandrake/back.png`: `90df1313cad3b0fe7dd8ba327bef21ee3329e004b0b2febc7b50fc8e9b483379`
- `gfx/pokemon/fortigard/front.png`: `42ee230f47699375e16564ea66ffd71ce720bf845f531c1320ac855de11b7309`
- `gfx/pokemon/fortigard/back.png`: `b22829482617e48078d4af725239e94c1fd825796177922d4a0bfe9fcc9e8530`

Rebuild from repository root:

```
blender -b --threads 4 --python tools/build-northstar-agates.py -- target/agate-family
```

The native evaluator checks closed two-manifold topology, unit normals,
finite vertices, bounded four-ink proportions, and stage-specific owners.
Studio CPU front/rear images deliberately use temporary native-face proxies;
actual in-engine screenshots are the authoritative final game view.
