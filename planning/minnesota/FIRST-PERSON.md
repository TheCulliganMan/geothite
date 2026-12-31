# Minnesota map authoring at eye level

Native 2D owns geography, movement, doors, encounters and scripts. Check the [3D visual contract](NORTHSTAR-3D-VISUAL-CONTRACT-20261227.md) when designing outdoor maps. Include an eye-level approach and reverse sightline in map review. Keep an append-only [review log](FIRST-PERSON-LOG.md) with changes, visible results and unresolved requests.

## Everyday street detail

Use the existing places and people to make the world feel occupied. Show what
a shop sells, where a worker takes deliveries or how residents use a river walk.
Keep normal skies clear of aircraft and blimps. Leave out miniature boats,
tethered toys, novelty spinners and generic festival strings. Keep the original
2D artwork, playable transport and functional landmarks intact.

## Author a viewpoint

Choose a real walkable tile from the compiled map. Include the approach where the player chooses a direction, the entrance or turn itself and the view back. Use the exact chunk ID and runtime movement tiles. Source metatiles cover two movement tiles per axis. Add the relevant rows to [first-person.csv](first-person.csv). The recommendation column records review ideas, not canonical map content.

The native location tester reads CRYSTAL_RENDER_TEST_CAMERA as four numbers. This tool uses zoom step 1, the CSV rotation and pitch, and first-person flag 1. Each rotation step spans 45 degrees. Add four for a reverse view. Positive pitch looks down. At Saint Paul (40,12) the sign fills the view. Step back to (40,17) and tilt up 13 degrees to see the dome. Never override collision to get a shot.

## Capture only images required for the current visual decision

Respect AGENTS.md on builds, evidence and release work. Use the existing native render_at_location example compiled with location-tester, a matching external pack, Python 3 and Pillow. Use fresh disposable location fixtures. Do not load a player's save. Run from the repo root. Set PACK to the local pack path and BASE and CANDIDATE to the relevant example binaries.

```sh
tool=planning/minnesota/tools/first_person.py
python3 "$tool" capture --binary "$BASE" --pack "$PACK" --out target/eye-before civic west
python3 "$tool" capture --binary "$CANDIDATE" --pack "$PACK" --out target/eye-after civic west
python3 "$tool" compare target/eye-before target/eye-after --differences target/eye-differences
```

Use new directories. The tool runs one native --view both process per viewpoint, with a fixed July 15, 2026 afternoon clock. Passive paired capture holds simulation across view switching. Separate 2D and 3D processes can show different NPC positions even at the same clock hour. The renderer still names its 3D image with a legacy 2.5d suffix. The tool labels it 3d in review output. Use --date and --hour on both runs for a different season or light. It rejects missing files, checksum changes and mismatched pack, clock, camera or resolution. A nonzero 2D difference requires inspection. The optional difference images show the largest absolute channel delta at each pixel. Black means unchanged. Paired capture holds each scene within one process, but separate runs can start at different animation phases. Review palette cycling, water animation and actor phase before attributing an image difference to the edit. A zero count applies only to the rendered pixels at those viewpoints.

For an intentional native map edit, changing the pack is expected. Review both sets manually against the intended layout delta. Keep 3D-only fixes in crystal-voxel-view. Do not reshape a native path, edit collision or relocate an actor just to improve a camera angle. Check visual landmarks against actual destinations. Distinguish distant atmosphere from playable ground. Avoid hiding gaps in streamed terrain with new foreground objects.

## Record the decision

Log the source base, pack identity, shot IDs, visible issue, proposed intervention, result and remaining uncertainty. Keep screenshots and generated receipts outside source control. Inspect the images. Pixel differences alone cannot assess composition, movement, sound or playability. Use clips only for questions about motion.
