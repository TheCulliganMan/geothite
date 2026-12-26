# The Northstar Survey – cinematic storyboard V2
**Proposal, not implemented.** 46 main scenes plus 8 optional city/landmark story cards. A = existing core event, proposed new direction; B = new/expanded cue. Preserve all gameplay flags, existing route order, optionality, and older save bypasses. The core story is a shared mystery rather than disconnected events.

## I • THE RIVER STOPS

### 01. Winona • cold river at dawn
- **Map:** room-mnwinonahome1f
- **Status:** New or expanded cue
- **Trigger:** NEW GAME / Mom's first greeting, before player reaches door.
- **Scene:** Mom walks from the window to the stairs; a field assistant runs past outside. She says Tamarack sent for the player: water Pokémon are stranded. The door opens and the camera briefly points toward the field station.
- **Player and next step:** Go straight to the field station. Mom remains at home to heal; if the player wanders, the station assistant steps into their path at the central junction.
- **Proposed line:** MOM: “Tamarack needs help at the river! Go to her field station.”
- **State and gate:** HOME_INTRO; automatic opening, no mandatory dialogue search.

### 02. Winona • the first assignment
- **Map:** room-mnwinonafieldstation
- **Status:** Existing core, proposed staging
- **Trigger:** FIRST STATION ENTRY with HOME_INTRO and no starter.
- **Scene:** Tamarack is attending two displaced Pokémon. An aide enters with a gauge reading, puts it on her desk. She lets the player choose a starter, hands them the sealed reading, and asks them to deliver it to Ivy at Rochester's Pokémon Center. Reed blocks the exit briefly for the first rival battle.
- **Player and next step:** Choose partner, battle Reed (loss counts), leave warden. The aide gives Poké Balls and points west. The player's assignment is the actual reason to leave home.
- **Proposed line:** TAMARACK: “Take this to Ivy in Rochester. Tell her our river fell at dawn.”
- **State and gate:** STARTER_RECEIVED, R01_PARCEL_RECEIVED, REED_FIRST_MET. Route 1 unlocked.

### 03. Route 1 • a friendly face
- **Map:** route-1
- **Status:** Existing core, proposed staging
- **Trigger:** FIRST ROUTE ENTRY; encounter Josie on ordinary path, no detour needed.
- **Scene:** Josie runs toward a stranded nest, camera out. She sees the player, waves and walks toward Nelson Farm, where a farmer helps move the nest. Nelson welcomes the trainer. Josie offers practice and explains Varel's test aloud.
- **Player and next step:** Rest at farm; complete current two-trainer and bluff challenge to get the voucher. On success Josie accompanies you to the road and says where Ivy is. No searching for a note or guessing a precise tile.
- **Proposed line:** JOSIE: “Ivy's at the Rochester Center. Let's practice before you go.”
- **State and gate:** JOSIE_MET → FARM_VISIT → BLUFF_WON; existing first gym voucher.

### 04. Rochester • Ivy's alarm
- **Map:** room-mnrochesterpokecenter1f
- **Status:** New or expanded cue
- **Trigger:** FIRST CENTER ARRIVAL holding parcel. A visible Ivy/aide approaches automatically; if you entered via another door, same scene.
- **Scene:** Ivy reads Tamarack's chart, stops, pulls out Rochester's own chart and compares them. A frightened clinic aide rushes in carrying an exhausted Pokémon. Ivy is visibly shocked: two rivers dropped at the same moment. No phone game, no choices, no optional hidden note. She signs a return report and urgently sends you BACK to Tamarack.
- **Player and next step:** Deliver the report to Tamarack at the Winona station. Aide escorts the player to the Center entrance; a brief text says which road. Varel's gym guide explains the field emergency if approached early.
- **Proposed line:** IVY: “Ours fell at dawn too! This can't be a coincidence. Take this to Tamarack. Now!”
- **State and gate:** DELIVERED_ROCHESTER_PARCEL; NEW N2_IVY_REPORT_SENT. Varel waits for Tamarack debrief.

### 05. Return to Winona • a changed hometown
- **Map:** winona-river-mouth
- **Status:** New or expanded cue
- **Trigger:** ENTER WINONA from any path with N2_IVY_REPORT_SENT and no N2_TAMARACK_DEBRIEF; station aide approaches.
- **Scene:** Two researchers hurry to the riverbank; the same nest is stranded farther from water. Tamarack finishes helping a Pokémon and reads Ivy's report in front of the player. She recognizes synchronized pumping, not a naturally low river. She says she needs the regional survey team and sends a messenger to Mankato.
- **Player and next step:** Tamarack gives the player her field badge/card (story state; no pack-space gate). She asks them to go back west, get Varel's badge for field safety, then visit Torven. If the player reaches the station directly, Tamarack delivers the same scene there.
- **Proposed line:** TAMARACK: “Both at once? Someone's moving the water. Torven watches the prairie channels. Go find him after Varel.”
- **State and gate:** NEW N2_TAMARACK_DEBRIEF; open first gym with existing parcel + voucher + course. No second return required.

### 06. Rochester • a public handoff
- **Map:** room-mnrochestergym
- **Status:** New or expanded cue
- **Trigger:** RETURN TO ROCHESTER after Tamarack debrief; guide greets at approach. After Varel's win, exit scene.
- **Scene:** Varel has received Tamarack's message. She holds the badge ceremony, then points to a waiting prairie messenger. The messenger explains Torven has a broken irrigation channel. Varel asks the trainer to help, not explore blindly.
- **Player and next step:** Win Care Badge. The messenger walks toward Route 2; guide gives explicit directions to Mankato and optional Flash. Restore normal gym service on return.
- **Proposed line:** VAREL: “Torven's waiting in Mankato. Take the prairie road. He'll know where to go.”
- **State and gate:** ENGINE_ZEPHYRBADGE. NEW N2_B1_HANDOFF only records scene viewed.

### 07. Route 2 • tracks in the field
- **Map:** route-2
- **Status:** New or expanded cue
- **Trigger:** ENTER ROUTE 2 after Care Badge (if visited early, play on first eligible crossing).
- **Scene:** Two field workers pass with empty water pails; a truck-like cargo crate sits by the channel, stamped with an unfamiliar split ring. Josie waves the player over, says she saw uniformed people moving equipment. They head toward Mankato. Optional battle with Josie remains offered.
- **Player and next step:** Follow the main route to Mankato. The workers leave after one brief scene; no hidden document, no detour and no new required battle.
- **Proposed line:** WORKER: “Those crews took our pumps. Torven told us to get everyone back to town.”
- **State and gate:** NEW N2_ROUTE2_WITNESS seen only; player has visible cause to visit Mankato.

## II • THE CONVOY

### 08. Mankato • the road is sealed
- **Map:** mankato
- **Status:** New or expanded cue
- **Trigger:** FIRST MANKATO ARRIVAL, Care earned, before Prairie badge. Scene from any entrance on first safe landing.
- **Scene:** A group of Team Ice grunts and a captain occupy the northbound Route 3 approach. A local farmer tries to pass, gets turned away. Torven leaves the gym to confront them; captain claims they're preparing a transport to Minneapolis. Torven tells the player to train while he checks on the road.
- **Player and next step:** The north exit has an actual visible temporary barricade with a speaking grunt. All ordinary town services and Route 2 travel remain open. The Prairie Lab notebook is strictly optional background.
- **Proposed line:** TORVEN: “They won't let anyone north. Come to the gym, then we'll see what they're up to.”
- **State and gate:** NEW N2_R3_CONVOY_ACTIVE while not N2_CONVOY_LEFT. Torven's normal Care/course gate unchanged.

### 09. Mankato • the convoy rushes out
- **Map:** room-mnmankatogym
- **Status:** New or expanded cue
- **Trigger:** WIN TORVEN / PRAIRIE BADGE, then automatic scene when leaving gym; badge win callback stores pending scene.
- **Scene:** Torven hands over the badge. A runner bursts into the doorway: the northern road is full of Ice uniforms. Immediately outside, squad members sprint north in formation; one carries the split-ring pump. Their captain orders them to rendezvous at Minneapolis Rail Dispatch. Torven watches them go, then tells you to follow.
- **Player and next step:** Follow the convoy through the now-open Route 3. Show barricade physically removed; if player goes straight to exit, captain's departure scene fires there. Cut is offered through the established tool keeper.
- **Proposed line:** CAPTAIN: “Everyone to Minneapolis! Dispatch wants the equipment there before dark.” TORVEN: “Follow them. Something is wrong.”
- **State and gate:** ENGINE_HIVEBADGE + NEW N2_CONVOY_LEFT (after scene); Route 3 open. No hidden notebook needed.

### 10. Route 3 • the last grunt
- **Map:** route-3
- **Status:** New or expanded cue
- **Trigger:** FIRST EAST/NORTHBOUND ENTRY after convoy departs; approach automatically along traveled lane.
- **Scene:** A trailing grunt is left behind with a dropped crate. He recognizes the player from Mankato and blocks the road while another grunt escapes. One actual fight, then he retreats toward Minneapolis. A delivery tag is visible but the grunt blurts the destination aloud.
- **Player and next step:** Beat rear guard (balance at pre-Avrin level, retry after loss; westbound retreat always possible). The path clears, and the camera follows the departing grunt for a few tiles.
- **Proposed line:** GRUNT: “We're only moving equipment to Rail Dispatch! Stay out of it!”
- **State and gate:** NEW N2_CONVOY_TAIL_DEFEATED. Backward routes always open; no item to hunt.

### 11. Minneapolis • someone is missing
- **Map:** minneapolis
- **Status:** New or expanded cue
- **Trigger:** FIRST ARRIVAL after convoy (all entrances; no exact coordinate dependence). Jo is staged near actual arriving lane/Center if needed.
- **Scene:** Team Ice march across the street toward the freight district. Jo, frantic, hurries past then stops when she sees Tamarack's field emblem. She says Ellis was working the incoming freight shift and never came home. She asks the player to help, and walks toward her house.
- **Player and next step:** Follow Jo down the street; next destination unmistakable. If you stray, Jo waits in front of her home and the journal names her, not a random building.
- **Proposed line:** JO: “Are you from Tamarack's team? Ellis hasn't come home. Please, help me find him!”
- **State and gate:** NEW N2_JO_MET; no need to discover Jo independently; public services still accessible.

### 12. Minneapolis • a promise to Jo
- **Map:** room-mnminneapolisdispatcherhouse
- **Status:** New or expanded cue
- **Trigger:** FIRST JO HOUSE ENTRY after N2_JO_MET (open door and Jo standing at entry).
- **Scene:** Jo shows Ellis's empty chair, coat, and his last call time. A neighbor from Dispatch arrives: workers are being held; the crew has sealed the freight hall. The neighbor points out the Dispatch Office. Jo asks you to bring Ellis back, then stays by the door.
- **Player and next step:** Go west of the gym to Rail Dispatch. The neighbor walks out first and waits outside its entrance. Direct conversation, no scavenger-list paperwork.
- **Proposed line:** JO: “He was meant to be home hours ago. He works at Rail Dispatch, west of the gym.”
- **State and gate:** NEW N2_JO_SEARCH_STARTED; existing ICE access remains gated by Prairie. Repeatable live directions.

### 13. Minneapolis • Reed puts on the uniform
- **Map:** room-mnminneapolisdispatchoffice
- **Status:** Existing core, proposed staging
- **Trigger:** FIRST DISPATCH ENTRY after Jo scene; actor approach starts MnNICEJoin-equivalent; if arrived early, guard sends you to Jo.
- **Scene:** A grunt recruits Reed in front of the player. Voss gives an order to hold the dispatcher; Ellis's voice is heard from behind a door. Reed hesitates, accepts the pay, and turns his back. The grunt rushes downstairs and Reed follows. Your rival is now part of the operation.
- **Player and next step:** Enter the cargo basement. Ada, frightened but sympathetic, steps out of Records to intercept you then gives a Card Key and verbal directions. Do not make Ada hidden behind an optional investigation.
- **Proposed line:** REED: “They'll pay me to train. I'm not going back to being nobody.”
- **State and gate:** REED_JOINED_ICE; Ada/key and cargo feed are actual actions, not discovered secret notes.

### 14. Minneapolis • the rescue
- **Map:** room-mnicecargobasement
- **Status:** Existing core, proposed staging
- **Trigger:** ENTER HIDEOUT; each active floor reveals next objective through guard/worker encounter; actual existing maze.
- **Scene:** Follow Ada to breaker; defeat guards and Reed in relay, cut holding power. See lock light change. Face Voss in Dispatch; win, then the latch visibly opens. Ellis walks free and takes you to the desk; he recognizes the split-ring cargo heading to St. Paul.
- **Player and next step:** Physically release Ellis. He asks you to come with him to Jo; a pickup scene on exit or Jo's doorway shows reunion. Existing optional evidence is flavor. R4 bridge opens and Avrin can face you.
- **Proposed line:** ELLIS: “That's their pump mark. Mina at Union Depot knows where those shipments go.”
- **State and gate:** ICE_CAPTIVE_RESCUED + DISPATCH_NOTE; safe old flags. No required hidden evidence list.

### 15. Minneapolis • the city reacts
- **Map:** room-mnminneapolisdispatcherhouse
- **Status:** New or expanded cue
- **Trigger:** AFTER RESCUE on leaving Dispatch / return to Jo; automatically stage reunion on street if skipped.
- **Scene:** Ellis and Jo reunite. Dispatch signal turns green outside. Ellis gives a clear account to Avrin; at gym exit after victory, Avrin warns that an Ice courier is headed for Union Depot. The city is visibly busier, not simply identical after the rescue.
- **Player and next step:** Win Current Badge; ask the mill foreman for Strength with a guide at doorway. Take the now-open bridge to St. Paul. Optional Pulse Lab/Device Works explain pump controls.
- **Proposed line:** ELLIS: “Thank you. Now hurry to St. Paul. Mina will know the truth.”
- **State and gate:** ENGINE_PLAINBADGE; N2_ELLIS_REUNION presentation. R4 east requires actual rescue.

### 16. St. Paul • a departing shipment
- **Map:** st-paul
- **Status:** New or expanded cue
- **Trigger:** FIRST ST PAUL ARRIVAL after R4 access/Current; a platform runner approaches on any arrival.
- **Scene:** Mina rushes from the depot toward the player, has been unable to stop a suspicious shipment. A courier wheels a crate past behind her; Reed is accompanying him. Mina points to the visible depot and asks you to come immediately.
- **Player and next step:** Follow her to Union Depot, public entrance. If player visits gym first Brannic directs them to Mina rather than relying on a note. No closure of unrelated neighborhood streets.
- **Proposed line:** MINA: “You're the one who freed Ellis? They're loading his equipment right now. Come with me!”
- **State and gate:** NEW N2_MINA_MET; public depot available; late west stairs remain visibly sealed.

### 17. St. Paul • stop the courier
- **Map:** room-mnstpauluniondepot
- **Status:** Existing core, proposed staging
- **Trigger:** ENTER DEPOT after Mina meets player; existing courier and Reed fights follow visible argument.
- **Scene:** Courier tries to leave with the pump; Mina confronts him. Player defeats courier, then Reed. Mina compares the official shipping date with her ledger aloud. At camera edge the sealed west stair is guarded; foreshadow why it matters later. She radios Sera: no answer.
- **Player and next step:** Mina hands the signed date directly into story state, names St. Cloud station, tells you to cross back through Minneapolis onto Route 5. Win Capitol Gym, surf available at angler. Don't require selecting a buried notebook.
- **Proposed line:** MINA: “That shipment left days before they say it did. Find Sera at St. Cloud station.”
- **State and gate:** COURIER_DEFEATED + REED_STPAUL_DEFEATED + DEEP_BORE_MANIFEST_READ. Capitol badge. Later stair locked.

## III • THE NORTHSTAR KEEPERS

### 18. St. Cloud • the warning
- **Map:** st-cloud
- **Status:** Existing core, proposed staging
- **Trigger:** FIRST ST CLOUD ARRIVAL with Mina's date; Sera scene on entry/approach, not hidden across town.
- **Scene:** A warning whistle, Sera rushes toward the depot; Reed steps into her way and stops her. She sees you and calls his name. The player steps between them (one brief dialogue, no menu puzzle). Reed backs away but says he'll be paid anyway. Sera runs to the radio window and warns Nell about the jammed lift. You hear reply.
- **Player and next step:** After Sera's message, she points to Saven. Wind badge and depot guide offer Fly in plain text; do not require another battle with Reed. Fair detour remains optional.
- **Proposed line:** SERA: “Finn's below that lift! Don't let them start it!” SAVEN: “Earn your badge, then go to Brainerd.”
- **State and gate:** REED_WORKER_RELEASED + DEEP_BORE_MANIFEST_READ; Wind course open, ENGINE_STORMBADGE grants Fly ability.

### 19. Brainerd • the shore is alive
- **Map:** brainerd
- **Status:** New or expanded cue
- **Trigger:** FIRST BRAINERD ARRIVAL after Wind (old visits replay only when eligible).
- **Scene:** A ranger blows a whistle by the pier. The camera briefly follows a boat stranded on mud. Children and an angler shift away. Josie runs in and holds up the Winona photo; the ranger says the lake also dropped suddenly. Sivren arrives and offers help, but needs the player to be ready for the north trail.
- **Player and next step:** Sivren tells you to challenge the lake gym and then meet the ranger at departure. No optional notebook or hidden gauge as mandatory path. Healing and boating remain accessible.
- **Proposed line:** RANGER: “It fell in minutes. First Winona, then this lake. The old gauge at Itasca can tell us when.”
- **State and gate:** NEW N2_BRAINERD_CRISIS; Lake gym unchanged; Brainerd date automatically granted in visible encounter for new journey.

### 20. Brainerd • the next expedition
- **Map:** room-mnbrainerdgym
- **Status:** New or expanded cue
- **Trigger:** WIN SIVREN, then gym exit / central shore approach before next region.
- **Scene:** Sivren awards Lake badge and brings ranger in. A boat crew passes carrying a water Pokémon to shelter. Ranger says Elle at Leech Lake has seen something odd; Orlis's people in Bemidji can compare the timing with an untouched gauge. The ranger escorts you to the northbound road.
- **Player and next step:** Leave via Route 7 for Leech Lake. If player Flys away, trigger next arrival via state rather than forcing repeat. Mille Lacs and Detroit Lakes are meaningful optional paths, not more main errands.
- **Proposed line:** SIVREN: “Go north to Leech Lake. Elle will be waiting by the landing.”
- **State and gate:** ENGINE_MINERALBADGE; NEW N2_NORTH_EXPEDITION; no arbitrary roadblock.

### 21. Leech Lake • an injured bird
- **Map:** leech-lake
- **Status:** New or expanded cue
- **Trigger:** FIRST ELIGIBLE LANDING after Lake badge; Elle at normal shore path, approach from any entry.
- **Scene:** Elle kneels by an injured water Pokémon; its partner cries from the inlet and another reflection shows low water. Josie arrives a few steps behind, helps Elle, then points north. Elle saw trucks headed through Bemidji, and introduces the field officer by name. This is a brief witnessed scene, not a required fishing puzzle.
- **Player and next step:** Follow Route 8 to Bemidji. Elle keeps optional canoe/echo challenge for later. A first-time player literally hears where to go without finding a sign.
- **Proposed line:** ELLE: “They took the old road north. Orlis can get you to the survey crew in Bemidji.”
- **State and gate:** NEW N2_LEECH_HANDOFF. Existing Elle side rewards remain optional.

### 22. Bemidji • the keepers gather
- **Map:** bemidji
- **Status:** New or expanded cue
- **Trigger:** FIRST ELIGIBLE BEMIDJI ARRIVAL after Leech scene; existing field officer and Orlis stage visible meeting.
- **Scene:** Orlis and field officer argue with a survey worker; the stamped official reading conflicts with Mina's date. Officer points to a big ink correction but reads it aloud; no player reading required. Orlis volunteers to take the player to the Itasca Gatehouse, then walks toward the path.
- **Player and next step:** Follow Orlis to Route 14; waypoint is the actual gatehouse. Itasca is reachable from alternative approach too; if read earlier, officer still stages debrief and asks you to come witness the true gauge. Don't add hidden-item check.
- **Proposed line:** OFFICER: “This says noon. Mina told us dawn. We need the gauge at Itasca, right now.”
- **State and gate:** NEW N2_ITASCA_REQUEST. Pine gym waits on debrief for fresh story; old winners keep access.

### 23. Itasca • the witness
- **Map:** lake-itasca
- **Status:** New or expanded cue
- **Trigger:** ENTER ITASCA with field request (also trigger if arriving alternate R19); the observer walks to bridge.
- **Scene:** A keeper is physically taking the reading. They lead the player onto the bridge, explain the number and date in text, and show the unaltered mark. Orlis says the forgery proves the miners' equipment is draining water. A message from Nell: lift alarm, Finn below. Orlis turns back to Bemidji.
- **Player and next step:** Witness the reading automatically, then return to Bemidji. If player left earlier, keeper waits at entry and can repeat. No finding the gauge tile; A on gauge merely displays details.
- **Proposed line:** KEEPER: “I checked at dawn myself. They changed the report. Orlis, tell the officer!”
- **State and gate:** HEADWATERS_READING; NEW N2_ITASCA_WITNESSED. All old reading routes honored.

### 24. Bemidji • signed in public
- **Map:** room-mnbemidjigym
- **Status:** New or expanded cue
- **Trigger:** RETURN BEMIDJI after witnessed reading; officer approaches at jump landing or gate, then scene at gym.
- **Scene:** The officer holds Mina's date and Itasca reading up to the group. Everyone hears the discrepancy; report is signed in view, and an aide warns the mine crew. No match-the-ink mandatory quiz. Orlis says only trainers prepared for the ridge should go. Player earns Pine badge, then Orlis points east.
- **Player and next step:** Win Pine Gym after signed report; take Route 9 to the Iron Range mine. Report offered even if optional Brainerd notebook never found, witnessed conversations supply evidence.
- **Proposed line:** ORLIS: “The report is signed. Get your Pine Badge, then go to Nell at the mine.”
- **State and gate:** SURVEY_PROVEN + HEADWATERS_REPORT via actual required witnesses; ENGINE_GLACIERBADGE + report opens mine.

### 25. Route 9 • the stopped railway
- **Map:** route-9
- **Status:** New or expanded cue
- **Trigger:** FIRST APPROACH to rail crossing with Pine/report; any arrival on mine side; Nell comes running.
- **Scene:** Freight stops at the crossing. A keeper bars the eastbound lane because the drill is shaking the track, not for a badge inspection. Nell runs out of the cave shouting that Finn's below. Foreman refuses to stop and walks into the mine. The camera follows him to the actual cave mouth.
- **Player and next step:** Speak to Nell already standing in the access lane. Foreman battle at cave entrance unlocks mine. Retreat west is open; railway changes visibly after actual drill shutdown.
- **Proposed line:** NELL: “The lift is jammed! Finn's still underground. The foreman won't shut it down!”
- **State and gate:** Pine + HEADWATERS_REPORT → FOREMAN_DEFEATED. R9 east hold until actual DRILL_STOPPED.

### 26. Iron Range • the crew below
- **Map:** room-mnironpumpgallery
- **Status:** Existing core, proposed staging
- **Trigger:** ENTER MINE after foreman battle; new floor entrances have crew/visible equipment.
- **Scene:** Two workers guide you past haulage and ventilation. Clearly marked two valves may be done either order; each visibly closes a pipe and opens passage. A worker at sump says both have to be off. Pump gallery has the feed isolation lever beside the worker, not hidden in a wall.
- **Player and next step:** Do controls, then follow Nell's voice to the core. Optional miners challenge and side passages, but no mandatory invisible switches. On loss, controls stay set and there is a safe return.
- **Proposed line:** WORKER: “Turn off haulage and ventilation. Then the sump gate can open.”
- **State and gate:** IRON_HAUL_PRESSURE_OFF + IRON_VENT_PRESSURE_OFF → sump access, DRILL_FEED_ISOLATED.

### 27. Iron Range • stop it now
- **Map:** room-mnirondrillcore
- **Status:** Existing core, proposed staging
- **Trigger:** ENTER CORE with feed isolated, visible piston demonstration; Reed blocks the shutdown control.
- **Scene:** Reed stands between Finn's crew and the emergency lever. The drill starts another cycle; Nell shouts. Player defeats Reed; he steps aside, but the machine keeps moving. Pull the prominently marked shutdown; Finn walks out, thanks the player and hands over his damaged instrument.
- **Player and next step:** Follow Finn out of the mine. The track signal changes to green and the keeper clears R9. Finn says take the meter to Grand Rapids' Survey Depot. No tapping/guessing menu ritual.
- **Proposed line:** FINN: “The drill's stopped! Take this meter to the survey depot in Grand Rapids. They'll know what it recorded.”
- **State and gate:** DRILL_TEST_WITNESSED + REED_MINE_DEFEATED + feed → DRILL_STOPPED, MINE_INSTRUMENT_RECOVERED.

### 28. Grand Rapids • the evidence moves
- **Map:** grand-rapids
- **Status:** New or expanded cue
- **Trigger:** FIRST GRAND RAPIDS ARRIVAL after mine meter (any entrance). Technician spots Finn's instrument and comes toward player.
- **Scene:** The technician runs out of the Survey Depot asking about Finn, recognizes the meter, walks back and opens the workroom. Inside, a colleague decodes the two pulses while both readings are spoken aloud. Realization: multiple pump stations are being switched together by someone at Lode. The technician sends a message to Duluth's harbor engineer.
- **Player and next step:** Go to Harbor Workshop in Duluth by Route 10. Optional Logging Museum and mill hall remain purposeful side stops. The meter handoff is a conversation, not a meter puzzle required to discover information.
- **Proposed line:** TECH: “That's deliberate. These pumps are drawing together. Take the result to the harbor engineer in Duluth.”
- **State and gate:** DEPOT_CLEARED after meter, NEW N2_DULUTH_WITNESS_CALL. No hidden log collection.

## IV • THE FALSE ALARM

### 29. Duluth • they're loading the North Bell
- **Map:** duluth
- **Status:** New or expanded cue
- **Trigger:** FIRST DULUTH ARRIVAL with DEPOT_CLEARED; engineer approaches at arrival then escorts toward North Bell.
- **Scene:** A shipment rolls toward the ore ship. Harbor engineer compares the recorded pulse with crate controls, recognizes the same equipment from St. Paul. North Bell captain argues with an ICE freight overseer. The engineer requests your help; the captain opens the boarding gate.
- **Player and next step:** Board the North Bell through visible gangway and speak to captain; if travel early, regular sightseeing allowed but story scene queued until evidence. Mansion is unrelated optional adventure.
- **Proposed line:** CAPTAIN: “Those aren't orders from my company. Come aboard. Show me what you found.”
- **State and gate:** NEW N2_NORTH_BELL_BRIEFED; no early ability to earn clearance from sightseeing.

### 30. North Bell • the proof on deck
- **Map:** room-mnduluthoredeck
- **Status:** New or expanded cue
- **Trigger:** BOARD DECK after captain briefing; mandatory approach scene with cargo crew.
- **Scene:** Captain leads you into cargo hold; a Team Ice guard attempts to close the passage. Player defeats one guard, captain pulls back tarp revealing several identical pump units. The departure order is read aloud, naming the North Shore. Captain cancels shipment and asks the engineer to signal Gale. No journal note hunt.
- **Player and next step:** Walk back to deck and engine workshop; engineer sends existing LIGHTHOUSE_SIGNAL as actual scripted handoff. Norek explains a rescue crew on shore can't land while pumps run. Route 11 remains open; gym awaits water restoration.
- **Proposed line:** CAPTAIN: “They're headed up the shore, not across the lake! Tell Gale at Grand Marais.”
- **State and gate:** NEW N2_NORTH_BELL_CLEARED; LIGHTHOUSE_SIGNAL after DEPOT_CLEARED + new ship scene. Older signal holders bypass.

### 31. Grand Marais • shore alarm
- **Map:** grand-marais
- **Status:** Existing core, proposed staging
- **Trigger:** FIRST ELIGIBLE ARRIVAL with Pine + LIGHTHOUSE_SIGNAL; queue from any entrance including Fly, clinic, walk.
- **Scene:** An ordinary harbor scene is interrupted by radio static and a siren. Several townspeople run for the clinic. The lighthouse keeper runs toward Gale saying the dam is holding but warning says evacuate. Josie recognizes the depot frequency. A pan follows villagers toward shelter. Gale directs you to help stop the broadcast, not hunt for a radio.
- **Player and next step:** Josie offers direct flight to St. Paul; no menu-based clue or optional lighthouse repair requirement. Cedar Tackle is temporarily closed for hazardous operations, not public road. Repeat lead from Gale or pilot if you decline flight.
- **Proposed line:** GALE: “The dam is holding! That's a false evacuation warning. The signal is coming from Union Depot!”
- **State and gate:** RADIO_ICE_ALERT with Pine + signal. Late Depot stairs open, Cedar operation blocked until all-clear.

### 32. St. Paul • the return pays off
- **Map:** room-mnstpauluniondepot
- **Status:** New or expanded cue
- **Trigger:** FIRST RETURN after Grand Marais alarm, from Fly/rail/road; visible staging at actual arrival.
- **Scene:** The depot is transformed: workers wait outside a shutter, ICE guards at west mail stairs. Mina runs toward the player; the same sealed stairs from the early visit are now open after a maintenance worker escapes. Mina points at them, saying the false broadcasts are below. She opens the public access lane.
- **Player and next step:** Take the plain-as-day west stairs. Pilot waits at entrance. A worker indicates lettered lifts and tells you to get a pass from Pax. No master key hidden behind a note; physical maze remains challenging.
- **Proposed line:** MINA: “Those stairs we couldn't open before lead under the Depot. Bell's broadcasting from down there!”
- **State and gate:** RADIO_ICE_ALERT + Pine + signal authorizes hatch. No second early encounter in first St Paul visit.

### 33. Depot lower levels • the right pass
- **Map:** room-mndepotvault
- **Status:** Existing core, proposed staging
- **Trigger:** ENTER SORTING after alert; lifts A/B/C/D visible; worker explains route at elevator.
- **Scene:** Take A into sorting annex and B into east vault; Pax has the pass. Beat Pax, take D back; take C to Rook and the breaker. Worker meets player after successful restoration and points to the shortcut back to vault. Signs show destinations, and each door's locked state gives a next action.
- **Player and next step:** Explore floors, earn pass, restore power; return route opens. Nurse optional, no hidden required document. Grunts may taunt but their stated destinations match actual stairs.
- **Proposed line:** WORKER: “Pax has the pass. Take lift A, then B. Come back on D.”
- **State and gate:** RADIO_ICE_PASS, ROOK, POWER. No false gate due to missed dialogue.

### 34. Depot studio • the real warning
- **Map:** room-mnicestudio
- **Status:** Existing core, proposed staging
- **Trigger:** POWER + Dax/Tova defeated; dam keeper voice becomes audible when player enters booth.
- **Scene:** Tova's fake recording plays beside three illuminated switches. A prisoner/technician directly explains how to reconnect the correct source: middle, right, left. Wrong sequence gives clear reset. Master recorder connects the real dam keeper and visibly lights the live-feed indicator.
- **Player and next step:** Solve switch order, no hidden pages or audio-only clues. Real keeper speaks in plain text. Worker opens rail yard stairs and points toward uplink. Make the puzzle spatial, not a guessing exercise.
- **Proposed line:** KEEPER: “The dam is safe! Put my voice on the air. Bell has the final transmitter.”
- **State and gate:** GUARD + TECH + FIRST/SECOND/TUNED → FEED. Essential instruction in text and fixture label.

### 35. Depot yard • reach the transmitter
- **Map:** room-mndepotyard
- **Status:** Existing core, proposed staging
- **Trigger:** After real feed, Line Room stairs to rail yard available; crew visibly beside train panel.
- **Scene:** Train blocks the west uplink; the worker points at the train and says Moss has the token in the east uplink. Traverse Rings via clearly marked stairs, win against Moss; worker helps move the train when player uses visible control. A large path opens on screen.
- **Player and next step:** Return through Rings to yard, use token, walk across moved train to west uplink and then Bell. No random letter to inspect. Preserve route maze and quick return after victory.
- **Proposed line:** WORKER: “That's the train blocking us. Moss has its token at the east uplink.”
- **State and gate:** RADIO_ICE_TOKEN → RADIO_ICE_TRAIN. West uplink path opens.

### 36. Bell • the truth goes out
- **Map:** room-mnicetransmitter
- **Status:** Existing core, proposed staging
- **Trigger:** ENTER TRANSMITTER after feed and train; Bell scene auto starts on approach; loss permits retry.
- **Scene:** Bell orders another false alert. Player confronts him, wins battle, but microphone light still red. The technician walks in behind the player and explicitly tells you to broadcast. After use, cut to Mina hearing the real all-clear; guards withdraw outside. Josie and pilot wait at exit.
- **Player and next step:** Use microphone physically, then return to Grand Marais via direct pilot or normal travel. No broadcast puzzle and no additional key. Cedar staff hear the real warning.
- **Proposed line:** BELL: “We needed the shore empty! The equipment's already running.” TECH: “Use the microphone. Tell them it's safe!”
- **State and gate:** RADIO_ICE_BELL → RADIO_ICE_CLEAR. Crew can resume rescue.

## V • THE WATER RETURNS

### 37. Grand Marais → Boundary Waters • race north
- **Map:** marais-cedar-approach
- **Status:** New or expanded cue
- **Trigger:** RETURN GRAND MARAIS after all-clear, including any arrival or Cedar approach.
- **Scene:** Gale welcomes the all-clear but a boat runner rushes in: crew trapped below Cedar Tackle. Gale and the runner move north toward the entrance center. Camera points to the direct route. NPCs in shelter relax, while a warning near water route points to the real hazard.
- **Player and next step:** Follow the clear north path through the approach to Boundary Waters Visitor Center and Cedar Tackle (no remote detour); public Ely access remains safe, Lake rescue is mandatory before final badge.
- **Proposed line:** GALE: “The warning's gone, but their pumps are still running! The crew is trapped below Cedar Tackle.”
- **State and gate:** NEW N2_GALE_RESCUE_HANDOFF presentation. RADIO_ICE_CLEAR unlocks Hale at shelter.

### 38. Cedar Tackle • the hidden facility revealed
- **Map:** room-mnboundarywaterssurveyshelter
- **Status:** New or expanded cue
- **Trigger:** FIRST SHELTER ENTRY after all-clear; Hale and assistant in view, automatic confrontation.
- **Scene:** Hale pretends the place is a supply shop. Assistant spots the player, rushes toward a short paddle rack, tries to reveal the entrance, and Hale blocks her. Defeat Hale. The assistant pulls the paddle in front of you; the rack shifts to reveal stairs. Kettlurk's distressed cry is heard/text shown from below.
- **Player and next step:** Walk down visible stairs; stock/heal as desired. Earlier shop visits remain normal and no hidden clue required. If action requires player A, assistant points directly at the short paddle and waits beside it.
- **Proposed line:** ASSISTANT: “He's been hiding something below us. Look! The stairs are behind this rack!”
- **State and gate:** Hale defeat + BASIN_LATCH + ARC_LINK_SENT; hatch available once actual scene/action complete.

### 39. B1 Landing • a real rescue
- **Map:** room-mnboundarylanding
- **Status:** Existing core, proposed staging
- **Trigger:** DESCEND VISIBLE HATCH; first landing guard and trapped worker both seen.
- **Scene:** Grit blocks a worker beside the sluice. Win, worker leads to the valve and points out trapped Barbelisk on a dry shelf. Turn valve, water rises on screen. Worker helps Barbelisk return to lake, then points at northwest stairs to stranded crew.
- **Player and next step:** Do visible controls and rescue; no hidden instruction. One shortcut opens on eventual return. Clear readable water level and light states.
- **Proposed line:** WORKER: “That fish can't get out. Turn the sluice valve right here!”
- **State and gate:** BASIN_GUARD → WORKER → DIVERTED → RESCUE. Northwest stairs open.

### 40. B2 Reservoir • bring the boat back
- **Map:** room-mnboundaryreservoir
- **Status:** Existing core, proposed staging
- **Trigger:** ENTER NW STAIRS after Barbelisk rescue; stranded pilot shouts from the far side.
- **Scene:** Wick tries to stop rescue. Defeat him. Pilot points to visible control row: isolate circuit, restart safe pumps, lower drain, winch pontoon. Each done action changes equipment and camera shows water level; if you approach wrong control it gives the next step in plain text.
- **Player and next step:** Bring pontoon alongside and speak to pilot as he walks ashore. Return through newly opened shortcut, center stairs to B3. Safe recovery on loss.
- **Proposed line:** PILOT: “First shut the circuit off. Then lower the water. Bring the pontoon to me!”
- **State and gate:** BASIN_WATCH → ISOLATED → POWER → DRAINED → PONTOON → EVAC.

### 41. B3 Crossing • open the lake channel
- **Map:** room-mnboundarycrossing
- **Status:** Existing core, proposed staging
- **Trigger:** CENTER STAIRS after evacuation. Crew member is waiting at junction to show two branches.
- **Scene:** West wheel and east fish ladder separated by a proper navigable loop; either order. Crew points to both objective signs, goes to one control. See Barbelisk swim through after ladder raised. Both branches light, bridge opens. Vale battles at center, then guide speaks REEDS before LAKE and control labels match.
- **Player and next step:** Turn both objectives, defeat Vale, restore reeds then lake. Short exit to landing; Rusk guards final stairs only until evacuation and lake flow complete. No clue item hidden in maze.
- **Proposed line:** CREW: “The west wheel opens the channel. The east ladder gets the fish through. After that, meet me at the bridge.”
- **State and gate:** BASIN_WEST + EAST → KEEPER → REEDBED → LAKE; Rusk then Intake.

### 42. B4 Intake • save Kettlurk
- **Map:** room-mnboundaryintake
- **Status:** Existing core, proposed staging
- **Trigger:** RUSK DEFEATED after flow/evacuation; enter core. Reed walks in between player and Kettlurk; Ivy in view.
- **Scene:** Kettlurk is visibly caught by machinery; Iver stranded. Reed now knows the harm and still refuses to leave, challenges you. After win, Ivy calls instructions: stop drive, close outlet, open clean bypass. Each control visibly restores flow. Ivy and Finn haul Iver up; Kettlurk swims free, not automatically caught. Brief silent moment of water returning.
- **Player and next step:** Follow crew through return exit, dialogue acknowledges specific rescue. Reed leaves angry, not forgiven. If user exits halfway, control state persists; Ivy repeats exact remaining action. No mandatory legendary capture.
- **Proposed line:** IVY: “Stop the drive! Close the outlet! Now open the clean bypass!”
- **State and gate:** Reed intake defeat + stop + outlet + bypass/crew sequence → SURVEY_RESTORED. Norek available.

### 43. Duluth • a city that's changed
- **Map:** room-mnduluthgym
- **Status:** New or expanded cue
- **Trigger:** RETURN DULUTH after restoration (any entry), then gym win scene.
- **Scene:** Harbor captain and Norek greet the player by the wharf: boats are launching again, crews reunited, equipment seized. Norek walks to the gym for the first challenge. The gym is the reward for solving the crisis, not another errand. After victory he points toward Ely and the League.
- **Player and next step:** Win Harbor Badge, Waterfall from actual outfitter offered by direct host. Proceed to League by North Shore/Ely Shore Pass/Route 13 as permitted. No extra gate after actual eight badges and restoration.
- **Proposed line:** NOREK: “The harbor's open again. Come to my gym. Then go show the League what you've learned.”
- **State and gate:** ENGINE_RISINGBADGE + SURVEY_RESTORED → League registration. Earlier winners honored.

### 44. Ely • the last invitation
- **Map:** ely
- **Status:** New or expanded cue
- **Trigger:** FIRST ELIGIBLE ELY ARRIVAL after 8 badges + restoration; if earlier arrival, friendly registrar explains requirements; no false progress.
- **Scene:** An aide at the city entrance sees the completed badge case and greets the player by name. The League doors open. The aide walks to the lobby; the registrar describes the four sequential challenges and points to Center/Mart before registration. No sideward walk to opponents or hunt for an unmarked chamber.
- **Player and next step:** Heal, prepare, register directly in the grand lobby. All four arenas are entered in order. Defeat the first four; each victory opens the next northward passage. Loss resets run but preserves story achievements.
- **Proposed line:** AIDE: “Eight badges and the waterworks restored. The League is waiting for you, straight ahead!”
- **State and gate:** 8 badges + SURVEY_RESTORED; League run registration, four earned wins.

### 45. Ely • the Champion
- **Map:** room-mnleaguechampion
- **Status:** Existing core, proposed staging
- **Trigger:** FOUR LEAGUE WINS → Champion Room entry; automatic greeting on approach, not when walking sideways.
- **Scene:** Long, straight view of the type arena. Casey steps forward and acknowledges what the player did in the region. After battle, Casey steps aside and escorts the player through Hall of Fame doors. Preserve the stronger previous Hall art; record the actual party.
- **Player and next step:** Complete Casey battle, record title. Aide congratulates you and asks you to visit home when you're ready. No additional fetch, no required legendary.
- **Proposed line:** CASEY: “I've heard what you've done for the crews. Now show me what you and your partners have learned.”
- **State and gate:** Champion victory + Hall of Fame recording; unlock title and postgame scenes.

### 46. Winona • the river again
- **Map:** winona-river-mouth
- **Status:** New or expanded cue
- **Trigger:** FIRST RETURN WINONA after Hall of Fame; Tamarack/ Josie approach airport landing, road or field station; no auto warp forced.
- **Scene:** A quiet echo of the opening camera. Tamarack and Josie lead player down to the riverbank. The original nest is back over water; show first and last photo side by side. Mom arrives with lunch. Tamarack says recovery will take time, but the river is flowing. No speech about destiny.
- **Player and next step:** Talk and enjoy farewell, then explore freely. Other starters become available, Stillroot legendary opens post-League, Reed remains a rival at St. Cloud. No mandatory capture or end-game errand.
- **Proposed line:** TAMARACK: “Look! The nest is over water again. Come back any time.”
- **State and gate:** Postgame title gates untouched; NEW N2_HOME_FINALE_SEEN presentation only.

## OPTIONAL • STORIES OFF THE MAIN ROAD

### 47. State Fair • a tiny crisis at the gate
- **Map:** fairgrounds
- **Status:** New or expanded cue
- **Trigger:** FIRST OPTIONAL FAIR ENTRY; a child and steward meet you on main aisle.
- **Scene:** A runaway fair Pokémon bolts between stands. A steward runs after it; the player follows two visible movements to the show ring. The animal returns safely and the steward introduces the existing attractions and stamps.
- **Player and next step:** Optional 30-second opener; all games available, no forced badge or main quest requirement. If declined, help desk repeats it. A bustling fair should feel like people are actually there.
- **Proposed line:** STEWARD: “There you are! Help me bring this little one back to the show ring.”
- **State and gate:** NEW N2_FAIR_WELCOME; passport/Blue Ribbon rules unchanged, independent.

### 48. Mille Lacs • the fish are moving
- **Map:** mille-lacs
- **Status:** New or expanded cue
- **Trigger:** FIRST optional shore arrival by Route 18; guide at pier approach, reacts to actual season.
- **Scene:** An angler points toward the spot where fish are jumping or holes have been cut in winter. A younger fisher excitedly asks the player to try local catches. Dot explains the fishing goals and shows the relevant water or fishing hole directly.
- **Player and next step:** Optional fishing challenge, plus optional post-restoration Latchusk encounter. No main story gate; winter fishing remains genuinely usable.
- **Proposed line:** DOT: “Look right here! The fish have moved into this bay. Want to try for one?”
- **State and gate:** Existing fishing rewards/seasonal ice fishers, no mandatory encounter.

### 49. Detroit Lakes • shore patrol
- **Map:** detroit-lakes
- **Status:** New or expanded cue
- **Trigger:** FIRST OPTIONAL ARRIVAL from Route 15 or 19, ranger appears on visible shore road.
- **Scene:** A lake ranger and angler argue over a washed-out landing. Ranger points out a marker and offers a short local patrol, visibly walks to the pier. Player helps with a short trainer encounter/shore task rather than searching every house.
- **Player and next step:** Return directly to ranger; unlock existing Ice Beam lesson or survey-related reward. Route to Moorhead and Itasca remains available. No badge or main flag.
- **Proposed line:** RANGER: “Our pier's in a mess. Come down with me and I'll show you what happened.”
- **State and gate:** Optional Detroit Lakes lesson/survey state, no main-story gating.

### 50. Moorhead • the co-op delivery
- **Map:** moorhead
- **Status:** New or expanded cue
- **Trigger:** FIRST OPTIONAL ARRIVAL from Route 16; co-op worker greets on main street.
- **Scene:** A co-op cart arrives carrying berry shells and a broken crate. Worker shows player the specialty-ball press and says the prairie trainers challenge only volunteers. One short optional local aim; no wandering to find helper.
- **Player and next step:** Tour the co-op and opt into Prairie Run; earn existing crafting/prize. Train/road return always available. Give the city a reason to visit without moving main plot's evidence here.
- **Proposed line:** WORKER: “Come see our ball press! The prairie trainers are just outside town.”
- **State and gate:** Co-op/Prairie Run only; early access safe.

### 51. International Falls • northern patrol
- **Map:** international-falls
- **Status:** New or expanded cue
- **Trigger:** FIRST OPTIONAL ARRIVAL via Route 17; ranger and weather-station worker greet at entrance.
- **Scene:** A squall is visible at horizon; ranger points north and describes Rainy River route, warning about frozen lakes and fishing holes. Worker leads to weather station and registers ranger circuit only if accepted.
- **Player and next step:** Explore Voyageurs/Rainy River, optional circuit with existing entry and credit conditions; no mandatory detour to Ely, no shortcut granting badges or survey progress.
- **Proposed line:** RANGER: “The river's changing fast. If you want to patrol with us, meet me at the weather station.”
- **State and gate:** Existing ranger credit/seasonal conditions retained; optional quest.

### 52. Duluth • the ghost mansion
- **Map:** room-mnduluthmanorhall
- **Status:** New or expanded cue
- **Trigger:** OPTIONAL MANSION ENTRY; caretaker approaches in foyer or outside entrance, independent of main story.
- **Scene:** Caretaker leads player into a dense multi-floor mansion; the player sees Ghost Pokémon and evidence of the haunting through movement, voices and visible room events, not invisible switches. Each stair leads to a sensible corresponding landing. A named ghost-story payoff resolves why the house is haunted.
- **Player and next step:** Explore willingly, with coherent stairs and ghost habitats; returning is possible. A separate mansion design pass will determine exact captain/keeper story, floors and local rewards. No mandatory main-quest clue.
- **Proposed line:** CARETAKER: “Something's been moving through the upper rooms. Will you come see?”
- **State and gate:** Optional mansion story, actual Ghost encounter table and resolution; no main flags.

### 53. Stillroot Grove • a quiet postgame mystery
- **Map:** room-mnstillrootgrove
- **Status:** New or expanded cue
- **Trigger:** POST-LEAGUE only; route warden appears when title earned, points to grove entrance.
- **Scene:** Warden says unusual frost and tracks appeared in the grove. Player approaches; short visible hints at distinct features rather than obscure A-pixel checks. Grove remains winter-themed, legendary reveal after player decides to investigate.
- **Player and next step:** Optional legendary encounter; battle/capture/leave without losing title. Preserve postgame gate on the actual entrance, not a random Route 8 encounter.
- **Proposed line:** WARDEN: “The grove's different now. See those fresh tracks? Follow them in if you want.”
- **State and gate:** Hall of Fame gate; optional legendary status, no progression requirement.

### 54. Devil's Kettle • the one that got away
- **Map:** devils-kettle
- **Status:** New or expanded cue
- **Trigger:** OPTIONAL RETURN after SURVEY_RESTORED; keeper greets at legible trailhead.
- **Scene:** Keeper spots Kettlurk's wake and remembers rescue. Kettlurk emerges near waterfall briefly and dives; no capture required to complete story. The keeper directs the player to safe approach and explains Waterfall access if relevant.
- **Player and next step:** Optional post-rescue encounter. No hidden marker, allow retreat and later return. Separate from Stillroot and League.
- **Proposed line:** KEEPER: “It's back. You can see its wake by the falls. Go gently.”
- **State and gate:** Actual restoration enables optional legendary return; prior capture/defeat behavior preserved.

## Implementation contract
All required scene cues must be automatic/visible. Each city arrival uses any safe eligible entrance and one-time pending/seen presentation state; existing earned outcomes stay independent. All mandatory evidence delivered verbally by a named character; hidden notes optional flavor. Explicit new proposed N2_ gates above must be mapped to existing earned states for legacy saves, not arbitrary numerical flags. Fly after badge 5; Depot return after Pine and Duluth signal. Test an uninterrupted ordinary-party campaign with no guide/debug flags and all arrival modes, save/reload, loss/retry.
## Source basis
docs/northstar-story-routes.md; tools/northstar-story-route.mjs; planning/minnesota/STORY.md, PROGRESSION.md, GYMS.md; ice_broadcast runtime; verified native manifest f9f8457f. Crystal progression reference: Bulbapedia walkthrough Part 2, Part 5, Part 9, Part 11. No implementation/deployment.