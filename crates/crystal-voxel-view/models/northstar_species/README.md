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
