# Vertex-budget corrected revision (supersedes prior package)

Same original source IDs, part identities, native pigments/pivots/integration patch, adaptive lower source sampling within 17.5k authored vertices and 20k total native ceiling. Replace earlier model JSON/BLEND and authoring script in place. The original native integration patch is identical; do not apply twice. Actual corrected Blender previews included.

# Tactunnel — original star-nosed tactile burrower
MN_344, the native purple-and-gold Minnesota star-nosed mole, with the exact existing ten-rayed golden stylized nose (organic curved sensor rays, terminal bulbs, dark paired nostrils), broad black muzzle, arched purple velvet coat and branching gold contour markings, flexed curled tail, massive shoulder/forepaw spades with three curved pale claws on each paw, planted dark hind pads. This is the original source design, not a generic rodent or conventional mole.

Every part evaluated from editable Blender source with native pigment weights (the original normal/shiny palettes are authoritative), existing native joint owner and canonical pose bounds, validated finite closed outward manifold geometry. The shoulder/hocks received selective subdivision after visual review; dense native samples elsewhere. Studio-only eye/chin/brow stand-ins excluded from JSON; integration preserves actual animated native glare, chin and brush hinge. Actual Blender CPU frontal and rear renders included, not native game captures.

Copy models into crates/crystal-voxel-view/models/northstar_species/, scripts into tools/. Apply integration.patch; reconcile shared starter_sculpts selector with other cloud families, replace only existing mole generator. Targeted native battle/geometry fixture still required; no full playthrough.

Rebuild: blender -b --threads 3 --python tools/build-northstar-tactunnel.py -- target/tactunnel
Validate: python tools/validate-tactunnel.py target/tactunnel/tactunnel.json
