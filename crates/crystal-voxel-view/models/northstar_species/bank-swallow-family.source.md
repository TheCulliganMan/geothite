# Burrowbill → Bankwing: original Mississippi bluff bank swallow
MN_337, MN_338 exact native original palette and proportions: small folded-wing orange-cheeked blue burrow chick, maturing into broader fork-tailed adult with separate open excavation wing arch, colored channel rims, overlapping coverts and individually shaped swept primary feathers. No artificial carried nests/buildings or identical bird recolor. Authoring sampled 24/28 closed native parts, 11,638/13,954 source vertices with head/body/wing/wingtip native owners. Actual native articulated beak, gaze, brow, walking feet and reinforced digging claws remain original code and unchanged contact. Editable Blender source, four real studio views, original native art/palette checksums, no stock models.

Copy output/bank-swallow-family.json and .blend into crates/crystal-voxel-view/models/northstar_species/; scripts into tools. Apply integration.patch while reconciling other independent loader additions. Replace only swallow() in wings/birds.rs, no modification to existing loon or other species. Native runtime tests remain required; no full playthrough. Rebuild blender -b --threads 3 --python tools/build-northstar-bankwing.py -- target/bank-swallow ; validate python tools/validate-bankwing.py target/bank-swallow/bank-swallow-family.json.

## Juvenile ocular cheek and feather refinement
Burrowbill's original round cap and folded wings retain the previous
20-component, 10,294-vertex authored skin. Orange cheek and breast are now
a continuous frontal color field; the high forked tail has narrow rust
streaks instead of broad orange interiors. Thin wing vanes retain their
eight exact native wing-tip owners. The moving white/pupil/edge tracks
are seated deeper and turned onto the cheek, while both brow hinges,
radius, jaw, feet and entire neck/neutral envelope remain unchanged.
All 28 Bankwing parts are exactly unchanged. Updated the legacy topology
validator's juvenile part count and source bounds to match the existing
round-cap revision. CPU neutral proof only; actual battle motion pending.
