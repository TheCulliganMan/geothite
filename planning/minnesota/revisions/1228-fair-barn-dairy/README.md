# Fair Barn / Dairy: exact 2801 source-backed redesign proposal (source-held implementation)

The actual 2801 base PNGs and crops are in defect-02.png. Barn is 8×8 and Dairy 10×8 walking tiles; each currently has only 48 FLOOR tiles and both exterior structures are far more substantial. Design as complementary destinations, not two reused rural houses. No real-world organization names. Preserve original NPCs, identities, warp IDs, reward flags and script branches.

## Strong practical expansion
Both proposed footprints are 28×18 walking (14×9 metatiles). Keep the entire old room in its NW rectangle, including all original blocks exactly, and make an L-shaped eastern exhibition wing. This preserves the real doorway and warp IDs, while adding genuine space. New wing starts x8 in Barn / x10 in Dairy. Old-side lower margin remains solid wall/void so existing exits remain a threshold instead of a carpet in the middle of an expanded room. The source receipt fair-barn-dairy-redesign-spec.json includes complete proposed raw block vectors, roles, notes and exact cameras. fair-redesign-plan.py reads dd083 pack, validates all original blocks unchanged and proves BFS access to all display southern approaches, original staff/Pokémon contacts, and all new wing cameras. Results: 218 Barn, 204 Dairy connected cells excluding fixed actors and exit warps. The collision plan is implemented in source; it has not been integrated or rendered in the native game.

Use current crates/crystal-assets/src/quality_interiors.rs + plan JSON precedent 1228-grandstand-stadium/plan.json. Already verifies original addresses, source bank, exact source blocks, no scripted block edits, event identity, and newly authored note reachability. Plans use 4 source-draw glyphs per metatile. Draw new wing via plan draw aliases; keep original art for old room or use source-authenticated furniture aliases preserving identical role. Barn bank mn_home_traditional_house_fairbarn 00 (all WALL) / 04 (all FLOOR); Dairy shared bank gate 40 (all WALL) / 44 (all FLOOR). Do not change shared global collision definitions/palette. Legacy timber_interiors/field_rooms/commerce.rs matches only old dimensions; inspect how Grandstand plan renderer bypasses old size-specific draw rules and retains original NW art. Generic 3D house-wall mapping is NOT enough; build physical wing furnishings using exact plan footprints/banks. Final architecture must not be flat wall/printed furniture.

## Barn exhibit
Warm weathered honey cedar, mellow red trim, cream boarding, straw and concrete floor divider. Raw WALL support clusters distinct, not repeated sprites. Central x16–19 circulation axis remains roomy. Original MnFairBarnVolunteer (5,3) and Oatlet MnFairBarnMoomoo (3,3), normal pose/facing. Retain south viewing (5,4)/(3,4). Existing fence (0..3,5 and 6..7,5) remains.

Proposed displays on qualified WALL support, each reachable FLOOR directly south:
- (12,3) grooming/feed station: brushed oatlet silhouette illustration, actual brush, trough, straw.
- (20,3) blue-ribbon judging kiosk; fictional Fair pennant.
- (12,7) birthing/health exhibit: veterinary tools, livestock chart; no invented healing feature.
- (20,7) hay loft/bedding stacks; raised timber edging.
- (12,11) draft harness rack and feed mix display.
- (20,11) species/farming history station, wooden gate, Minnesota-themed exhibit photo.
Southernmost WALL support: straw bales, stable partition, clean wash station and exit-free boundary; not notes on bottom row. Additional actors not necessary; use true script/sprite if later added without changing existing IDs.

## Dairy exposition
Cream/teal enamel, stainless equipment and copper. Washable tile demonstration side and warmer wooden spectator gallery, never cabin clone. x18–21 aisle. Demonstrator lass (3,1) and BUTTERMUSE MnFairButterArtist (6,1) stay behind original COUNTER, interaction from (3,3)/(6,3) across (3,2)/(6,2).
- (14,3) cooling stainless vat, copper piping, level display, temperature readout.
- (22,3) butter sculpture display (Buttermuse motif, churning, blue ribbon).
- (14,7) insulated cream separation station; tray shelving.
- (22,7) chilled tray demonstration with varied butter pieces, gentle clue tied to CHILL TRAY without new flags.
- (14,11) dairy-to-table informational kiosk, labeled cartons/cream.
- (22,11) cleanout/display sink and refrigeration gauges.
Physical islands/rear walls must not extend into adjacent note approach FLOOR. Walkable display lanes, not maze; no duplicate Pokecenter counter/teleporter decals.

## Actual baseline and future native QA
- Pack SHA dd083bf8db3812f941e6205b7c1d7f0770875f405f1a317a0901e709fb326a04.
- Barn source MnStateFairgrounds(7,51) exact index3 into target warp3 (3,6); original exits indices1–2 (3,7),(4,7) return target4, arrival warp3 also target4. Native exterior floor (7,52); native old staff/species contacts (5,4) Up/(3,4) Up. New wing cameras (17,8),(18,13).
- Dairy source MnStateFairgrounds(75,51) exact index5 into target warp3 (3,6), exits indices1–2 (2,7),(4,7) return target6; arrival warp3 target6. Native exterior floor (75,52). Native contact positions (3,3),(6,3) Up across real counter. New wing cameras (19,8),(20,13).
- Actual 2D+3D captures at exact map/date/hour July1 noon. Before/after two cameras per new wing plus both original actor interactions. Verify actors SPRITE_POKEFAN_F, SPRITE_OATLET, SPRITE_LASS, SPRITE_BUTTERMUSE, correct text/source IDs, stamp repeat/persistence, brush correct/incorrect and tray correct/incorrect, no fee twice/recovery change, exits real (7,52)/(75,52), no user saves/full playthrough.
- fair_recovery.rs expects (5,4) Barn old address. northstar_current/beacon_fair.rs installs EVENT_MN_FAIR_BARN_STAMP and EVENT_MN_FAIR_DAIRY_STAMP, brush NECK (not tail), CHILL TRAY (not warm). state_fair_scripts.rs, fair_festival.rs, northstar_afterglow.rs refer to original activity scripts.

Implementation status: native package plan registered and original 128 dedicated 16px art tiles authored; exact room relief uses geometry for troughs, brush racks, hay bales, judging panels, veterinary equipment, history boards, vats, sculpture, cooling tray, cartons and wash stations. Every local geometry piece stays within its authenticated blocked source cell. This is a source-held change. Run py -3 tools/check-fair-barn-dairy.py --pack <verified dd083 pack> (source, BFS, art/role and note contracts) and rustc --edition 2024 --test tools/check-fair-barn-dairy-geometry.rs -o <temporary executable> followed by the executable (production module compiled with geometry recording stubs, not a native render). Both checks passed. Source-art preview is only a preview, not a runtime image. Native/candidate integration must still prove the actual two room captures and interactions.
