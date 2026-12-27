# Northstar hero wardrobe — Blender vertical slice

Original editable Blender components selected into the live regional Figure,
not disconnected static accessories. The hero's six-panel cap and tailored
bill, the actual field ranger's longer woodland visor, five shaped backpack
shells with sewn zipper/pull, and both molded sneakers (outsole, midsole,
upper, toe bumper, padded collar, crossed laces and side stitching) are
native Head/Chest/LeftFoot/RightFoot skin groups with semantic color roles.
The actual native face, all existing hair styles, interactive outfit/menu
selections, run/cycle/walk poses and authored NPC identity remain intact.

Blender 4.5 LTS rebuild from repo root:

    blender -b --threads 2 --python tools/build-northstar-hero-wardrobe.py -- target/hero-wardrobe

The Blender file remains in original native bind space, and the evaluated
JSON is the renderer input. The script also creates an isolated studio
accessory proof, not a simulated game screenshot. Palette values in the
studio are illustrative; native colors follow the actual chosen player
or ranger wardrobe. A native build should prove front, rear, walking,
custom hair choices, and the actual field ranger identity before release.
