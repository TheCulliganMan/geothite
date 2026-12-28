# Adventure puzzle accessibility: Superior cave

Devil's Kettle is now deliberately unchanged in this pass. Its real native
Cedar Approach image already shows an authentic stepped waterfall trail and
the existing sign at (4,12) directs northeast. Actual two-lane summit entry
(12/13,4) goes to (30,32), real ranger at (30,25), optional Kettlurk at
(20,12), and the prior held story pass already clarifies walking up the
east bank, facing west and pressing A from (21,12) without Waterfall. The
native encounter/refusal/return tests remain authoritative.

Instead, Superior Ice Cave had a genuine environmental discoverability
defect: the one authored clue was an invisible BGEVENT_READ on an ordinary
walkable floor tile. Its hidden NeverMeltIce was on an undifferentiated dark
wall with only a vague "far wall" clue.

* Reuse actual native ice_path metatile 0x4c, the cyan wall plaque visible on
  the authenticated Voyageurs Ice B1F map. Place it on the old wall at 1F
  metatile (0,7), readable facing west from (2,15). The nearby native entrance
  ladder remains unchanged. The existing clue program is now physically
  marked (not a secret floor event).
* Reuse authentic 0x49 dangling turquoise frost glyph adjacent to its existing
  twin at B1F metatiles (11,9) and (12,9), marking the existing southeast wall
  cache at (24,18). Read the clue, take the east ladder, follow the lower path,
  and examine the wall from dry tile (24,17). It remains a hidden optional
  item, not a new visible pickup.
* Exact raw e682 ice_path collision for 0x48, 0x49, 0x4c is
  WALL/WALL/WALL/WALL. Native authoring checks this invariant before
  installation. No walking lane, frost slip, warp, battle, encounter table,
  reward flag, quantity or seasonal access condition changes.

The original snow/green cave gate test is unchanged. A new targeted native
controller regression reads the actual plaque, proves collision identity,
faces the real hidden item, collects NeverMeltIce with no seeded receipt,
and checks repeated A cannot claim a second reward. Explicit source page
compiler regression includes the exact marked wall and unique twin frost
cue. No full campaign.
