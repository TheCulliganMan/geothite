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
