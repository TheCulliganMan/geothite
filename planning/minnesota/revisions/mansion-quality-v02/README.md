# Captain Nell's haunted mansion
Optional Duluth side dungeon; no Team ICE, badge, League, or legendary-capture requirement. This is a runtime-local revision of the mansion introduced with the North Bell, preserving the three existing map identifiers and world entrance. It does not alter the ship.

## Floorplan and stairs

All three floors share a 26-by-20 movement-square footprint (13 by 10 metatiles). Their painted furniture and walls use the existing mature timber art with native house collision. The vestibule and main runner are safe from random encounters. Each short partition opens into a usable adjacent room or passage, not a duplicate blank annex.

* **Hall (1F)**: entry/keeper beside the central runner, tall pipe organ and music/library at northwest, grandfather clock and stair hall upstairs to the east, side parlor and dining room. The front carpet returns to the mansion entrance on Duluth.
* **Gallery (2F)**: the east down flight meets Hall's east up flight on exactly the same shaft at (20,2). Two bedchambers open from the picture gallery; Captain Nell's portrait and model steamer are distinct full objects. The west up flight at (2,2) leads to the attic.
* **Attic (3F)**: the west down stairs meet the Gallery's west stairs at (2,2), real nursery/storage wings, furniture and cobwebs, toys around a clear central glowing toy steamer. No pseudo-stair exits along upper floors' south walls.

The numbered warp pairs are retained: landing 3 on each floor, 5 for the upper-flight return landing. Going upstairs and back down from a shaft arrives at its matching safe square. Stairs have painted UP/DOWN treads and actual destination floor plaques. Existing manor IDs, front door, keepsake events and Spell Tag receipt are retained. Old blocked Continue squares are repositioned to the appropriate floor's safe landing only; legal positions, party/pack/flags and already collected prize survive.

## Story

The player's first entrance starts the keeper's clear request; the keeper remains near the door to repeat it. Captain Nell once kept two MITWIST and a toy steamer. The mitten is trapped inside the pipe organ and the winding key is in the model steamer in the gallery. Ghost actors point toward the actual large illustrated fixtures. Arrival on both upper floors announces the next action; the attic centerpiece gives an exact missing-item clue. Neither the portrait, another collectible nor an obscure hidden note is required.

Retrieve the red mitten at the organ (6,3) and the winding key at the gallery model (19,7), in either order. A-button at the glowing attic boat (12,9) reunites its two visible companions, with movement and departure; the keeper acknowledges the change afterwards. The Spell Tag is a separate receipt: a full Pack cannot erase the successful reunion, and retry grants it once. Older completion flags also count. Regular Ghost encounters remain available after the story.

## Habitats

Eight named indoor habitat zones are distinct, not universal room grass; no encounters at the front entry, stairs or attic finale. Each uses the native seven slots and ordinary daytime/nighttime encounter rate. The Guide's habitat generator samples real walkable collision and zone membership, including indoor floor.

- Hall: parlor and dining (morning/day 10, night 16 per 256).
- Gallery: two bedrooms (14,14,20) and picture gallery (12,12,18).
- Attic: west and east storage (16,16,22) and cold corridor (14,14,20).
- MITWIST, OWLETCH, CROWSCARE, MISPAIR, HOLLOWL, DOUBLEHEX and rare WRECKQUIEM; level 28–39 authored, with the existing Northstar dynamic encounter policy unchanged. All residents must be genuine Ghost-types in the installed registry. Night and upper floors favor stronger ghosts.

Native tests cover actual door input/three arrival scenes, item acquisition, full Pack and retry, aligned stairs in both directions, Continue after upper landing and return, actual battle starts in each floor's habitat, scope-limited old tile repair, native day/night Guide maps, and clickable Guide habitat serialization with real Ghost roster and positive rates. These are targeted local checks; they are not a full campaign replay or deployment.
