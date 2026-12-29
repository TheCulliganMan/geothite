# First-partner authored starter sculptures

The current native starter story uses **Pouchid, Kindlit and Birchit**.
Portabeau is Birchit's second evolution and its game records are unchanged.

The approved source art for the three authored base forms is the r8 orchid,
beaver and lynx family sheets in planning/minnesota/pokemon/sprites. Pouchid
receives two thick curved clasping green leaves, raised leaf ribs and a
swept white/gold orchid hood. Its native animated golden hollow pouch,
face and moving petal system remain. Birchit gets an integrated plump gold
kit torso, real single birch-paddle tail with pale interior and exactly
three bold dark bark markings on both views, plus white swept forehead
blaze. Kindlit gets an integrated low lynx pelt, short bobtail (no invented
tail flame), and two dark triangular ears with swept ember tufts. Its four complete snowshoe legs now have a continuous paw/hock/shoulder
surface with integral toe lobes, ash socks, and a curved white skull mask.
Three crisp painted flank marks wrap the directly sampled high-resolution
pelt rather than floating leaf primitives or smoothed coarse weights.
The seated eye geometry grades the original moving iris, lid and pupil
around a curved socket plane, retaining the original front extent. Existing ear, bobtail, eye/jaw joints, neutral extent, and normal
and shiny palette ownership remain.

The editable Blend file and evaluated JSON use the original regional
Head/Body/Crest/Brush/arm ownership and native four-ink pigment coverage;
normal and shiny palettes remain pack-authoritative. No species data,
learnsets, encounter odds, attack timing, world size or other runtime
gameplay records are modified.

Rebuild:

    blender -b --threads 2 --python tools/build-northstar-starters.py -- target/starter-sculpts

All 19 imported components independently validated finite coordinates,
closed genus-zero triangle topology, every triangle edge used exactly
twice, unit normals, bounded pigment coverage and valid indices.
The native test also checks original joint ownership. In-engine native
visual proof should use the real battle fixture for POUCHID, KINDLIT,
and BIRCHIT, not a separate authoring render.

## All six evolved first partners

The same original approved orchid, voyageur and northern lynx r8 sprite
families now extend through their complete evolution lines. Blender
authoring replaces the former geometric placeholder parts in the actual
native runtime skin, not just a separate render:

* Slipperina: asymmetrical folded lavender hood, fluted dangling petals.
* Cyprielle: veined swept three-lobe floral crown, two broad recurved pink
  skirt petals and two rear folded lobes; original dancing tendrils remain.
* Portabeau: rounded adolescent barrel torso, low attached paddle tail,
  patterned sash, substantial rounded canoe pack and cinched bedroll.
* Voyagear: broader adult body, low tail, native-pattern sash, rust/blue
  soft wool tuque and single straight canoe paddle weighted to the
  original gripping arm. No generic hat/paddle on Portabeau.
* Rimepelt: continuous coal-orange lean lynx body, short bobtail, two
  fluttering dark ears and embers, sculpted orange shoulder mantle.
* Borealynx: powerful broad orange-chested lynx form, contiguous white/cyan
  frost mantle with sculpted shoulder flare and ember ruff, short bobtail
  and tall swept ember ears. Existing four large snowshoe paws stay native.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-starter-evolutions.py -- target/starter-evolutions

Forty additional closed Blender mesh components, 43,752 vertices across the
six variant assets, individually valid triangle topology/outward winding,
unit normals, finite points, bounded palette coverage and native joint names.
Game frame/evolution data, learned moves, attacks, shiny palette, species
size and animation timing are untouched. All animations remain in native
skin. In-engine model proof is the actual battle fixture.

## Kindlit native rear-angle follow-up

Actual 9a5b1a5f native opposed battle exposed its thin ember tips and
fragmented rear coat. The packed back sprite carries a dark continuous
rear ash saddle, broad striped thigh transition and tall swept ember
ears. Revised real pelt has 165 solid ash vertices in the central dorsal
saddle (previously zero); four ear/tuft parts now have broader profile
and actual seated tuft roots (18 intersecting vertices each rather than
5). Native full, face/eye and floor bounds and hinge/owner ordering
remain exact. All other starters and 2D are untouched. Exact CPU source
comparison is not a new native gameplay capture.
