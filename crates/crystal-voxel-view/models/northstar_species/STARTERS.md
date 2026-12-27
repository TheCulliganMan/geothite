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
tail flame), and two dark triangular ears with swept ember tufts. Its
original four paws, face and eye/jaw motion remain.

The editable Blend file and evaluated JSON use the original regional
Head/Body/Crest/Brush/arm ownership and native four-ink pigment coverage;
normal and shiny palettes remain pack-authoritative. No species data,
learnsets, encounter odds, attack timing, world size or other runtime
gameplay records are modified.

Rebuild:

    blender -b --threads 2 --python tools/build-northstar-starters.py -- target/starter-sculpts

All 14 imported components independently validated finite coordinates,
closed genus-zero triangle topology, every triangle edge used exactly
twice, unit normals, bounded pigment coverage and valid indices.
The native test also checks original joint ownership. In-engine native
visual proof should use the real battle fixture for POUCHID, KINDLIT,
and BIRCHIT, not a separate authoring render.
