# Adult vertex-budget corrected revision

Juvenile native mesh is exactly byte-equivalent by decoded parts; adult adaptive sampling remains under 16,500 authored vertices. The original integration patch is identical; replace previous JSON/BLEND/script, do not apply twice.

# Original Northstar F026 mosquito family — cloud production
Model selection: Midgebit (MN_065) and Skeeterex (MN_066) only. Mosquitan unrelated model remains untouched. The juvenile receives tan/violet segmented body, broad oval white venated membranes, long pointed proboscis, small antennae and six tripod legs. The adult receives crimson pleated swollen abdomen, high pointed collar, separate hooked cloak wing lobes and fangs/scowling gaze. Exact installed four-ink palettes are the authority, not arbitrary preview RGB.

Each mesh part carries native joint, smooth normals, three bounded pigment weights and triangles in original native 100-unit pose (x across, y up, z face). Geometry validator proves closed manifold genus-zero sections, outward winding, finite unit normals, nonzero triangle area, in-range color and joint keys, exact contact/extent. Dense continuous surface samples avoid needless extra subdivision. The two species preserve native wing gait and opposing tripod middle leg binding. Native eye tracks and actual jaw/crest/brow pivots remain in integration patch; Blender eye/brow stand-ins are explicitly marked preview_only and excluded from exported JSON. Studio previews are actual cloud Blender renders, not runtime or mockups.

Integration: copy the two models into crates/crystal-voxel-view/models/northstar_species/ and builder/validator into tools/. Apply integration.patch against the original source harness, reconciling shared starter_sculpts edits from other model families (one common JAW import/case). The distinct Midgebit/Skeeterex branch adds real native meshes and old animated eyes/brows/hinges; untouched other species. Run targeted native original-species geometry and exact battle fixture before release. No full playthrough. No runtime tests or deployment from cloud.

Rebuild: blender -b --threads 3 --python tools/build-northstar-mosquito.py -- target/mosquito-family
Validate: python tools/validate-mosquito-family.py target/mosquito-family/mosquito-family.json

Dec 28 adult-only fidelity revision: actual Skeeterex scarlet cape bays, pointed collar, fine cape spars, narrow tapered proboscis and cheek geometry; dynamic native gaze refitted. Midgebit's parsed mesh unchanged. Existing joint ownership and adult vertex budget preserved.
