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

## Badgers, moose, pike and barred owls

Each stage has its own 56×56 front and 48×48 rear drawing. The mask uses
separate marks for opaque white and empty space. The same ink indices drive
the normal and shiny PNGs. The four families use their stable roster IDs.

- Settkit, Braclaw and Riftmaul (MN_348–350) progress from a compact crouch
  through a long digging lunge to a broad stance braced on two heavy paws.
- Wadebud, Rakehorn and Marshrack (MN_295–297) grow from a springing calf
  into a head-down yearling and a mature moose with broad antlers.
- Pikeling, Pikeman and Musketunge (MN_263–265) turn a curled fry into a
  streamlined swimmer and then a deep-bodied adult with flared gill plates.
- Owletch, Hollowl and Gloamowl (MN_325–327) progress from tucked wings
  through a one-legged balancing pose to a dive with both wings in frame.

The native palette projection checks the source images and banks before
applying the normal colors for pike, moose and owls. Shiny colors, field
sprites and save identifiers stay unchanged. The Pokédex uses the manifest
for both fresh exports and updates to older pages.

## Prairie ice guardians, original morphology retained

Driftpeg, Fencicle and Rimeguard (MN_128-130) retain the original
quadrupedal frost-wall morphology, growth, curled/slatted snow-catching
arch, stance and rear crop. The ink craft gives each face a distinct
expressive eye and catchlight, adds darker foot joints, icy rail facets
and light glints on the rear snow caps without a painted eye. No
silhouette replacement is used. Six original CRC guards protect custom
drawings and all four inks retain exact approved normal and shiny palette
words. Actual compiled before/after native ink+mask dumps confirm all
six original masks, including enclosed rail holes and cropped rear
contours, are byte-identical. Both the eight isolated compiled native
mask tests and 225-entry web regression pass. This is an incremental
portrait refinement, not a new species design.
