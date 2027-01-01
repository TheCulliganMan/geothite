# Distant trees and buildings in Northstar

The native 3D renderer uses a shared multi-angle image for small, opaque
trees and building shells. Nearby scenery keeps its modeled geometry.
The image is generated locally from the same model and season as the field.
It does not extend the loaded map or change which tiles are walkable.

## How the image follows a turn

[Ryan Brucks describes octahedral impostors](https://shaderbits.com/blog/octahedral-impostors/).
Imagine taking pictures of the same tree from points on a dome. Octahedral
mapping lays those directions out in a square texture. As the camera moves,
the viewing direction lands inside a triangle of three sample directions.
The shader projects the three images onto one camera-facing surface and
weights them by that position. A nearest-image lookup alone would visibly
snap between branch arrangements during a slow turn.

[Epic's Impostor Baker](https://dev.epicgames.com/documentation/en-us/unreal-engine/impostor-baker-plugin-in-unreal-engine)
documents upper-hemisphere trees in Fortnite Battle Royale with Nanite
disabled. Epic describes 12 × 12 views for typical distant foliage and offers
several depth correction modes. This is a documented example of the technique.
I found no primary source for GTA VI's exact sampling or switching algorithm.
The [GTA VI rendering breakdown](https://justcompiled.dev/videos/gta-6-rendering/)
explicitly describes its analysis as speculative.

## When the renderer changes detail

[Tree detail selection](../crates/crystal-voxel-view/src/occluder_fade/tree_lod.rs)
measures the projected height of the original bounds. The final level reuses
that measurement for trees with a simplified crown. Different thresholds
on the way in and out keep small camera movements from toggling the model.

| Geometry | Switch to lower detail | Restore higher detail |
| --- | ---: | ---: |
| Full tree to shared simplified tree, when available | Below 25% | At 30% |
| Tree to image | Below 10.5% | At 13% |
| Building shell to image | Below 14.5% | At 17% |

[Selection and cache](../crates/crystal-voxel-view/src/occluder_fade/distant.rs)
use the opaque part of a prepared cutaway group with at least 256 triangles.
Actor models, signs, facade overlays and collision keep their own geometry.
A player reveal, fade or blocked sight line restores the model. Each placement
keeps its original bounds and transform. The separate mesh and image levels
switch discretely. The three-angle blend happens within the image level.

## Texture budget

The [background baker](../crates/crystal-voxel-view/src/occluder_fade/distant/bake.rs)
makes a 9 × 9 grid of upper-hemisphere views. A single RGBA8 atlas stacks
linear color and coverage above the local normals and depth. Each tree
view is 96 × 96 pixels and each building view is 128 × 128. The atlas costs
5.70 MiB per tree prototype or 10.13 MiB per building prototype before
driver overhead. Instances of a shared prototype reuse the same atlas,
mesh and material. Up to two jobs can run at once. The cache holds up to
24 live prototypes and drops entries when the source is no longer in use.
Other objects keep their existing geometry while waiting for a slot.

The [surface shader](../crates/crystal-voxel-view/src/voxel_surface.wesl)
corrects each sample once using depth, combines the three neighboring
directions, and writes surface depth. The shadow pass uses one view.
A smaller triangle count alone does not establish a frame time improvement.
