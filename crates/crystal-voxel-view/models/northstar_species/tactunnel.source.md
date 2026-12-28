# Vertex-budget corrected revision (supersedes prior package)

Same original source IDs, part identities, native pigments/pivots/integration patch, adaptive lower source sampling within 17.5k authored vertices and 20k total native ceiling. Replace earlier model JSON/BLEND and authoring script in place. The original native integration patch is identical; do not apply twice. Actual corrected Blender previews included.

# Tactunnel — original star-nosed tactile burrower
MN_344, the native purple-and-gold Minnesota star-nosed mole, with the exact existing ten-rayed golden stylized nose (organic curved sensor rays, terminal bulbs, dark paired nostrils), broad black muzzle, arched purple velvet coat and branching gold contour markings, flexed curled tail, massive shoulder/forepaw spades with three curved pale claws on each paw, planted dark hind pads. This is the original source design, not a generic rodent or conventional mole.

Every part evaluated from editable Blender source with native pigment weights (the original normal/shiny palettes are authoritative), existing native joint owner and canonical pose bounds, validated finite closed outward manifold geometry. The shoulder/hocks received selective subdivision after visual review; dense native samples elsewhere. Studio-only eye/chin/brow stand-ins excluded from JSON; integration preserves actual animated native glare, chin and brush hinge. Actual Blender CPU frontal and rear renders included, not native game captures.

Copy models into crates/crystal-voxel-view/models/northstar_species/, scripts into tools/. Apply integration.patch; reconcile shared starter_sculpts selector with other cloud families, replace only existing mole generator. Targeted native battle/geometry fixture still required; no full playthrough.

Rebuild: blender -b --threads 3 --python tools/build-northstar-tactunnel.py -- target/tactunnel
Validate: python tools/validate-tactunnel.py target/tactunnel/tactunnel.json

## Latest approved v4 identity correction
Supersedes the obsolete ten-rayed nose geometry above. Exact actual gallery #211 and approved mn-f156/native-redesign-20261104-v4 art explicitly require five short blunt sensory lobes around one black central nostril, entirely violet face and forepaws, six white digging claws, two small hind feet, tiny tucked ears, shorter blunt tail, large wedge head and small squat body. One closed physical five-lobed pad with a 2.65-unit recessed black center replaces twenty loose rays and beads plus paired nostrils; no gold knuckle or scalp marks. Gold is only nose/back. Four small rear claws, two tiny purple ears, original limb/brush/head/eye/chin ownership preserved. 25 parts / 12,646 verts; exact five radial peak measurement; revised shape bounds height80.49, rear-66.84, width132, source topology strict closed genus zero and native physical height normalized by original rig. CPU front/back/side, genuine native pose verification pending.

## Original branching coat and connected spade refinement
The approved five-lobed recessed star nose and its geometry, all six
front and four rear claws, tucked ears, and clean violet face/paws remain.
Both orange dorsal glyphs now branch into narrow channels with raised
coat relief; the low muzzle tapers, glare surfaces sit deeper, and both
actual shoulder endcaps extend into their attached palm. Actual triangle
containment increases from 117 to 173 shoulder vertices per spade.
Native eyes and brow hinge owners, rear feet, brush, jaw and full neutral
and head/eye envelope are retained. CPU exact source geometry and targeted
validation only; actual native encounter motion remains to be checked.
