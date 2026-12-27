# Northstar story and route access

Northstar keeps travel separate from permission to act. Follow the **first unsolved local problem** on the Gym sign or in Field Notes. Only the leader can award a badge. The Guide at the door gives matchup advice.

The design takes two pacing cues from [Crystal’s Mahogany investigation](https://serebii.net/crystal/teamrocket.shtml) and the [Goldenrod Radio Tower rescue](https://bulbapedia.bulbagarden.net/wiki/Radio_Tower_(Johto)). Let the player see a problem before learning who caused it. When the problem is solved, change what the player can do.

## What changes along the journey

Ordinary roads stay open. Three first Gym challenges and two eastbound crossings depend on local emergencies. Each leader checks the local course and, after Rochester, the previous badge.

| Leg and suggested roads | What the player can learn | What opens |
| --- | --- | --- |
| 1 · Winona → 1 → Rochester | Reed wants a paid job with the field crew. Josie is photographing the bluff. Meet her, visit Nelson at the farm, win two practice matches and beat her at the bluff. | The warden needs a partner. Ivy needs her parcel. Varel checks delivery, the field test and the course. The guide has no reason to know Josie. |
| 2 · Rochester → 2 → Mankato | Josie can compare the bridge with her earlier print. Reed has an offer of a free kit and a wage. Torven hears a bridge alarm over the radio. | Care Badge and local course for Torven. The Prairie Badge lets the player confront Voss in Minneapolis. |
| 3 · Mankato → 3 → Minneapolis | A freight train ran a red signal. At Rail Dispatch west of the Gym, the player sees what Reed agreed to do for the kit. Ada has a Card Key. Either the Operations door or the annex panel reaches the secure side. | Cut the cargo feed, beat Reed, cut holding power and defeat Voss. Open the cell. Ellis restores the east signal and draws the split O. Avrin can battle. |
| 4 · Minneapolis → 4 → St. Paul | The split O identifies the courier’s load at Union Depot. Reed is paid to move a pump. Mina can date the earlier flood. A sign marks the sealed west stairs. | The courier win restores passenger service, with destination discovery still in force. Beating Reed gives Mina a chance to offer the date. It can be declined and collected later. Brannic requires the Current Badge and course. |
| 5 · St. Paul → 4 → Minneapolis → 5 → St. Cloud | Reed earns extra if Sera misses the radio. Stand beside her west of the station. She reaches the window and reports on Finn. | Saven needs Mina’s flood date and Sera’s release as well as the Capitol Badge and course. The Fair is an optional detour. |
| 6 · St. Cloud → 6 → Brainerd | Josie can show the nest she caught. A ranger remembers a low-water mark and can supply a useful date. | The Wind Badge and course qualify the player for Sivren. The ranger is optional. |
| 7 · Brainerd → 7 → Leech Lake → 8 → Bemidji ↔ 14 ↔ Lake Itasca | Read the gauge or ask a witness. Compare it with the officer’s figures. The officer, Mina or Sera can finish the report once the final evidence is in. | Orlis checks the Lake Badge and the local course. Cut clears the hedges. The foreman checks for both the Pine Badge and signed report. |
| 8 · Bemidji → 9 → Grand Rapids → 10 → Duluth → 11 → Grand Marais | Stop the drill, get Finn’s meter and take it to the Grand Rapids survey depot. Send the signal at the Duluth harbor workshop. | A false warning airs in Grand Marais. The local lighthouse repair is optional. If you missed the warning, talk to Josie by the clinic or check the radio at Cedar Tackle in Boundary Waters. |
| 8 · Grand Marais ↔ St. Paul | Josie can arrange a flight to Union Depot. The pilot outside can fly you back. Both flights are optional. | The alert opens the west stairs. Restore power and put the dam keeper on air. Use the microphone after beating Bell to broadcast the all clear. |
| 8 · Grand Marais → 12 → Boundary Waters → Duluth | Cedar Tackle sells supplies and offers first aid. After the all clear, defeat Hale and listen to the rescue call. The radio can repeat the clue. | Follow the clue at the paddle rack. Evacuate the crew and restore the lake channels. Defeat Reed, stop the intake drill, close the outlet and open the clean bypass. Free Kettlurk and return to Norek. |
| 9 · North Shore → 13 → Ely | The League registrar is inside. Reaching Ely early is safe. | Eight badges **and** the completed rescue enable registration. Four rooms, the champion and the Hall of Fame lead to the title. |
| 10 · Return trips | Meet Reed at St. Cloud Station. Josie’s last print brings her home to the Winona fort. | The title opens Reed’s rematch and supper at home. Josie’s photos have their own sequence. |

## Below Union Depot

1. Take the stairs from Sorting to the Exchange. Ride A into the sorting annex and B into the east vault. Defeat Pax for the pass.
2. D returns directly to Sorting. Take C into the east exchange, defeat Rook and switch the breaker. The nurse can heal the party once. Take the newly opened shortcut back to the vault.
3. Defeat Dax in the Line Room and Tova in the Studio. Press middle, right, left and use the master recorder. Return to the Line Room for the yard stairs.
4. Go through the Rings to the east uplink. The Hyper Potion is optional. Defeat Moss for the token and return through the Rings. Move the train in the yard, cross to the west uplink and climb to the transmitter. Defeat Bell and use the microphone.

## Cedar Tackle and the waterworks

1. After the rescue call, inspect the paddle rack in the southeast corner of Cedar Tackle. Pull the short paddle to reveal the stairs.
2. On **B1, the Landing**, defeat Grit and speak to the worker. Use the sluice valve and help Barbelisk back into the water. The northwest stairs now lead to the Reservoir.
3. On **B2, the Reservoir**, defeat Wick, isolate the circuit and restore power. Lower the water at the drain. Winch the pontoon into position and speak to the pilot. Evacuating the crew opens the northeast shortcut to the Landing.
4. Take the center stairs on the Landing to **B3, the Crossing**. Turn the brass wheel in the west and raise the fish ladder for Barbelisk in the east. Either order works. The Hyper Potion on the west side is optional.
5. Cross the center bridge, defeat Vale and use **REEDS** before **LAKE** to return water to the reed bed. The south stairs lead back to the Landing.
6. Defeat Rusk on the Landing and take the stairs behind him to **B4, the Intake**.

## Runtime checks

Names below omit `EVENT_MN_`. The Guide’s `/guide/v1/progression.json` lists an ordered itinerary and local flags. In V2, follow each stage�s details URL for full scripts, alternative guards, and native entry evidence. Follow a stage’s `evidence` URL and find its ID for exact script offsets. The `witness` link traces one route through eight badges and the League. Its `eastFirst` steps show how to raise the fish ladder before turning the wheel. Its `skipped` list identifies activities left out of the journey. The model tracks room connections, separate depot wings and named checks. It assumes successful interactions and battles.

| Local check | First journey | Earlier progress honored |
| --- | --- | --- |
| Route 4 east, `MnR04C00R00` at x54, y18–19 | `ICE_CAPTIVE_RESCUED` | Gym 3 won, signed report or restored water |
| Minneapolis first challenge | `ICE_CAPTIVE_RESCUED` | Signed report or restored water |
| St. Cloud first challenge | `DEEP_BORE_MANIFEST_READ` and `REED_WORKER_RELEASED` | Signed report or restored water |
| Route 9 east, `MnR09C01R00` at x62, y24–25, Guide x126 | `DRILL_STOPPED` | Meter recovered, depot cleared, signal sent or restored water |
| Union Depot west stairs and return flight | Pine Badge, `LIGHTHOUSE_SIGNAL` from Duluth and `RADIO_ICE_ALERT`. Josie’s outbound flight ends at the all clear. | The stairs and return flight remain available after the broadcast until the intake visit or later progress. |
| Cedar Tackle | `RADIO_ICE_CLEAR` for Hale. The call sets `BASIN_LATCH`. Pulling the short paddle sets `ARC_LINK_SENT`, which opens the stairs with radio clearance. | An existing `ARC_LINK_SENT` still counts without repeating the paddle puzzle. Old saves retain radio clearance for an intake visit, a win over Reed there, restored water or a Duluth win or badge. Returning up the intake stairs with the link set also protects older saves from before the entry scene. The Pine Badge alone grants no clearance. |
| Landing and Reservoir | `BASIN_RESCUE` opens the northwest stairs. `BASIN_EVAC` opens the return shortcut and the center stairs to the Crossing. | Prior intake progress keeps the stairs open. |
| Crossing and Intake | `BASIN_WEST` and `BASIN_EAST` allow the challenge against Vale. `BASIN_KEEPER` permits `BASIN_REEDBED`, then `BASIN_LAKE`. Rusk checks both evacuation and lake flow. | Players who already beat Rusk (`BASIN_FOREMAN`) or reached the intake retain passage. |
| Duluth first challenge | `SURVEY_RESTORED` | Existing winners keep their TM claim and rematches |
| Route 20 ranger credit | Register in International Falls. Enter from Rainy River eastbound at x0, y44–45. Arrive eastbound at camp at x0, y24–25 with all eight badges, signal and report. | Prior arrivals and prizes count. Starting at camp and stepping out and back earns nothing. |

Both road closures give a reason and step the player back one tile. Westbound travel remains open. Visiting a town, taking a train, Surf and Fly grant no rescue credit. The crew still needs the foreman and meter at the survey depot, the depot result at the harbor and the signal at the shelter. No road change can supply a missing flag. Return visits by winners still reach their existing gifts.

## Battle pacing and access

The first-journey Guide samples the low and high ends of party scaling. The Gym aces in order are levels 6–10, 10–14, 22, 24, 30, 32, 38 and 42. The relay fight with Reed (14) and Voss (15) fit between Torven and Avrin. The courier (18) and Reed (20) can be taken before Brannic. Sera’s confrontation needs a choice, with no added battle. After the Route 9 foreman (36) and Reed (33), the depot teams range from 34 to Bell’s 39. Hale (38), the lower works guards (36–38) and the intake fight with Reed (39) come before Norek. The first League run peaks at 40, 42, 42, 44 and 48. Both mine opponents are below the level of the previous Gym ace, so this sequence has a dip in difficulty.

The regular Gym qualification scripts remain authoritative for alternate lessons, switches and trainer counts. The HMs become usable in badge order with Flash, Cut, Strength, Surf, Fly, Whirlpool and Waterfall after badges 1, 2, 3, 4, 5, 7 and 8 respectively. Fly also needs a registered landing. Waterfall cannot be a prerequisite for the intake.

Route 15 reaches Detroit Lakes and Route 16 continues toward Moorhead. Route 19 is an alternate approach to Itasca. Route 17 leads to International Falls. Route 18 reaches Mille Lacs. Route 20 links Rainy River Icefields and Boundary Waters. The optional border circuit starts with the ranger’s registration, not an International Falls road directly to camp. Ely Shore Pass connects Route 11 to Ely.

For isolated checks of the false alarm, the two flights, the underground floors and the rescue, use the ignored `ice_broadcast_` and `boundary_works_` fixtures. For other road closures use the ignored `rescue_routes_` and `international_falls_controller_border_` fixtures with the installed pack. Their controllers use isolated starts and temporary saves. Always regenerate the Guide from that runtime when a script changes.
