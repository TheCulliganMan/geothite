# Northstar creature progression review, 2026-12-27

Audit scope: 225 active effective Dex identities in installed release 2603;
native Guide encounter tables and the verified shipped pack, not proposal-only
species. No playable creature art, ID, number, evolutionary method,
existing move ID, machine compatibility, or encounter rate is changed.

## Findings

- The prior typing correction is sound: each of the 225 active species'
  actual evolution edges retains its previous type(s). There are no
  identical level-up move lists. Do not flatten original line identity.
- 35 forms shown in effective ordinary grass/water habitats had no native
  available slot below their next level evolution (including late juveniles
  such as Cindore, Scraplow, Trailpup and Settkit). Native challenge scaling
  already retained roughly a quarter of authored draws, but it couldn't
  make a level-34 base Cindore into a young creature.
- Numerous two-stage lines start around 260–300 BST and jump by over 200
  at evolution. Their first form is often disproportionately frustrating.
- Widespread lake and coast pools repeated the same few species. Scutlet
  appeared in 45 raw maps, Bristub and Tesslarv in 39 each. The goal is
  distinction between habitats, not systematic removal of regional staples.
- Fossil acquisition, gifts, legendary quests, rods and user-approved starter
  lines remain intact and separate. Species already accessible through
  fishing, restoration, quests or breeding are not arbitrarily made wild.

## Changes

The exact reviewed data is `quality-progression-20261227.json`: 72 slot edits,
one new reachable nursery level for each of 35 evolving forms, in original
appropriate habitats. Distinct physical microhabitats stay coherent all day;
broader routes retain the original challenging bands at the other times.
Deepulse, Aurorill, Mantlsnail, Skatuff and Pasquib become findable at a modest
nocturnal slot rather than forcing a 1% grind; their prior local resident is
moved, not deleted. Water changes distinguish the Duluth ore harbor (Tugget),
Grand Marais nocturnal Burbot (Keypout), North Shore softshell (Hissip),
Itasca loon (Loobit), Leech surface beetle (Rondive), Ribbon river mayflies
(Mayquip), and western prairie wetlands (Pothollow). Every previous
map/species/level remains an accepted real save origin.

Sixteen vulnerable first forms gain +26–36 BST, principally bulk or their
signature attacker stat, no final-stage or starter changes. Tesslarv gains
Silk Stitch at 14, Rustlebee Needle Sip at 15, Clickit has Fury Cutter at 15,
Keypout has Night Shade at 16, and Rillbow has Low Kick at 16. These are
specific lessons, not duplicate universal move sets. Existing partners keep
their actual learned moves, experience, DV, items and IDs. The exact
preimage migration adjusts idle party/storage stats while retaining damage
and fainted flags; suspended battle snapshots retain their already
calculated combat stats.

Verified statically against 2603 native Guide and pack: all 72 old slot
preimages match; all chosen species and move IDs exist; all seven new water
entries preserve the old species/level in another local time pool.
Native runtime focus tests exercise the actual scaling doses and previous
save origins, exact old partner migration, and effective native Dex stats
and encounter export. These must run in the integrated candidate before
publishing. No full-game playthrough is part of this review.
