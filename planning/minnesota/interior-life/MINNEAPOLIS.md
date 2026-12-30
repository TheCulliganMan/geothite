# Minneapolis room and door manifest

Headwaters has 40 city doors on disk. The Echoes runtime adds the mill clinic
at warp 81. This review covers all 41 street entrances, the remaining five
store maps and six connected ICE maps. Of those 52 addresses, 41 have changed
and 11 retain their established rooms. Both clinics also lead to the shared
upstairs service map.

[Interior contracts](../interiors.json) reserve space for the source builders.
The table uses the installed Headwaters maps, the
[mill clinic addition](../../../crates/crystal-assets/src/mill_clinic.rs)
and [player arrival rules](../../../crates/crystal-assets/src/minnesota_door_arrivals.rs).
A street warp targets #3. **Anchor** is that indexed position. **Mat** is the
actual walk-in square, facing up. Step north from it into the room. Reverse
the approach and step south on either exit carpet to return via the next even
street warp, one square south of the listed door. The Game Corner enters on
carpet #2. The other entrances use #1. For example, the Mart returns through
#6 to (71,26).

All numbers are movement squares from the northwest. Names omit
`MnMinneapolis` unless they start with `MnIce`. The door column includes the
earlier address when it moved. Seven anchors supersede reservations, at #1,
5, 11, 29, 43, 61 and 71. The arrows beside people indicate which way to face
from a clear standing position. These are static routes through the collision
and event records. They do not claim a played encounter.

## Street entrances

| # | Room | Door | Anchor | Mat | Review and usable approach |
|---|---|---|---|---|---|
| 1 | Pokecenter1F | 63,25 | 3,5 | 3,7 | Retained. North to 3,3 ↑ across the healing counter. Cross row 4 to 9,2 ↑ for the PC. West along row 6 to stairs at 0,7. |
| 3 | Gym | 64,33 | 6,19 | 6,21 | Retained mill switches. Go west to 4,16 ↑, through the open feed at 4,10, then 8,8 ↑. Both feeds open the upper gate to 8,3 ↑. Return through open gates. |
| 5 | Mart | 73,25 → 71,25 | 6,6 | 6,7 | Changed. Cool floor, clerk's family sign and ball display. West along row 6 to column 3, then 3,3 ← across the till. |
| 7 | DispatchOffice | 25,33 | 10,14 | 10,15 | Retained Rail Dispatch and ICE occupation. Either join trigger on row 13 leads to 11,8. Copy at 9,12 ↑ and cell latch at 11,6 →. Reed's route to 5,2 and the revealed ladder at 5,4 stay clear. |
| 9 | DispatcherHouse | 23,41 | 5,6 | 5,7 | Widened to 14. Family photograph, timetable, mail, screened double bed. North to 5,3 → for Jo, then 6,5 → for Ellis after rescue. Row 5 continues to the bedroom. |
| 11 | SupplyCoop | 7,9 → 9,11 | 6,6 | 6,7 | Widened to 16. Grain hoppers, sacks, scale and lathe. Approach the scale from 8,6 ↑. Cross the open grating on row 5 to the west till at 3,3 ←. Row 2 reaches the work bay east of the sack rack. |
| 13 | GrainExchange | 22,9 | 5,6 | 5,7 | Widened to 16. Quote boards over the trading desk, sample mill, weigh books and bag stacks. Host from 5,3 →, clerk from 6,5 →. Row 6 reaches the new ledger island. |
| 15 | ToolWorkshop | 24,15 → 24,17 | 2,6 | 2,7 | Changed. Stone machine floor, lathe and tool rails. Bicycle host from 2,5 ↑ and wheel from 9,5 ↑ via row 6. |
| 17 | PrintShop | 47,9 | 2,6 | 2,7 | Changed. Screw press, rollers and ink supplies. Host from 2,5 ↑, apprentice from 5,6 ↑, PC from 5,2 ↑. |
| 19 | FoundryMuseum | 8,19 → 10,21 | 2,6 | 2,7 | Widened to 14. Wheel from 2,5 ↑. Go around the west side to 4,3 ↓ for grain. Rows 2 and 3 reach the machine gallery. Archive from 6,6 ↑ and Magnet host from 4,6 ↑. |
| 21 | ArtsStudio | 19,19 → 19,21 | 2,6 | 2,7 | Widened to 12. Separate easels and mixing bench. Artist from 2,5 ↑, model from 5,6 ↑, then row 3 to the east work area. |
| 23 | MusicRoom | 57,9 | 5,12 | 5,13 | Changed. Bracketed keyboard and speakers. Cross row 8 to 7,5 ← for the host. Side aisles 1 and 10 reach the stage and lead back around the apron. |
| 25 | CommunityLibrary | 66,9 | 5,8 | 5,9 | Changed. Reading desk and book rug clear of the stacks. Row 8 to column 2 for 1,3, column 9 for 10,5 and 11,8 ↑ for 11,7. Librarian from 8,6 ↑. |
| 27 | NortheastHome | 74,9 | 2,6 | 2,7 | Changed. Loom rug, kitchen and tea table. Host from 2,2 ←, teapot from 9,4 ↓ via row 4. |
| 29 | GardenShop | 47,17 | 6,6 | 6,7 | Widened to 18. The cart lane at columns 6–7 runs between flower and fern benches to hanging vines. Cross row 2 to the west till at 3,3 ←. Return via row 6. Two more paired lanes at 10–11 and 14–15 serve the greenhouse. |
| 31 | RiverNaturalist | 55,17 → 53,17 | 2,6 | 2,7 | Changed. Owl specimen case, camera and plant notes. Naturalist from 2,4 ↑ and student from 3,6 ↑. |
| 33 | BoatHouse | 9,29 | 2,6 | 2,7 | Changed. Canoe rack, nets and repair bench. Boat host from 2,2 ←. Follow row 6 to 9,5 ↑ for the display. |
| 35 | AnglerHome | 19,29 → 17,29 | 2,6 | 2,7 | Widened to 14. Two beds and a tackle corner separated from the stove. Angler from 2,4 ↑ and child's portrait from 8,5 →. Enter the sleeping bay via row 6. |
| 37 | LakeCabin | 7,45 | 2,6 | 2,7 | Widened to 12. The old ID belongs to a lakeside walk-up. Loon rug, wall rack, bed and reading corner. Host from 2,5 ↑, blue-feather book from 6,6 →. Row 5 passes above the book. |
| 39 | Greenhouse | 25,55 | 2,6 | 2,7 | Widened to 12. Glass lights and seedling beds. Grower from 2,5 ↑, helper from 5,6 ↑, east propagation room along row 6. |
| 41 | BridgeHome | 27,21 → 25,23 | 3,6 | 3,7 | Widened to 12. Bridge clock, map desk and partitioned sleeping alcove. From row 5 turn north at 2,4 ↑. Visit the neighbor from 5,6 ↑ and cross row 5 to the alcove. |
| 43 | DepartmentStore1F | 54,35 | 7,6 | 7,7 | Changed. Pearl floor, balls and travel supplies. North to row 3, then 10,3 ↑. Reach elevator 2,0 and stair 15,0 from the side aisles. |
| 45 | BattleClub | 70,45 | 10,14 | 10,15 | Changed. Ring, equipment lockers and trophy cases. Follow column 10 and branch along rows 11 and 6 to trainers at 5,10, 14,10, 5,5 and 14,5. Inez's double challenge stays opt-in. |
| 47 | CedarHome | 63,51 | 3,6 | 3,7 | Widened to 12. Short pie counter, kitchen and mother's bed. From row 5 use 2,4 ↑ for the host and 5,6 ↑ for the neighbor. The north side of the former four-square table now opens onto the kitchen. |
| 49 | CommunityKitchen | 73,53 | 2,6 | 2,7 | Widened to 12. Serving bell, hot line and supper table. Follow row 5 to 5,3 → through the counter to the cook, or face left for the diner. Pass south of the counter at row 6. |
| 51 | CouriersDesk | 76,59 | 2,6 | 2,7 | Changed. Intake desk, mailboxes and parcel staging. Clerk from 2,5 ↑, then row 6 to 9,5 ↑ for the dispatch counter. |
| 53 | FieldClub | 17,51 | 5,8 | 5,9 | Changed. Herringbone floor, field station and owl inlay. Host from 5,3 →, bird counter from 8,6 ↑. |
| 55 | GardenersHome | 7,57 → 5,57 | 2,6 | 2,7 | Widened to 12. Kitchen, separate beds, plant work surface. Gardener from 2,5 ↑ and child from 5,6 ↑. Turn north at column 6 and east across row 5. |
| 57 | ArrivalInfo | 45,59 → 43,59 | 2,6 | 2,7 | Changed. Ticket desk, clock and map alcove. Host from 2,5 ↑. Row 6 to column 7, then 7,4 → for the directory. |
| 59 | RiverInn | 53,59 | 3,6 | 3,7 | Widened to 12. Bell desk and guest rooms. Host from 2,4 ↑, original rest bed from 6,2 or 6,3 →. Row 5 connects the additional guest beds. |
| 61 | SouthMarket | 62,59 | 6,6 | 6,7 | Widened to 16. Slatted produce island at 4–5,4–5 and a bread cart at 9,4–5. Approach the crates from 4,6 ↑, then turn north at column 3 to the till at 3,3 ←. The opening at columns 10–11 leads along the hot stall and back to row 6. |
| 63 | MillWorkersHouse | 71,59 | 2,6 | 2,7 | Widened to 16. Crew portrait, work lockers, hot plates and sleeping quarters. Host from 2,2 ←, wheat from 9,4 ↓. Continue east along row 4. |
| 65 | Bookbinder | 74,17 | 2,6 | 2,7 | Changed. Binding press and thread bench face across the aisle. Binder from 2,5 ↑ and apprentice from 5,6 ↑. |
| 67 | CooperativeFlat | 44,51 | 2,6 | 2,7 | Widened to 14. Shared meal and extra sleeping bay. Healer from 2,5 ↑, linen note from 8,4 →. Both southern rows continue east past the cupboard. |
| 69 | ToolFlat | 51,51 → 49,51 | 2,6 | 2,7 | Widened to 14. Tool shelf and separate sleeping bay. Doll host from 2,2 ← and broom tools from 2,4 →. Cross east on row 5. |
| 71 | CornerHome | 56,51 | 3,12 | 3,13 | Changed. Game Corner marquee, coin service and prizes. Coin Case from 3,9 ←. Go north to 3,4 ↑ and along row 4 to prize positions 16 and 18. Machine aisles at columns 5, 8, 11, 14 and 17. |
| 73 | RiverFamilyHome | 15,9 → 15,11 | 2,6 | 2,7 | Widened to 16. Model boat worktop and family sleeping bays. Mystic Water host from 2,4 ↑ and keepsake from 7,6 →. Cross above the chest on row 5. |
| 75 | GardenFlat | 60,17 | 2,6 | 2,7 | Changed. Compact apartment with cooking wall, bed and window boxes. Berry host from 2,5 ↑ and neighbor from 5,6 ↑. |
| 77 | PatternStudio | 67,17 → 65,17 | 3,6 | 3,7 | Widened to 12. Short loom, spools and cutting table. Host from 2,4 ↑, maker from 5,6 ↑. Cross row 4 to the press. |
| 79 | MillForemanHome | 60,45 | 2,6 | 2,7 | Widened to 16. Roll book, separate family beds and south kitchen. Strength host from 2,5 ↑. Turn north at 4,5 for 4,4 ↑. Follow row 5 to the kitchen. |
| 81 | MillPokecenter1F | 50,43 | 3,5 | 3,7 | Retained. Shares clinic art and nurse/PC approaches with #1. Recovery and all three city links use #82. |

## Connected rooms

| Address | Review and return |
|---|---|
| DepartmentStore2F | Changed. Pharmacy sign, aid case and cool floor. From 15,0 take row 2 to 11,5 →. Stair 12,0 continues up. |
| DepartmentStore3F | Changed. Ash floor and battle equipment. From 12,0 take row 3 to 6,3 ↑. Stair 15,0 continues up. |
| DepartmentStore4F | Changed. Scales, vitamin jars and sage floor. From 15,0 take row 3 to 11,5 →. Stair 12,0 continues up. |
| DepartmentStore5F | Changed. Disc rack and sleeves around the move kiosk. From 12,0 take row 3 to 8,3 ↓. Return down the same stair. |
| StoreElevator | Retained. All five floors use 2,0. Panel from 3,1 ↑. Both mats at 1/2,3 return to the selected floor or the boarding floor. |
| MnIceCargoBasement | Retained. Dispatch arrives at 4,19. Approach breaker 23,16 from the east. Open 22,6 to ladder 23,4 and the 8,16 shortcut back toward Dispatch. |
| MnIceOperations | Retained. Arrival 4,19, return 5,18. North via column 14 to Records at 15,2. Keep the coded door at 16,14 and relay link at 27,18. |
| MnIceRecords | Retained. Arrival 8,19, return 9,18. Via row 12 and column 12 reach Maintenance at 13,2. Panel H pairs 27,8 with Operations 5,4 for access to Ada at 25,5. |
| MnIceMaintenance | Retained. Arrival 4,19, return 5,18. West via column 3 to row 11, north to panel A at 11,4. Keep workshop door 14,6 and Ollie at 25,7. |
| MnIceTransfer | Retained. Arrival 4,19, return 5,18. Read evidence from 10,12 ↑. B and E lead to Records, F to Maintenance and G to Operations. Keep both gated bays. |
| MnIceRelayFloor | Retained. Arrival 4,15, return 5,14. Follow row 10 to column 17 and row 14 to column 20. Holding switch from 20,3 ↑. Preserve Reed's scene. |
| Pokecenter2F | Shared exception outside the 52. The clinic stairs link to #1 on this map. The existing return script selects the originating clinic. |

## Authoring and review

[Room plans](../revisions/rooms-v01/minneapolis.json) match the installed
bank and metatile rows. Each drawing row names 16-pixel squares. A dot leaves
the [public room drawing](../revisions/rooms-v01/public-woodwork.json) in
place. The matching [runtime module](../../../crates/crystal-assets/src/timber_interiors/minneapolis.rs)
uses existing collision blocks in the new bays. Widening east keeps all prior
coordinates, including the side lanes already opened on older home sheets.
The museum replaces the display directly in the new passage. The music stage
opens the two end blocks of its former one-way drop.

The repeated plans were particularly visible at Bridge, Cedar and Pattern,
at both garden homes and the greenhouse, at the two mill households and
Northeast, and across the four street shops. The first revision still put
nearly every bed against the same wall, left a dead end at the cooperative
flat and used similar brown floors in the machine shops. The second pass
separated the sleeping spaces, cleared the southern passage, gave the heavy
machinery a stone floor and split retail work areas by use. The Mart sign
matches the clerk's line about the sign their mother made.

The three smaller shops initially repeated the Mart's two square displays
and center seal. Their revised plans keep the clerk at (1,3), the shopper at
(5,3), both exit carpets and every formerly open square. Only these three
banks can relocate a merchandise shelf. Each moved block must still occur
once in its original row. South Market moves the right shelf to the bread
cart and the crate shelf to the hot stall. The Co-op has one shallow sack
display with a walkable grate where the second shelf row used to be. That
shelf now fronts the work bay. The Garden Shop moves the vertical rack east
to open the second cart lane. The Mart and department floors keep their
existing counters and stock.

For a blind comparison, use the same stationary camera points in each shop.
The [room frame fixture](../../../crates/crystal-bevy/src/bevy_shell/tests/residential_rooms.rs)
accepts noon placements at (6,6) just above the door, (6,5) to match the
earlier native images, (3,3) beside the till and (12,3) in the east bay.
Use (9,3) instead of (12,3) in the narrower Mart. The updated shop views
still need a capture from a renderer containing these plans.

Review used installed collision, prior native captures and stationary
160 × 144 source-art projections at matching coordinates. These omit some
late inlays, live sprite palettes, conditional events and transition layers.
No campaign, player save, build, pack export or deployment was used.
