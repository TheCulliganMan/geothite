# Adult vertex-budget corrected revision

Juvenile native mesh is exactly byte-equivalent by decoded parts; adult adaptive sampling remains under 16,500 authored vertices. The original integration patch is identical; replace previous JSON/BLEND/script, do not apply twice.

# Wrigglet → Pupump — original native cloud models
MN_151 is a J-shaped marsh larva with a continuous curved muscular abdomen, single true recessed breathing siphon, segmented green cuticle, feeding feelers and dark rounded head capsule. MN_152 is a distinctly upright reservoir pupa, overlapping closed violet wing cases, mint pleated chest, curled tail and twin evaluated hollow air-trumpet surfaces. Not stock insects or generic oval cocoons. Preserve exact installed four-ink palettes and canonical stage proportions. Mosquitan final adult remains independently rendered, not part of this bundle.

Every imported part carries actual native joint owner, positions, unit normals, bounded pigment coverage, outward closed manifold triangles and the exact pose bounds in validation.json. Studio eyes/brows are preview-only; runtime uses the native articulated gaze and jaw/antenna pivots preserved by patch. No new flap animation for the closed pupa. Front and rear previews are actual Blender CPU renders, not native captures. Targeted native game verification still required, no complete campaign.

Copy models into crates/crystal-voxel-view/models/northstar_species/, scripts into tools/. Apply integration.patch, reconciling shared starter_sculpts family branches/JAW import with other model family patches. The local insects.rs wriggler function is replaced; unrelated creature generators untouched.

Rebuild: blender -b --threads 3 --python tools/build-northstar-wrigglet.py -- target/wrigglet-family
Validate: python tools/validate-wrigglet-family.py target/wrigglet-family/wrigglet-family.json
