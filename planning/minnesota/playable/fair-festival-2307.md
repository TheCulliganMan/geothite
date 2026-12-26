# State Fair festival (Basin runtime)

The current game retains the 96 × 72 exterior, its three staffed halls,
all 255 actor slots, the passage through St. Paul's Snelling Gate 5, and
the original passport, ring toss, Grandstand, vendor and trainer scripts.

The public Basin archive did not identify itself as the earlier Afterglow
edition, so the three native fair games had become inaccessible despite
their existing controller, visual panels and illustrated album memories.
The current runtime restores them without a second pack, copied assets,
or a new save format:

| Attraction | Actual play location | Native game |
|---|---|---|
| Corn roast | northeast food row, near (59, 12) | flip adjacent ears to gold |
| Hay slide | southwest barn, inside or near (7, 51) | slide Oatlet to every bale |
| Giant wheel | northwest approach (6, 15) | pan and focus three photographs |
| Crop art | two north seed mosaics; judge (41, 12) | identify the corn and fish panels |
| Show ring | ELI and JAMIE near (32, 54) | both optional trainer victories |

On the Fair Passport, **UP** opens the map, **DOWN** opens the games.
Trying to start a game outside its actual district shows the correct map
destination instead. Normal and gold courses persist their real events.
Complete all three playable games (not necessarily gold) and The Last
Note show for a family picture from the red-balloon girl. The original
three-stamp desk still gives its original candy and postcard. On a return,
the same clerk offers a Blue Ribbon tour prize (one PP UP); each missing
event gives the exact next destination, and a full bag leaves the prize
unclaimed. This tour is entirely optional for story progress.

The two crop-art panels are flat art on existing floor positions, and
roof signs occupy only the pre-existing solid wall above the matching
vendor counter. No path/collision/warp/actor identity changes are needed.
The eight long food-roof labels match the actual eight merchants. The
midway quiz, ring toss and prize counters have distinct visual goods.

Source: current pack maps and event programs materialized in
`crates/crystal-assets/src/fair_festival.rs`, the region controller
`afterglow.rs`, and the normal native building and terrain renderer.
The runtime installer preserves previous flag indices and appends only
missing festival flags after existing runtime additions.

A focused current-Basin controller fixture is available as
`basin_festival_restores_midway_at_actual_attractions` with
`CRYSTAL_FAIR_FESTIVAL_PACK`. Never use a personal save to exercise it.

### Christmas follow-up: a visibly busy fair

The full exterior already reached the native byte-sized actor ceiling, 255.
The former 113 rotating visitors had narrow four-hour shifts. At noon the
published native projection showed only 168 of them and at 22:00 only 148.
The festival now retains 19 special shift-only guests, extends 20 daytime
family groups until 20:00, and has 74 other scheduled guests attend from
06:00 to 23:00. Counts: **236 at noon and 222 at 22:00**, with 142 still
present after closing. All 35 original trainers and 255 actor identities
are unchanged. 31 previously dispersed stationary residents move into
specific groups for food lines, Sky Wheel, picnic tables, show-ring
spectators, prize desk and Gate 5, with new initial and repeat dialogue.
The repeat conversations preserve their original trigger flags.

Static compiled candidate review compared all 255 original and new locations
against the native collision grid: every actor on FLOOR, all coordinates
distinct, all warps and triggers and service approaches preserved, no new
actor intersects an authored patrol perimeter or fixed trainer sightline.
With all 255 actors present, a floor graph flood from both Gate 5 landings
reached the same 4,871 cells before and after and preserved every originally
reachable actor approach. Art projection uses the candidate's actual native
background and per-actor sprite atlas at native resolution, including the
previously hidden guests' audit poses. It is a pre-integration projection,
not a substitute for rendering the updated runtime on the integrated build.
