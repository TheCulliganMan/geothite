# Aldercrest Estate: Duluth's haunted mansion
Optional Duluth side dungeon; no Team ICE, badge, League, or legendary-capture requirement. This is a runtime-local revision of the mansion introduced with the North Bell, preserving the three existing map identifiers and world entrance. It does not alter the ship.

## Floorplan and stairs

All three floors share a 26-by-20 movement-square footprint (13 by 10 metatiles). Their painted furniture and walls use the existing mature timber art with native house collision. The vestibule and main runner are safe from random encounters. Each short partition opens into a usable adjacent room or passage, not a duplicate blank annex.

* **Hall (1F)**: entry/keeper beside the central runner, tall pipe organ and music/library at northwest, grandfather clock and stair hall upstairs to the east, side parlor and dining room. The front carpet returns to the mansion entrance on Duluth.
* **Gallery (2F)**: the east down flight meets Hall's east up flight on exactly the same shaft at (20,2). Two bedchambers open from the picture gallery; Lady Maren's portrait and model steamer are distinct full objects. The west up flight at (2,2) leads to the attic.
* **Attic (3F)**: the west down stairs meet the Gallery's west stairs at (2,2), real nursery/storage wings, furniture and cobwebs, toys around a clear central glowing toy steamer. No pseudo-stair exits along upper floors' south walls.

The numbered warp pairs are retained: landing 3 on each floor, 5 for the upper-flight return landing. Going upstairs and back down from a shaft arrives at its matching safe square. Stairs have painted UP/DOWN treads and actual destination floor plaques. Existing manor IDs, front door, keepsake events and Spell Tag receipt are retained. Old blocked Continue squares are repositioned to the appropriate floor's safe landing only; legal positions, party/pack/flags and already collected prize survive.

## Story

Aldercrest is an original iron-and-shipping fortune estate inspired by the atmosphere and layered domestic history of Duluth's historic lakefront mansions, not a recreation of any real family's tragedy or layout. Lady Maren Ashwick and her long-serving attendant Iona both died on a winter night amid an inheritance dispute. Their spirits have remained in the sealed rooms, while the organ and household bells sound without a hand. The first arrival tells the player this directly; the estate's caretaker stops the player and asks for help rather than relying on an optional notebook.

1. **Hall:** the keeper's request and Iona's manifested Ghost point toward the actual pipe organ (6,3), where a stitched red mitten contains Iona's clue to a hidden key.
2. **Gallery:** an automatic eerie bell/portrait scene draws the player toward the ore-steamer model (19,7); Maren's apparition says she would never sell the house. The optional portrait explains the source of the Ashwick fortune and their relationship with Iona. The brass key reveals the next destination, and the west stairs lead there.
3. **Attic:** both spirits wait beside the illuminated toy steamer (12,9). Its hidden box only opens with the two keepsakes. The original signed will reveals Maren wanted Aldercrest preserved as a refuge for people and lost Pokémon; Iona protected it from the heirs, who falsely claimed Maren sold the house. The signed will disproves their story. The spirits move toward the boat, exchange thanks and fade on the final bell.
4. **Return:** the caretaker acknowledges the recovered will and vows to keep the estate open. A separate Spell Tag receipt remains beside the will until a full Pack has room for it.

No optional portrait, hidden pixel, third collectible, forced capture, violence depiction or badge is required. Existing `EVENT_MN_DULUTH_NELL_*` flag identifiers deliberately survive the story rewrite, including older resolved saves. Legal movement squares, existing claims, item counts, Ghost habitat rates, map/warp IDs and all native floor art remain intact. Ordinary wild Ghosts still visit the estate after the haunting is resolved.

## Habitats

Eight named indoor habitat zones are distinct, not universal room grass; no encounters at the front entry, stairs or attic finale. Each uses the native seven slots and ordinary daytime/nighttime encounter rate. The Guide's habitat generator samples real walkable collision and zone membership, including indoor floor.

- Hall: parlor and dining (morning/day 10, night 16 per 256).
- Gallery: two bedrooms (14,14,20) and picture gallery (12,12,18).
- Attic: west and east storage (16,16,22) and cold corridor (14,14,20).
- MITWIST, OWLETCH, CROWSCARE, MISPAIR, HOLLOWL, DOUBLEHEX and rare WRECKQUIEM; level 28â€“39 authored, with the existing Northstar dynamic encounter policy unchanged. All residents must be genuine Ghost-types in the installed registry. Night and upper floors favor stronger ghosts.

Native tests cover actual door input/three arrival scenes, item acquisition, full Pack and retry, aligned stairs in both directions, Continue after upper landing and return, actual battle starts in each floor's habitat, scope-limited old tile repair, native day/night Guide maps, and clickable Guide habitat serialization with real Ghost roster and positive rates. These are targeted local checks; they are not a full campaign replay or deployment.
