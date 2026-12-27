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
