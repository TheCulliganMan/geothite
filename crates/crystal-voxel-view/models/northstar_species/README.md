# Northstar authored creature vertical slice

Musketunge is the first Northstar creature with an editable Blender carapace
in the native regional skin system. The source is ten closed subdivided
surfaces (7,620 vertices, 15,200 triangles): paired pressure chambers, three
individually shaped structural ribs per chamber, and two bracing fins. The
native angular face, hollow mouth, tail, eyes, jaw articulation, species
dimensions, normal/shiny pigment weights, animation timing and existing
world/battle model identity are retained.

The .blend is editable authoring source; the .json is the evaluated
runtime geometry. Runtime colors are four-ink coverage, not baked preview
RGB, so the original installed palette and shiny swaps continue to work.
The named body, foot_left and foot_right bindings are mapped to the native
skin joints and existing blended fin motion, not a disconnected decorative
prop. Preview colors in Blender are a neutral editing aid, not authoritative
game color.

Rebuild with Blender 4.5 LTS, from the repository root:

    blender -b --threads 2 --python tools/build-northstar-musketunge.py -- target/musketunge-blender

Copy the evaluated JSON and editable .blend from that output after inspection.
Checks: each authored component is finite, closed, genus zero, with every
triangle edge used twice; normals are unit length; pigment coverage is
bounded; native tests additionally check model dimensions, skin ownership
and visible actual anatomy. Native render proof must use the actual battle
preview executable with the installed Northstar pack.

## Native Nibbin, Cacheek and Furrowbank seed-cheek family

The original source sprites remain authoritative: MN_110 / 111 / 112,
regional #10 / 11 / 12, 8 / 22 / 46 inches and original normal RGB555
(32767,11931,5388,0), (32767,9782,8423,0), (32767,10839,5320,0).
No sprite, type, size or species data is changed. Nibbin's standing seed
cheeks, pointed ears, curled striped brush and grasping arms become a
low quadruped with one contoured cache shell and ochre disks, then a
more massive digging animal with three arched overlapping guard bands.
The new Blender surfaces replace the old body/armor pieces, not the
native animated face and gait. Eye and jaw geometry, runtime palette
binding, existing limb and brush joint owners and clip timing remain.
The original native 2603 front/back source portrait bank SHA256s:

- Nibbin: 75dfcf525c48b79908b2527cefed9f28df4455a3f81de40adcc062558c716f77 / c26bde1dff98ba289fb7cd57e4f0d8b3915692c4fffa92779e14f9d35d125f30
- Cacheek: dee575d9ff1a048010a1925b75d8f3676b280035d7b69c2d884814fd02cece39 / a424bb65468cc96be6399e9a3370f9d94f2487da2bdc056fd00c0bcbc67ee563
- Furrowbank: 1b104c9d1bc7564043be6a82dd5b6fb9ce5d56df0b5f4675e29d2bb9d638e39b / 14d02c607d8ad376cf8b5f86b16ee3eec48d8a7c542288fae098be4104f906b6

Source model receipt: 11/20/22 closed components, 6810/11824/12944 vertices,
13576/23568/25800 triangles. All indices, finite unit normals, four ink
coverage, manifold incidence and positive signed volume were independently
checked; all 53 components overlap the neutral anatomical assembly by
their bounds. Runtime test receipts are separate from Blender studio
images (the latter omit the native animated eyes, chin, nose and whiskers).

Rebuild source:
    blender -b --threads 2 --python tools/build-northstar-seed-cheeks.py -- target/seed-cheek-family

Review actual authored mesh (CPU studio, no game/GPU):
    blender -b --threads 2 --python tools/render-northstar-seed-cheeks.py -- target/seed-cheek-family

## Original Podlet, Flossail and Parafloss milkweed family

MN_125 / 126 / 127, regional #13 / 14 / 15, 8 / 26 / 55 inches.
The original selected native sprite silhouettes remain unchanged. Podlet's
single pointed seedpod is a continuous asymmetrical volume with a dorsal
split seam and paired animated valve leaves. Flossail retains a triangular
silk sail with two closed curved membranes. Parafloss evolves into a raised
rounded central floss lobe and two broader side fans, with curled leaves.
The front and rear retain white/light/dark native RGB555 pigment geometry:
(32767,14135,6570,0), (32767,29367,16652,0), (32767,28249,15595,0).
Native eye and mouth geometry and existing gait, crest, arm/foot/tip owners
remain; only their original sculpted contact roots are made explicit. There
is no change to Dex stats, types, levels, sprite banks or dimensions.

Original source front/back 2bpp SHA256:
- Podlet: 53116e26ccd34f3ac22a1064c721ad04423f1599756b87bb43c4488fa6184011 / 450643cc3c7d6e6011c50721847612ee6311ea3b1ac9890448b016ed94e306a2
- Flossail: 5b5ad6ad336476e6ba96b37c9f9448a5518b3d2d00a1010d72b538e0952af980 / b1d5cc0325f8226eb3d77e05e2c2c9a690e301caac6cd60351a6f48792ee9d7d
- Parafloss: ecf7e342c11cabb130166eaed6a34db25eb132a01d9ee4c967ba2a8e1512eef5 / 4179a5dca35a10f0ef9b8e98afb2b4aabc73fd9af045c83dcaf0c05ad2110521

Source receipt: 8/10/13 closed components, 5678/7158/9366 vertices,
11324/14276/18680 triangles. Independent source check verified all 31
components' closed manifold topology, outward volume, unit normals, valid
indices, pigment limits and neutral anatomical bounds connectivity.
CPU authoring proof displays the actual exported geometry but not native
animated eyes/mouth; runtime rig/motion verification is separately tested.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-milkweed.py -- target/milkweed-family

Review authored mesh:
    blender -b --threads 2 --python tools/render-northstar-milkweed.py -- target/milkweed-family

### Chorip / Choirbog — original native chorus frogs

MN_139 (#39, 10 inches) and MN_140 (#40, 36 inches), based on the
installed approved original front/rear pixel sources. Normal RGB555:
(32767,23311,17704,0), (32767,27159,16618,0).
Chorip's single huge inflated blue-green bell becomes Choirbog's two broad
purple resonators. The raised orbital crests, folded hind haunches, closed
three-lobed webbed feet and mottled dorsal skin are real authored mesh.
Native eye, jaw and arm joints are unchanged; the exact species dimensions,
field gait, call and battle clips, shinies and palette roles remain native.

Native source front/back 2bpp SHA256:
- Chorip: bc7f3130e92e4ce3148222f7dc47c07ce394a9a3bdac1cb88b6ab7506d0ca1b2 / 92d499d8433c239e1a76dfe1ea5172091733d55bba59c9b117083b98c76f8e39
- Choirbog: e6e04b0ad511329a65ad69a9a0ce4e23febe2083bd31a11cd76b720d7a086e57 / 4f58fa45116537e4e296fa08aa0af5ddbbdd9b04ea44f46d6c06f98fde6041f7

Source receipt: 15/16 closed components, 12332/13666 vertices,
24604/27268 triangles. Independent source topology test verifies every
closed component, outward volume, unit normals, valid indices, exact pigment
limits and connected neutral anatomical bounds. CPU studio proof renders
the actual authored skin; native animated eye and jaw geometry is separate.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-chorus.py -- target/chorus-family

Review source mesh:
    blender -b --threads 2 --python tools/render-northstar-chorus.py -- target/chorus-family

### Bristub / Latchquill — original bark brace porcupines

MN_298 (#95, 13 inches) and MN_299 (#96, 36 inches). Exact original
normal RGB555 (32767,9784,6410,0), (32767,25332,6443,0). Based on the
installed approved native front and rear 2bpp silhouettes: the juvenile
carries blunt ivory guard quills, and mature Latchquill develops taller
inward-curved blue-green locking bars around its broad climbing tail.
The authored strap geometry includes real longitudinal ridges and the
adult bars' darker center channels. Native four-foot gait, brace-tail
brush, dynamic pupil, eyes, jaw and whiskers retain their established
owners and motion; species dimensions, type, and shiny palettes are untouched.

Native source front/back 2bpp SHA256:
- Bristub: 1a75b149ba53e845b1153c807ecc421546de5982e45378979e5a7edf08233954 / 6080ce72714cf52d25997fa627b58894b867328cd39a0965e334ad1fe0c5b99b
- Latchquill: 31fe735e285851c2b5949a7ab0c16abbc54b139229e5a182ec574e19b6db332a / c6bf8daa2c1244ecc3ec3c3bc839a61ade49307713ef9de36845fec1d06dfb1f

Source receipt: 45 closed components, 15938 vertices and 31696 triangles
per species. Independent source checks verify all 90 pieces' manifold
topology, outward volume, unit normals, finite attributes, pigment limits
and connected neutral anatomical bounds. CPU studio preview shows the
actual authored parts; native dynamic face is assembled separately.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-quill-brace.py -- target/quill-brace-family

Review source mesh:
    blender -b --threads 2 --python tools/render-northstar-quill-brace.py -- target/quill-brace-family

### Tapduck / Dartduck / Greytag — original native tag waterfowl

MN_267 (#79, 12 inches), MN_268 (#80, 24 inches), MN_092 (#81, 34 inches).
Exact original RGB555 normal palettes (32767,6975,3378,0),
(32767,19309,9603,0), (32767,25300,18858,0). The original rounded yellow
chick evolves into a narrow sprinting green duck and broad gray athlete.
Their actual one/two/four signal crest feathers, curved flight-feather
primaries and overlapping coverts, rounded webbed pivot feet and flattened
upper bills are editable closed authored meshes. Native moving eye, jaw,
wing, wrist, crest and feet owners and existing drum clips remain. Exact
species dimensions, types, normal/shiny palette bank and all unrelated
species unchanged.

Native source front/back 2bpp SHA256:
- Tapduck: fa367443fa9afcb8b7117b9b1a5e6bd2e49eac7377759ca5c7fe98c53509635c / 95fe2f6241a5437999e444a79b464aa108440d0750bbf5a35be7513e54b44c3c
- Dartduck: cd9e2daf9faf71af60c4dc0e4c03791ac7f9c7ba68e2ecd65f3b9b1952a26881 / 65e280f64b20701f18f43709b2e43f74aa88fa3004e940f3a4aaf118b0416a27
- Greytag: d16e485476edca09e0733e403eca252cc28383f719e694ac1f3ad9fc4177e623 / 4980845780c827f697f8becd3a27f2a32eea6872273b94681843501090f0e3d2

Source receipt: 27/30/32 closed components, 13726/14866/15626 vertices,
27344/29612/31124 triangles. Independent topology validation confirms all
89 components are closed manifolds with outward volumes, unit normals,
valid finite attributes, exact pigment limits and connected neutral
anatomical bounds. CPU preview renders actual authored skins without
the runtime native animated eyes and lower jaw.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-tag-ducks.py -- target/tag-duck-family

Review source mesh:
    blender -b --threads 2 --python tools/render-northstar-tag-ducks.py -- target/tag-duck-family

### Mayquip / Hatchrush — original Mississippi mayfly hatch

MN_063 (#82, 5 inches) and MN_064 (#83, 28 inches). Exact normal RGB555
(32767,20309,15817,0), (32767,27510,18792,0). The original small green
thread fly develops four tall pale blue mayfly wing membranes, with
real curved cells, raised vein network and tapered trailing edges.
Articulated antennae, six delicate native tripod legs with split claws,
segmented abdomen and slender paired curved cerci preserve its distinctive
Mississippi hatch identity. Native moving eye, jaw, antenna, wing, tip
and foot joints and existing flight clips remain; no changes to species
dimensions, stats, types or shiny/field banks.

Native source front/back 2bpp SHA256:
- Mayquip: 898e5ab2d2002d0900fd12585c726b4a21b11bc99ae706d0056411eac7ef5dd0 / a4c2c35e9f176a1d0fa0faa9f05e93e2c5b309716dfc525c07875d737e6cb8a7
- Hatchrush: b2bb4dd2843571f4923d995498c805f733817036fa99afd5770cb7b1c0a3d01d / 6111f4d5a6867c03e1def8cdb508fe16ab8974d260b8a8ec5982ddeb63da6af3

Source receipt: 29 closed parts, 15532 vertices and 30948 triangles per
species. Independent topology check confirms all 58 components have
positive volume, closed manifold edges, valid unit normals and exact
pigment limits, plus connected neutral anatomical bounds.
The paired .source.json records for the authored families track exact
approved source bank, editable Blender and evaluated mesh hashes, native
species IDs, dimensions, pigment words, joints and topology counts.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-mayfly-hatch.py -- target/mayfly-hatch-family

Review source mesh:
    blender -b --threads 2 --python tools/render-northstar-mayfly-hatch.py -- target/mayfly-hatch-family

### Curdlet / Squeakurd — original Minnesota State Fair curds

MN_079 (#125, 6 inches), MN_080 (#126, 27 inches). Exact approved native
RGB555 (32767,14207,4565,0), (32767,6847,2321,0). The original soft cheese
curd's two uneven ear pulls, tucked arms, curling curd tail and broad
soft toes are sculpted into actual closed relief. Mature Squeakurd has
two articulated giant fried batter fists with visible thumb, knuckle,
fold and crispy pore/ridge geometry, no round placeholder boxing gloves.
Original drum motions, moving eye/jaw, arm, crest and wrist owners,
species dimensions and shiny/field palette banks remain unchanged.

Native source front/back 2bpp SHA256:
- Curdlet: 4b5b629d8eb28fc796068d0650f73c595eba42cb8f04ce39b6c6756893e5c1b0 / 888657ca325d4213660725a3973438d38411c1df3c591e63c4fb1246946cc074
- Squeakurd: 85a6b8aa09db03d85fcb9c2d263bd5ada8c49827daa3ded65bb1066619432821 / 67b31659e8374ae11432cc4f282c89625219a927e3b26b80232c76acaa83fc4b

Source receipt: 11/13 components, 10646/14354 vertices, 21248/28656 triangles.
All 24 authored parts independently manifold with outward volume, unit
normals, finite geometry and valid exact pigment coverage, neutral bounds
connected. CPU source preview shows actual authored relief without the
runtime animated native eyes/jaw. Exact file and bank hashes, canonical
species dimensions, part counts and owners are in curd-family.source.json.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-curds.py -- target/curd-family

Review source mesh:
    blender -b --threads 2 --python tools/render-northstar-curds.py -- target/curd-family

### Pipboom / Boomruff / Prairondo — original native prairie drum birds

MN_113 (#53, 8 inches), MN_114 (#54, 23 inches), MN_115 (#55, 42 inches).
Exact original normal RGB555 (32767,13086,4366,0), (32767,7774,4330,0),
(32767,6651,4299,0). The Minnesota prairie-chicken family grows from
a tiny five-feather chick tail to seven- and eleven-feather booming fans.
Tail rectrices have true overlapping rounded feather geometry, dark bars,
raised shafts and fine barb relief. Two small chick pouches become broad
orange throat resonators, with swept display feathers, layered wing
coverts and articulated stamping toes. Native gaze, beak/jaw, head,
wing, crest and foot owners and existing drum motions are retained;
no change to species dimensions, types or shiny banks.

Native source front/back 2bpp SHA256:
- Pipboom: 15ab1c223fd91b4c1db5a8f1de266309cd3f31169ee25032b11ebc0c05994cfa / e2a76d2b8416fb552814db576ba3d83055d59a311e2b0f6605d2562812b25c2f
- Boomruff: a88e2cb5e930ac7158fae0d9f086517b653279145298434a00f36ee8b7d6ae84 / 71643ac247319c66b0e179c03428212b13d7b20413b7f5a5d7681a97cd180055
- Prairondo: 28d7ed081ae33c9c772e3734bc891aa71fe50def0047c280bf417498dceec928 / f1054ceedea2063147ed1b490c1405970c0ee2132d1c86d83433902b1f92963b

Source receipt: 34/36/40 closed components, 13072/13916/15604 vertices,
26008/27688/31048 triangles. All 110 parts independently validated
closed manifold, positive volume, valid finite attributes, exact
pigment limits and connected neutral bounds. Studio preview renders
actual authored surfaces without runtime moving face/beak geometry.
Native bank, editable and evaluated file hashes and owner counts
are recorded in prairie-drum-family.source.json.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-prairie-drums.py -- target/prairie-drum-family

Review source:
    blender -b --threads 2 --python tools/render-northstar-prairie-drums.py -- target/prairie-drum-family

### Bluestip / Stembolt / Prairion — original Minnesota prairie bluestem

MN_116 (#56, 10 inches), MN_117 (#57, 36 inches), MN_118 (#58, 70 inches).
Approved original normal RGB555 (32767,15121,10630,0), (32767,19182,11589,0),
(32767,14135,13701,0). Native silhouettes progress from three leafy
seedling crown stems and soft reach leaves to articulated fighting
stalks, folded sickle grass blades, crossed living sheaths and the long
mature swept five-leaf crown. Real closed leaf geometry has curved
flanks, raised midrib and aligned venation. Individual rooting toes
preserve the original rooted stance. Native dynamic face, arm, wrist,
crest and feet joint identities and existing dueling motions remain.
No changes to canonical dimensions, stats, types or shiny palette.

Native source front/back 2bpp SHA256:
- Bluestip: 5a8107646116769ecc95f2d9dc061fff9565632359eabc60a2fec7855b936bf6 / 2e31c74a78ec5a7ce7c37fd626931ed2561e8254f8e39dc69deb1eb1cbe9bfee
- Stembolt: eae53bdf77447a7cfc2ee1df10bc73095519a2aef1b35d215c3cc99a091ae665 / e82a92e1f2d493ce9920e76833b61cc0675b99c39a95d4487a980e566dbbf818
- Prairion: 7faa321f2fb2c8bfc7c569b0e49663f88434e25446b7dc23c440078cb3ba47f5 / f0007231fcb4cb10ae64a4ad8b28c79e82ba62789d20289eecbbf57dde5585bd

Source receipt: 23/29/33 closed components, 9506/12602/14286 authored
vertices, 18920/25088/28440 triangles. All 85 independently verified with
closed manifolds, outward volume, unit normals/valid finite attributes,
exact pigment limits and attached neutral anatomical bounds.
Editable and evaluated mesh hashes and canonical records are in
bluestem-family.source.json. CPU studio proof intentionally excludes
the runtime animated eyes and jaw.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-bluestem.py -- target/bluestem-family

Review source:
    blender -b --threads 2 --python tools/render-northstar-bluestem.py -- target/bluestem-family

### Sodcalf / Rumblehide / Thundraze — original Minnesota bison herd

MN_104 (#63, 24 inches), MN_105 (#64, 60 inches), MN_106 (#65, 100 inches).
Exact original normal RGB555 (32767,10872,4364,0), (32767,8759,5353,0),
(32767,6975,6410,0). Native calf develops a broad rising bison hump,
continuous draped shaggy mane, lower rump, larger keratin horns and four
weight-bearing independent legs with physically split cloven digits.
Mature Thundraze has raised gold-marked shaggy locks, a golden dorsal
lightning band and golden horn keratin using only the installed original
pigments. Native head, eyes, lower jaw and original brush-tail owner and
four-foot gait remain; no change to canonical stats, type, dimensions,
shiny or field bank.

Native source front/back 2bpp SHA256:
- Sodcalf: 6b5d373655e3ce18cfcc9f39e636a6ae09b6b4f6d2491630677cf25d25a3d7ff / bb947573afffef43dfac48aa186c2120f7fb53340f961026dca1004b9e075cfb
- Rumblehide: 09fc6ea36e341c948fe8b8fc2e24bbdf5ae12eb1707d98e4df76ff64513bbed2 / f64e66b6cc96eebedb07e817c8f6c0ef8a7143fb3124f8a8edd6ac1b9a933adf
- Thundraze: eabfac8ad2a4b5f79d4123ec5a3fe3ac920d6ca5ae29e4335a0675f65ec9aff8 / 526b9c12e0271f7ee108af61aa4e7a17a9475cf337a09907c70a7183bbd424e6

Source receipt: 24/27/29 closed components, 11944/13198/14030 authored
vertices, 23792/26288/27944 triangles. All 80 source parts independently
verified manifold, outward volume, unit normals and valid finite geometry,
exact pigment limits and neutral attached anatomical bounds. Original
source banks, canonical dimensions and owner counts, editable and
evaluated asset hashes are recorded in bison-family.source.json. Native
animated eyes/jaw are assembled separately from CPU studio proof.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-bison.py -- target/bison-family

Review source:
    blender -b --threads 2 --python tools/render-northstar-bison.py -- target/bison-family

### Oatlet / Millimp / Flourgeist — original Minnesota grain mill spirits

MN_028 (#69, 8 inches), MN_029 (#70, 26 inches), MN_030 (#71, 54 inches).
Approved original RGB555 (32767,13051,5422,0), (32767,12952,7467,0),
(32767,22298,17740,0). The oat grain imp's tapered husks and split grain
seam evolve into the sandy turning millstone spirit, with true closed
radial grinding furrows, recessed axial sockets and square spindles.
Flourgeist retains both original purple grinding stones and becomes a
white floating powder shroud with attached spiralling dust tendrils,
without invented feet. The original crest, arm, turning tip wrist, head
and foot owners and native dynamic eyes/jaw remain; canonical dimensions,
types, normal/shiny and field banks are unchanged.

Native source front/back 2bpp SHA256:
- Oatlet: be341a90e8dd92fe2f2e543e747f2cd68661bc3cce399dd69ff4728932c40106 / 90df01c772b436006bdbf0bc3fd5f2848cb0e7f92b8f2de535665807b5009d24
- Millimp: cfbf2dc04893342ee6b6789087be9919dc4e6175ec75b3a1e104e803bc74b92e / b89bae4b0ad1bc826bd2a650f77c003ea62ccb0aab0214483894611de59cb3a8
- Flourgeist: 0c0e48414841667b712856b7be65c502e4659ae1598e42bc6c7b694ec32678c2 / 0069df85cac494943ea5eb934aed3e2155fe6f392d4ed85d8a33634b32e48b29

Source receipt: 15/16/13 closed components, 10052/13884/12602 authored
vertices, 20044/27704/25152 triangles. All 44 source components
independently verified closed manifold, outward volume, finite valid
geometry, unit normals and exact pigment coverage, neutral bounds
attached. Canonical source bank, editable and evaluated mesh SHA and
native owner counts are recorded in mill-spirit-family.source.json.
Studio preview intentionally excludes runtime animated face geometry.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-mill-spirits.py -- target/mill-spirit-family

Review source:
    blender -b --threads 2 --python tools/render-northstar-mill-spirits.py -- target/mill-spirit-family

### Knotlet / Lasserp / Knotitan — original Minnesota twine dragons

MN_137 (#72, 22 inches), MN_138 (#73, 104 inches), MN_270 (#74, 144 inches).
Exact approved normal RGB555 (32767,11996,5388,0), (32767,8826,4298,0),
(32767,13054,3309,0). The original small hay-knot body becomes a loose
lasso drake and finally a heavy three-bight over-under knot. Real
closed continuous rope tubes have a genuine helical three-strand braid
with raised grooves, finer fiber relief and contrasting native pigment.
Native loops have actual open inner spaces, not solid round props.
Adult limbs return through their bights; original tail pivot and terminal
wrap retain their native right/tip ownership. Small and giant feet share
the exact source minimum y=1 with no floating body support. Native
moving jaw/tassels, eyes, brows, crest and tail hinges, canonical sizes
and existing slide/attack clips remain unchanged.

Native source front/back 2bpp SHA256:
- Knotlet: 1721fcf1a28485e276989e7b8a269ed5bdc4279fcfce242c1033a830719694a2 / 956f77ed9a36c84f835584ade19a7832c0a97c8311e293a96183f5f4bd374e5c
- Lasserp: 5fdd8b455880019b36128e488096137e6294b2c4a23d4ca935bc59e4499c4b7e / 09188eb4a53c1a09f77cbbcb133f00d97701e4694cd8b6689953f56972ab7f27
- Knotitan: ebb218902e4b33e540d27d0a5608e003e10d6eb41d99230794069f2820db10c6 / 44dbc39dd2c4f3ac888afce0a4381928944894f21403bf9b8c523058abbedcc5

Source receipt: 11/9/14 closed components, 11228/11224/15570 authored
vertices, 22412/22412/31084 triangles. All 34 parts independently
validated closed manifold, positive volume, unit normals, finite
geometry, exact pigment limits and neutral attached bounds. Native
bank and editable/evaluated asset hashes, canonical IDs/height and
owner counts are in twine-dragon-family.source.json. CPU authored
studio preview excludes native dynamic face and chin tassels.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-twine-dragons.py -- target/twine-dragon-family

Review source:
    blender -b --threads 2 --python tools/render-northstar-twine-dragons.py -- target/twine-dragon-family

### Settkit / Braclaw / Riftmaul — original earth-shear badgers

MN_348 (#76, 10 inches), MN_349 (#77, 24 inches), MN_350 (#78, 47 inches).
Exact original RGB555 normal palettes (32767,4895,22821,0),
(32767,5631,23723,0), (32767,8575,22697,0). Native strong white blaze
and blue-violet eye stripes remain in physically sculpted tapered skull
and dark orbital roots. A low continuous digging body gains progressively
larger real curved dorsal orange shoulder-force ridges and articulated
forearm guards, broad flattened burrowing paws and six individually
curved ivory earth-shear claws. Native four-foot gait and brush tail,
animated gaze/nose/jaw/whiskers and canonical dimensions are retained.
Stats, type and shiny/field palette banks are untouched.

Native original front/back 2bpp SHA256:
- Settkit: f0bb0ca0c4b849212e4bc0bda0ebff2394908d473806757993bf9c7acd10fb81 / e7deacb0e552df561535ad79660ad2b6d52af0a6236d8091df05b3af65a24312
- Braclaw: 57c07f3d8dc066fddafbc09cb5a701a0d25715a8c0f5b4ae09f7f0a0e95840f2 / 1674791b08378d8ac64360b5896dd4af24888e6b33d316799d5aac7c94d15a10
- Riftmaul: 4ce6ac0e48f16fa16a7d44167f38b87a2e4f6c5058a4b727ce8c600de4844419 / 991d996c17cf1a1f3fa5408f4e3551f8edf67a7a7b4a6e53c73f34b6288c7344

Source receipt: 23/27/31 closed components, 11824/14032/16240 authored
vertices, 23556/27956/32356 triangles. All 81 independently validated
closed manifold, positive outward volume, unit normals, finite
geometry, valid pigment weights and neutral anatomical attachment.
Exact source bank, editable/evaluated mesh hashes, species IDs, heights
and owner counts recorded in badger-family.source.json. CPU studio
proof displays actual orbital roots, not the native dynamic eye/nose
and jaw geometry.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-badgers.py -- target/badger-family

Review source:
    blender -b --threads 2 --python tools/render-northstar-badgers.py -- target/badger-family

### Pendulop — original Minnesota rocky pendulum mouse

MN_347 (#75, 17 inches), exact original RGB555 normal palette
(32767,3935,24870,0). Native original blue mouse with golden strata,
rounded cupped ears, gold muzzle, broad spring haunches and elongated
leaping feet is sculpted into closed mesh. The signature full return
arc follows the original native tail path and carries the faceted blue
pendulum weight on the same RIGHT motion owner. The body receives
real raised stratum relief and native dynamic gaze, eyebrows, whiskers,
nose and lower jaw remain unchanged. Canonical dimensions, types, stats
and normal/shiny banks remain unchanged.

Native original front/back 2bpp SHA256:
- Pendulop: 7870aa10c6f6298e806e7078bf8f5c384620ef0f6f23f8cb2d764427d20e093b / 1ead62a49f1fb932f02b12991de5ff883904c731d1339d3bf0c5b95c1c0f2085

Source receipt: 14 closed components, 10274 authored vertices,
20492 triangles. All 14 verified closed manifold, outward volume,
unit normals, finite attributes, valid exact pigment weights and
neutral connected anatomical bounds. Exact source bank and editable
/evaluated asset hashes and owner counts recorded in pendulop.source.json.
CPU studio preview shows actual authored geometry without runtime
moving eyes/nose/jaw.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-pendulop.py -- target/pendulop

Review source:
    blender -b --threads 2 --python tools/render-northstar-pendulop.py -- target/pendulop

### Crispip / Cidermaw — original Minnesota orchard apple family

MN_053 (#51, 8 inches), MN_054 (#52, 26 inches). Approved exact native
normal RGB555 (32767,10813,7754,0), (32767,15770,16586,0). Real five-lobed
pome with recessed stem basin, curled calyx, petiole and serrated veined
leaf arms and crown uses intrinsic native pigment and true peel
lenticel relief. The ripe orange Crispip becomes the original bruised
pink Cidermaw with two inflated purple fermentation-pressure cheeks and
physically attached foam curls, preserving the native sour fangs,
gaze and jaw. Native leaf and arm/feet owners and canonical sizes,
stats and type/normal/shiny banks remain unchanged. Existing Bitterry
geometry and expression are preserved separately.

Native original front/back 2bpp SHA256:
- Crispip: abe0c079abc2bc3780004f4db562d353450fef3a2baed009a76a15123769661c / 6b8ba75cef12c54afec7bd8d7523063cea59da50ffb471c8b03c86c113aadb38
- Cidermaw: b7e71a5ffa071a176b0838db633dbff927f451cb3ea0a5bef82407e340b3302f / f47e10c37753e3e54b72f557875a743f7a82d7a0b07a5623714cd5b1f5e6b2e5

Source receipt: 16/22 components, 9751/13579 vertices, 19438/27070
triangles. All 38 parts independently verified manifold, outward
positive volume, valid unit normals, finite attributes, exact
pigment limits, neutral anatomical bounds connected. Source bank,
editable/evaluated asset hashes and canonical species owner counts
recorded in apple-family.source.json. CPU studio proof excludes
native moving eyes/jaw/fangs.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-apples.py -- target/apple-family

Review source:
    blender -b --threads 2 --python tools/render-northstar-apples.py -- target/apple-family

### Flapip / Stackajack — original Minnesota griddle cake family

MN_045 (#119, 6 inches), MN_046 (#120, 34 inches). Exact approved native
normal RGB555 (32767,12062,5457,0), (32767,8927,4336,0). Flapip balances
on the edge of one real toasted griddle cake, which becomes the original
three horizontal uneven cakes of Stackajack. Actual closed porous crumb
relief, toasted rim, softened bevelled butter pat, scalloped maple
syrup crown, connected syrup drips and flowing syrup beard. Both have
two articulated syrup wrist curls and flared cake feet. Native face/jaw,
eyebrows and arm/tip/crest owners, canonical sizes, type and shiny banks
are unchanged.

Native original front/back 2bpp SHA256:
- Flapip: 33456edf11e70659fc80aff0c1aebf2efb1ffb3edec3e5041892336ec6a8e9aa / b0fb543ad56a474db704ea1b05974e8fcf368eb3360772dca8ecde90286428b0
- Stackajack: a834c57aa712d3b812a6258aac54549bfea2c54bde6261c8368a1023bdc430cd / d6b0dd2654ecd4b4fe81d449cedc34c7f10130af70efb22593a6a4be87587b33

Source receipt: 10/16 closed components, 6528/13266 vertices,
13016/26468 triangles. All 26 parts independently verified closed
manifold, outward volume, valid unit normals, finite attributes,
exact pigment limits and attached neutral bounds. Original bank,
editable/evaluated asset hashes and canonical IDs/owner counts in
griddle-cake-family.source.json. CPU studio preview intentionally
excludes animated eye and native mouth/brow geometry.

Rebuild:
    blender -b --threads 2 --python tools/build-northstar-griddle-cakes.py -- target/griddle-cake-family

Review source:
    blender -b --threads 2 --python tools/render-northstar-griddle-cakes.py -- target/griddle-cake-family


### Berryboo and Muffiend
Original waxy five-point crown, folded basal leaves and articulated
berry wrist calyx mature into a real sixteen-pleat baking-paper cup,
split baked crust, attached blueberries and five ivory teeth.
12/17 parts; 9372/10520 vertices, 18696/20972 triangles.
Source geometry independently verified closed manifold, outward volume,
unit normals, pigment limits and attached neutral bounds.
Original native dynamic eyes, brow, mouth, stance and wrist hinge retained.
See berry-muffin-family.source.json for source pack and exact bank hashes.

    blender -b --threads 2 --python tools/build-northstar-berry-muffins.py -- target/berry-muffin-family
    blender -b --threads 2 --python tools/render-northstar-berry-muffins.py -- target/berry-muffin-family


### Emberm, Smoulden and Cinderfen
One/two/three fractured peat clinker slabs with a recessed hot seam,
swept ember crests with hot cores, grounded coal toes evolving into
articulated fists and a floating cinder spiral. Native visor and crest
pivot preserved. 14/19/17 parts, 9086/14586/16290 vertices,
18116/29096/32512 triangles. All independently validated for manifold,
normal, positive volume, pigment and attached neutral bounds.
Source provenance: peat-clinker-family.source.json.
    blender -b --threads 2 --python tools/build-northstar-peat-clinkers.py -- target/peat-clinker-family
    blender -b --threads 2 --python tools/render-northstar-peat-clinkers.py -- target/peat-clinker-family


### Kensigard
Original fictional native rune actually recessed into a chipped
sandstone stele, branching fracture carved in the weathered rear slab,
bevelled feet, articulated front arm faces and native visor.
10 parts, 13082 vertices and 26124 triangles. All independently validated
closed manifold, positive volume, finite unit normals, pigment and neutral
bounds connectivity. Source provenance in kensigard.source.json.
    blender -b --threads 2 --python tools/build-northstar-kensigard.py -- target/kensigard
    blender -b --threads 2 --python tools/render-northstar-kensigard.py -- target/kensigard
