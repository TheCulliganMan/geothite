# Minnesota clinics and shops

The 19 clinic lobbies and 42 retail interiors share service furniture. Each
room has its own selection of local details. Look for the lighthouse between
the bluffs and the lake at Split Rock, the wheel in the fair stands, and
the river mills in Minneapolis. The clinic heart and brass star mark the
nurse. The monitor and keyboard occupy the public PC square. Store shelves
show the goods, from boots and coiled rope to pansies, mail and fresh bread.

## Editing the artwork

- `art.json` lists all 61 maps under `rooms`. A variation changes a named
  part of that room, such as the register or the counter trim.
- Each entry in `details` gives a pair of 32-pixel block coordinates in
  `at`, the expected hexadecimal block ID in `from`, and four motif names
  in `tiles`. Panoramas span three walking squares and floor medallions span
  four. The original block stays available in the room's private sheet.
- In `recipes`, each two-digit hexadecimal key is the existing block ID.
  Its four names specify the upper left, upper right, lower left and lower
  right walking squares. The compiler resolves variations once, then reads
  the matching entry in `motifs`.
- Each motif has sixteen rows of sixteen two-bit pixels. The four digits in
  `inks` select the palette of each 8×8 tile in the same quadrant order.
  `service.pal` supplies the eight RGB555 palettes from light to dark.

`northstar_service_art::install` binds the rooms to private native tile
banks. Each location-specific block inherits all four collision entries
from its source. Scripts, NPCs,
warp positions, inventory and neighboring maps stay intact. The clinic
recovery lookup recognizes both the original and private clinic banks.

The static test `service_banks_keep_original_map_behavior` takes
`CRYSTAL_SERVICE_PARENT` pointing to a verified Minnesota pack before this
revision. It checks both copies of the map attributes, every collision
quadrant and the complete map records, including maps outside Minnesota.
