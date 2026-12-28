# Clickit → Windhopper: original prairie grasshopper living turbine
MN_143 and MN_144. Exact approved lime/leaf-green young grasshopper and rich yellow/green mature fan-hopper palettes. Clickit has folded dorsal leaf wings, five-ring abdomen, articulated antennae and spring-jump rear legs. The adult gains eight genuine raised, curved turbine-fan blades with pigment edge marks and white tips, more angular facial plates, native concentric spindle sockets and larger spring-piston knees with actual tibial spurs, while retaining anatomy and gait. Not stock insects or identical generic recolors. Actual closed manifold sculpt on exact native rig owners, source 14,814/15,672 vertices under 16.5k target, exact planted contact y=0. Native gaze, brow, mandible and antenna hinges retained at original coordinates; no gameplay changes. Four final studio views use Standard display to preserve RGB555 chroma.

Copy output/hopper-family.json and .blend to crates/crystal-voxel-view/models/northstar_species/, scripts into tools. Apply integration.patch reconciling existing independent shared selector additions; replace only hopper() in wings/insects.rs. Rebuild blender -b --threads 3 --python tools/build-northstar-hopper.py -- target/hoppers; validate python tools/validate-hopper.py target/hoppers/hopper-family.json. Native runtime proof remains required; no full playthrough.

## Clickit original juvenile armor refinement
The exact packed original now informs the dark flatter folded elytra,
lime perimeter seams, visibly angular spring-thigh plates, diagonal
dark rear collar and pale antenna tips. Adult Windhopper's 43 authored
parts are identical; all joints, planted contact geometry, eye/jaw
anatomy and the raw and normalized neutral envelope remain unchanged.
Whole-family manifold validation refreshed. CPU exact source preview
and geometry tests do not establish native battle animation acceptance.
