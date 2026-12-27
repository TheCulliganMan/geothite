# Vertex-budget corrected revision (supersedes prior package)

Same original source IDs, part identities, native pigments/pivots/integration patch, adaptive lower source sampling within 17.5k authored vertices and 20k total native ceiling. Replace earlier model JSON/BLEND and authoring script in place. The original native integration patch is identical; do not apply twice. Actual corrected Blender previews included.

# Mosquitan — original marsh pressure adult
MN_153 completes the separate Wrigglet/Pupump pseudo-legendary family. Native source palette and identity retained: four broad actual venated wing membranes, acid green expanded four-pleat pressure abdomen, hunched violet chest armor with green bladder, very long lance-like proboscis, yellow antenna combs, angular fierce face and six long splayed jointed tripod legs. No duplicate Skeeterex cape or held machinery. Exact native source adult pose extents, source scale and contact, real native palette weights. Mesh geometry validated closed manifold, outward winding, bounded pigment and valid joint owners. Studio rendered original Blender meshes; preview eye/brow stand-ins excluded from JSON. Actual native gaze/jaw/hinges preserved.

Copy models to crates/crystal-voxel-view/models/northstar_species/, scripts to tools/. Apply integration.patch with already integrated Midgebit/Skeeterex family branch intact: only change Mosquitan match to mosquitan_authored; do NOT revert earlier small mosquito sculpt. Reconcile shared starter_sculpts selector/JAW case once. If no users of old mosquito fallback remain, remove its obsolete function only during integration, not other helpers. Run targeted native battle and manifold tests before release. No full playthrough.

Blender rebuild: blender -b --threads 3 --python tools/build-northstar-mosquitan.py -- target/mosquitan-guardian
Validator: python tools/validate-mosquitan.py target/mosquitan-guardian/mosquitan-guardian.json
