# Native portrait craft, December 27

This native source pass uses all 225 active front/back sprites extracted from
the verified 2603 gameplay pack, not concept art or an old public ordering.
The three linked winter cloth spirits Mitwist/Mispair/Shawlter were selected
for their unusually flat felt, weak faces, hard block cuff lines and visually
empty scarf folds. The existing source-fingerprint ink layers already added
checker shading. This pass compares and replaces those actual effective layers:
rounded matching eyes, explicit highlights, little expressions, knitted cuff
ribs, side shading, fabric seams, and folded shawl design in both battle poses.

The preimages are exact native 56x56 front / 48x48 back two-bit banks. Original
CRC32s and per-file SHA256s are recorded; no original bank, field pose, species
identity, typing, normal/shiny palette, evolution or save changes. The native
renderer applies edits through its existing four-ink shared portrait pipeline.
The cropped white shawl stays visible: its original mask intentionally retains
the 387-pixel white rear cloth region; new folds are inside that region.

The web assets are the same six final native ink grids expanded through their
original normal and shiny RGB555 inks (12 PNGs). The stage reconciler validates
the hashes and retargets only those exact stable IDs to an immutable art release,
including front, back, normal, shiny and evolution links. All unrelated media,
archive and field sprites are unchanged.

The focused actual predecessor-site regression passed, including all 225
records, preserved archived cards, palette metadata, exact new PNG hashes and
idempotent second staging. Rust native portrait fixture checks all six source
CRCs/output CRCs, changed pixel counts, alternative palette, native background
mask and rejection of altered source drawings. Native build remains a separate
integration step.

## Hibernation bat family, full pose redraw

The second pass redraws all six 56/48-pixel combat poses for
Hushbat/Deepulse/Noctector (MN_334/335/336), preserving the exact native
psycho-flying family and purple/magenta normal and amber/red shiny palette.
The canonical sleepy round juvenile curls into a folded two-rib wing; the
intermediate juvenile has separate ears, real membrane folds, alert eyes,
an insulating layered chest ruff and articulated hind claws; the adult
has asymmetrical three-quarter flight with broad articulated finger
ribs and scalloped trailing membranes, broad ears, layered shoulder
ruff, folded hind claws and tail membrane. Rear views are independently
authored, with rounded nape, rear ear backs and dorsal wing geometry only.
No face is painted on the back of a creature. The new silhouette grid uses
the runtime's existing explicit opaque white and clear markers, not a
white-removal heuristic, so all normal/shiny highlights remain visible.
A connected-component audit found a single occupied silhouette in each of
the six views. The original bank CRC guards all six replacements; complete
native test verifies both palette paths and the exact generated mask counts
(779/1333, 1351/1525, 1857/1703 visible pixels in front/back order).
The static guide now stages 24 PNGs (six stable source species, both views,
both palettes) in one content-addressed release. No field-sprite, ID, type,
moves, ecology or story changes. The staged predecessor regression exercises
all 225 entries and confirms unrelated art/archived content unchanged.
