# Multi-angle impostors for Northstar forests

**Recommendation** — Keep the current 3D trees for this camera change. Try a
single dense spruce crown at the far side of a clearing first. A small, sharp
outline against water will expose a bad transition quickly. Keep nearby trees,
ferns, bare twigs, actors and route signs in 3D. This is a proposed comparison.
The current renderer has no new sprite stage.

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

## Where it fits

[Forest instances](../crates/crystal-voxel-view/src/forest_instances.rs)
already share geometry across placements. [Tree detail selection](../crates/crystal-voxel-view/src/occluder_fade/tree_lod.rs)
switches eligible trees to a simpler mesh below 25% of viewport height and
restores full detail at 30%. That is 200 and 240 pixels in an 800-pixel
frame. A tree that large still needs convincing depth and wind.

| Screen presence | Proposed draw |
| --- | --- |
| Near the player, revealing the player, or fading | Keep the existing full mesh and reveal behavior. |
| Middle distance | Keep the existing shared simplified mesh where available. |
| Small, distant, dense spruce | Try the impostor below 7% of frame height and restore the mesh at 9% (56 and 72 pixels at 800p). Start with those thresholds only as an experiment. |

Count eligible visible crowns first. If the normal orbit rarely reaches that
last band, stop there. Impostors cannot cover missing ground or extend the
[loaded terrain boundary](../crates/crystal-voxel-view/src/camera/northstar.rs).

## Smallest useful comparison

1. Bake one shared prototype in its rest pose with a fixed pivot and bounds.
   Keep the trunk in 3D and exclude it from the crown capture. Store unlit
   color and coverage, plus local normals and depth. Give each view padded,
   coverage-preserving mip levels to keep distant needles from disappearing.
   Never bake per placement, per turn or while entering 3D.
2. Use the direction from each crown to the eye in that tree's local space,
   including its rotation and scale. Even at a fixed pitch, trees near the top
   and bottom of the screen have different elevation angles. Compare three-view
   blending alone with a single depth correction per view if tips appear doubled.
   Apply the scene's lighting, season and wind once. Keep the existing simplified
   mesh for shadow casting during the comparison so shadows stay fixed as the
   camera turns. Include that cost.
3. Handle the switch between geometry and images separately from the blend
   between angles. Use distinct enter and return thresholds to prevent repeated
   swaps. If a single switch pops, try a short complementary dither on the two
   draws only during the change. Inspect for sparkling against water.
   [Godot's visibility guide](https://docs.godotengine.org/en/stable/tutorials/3d/visibility_ranges.html)
   explains the trade between hysteresis, fading and visible dither noise.
4. Compare the same tree at fixed time and weather through a slow full turn,
   including the wraparound, and across both distance thresholds. Reject
   floating crowns, doubled outlines, color jumps, moving shadows or any
   change to collision and cutaways. Compare against the current simplified
   mesh on Apple Silicon using GPU frame time, memory, first-view delay and
   overdraw. Fewer triangles alone cannot establish a win.

## Texture budget

An 8 × 8 trial with 96 × 96 pixels per view and two uncompressed RGBA8
textures costs 4.5 MiB per prototype before mipmaps, about 6 MiB with a
full mip chain, excluding padding. Northstar has 12 shape and height variants
per Minnesota tree family. Giving each a unique pair would cost about 72 MiB
per family. Start with one shared pair and check the silhouette before sharing
between height variants. A separate texture per tree would defeat instancing.
