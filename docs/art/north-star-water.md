# North Star water at field zoom

The red canoe at Layered Fen is the reference. The first readable mark
should be a dark trough with a short lit face on the paddle side. The next
one should be downstream of the blade's entry. A turn must leave the old
marks in the water. Pause the source clock and they should stop spreading.

## The path through the renderer

* `mesh/outdoor_water.rs` supplies the existing surface. `water_surface.rs`
  fits it to shore, rock feet, bridges and fishing piers. Contact distance
  in R controls wetness. G measures distance from land so the foot of a
  pier can reflect over deep water. Missing cells block the stencil.
* Previously the general water code saw a single swimmer position. The
  canoe also carried a pair of bright wake strips and a paddle ripple on
  its own model. That second drawing moved through turns with the hull
  and had no knowledge of the bank. Large publications could exceed the
  grid budget and lose the interaction entirely.
* `new_bark_actors/canoe/contact.rs` now uses the same eased foot, yaw,
  paddle, roll, lift and waterline as the model. The last fraction of
  travel eases into the published foot. No prediction changes the player
  tile. `water_ripples/canoe.rs` samples the swept hull shoulders and the
  narrowing stern separately. Submerged length and motion relative to
  the hull and current weight the blade pressure. The immediate lip
  requires an immersed blade above a wet sample. The surface owns the
  remaining trail, even when the blade is out of the water.
* `sync_cave_water_phases` gathers the motion between source updates.
  The fixed stencil advances only with the authenticated pool clock.
  Releasing a stroke leaves a turning pair of pressure lobes in the
  field. Transfers, reduced motion and discontinuities drop the pending
  path. Overlapping wet samples retain both heights, vertical velocity
  and remaining curls across a reciprocal map connection. The same
  coordinate shift keeps the wind pattern registered.
* `voxel_surface.wesl` reads the two heights from BA with the source
  blend, uses the gradient to bend the reflected sky and lights opposite
  faces of the ripple differently. Shallow reflections admit more of the
  refracted bed. Sunlight, cloud, rain and night exposure use the existing
  scene light and palette. All of this is presentation state.

## Choices from the references

[John Wigg's Planet Coaster 2 water](https://www.gamedeveloper.com/programming/deep-dive-crafting-detailed-and-dynamic-water-in-planet-coaster-2) carries body displacement
and horizontal velocity through an evolving fluid grid. The old wave
stencil already had vertical velocity. Adding a horizontal vector to
every sample would cost another 288 KiB at the new maximum, before
advection buffers or a pressure solve. Four small drifting, decaying
blade releases and signed pushes provide the brief local rotation the
camera can resolve. They cannot transport debris or simulate a hydraulic
jump. A dry center or a blocked pressure pair suppresses the push.

[Jeschke and Wojtan's dispersive shallow water](https://visualcomputing.ist.ac.at/publications/2023/GSWSDSW/) separates bulk
transport from frequency-dependent wave travel. Their bank interaction is
the useful visual reference here. A wet neighbor stencil reflects the
wake from the fitted bank while directional packets provide wind waves
and the current carries the wake. At each active step, the river samples
pull both height and vertical velocity from their two upstream neighbors.
The weights come from the local bearing, bank gradient and fall aeration.
A dry neighbor returns the original sample. This first-order method softens
small ripples and can show grid bias. It does not solve for physical
wavelength-dependent group velocities.

[Vlachos](https://cdn.fastly.steamstatic.com/apps/valve/2010/siggraph2010_vlachos_waterflow.pdf) and [Grimes](https://steamcdn-a.akamaihd.net/apps/valve/2011/gdc_2011_grimes_nonstandard_textures.pdf) show how short offsets and two
staggered samples limit stretching and conceal the reset of a moving
normal field. The renderer stores one of 127 headings in the pool mask's
red byte. Live water uses 128–254 and reserves 255 for still water.
A submerged deck or static drawing can use 1–127 for direction while
borrowing phase from a live tile. Zero carries neither. The mask keeps
its cascade role, source phase and impact data. The tangent comes from
the mapped courses in `water_surface/river.rs` and its `channels` module.
A local shore gradient
turns the flow along a wall, an upstream lip takes the pressure and the
sheltered side loses speed. A falling stream uses its authored course.
Two noise evaluations blend half a cycle apart with a spatial phase offset.
They avoid a second flow texture and the stretching of long, unbroken
scrolls. A guide does need updating if its channel moves.

[Malan, slides 31–33 and the coast section](https://advances.realtimerendering.com/s2022/SIGGRAPH2022-Advances-Water-Malan.pdf) localizes the moving
face of a standing wave and lets individual breakers miss a cycle.
A bank normal and a passing crest gate the wash here. At field scale a
few exposed faces tell more about direction than a continuous strip of
white. The existing height surface stays single valued. Animated volume
slices, tessellated breakers and the overturning geometry of the
[2024 SIGGRAPH rolling-wave talk](https://www.siggraph.org/wp-content/uploads/2024/09/talks.html)
would spend geometry and memory on a silhouette this camera rarely sees.

[Finch](https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-1-effective-water-simulation-physical-models) separates long wave shape from short normal detail. The
broad groups survive when fine chop and glints fade. [Chentanez and
Müller](https://matthias-research.github.io/pages/publications/hfFluid.pdf) use particles for details beyond a height field. The newer
[two-phase FLIP work](https://ge.in.tum.de/publications/very-large-scale-two-phase-flip/)
also resolves air and spray. At this zoom subpixel spray would add
particle updates, overdraw and temporal noise. The blade gets a small
filtered lip instead.

The [Minnesota DNR's description of Superior rock shores](https://files.dnr.state.mn.us/natural_resources/npc/lake_shore/lku43.pdf)
motivates the broader exposed swell and interrupted rock wash.
[White Iron Lake](https://www.dnr.state.mn.us/fisheries/slice/white-iron-lake.html) informs the dark, bog-stained shallows and
wooded reflections of the Boundary Waters. A release there can persist
for 152 source steps, compared with 54 in the sheltered fen. Leech and
Mille Lacs lose their short chop as the bed rises. Formal ponds and
shield lakes retain separate palette and exposure settings.

## Cost model

These are limits from the implementation. They are not frame timings.
The target is 16.7 ms for the entire native frame at 60 fps.

| Work | Previous path | Current path |
| --- | --- | --- |
| Fixed steps | Up to 512 × 512 samples across a publication, then no grid above that limit | At most 192 × 192 samples in a 48 × 48 source-cell window. Up to six steps per callback, traversing wet entries only. Settled Minnesota water sleeps. |
| Retained CPU data | Four floats per sample plus wetness and five u32 values per wet sample | At most 576 KiB of float planes, 360 KiB of wet neighbors and 432 KiB of current entries before vector capacity. Up to 64 poses and four release curls. |
| Current transport | Surface direction and isolated drifting curls | Ten bytes per wet sample and twelve more for flowing samples. Two extra loops over flowing entries per active step. Reuse the height scratch plane. |
| Publishing heights | Re-encode the full supported shore, up to 1 MiB of RGBA8 | A full active window covers 144 KiB of RGBA8 before upload tile rounding. Clear the old footprint on relocation within the same image. No sleeping height updates. |
| Fragment reads | Four neighbor taps for normals, additional taps for focusing and separate obstacle gradients | Reuse four RGBA neighbors for both gradients and crest. One extra center tap for resolved shallow focusing. Skip height taps away from the active window unless a nearby obstacle needs its gradient. |
| Falls | Two four-tap impact samples and a nine-cell bubble search | One four-tap impact sample. Use the mapped drop length for the boil. Search for bubble outlines only at resolved pool pixels. A borrowed phase can cost one bearing read outside a registered reach. |
| Other shading | Wind, shelf, sky, bank traces and rain | A pair of advected fields at river pixels. Sheltered lakes omit the second fine wavelet. No new texture, draw pass or GPU readback during play. |

Only 8 × 8 upload tiles touched by a change to the encoded heights feed
the streamer's rectangles. An unchanged window emits no image event.
The regular mask, atlas updates and static shore construction still have
their own costs. The upload figures describe the marked area, not measured
bus traffic. Alignment, a window shift, sparse publications, an image
replacement or a streamer fallback can cost more. The existing bank and
canopy reflection probes are additional reads. The fixed-time
[location preview](character-rendering.md) isolates poses and cannot
establish a frame budget.

## Minnesota rivers and falls

The [Army Corps' description of Upper St. Anthony Falls](https://www.mvp.usace.army.mil/Missions/Navigation/Locks-Dams/Upper-St-Anthony-Falls/)
informed the horseshoe crest and broad overflow sheet. In Minneapolis the
center of the lip turns upstream while the two wings meet dressed limestone
from the city's landing model. The apron flattens into the existing pool
above the first bridge. The [playable route](../../planning/minnesota/playable/minneapolis-falls.md)
keeps the original [river travel rules](../../planning/minnesota/playable/mississippi.md).
Approach from the receiving pool facing north. Ascent takes Waterfall and
the Rising Badge. Descent follows the original forced current. The upper
buoy line checks the Plain and Fog Badges separately from the climb.
Visual flow moves water and wakes without steering the player or changing
a save.

The existing pairs of reach vectors carry both the channel width and the
length of each descent. A sign distinguishes the mill profile and another
marks the Baptism's two elbows. Source drawings give each chute its own
southward bearing. The same continuous source phase drives the approach,
a wrapping strip of accelerating filaments and the boil at the toe. The
blade parts the foam immediately. Signed pressure then bends the strands
and darkens the trough after the paddle lifts.

| Water | How the flow follows the map |
| --- | --- |
| St. Anthony Falls | Route 5 enters the mill pond. The current follows the spillway and three Minneapolis bridge openings. |
| Baptism, gorge, Knife and Lester | Each reach keeps its own spring, narrow channel and landing. |
| Temperance and Stoney Point | Separate drops leave a flowing shelf in between. The lower Stoney Point chute is offset. |
| Devil's Kettle | The west branch draws toward its submerged rim. The east branch turns around the island. |
| Mississippi, Minnesota and Red rivers | The guides follow chart bends and bridge openings, including the Red River's northbound course. |
| Smaller channels | Route creeks, the Shiner narrows, wetland cuts and lake outlets follow mapped openings. Their directions are visual interpretations where the source specifies no current. |

## Native field observations

The local North Star pack supplied these disposable scenes at 1280 × 800,
14:00 on July 3. The view was the normal field camera throughout.

* At `MnLayeredFen` (17, 19), the paired views agreed on the player, bank
  and submerged blue stones. With the canoe stationary, fewer bright
  fragments competed with the paddle and the shallow rim stayed green.
  The character sheet showed the blade passing through its reference plane
  and lifting clear, but that plane has no simulated water.
* In the first `--walk LU` sequence the catch showed a small pale hook
  against the immersed blade. The turn landed the trainer and the wake
  became visible late as straight streaks. Favoring the incoming slope
  earlier in the blend and breaking the reflection into short facets made
  the trail visible on the second leftward sample. With `--walk LD` the
  ripple stayed on water even where the long bow overlapped the south bank.
* Starting the left and up route at (21, 19) gave room for a clean turn
  across the original view. The canoe ended facing north at (17, 17).
  The older wake remained east of the boat, widening after release. The
  sequence ends before complete decay. It cannot establish the last
  instant of blade clearance or measure coast duration.
* At `MnR11C00R02` (62, 5) the initial blue swell had conspicuous
  parallel lines of silver. Weighting a crossing wave as well as the main
  crest left gaps between shorter bright patches in the same shot. The
  shallows followed the rock faces.
* At `MnMississippiConfluenceC01R00` (9, 10), two frames from the same
  camera showed bright loops over the open channel. Lighting one lateral
  slope and dropping the lake flecks there left short, mostly east–west
  streaks and quiet water behind the foreground stone projections. The
  difference between the final frames is too small to confirm the
  downstream drift or the rotation of an individual sheltered eddy.

These first captures used the native location renderer with the source
shader override. That executable predates the final Rust changes to the
last wet point, idle work and upload hints.

### Falls at the same hour

* The paired `MnMinneapolis` views at (33, 10) located the canoe just above
  the road bridge. A lighting preview on the earlier mesh used the authored
  eight-row spillway length. Its crest looked like an unbroken white wire.
  The revised shader only catches light on the tops of passing folds.
* With the new mesh, a disposable `--preview-canoe up --walk R` from
  (33, 10) ended at (35, 10). Two moving frames and the released pose
  showed the curved crest, fitted limestone and falling ribbons shifting
  above the canoe. The return stroke from (35, 10) reached (33, 10).
  On both crossings the road bridge obscured the waterline.
* From (34, 5), `--preview-canoe down --walk D` carried the canoe over
  the crest, through the whitewater and into the lower pool at (34, 10).
  The blade was visible beside the falling sheet. Its individual wake
  was hard to distinguish from the foam. This isolated descent provides
  no evidence of the badge checks or the upstream climb.
* From the west bank of `MnDevilsKettle` at (7, 12), both drops, the
  dividing rock and the dark pothole were visible in one frame. A straight
  shading boundary crossed the left chute where the steep triangles
  stopped reflecting the banks. Fading that reflection into the foam
  removed the boundary in the second view. This pair used `new_bark_3d`
  with a shader override. Neither view demonstrates wake transport at
  the pothole.

The fixtures do not cover rain, darkness, streaming across a map
connection or the native frame budget.

