//! Relationship continuity for live Northstar. Old flags and battle/warp
//! programs remain authoritative: this pass changes character dialogue and
//! stages existing actors in two already-required encounters.
use crate::runtime_script_authoring::{command as c, text};
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

// The real script labels are from the 2603 runtime export, not invented
// dialogue or invisible hints. Keep skill/badge/travel instructions explicit.
const LINES: &[(&str, &[(&str, &[&str])])] = &[
    (
        "MnRochesterPokecenter1F",
        &[
            (
                "MnArcRCPathsText",
                &[
                    "REED: VOSS hired me to haul a TEAM LODE pump. Finally, someone said yes!",
                    "If I get the guard job, I can buy CROOKIT his own supplies.",
                ],
            ),
            (
                "MnArcRCChallengeText",
                &[
                    "REED: VOSS wants my battle record. Let's see which of us really belongs on a field team. Ready?",
                ],
            ),
            (
                "MnArcRCDeclinedText",
                &["REED: Fine. I won't count a win if we didn't battle."],
            ),
            (
                "MnArcRCWonText",
                &[
                    "REED: Nurse! CROOKIT's leg!",
                    "Sorry, pal. I pushed you too hard.",
                    "We're due at RAIL DISPATCH in MINNEAPOLIS. I'll ask VOSS for the job there.",
                ],
            ),
            (
                "MnN2SouthIvyReportText",
                &[
                    "IVY: A fisherman brought in this LOOBIT. Its pool dried up while it slept. It had no water left to dive into.",
                    "Two rivers fell at dawn. I can't leave the ward.",
                    "Take these readings back to TAMARACK now! Follow Route 1 east to WINONA. I'll ask VAREL to wait.",
                ],
            ),
            (
                "MnN2SouthIvyAfterDebriefText",
                &[
                    "IVY: Your report reached her. Good. VAREL is waiting at the GYM.",
                    "I count the nests every morning. I'll let you know when they're full again.",
                ],
            ),
            (
                "MnOverhaulIvyNorthText",
                &[
                    "IVY: MINA noted the flood date. SERA saw the lift jam. I know her brother FINN.",
                    "Find SERA west of ST CLOUD STATION. Listen to what she saw.",
                ],
            ),
            (
                "MnOverhaulIvyHarborText",
                &[
                    "IVY: Take the pump times to the engineer at DULUTH HARBOR WORKSHOP. Follow the main street east, north of the canal. The workshop is just south of the main POKEMON CENTER.",
                    "I'm going north to help FINN. Someone needs to count the people, not just the pumps.",
                ],
            ),
        ],
    ),
    (
        "MnWinonaFieldStation",
        &[
            (
                "MnN2SouthDebriefText",
                &[
                    "TAMARACK: Two readings, same hour. Look at our old chart. A dry spell wouldn't drain two rivers all at once.",
                    "I was wrong. Could something be drawing off the water? I'll ask TORVEN in MANKATO to check the fields.",
                    "Take ROUTE 1 west back to ROCHESTER. If you still need a GYM VOUCHER, visit JOSIE inside NELSON FARM, north of the road.",
                    "For that voucher, beat any two ROUTE 1 trainers, then battle JOSIE at the bluff west of the farm. Show VAREL this report at ROCHESTER GYM.",
                    "Earn her badge, then leave ROCHESTER west on ROUTE 2. Meet TORVEN at MANKATO GYM.",
                ],
            ),
            (
                "MnArcTamarackAfterText",
                &[
                    "TAMARACK: IVY called. Everyone is out! I checked our old stake; the water's rising.",
                    "You didn't just fill in my chart. You changed it.",
                ],
            ),
        ],
    ),
    (
        "MnMinneapolisDispatchOffice",
        &[
            (
                "MnNICECaptainOfferText",
                &[
                    "VOSS: ELLIS could stop our train. Anyone who might warn the shore goes on my list.",
                    "Take his key, REED. Your kit and pay wait when the pump leaves.",
                ],
            ),
            (
                "MnNICEReedQuestionText",
                &["REED: Lock him up? What's he done, CAPTAIN?"],
            ),
            (
                "MnNICECaptainAnswerText",
                &[
                    "VOSS: He lacks a permit.",
                    "ELLIS: That's my permit!",
                    "VOSS slips it in his pocket.",
                    "VOSS: Not anymore.",
                ],
            ),
            (
                "MnNICEReedAcceptText",
                &[
                    "REED: Just till the train goes?",
                    "VOSS: That's right. Your uniform's here.",
                    "REED: CROOKIT, we've got a job.",
                ],
            ),
            (
                "MnNICEReedPlayerText",
                &[
                    "REED: See these POTIONS? CROOKIT can heal whenever he needs to.",
                    "ELLIS will be out after the shift. Stop looking at me like that!",
                ],
            ),
            (
                "MnMPICESeenText",
                &[
                    "VOSS: Hear the bridge bell? I cut the signal. The freight has the whole track.",
                    "My crew is loading the pump during this match. Go on, battle me.",
                ],
            ),
            (
                "MnMPICEWonText",
                &[
                    "A whistle blows.",
                    "VOSS: Right on time. Freight is gone. I told REED I'd let ELLIS out. But he saw the false orders.",
                    "I can't let him warn the shore. ELLIS stays locked.",
                    "His cell is on the east wall. I won't open it.",
                ],
            ),
            (
                "MnMPICEAfterText",
                &[
                    "VOSS: Sign here. I SAW THE MAN LEAVE FREELY.",
                    "You hear tapping from the cell.",
                    "VOSS won't meet your eye.",
                ],
            ),
            (
                "MnNICEPowerLockedText",
                &[
                    "ELLIS: They wired the latch to a switch downstairs!",
                    "Take the northwest loading stair to CARGO. Cut its breaker if it is still on.",
                    "Then go up to OPERATIONS. Use its southeast stairs to RELAY. Beat REED and switch off CELL LOCK.",
                ],
            ),
            (
                "MnMPCellLockedText",
                &["ELLIS: The power is off. VOSS is still guarding the cell. Beat him, then try this latch again!"],
            ),
            (
                "MnFlowEllisAtDeskText",
                &[
                    "ELLIS: That broken ring on my desk is from the bad pump. ICE sent a matching one to ST. PAUL.",
                    "Inspect my desk just left of the entrance aisle before you leave. Sketch the split O in the stamp for MINA at UNION DEPOT.",
                    "I have to go home. JO thinks I'm still on shift!",
                ],
            ),
        ],
    ),
    (
        "MnIceCargoBasement",
        &[
            (
                "MnNICEBreakerDoneText",
                &[
                    "CLACK! The gates lift. The cargo belt stops.",
                    "The northeast stairs lead to OPERATIONS. You'll need a CARD KEY for its blue shutters. The southeast RELAY stairs lead to the cell lock controls.",
                ],
            ),
            (
                "MnNICEBreakerAfterText",
                &[
                    "CARGO FEED OFF. Northeast stairs to OPERATIONS. Its southeast RELAY stairs lead to the holding power switch.",
                ],
            ),
        ],
    ),
    (
        "MnIceRelayFloor",
        &[
            (
                "MnNICEReedSeenText",
                &[
                    "Tap, tap... TAP!",
                    "REED: ELLIS keeps knocking. VOSS said he'd let him out when the train left.",
                    "I can't leave the switch. CROOKIT, guard it!",
                ],
            ),
            (
                "MnNICEReedWonText",
                &[
                    "REED: My pay slip!",
                    "CROOKIT, back. Don't lean on that paw.",
                ],
            ),
            (
                "MnNICEHoldingDoneText",
                &[
                    "The light dies.",
                    "REED: VOSS said one shift! Now he wants another.",
                    "HALE offered me a post at UNION DEPOT in ST PAUL. I'm going there.",
                    "ELLIS over the intercom: The bolt's free! Come back to RAIL DISPATCH. Take the southwest stairs to OPERATIONS, then its southwest CARGO stairs.",
                    "The loading stair in the southwest of CARGO leads up to DISPATCH. VOSS is still guarding my cell on the east wall. Beat him, then try its west latch!",
                ],
            ),
            (
                "MnNICEHoldingAfterText",
                &[
                    "CELL LOCK OFF. Southwest stairs to OPERATIONS. Its southwest CARGO stairs lead back to the loading stair up to RAIL DISPATCH.",
                    "The latch is on the west side of the cell at the east wall of DISPATCH.",
                ],
            ),
            (
                "MnSurveyReedAgainText",
                &["REED: HALE put me back on this switch. Just one more shift. I need that pay."],
            ),
        ],
    ),
    (
        "MnMinneapolis",
        &[(
            "MnN2SouthReuniteText",
            &[
                "JO: ELLIS! Your scarf! Here, let me.",
                "ELLIS: I'm home. This trainer got the latch open.",
                "The pumps went to ST. PAUL. MINA at Union Depot can stop them.",
                "JO: Take your coat off. I'll make the tea.",
                "ELLIS: If you haven't sketched the ring yet, inspect my desk inside RAIL DISPATCH, just left of the entrance aisle.",
                "The split ring is our proof. MINA can compare it with the pump she is trying to stop.",
                "Tell AVRIN at the GYM, then take the sketch east on ROUTE 4 to ST PAUL. Show MINA at UNION DEPOT.",
                "JO: For your next trip, the TOOL WORKSHOP north of RAIL DISPATCH on this west bank gives CARE BADGE holders a free BICYCLE.",
            ],
        )],
    ),
    (
        "MnRochesterGym",
        &[(
            "MnRochesterGymLeaderGiftText",
            &[
                "VAREL: Two hearts on the CARE BADGE. One for each of you. Same size. Take it and my HEADBUTT TM!",
                "For HM FLASH, go east on ROUTE 1. Take the first cave opening in the bluff north of the trail. The hollow guide waits just inside the west end. Show your badge.",
                "The center lane is open to walk back out.",
            ],
        )],
    ),
    (
        "MnMankatoGym",
        &[(
            "MnMankatoGymLeaderGiftText",
            &[
                "TORVEN: I polished the grass on your PRAIRIE BADGE till it shone. Take my MUD-SLAP TM too.",
                "For HM CUT, go east on ROUTE 2 and cross the broad river bridge. Stay on the east side of the river and follow the field paths southeast. The TOOL SHED is at the far southeast end, not the barn before the bridge. Show your badge to the tool keeper.",
                "Then come back to MANKATO and take ROUTE 3 north to MINNEAPOLIS for your next GYM.",
            ],
        )],
    ),
    (
        "MnMinneapolisGym",
        &[
            (
                "MnMinneapolisGymLeaderGiftText",
                &[
                    "AVRIN: The CURRENT BADGE is yours! Take my TM for THUNDERPUNCH, too.",
                    "For HM STRENGTH, cross the brick avenue south of the GYM. The mill foreman lives in the small house just west of the BATTLE CLUB, east of the mill POKEMON CENTER. Show him your badge.",
                ],
            ),
            (
                "MnMinneapolisGymLeaderAfterText",
                &[
                    "AVRIN: ELLIS is safe. If you still need the broken-ring sketch, inspect his desk inside RAIL DISPATCH on the west bank.",
                    "The desk is just left of the entrance aisle. Show the sketch to the courier at UNION DEPOT in ST PAUL, then MINA.",
                ],
            ),
        ],
    ),
    (
        "MnMinneapolisDispatcherHouse",
        &[
            (
                "MnNICEEllisQuestText",
                &[
                    "ELLIS: The broken pump ring is still on my desk back at RAIL DISPATCH, north of this house.",
                    "Inspect the desk just left of the entrance aisle. Sketch the DEEP BORE stamp with the split O.",
                    "Then take the sketch east on ROUTE 4 to ST PAUL. Show the courier at UNION DEPOT, then MINA beside him.",
                ],
            ),
            (
                "MnArcEllisAfterText",
                &[
                    "ELLIS: FINN called from the shelter. I read every name back to him. All safe.",
                    "JO has the kettle on again. I still answer every ring.",
                ],
            ),
        ],
    ),
    (
        "MnStPaulGym",
        &[(
            "MnStPaulGymLeaderGiftText",
            &[
                "BRANNIC: I award the CAPITOL BADGE and my TM for STEEL WING! Any objections? The gavel snores.",
                "Show your badge at the ST PAUL CANOE SHOP for HM SURF and a free CANOE.",
                "Cross the bridge on the west side of the city, then follow the south bank west to the little shop on the southwest boardwalk. Read the CANOE SHOP sign.",
            ],
        )],
    ),
    (
        "MnStPaulUnionDepot",
        &[
            (
                "MnArcSPBeforeText",
                &[
                    "REED: Step aside, MINA. The pump's ready to ship.",
                    "MINA: Same split ring as the pump that flooded our mine. Read this date!",
                    "REED: HALE says it's a new seal. I'm not losing another job.",
                ],
            ),
            (
                "MnArcSPWonText",
                &[
                    "REED: There goes my delivery pay.",
                    "MINA: The pump stays. Read the date before you sign something else.",
                    "REED: HALE needs a radio guard in ST CLOUD. I'll get the work there.",
                ],
            ),
            (
                "MnArcSPAfterText",
                &["REED: Take it up with HALE. He's the one who put my name down."],
            ),
            (
                "MnNSTPMinaInterruptText",
                &[
                    "MINA: A broken ring flooded our mine. This courier wants to ship another pump just like it!",
                    "Show him the sketch. If you don't have it, inspect Ellis's desk inside RAIL DISPATCH on the west bank of MINNEAPOLIS.",
                ],
            ),
            (
                "MnSPCourierNoteText",
                &[
                    "COURIER: HALE says to ship this pump. MINA says one like it flooded her crew.",
                    "Prove it. Inspect Ellis's desk inside RAIL DISPATCH on the west bank of MINNEAPOLIS. Sketch the stamp on the broken ring.",
                ],
            ),
            (
                "MnNSTPMinaReadyText",
                &[
                    "MINA: The pump is staying put. FINN's sister SERA saw our lift jam the day it flooded.",
                    "Will you take my dated account to SERA at ST CLOUD STATION?",
                ],
            ),
            (
                "MnNSTPMinaQuestText",
                &[
                    "MINA: Keep the flood date. I keep a copy of everything. SERA saw FINN's lift jam that day. She can tell us what happened.",
                    "She called from ST CLOUD STATION. I heard REED, then nothing.",
                    "For your first trip, take ROUTE 4 west through MINNEAPOLIS, then ROUTE 5 north to ST CLOUD. SERA will meet you on the road as you enter town. She was at the STATION on the northeast side.",
                ],
            ),
            (
                "MnSurveyMinaSeraText",
                &[
                    "MINA: FINN was on the lift when it jammed. His sister SERA saw it. She's got his lamp in ST CLOUD.",
                    "Help her reach the radio. Go west on ROUTE 4 to MINNEAPOLIS, then ROUTE 5 north to ST CLOUD.",
                    "SERA will meet you on the road as you enter town. If you're already there, find her on the north road west of the station.",
                ],
            ),
            (
                "MnN2LateDepotText",
                &[
                    "MINA: It's my voice on that fake warning! My father heard it and ran for the bus.",
                    "REED opened the WEST mail stairs. ICE took the studio below this depot. Put the real warning on air so the rangers can go back.",
                    "Find the sorting clerk downstairs. I'll keep these passengers safe.",
                ],
            ),
            (
                "MnRadioLookoutText",
                &[
                    "REED: The clerk saw my uniform and handed me the radio key.",
                    "They said it was an empty lake. I heard people running. That's not my job, is it?",
                ],
            ),
        ],
    ),
    (
        "MnStCloud",
        &[
            (
                "MnN2NorthMnStCloudArrivalText",
                &[
                    "SERA: REED! You saw what happened at the relay. FINN could be next.",
                    "Give me the radio. I don't know which shaft FINN is in. ICE is taking a drill north. Follow the missing water.",
                    "I warned BRAINERD. The ranger needs someone with the WIND BADGE.",
                    "If you haven't got it, visit SAVEN at the southwest ST CLOUD GYM. He gives HM FLY to his winners. We may need you to fly back fast.",
                    "Then take ROUTE 6 north to BRAINERD. Find the ranger at the lake!",
                ],
            ),
            (
                "MnArcSCBeforeText",
                &[
                    "SERA: FINN's stuck in the mine! I need the radio to warn the next shift.",
                    "REED: HALE wants your brother's meter. He said nobody was below.",
                    "SERA: You heard my brother on the line! Move.",
                ],
            ),
            (
                "MnArcSCStandText",
                &[
                    "You stand beside SERA.",
                    "SERA: FINN carved that F into his lamp. Do you think he'd just leave it?",
                    "REED looks down. He steps aside.",
                ],
            ),
        ],
    ),
    (
        "MnBrainerd",
        &[
            (
                "MnN2NorthMnBrainerdCrisisText",
                &[
                    "RANGER: Our survey boat floated here last night. Now fish are trapped in the shallows.",
                    "The pump crew called it planned maintenance. Nobody warned us. I logged the date for MINA.",
                    "Beat SIVREN at the GYM, then find me at the east pier, just north of the OUTFITTER, for HM SURF.",
                ],
            ),
            (
                "MnN2NorthMnBrainerdExpeditionText",
                &[
                    "RANGER: Well done, you beat SIVREN! The lake at Leech fell too.",
                    "Meet me at the east pier, just north of the OUTFITTER, for HM SURF. Then take ROUTE 7 north to LEECH LAKE. ELLE will meet you as you enter; she saw the survey boat.",
                ],
            ),
        ],
    ),
    (
        "MnBemidji",
        &[
            (
                "MnN2NorthMnBemidjiRequestText",
                &[
                    "MINA: Brainerd's lake reading and Elle's pump report don't match ICE's timeline.",
                    "The keeper at ITASCA logs the river at dawn. Take the WEST road out of BEMIDJI.",
                    "Follow ROUTE 14 west to the ITASCA GATEHOUSE. I'll send word. She'll meet you at the park gate. Bring her river log back to me.",
                ],
            ),
            (
                "MnN2NorthMnBemidjiSignedText",
                &[
                    "MINA: The keeper saw the water fall before dawn. Elle heard a pump at dawn. ICE claims its survey began at noon!",
                    "ICE hid the real start time. Let me check the other statements before I sign. Then see ORLIS at BEMIDJI GYM for a mine permit.",
                ],
            ),
        ],
    ),
    (
        "MnBemidjiGym",
        &[(
            "MnN2NorthMnBemidjiGymNeedSignature",
            &[
                "ORLIS: Mina needs the keeper's statement first.",
                "Take ROUTE 14 west through the ITASCA GATEHOUSE. The keeper will meet you at the park gate. Bring her log back to Mina.",
            ],
        )],
    ),
    (
        "MnIronDrillCore",
        &[
            (
                "MnNDrillReedSeenText",
                &[
                    "REED: FINN rang the stop bell. HALE said keep the bit turning.",
                    "So I cut the cord. I get my own crew if this shift finishes!",
                    "CROOKVEIL! Don't let them touch the switch!",
                ],
            ),
            (
                "MnNDrillReedWorkText",
                &[
                    "REED: FINN, toss me that meter. HALE wants it!",
                    "FINN: It logged both pump starts!",
                    "REED: ...Then I need it. Want the switch? Beat me first!",
                ],
            ),
            (
                "MnNDrillReedWonText",
                &[
                    "REED: Back, pal! Watch that paw.",
                    "FINN knocks up the shaft. The drill pounds.",
                    "REED goes quiet. He steps away.",
                ],
            ),
            (
                "MnNDrillReedAfterText",
                &[
                    "REED: I can't stay here. HALE needs a boss at the BOUNDARY WATERS intake.",
                    "FINN: Go south around the machinery bank, then north up the east aisle. Shut off the DRILL MOTOR in the northeast corner!",
                ],
            ),
            (
                "MnBlueMineGiveText",
                &[
                    "REED: VOSS's signature got me this job. HALE will see who cost me my crew!",
                    "FINN: Go south around the machinery bank, then north up the east aisle. Stop the DRILL MOTOR in the northeast corner!",
                ],
            ),
            (
                "MnBlueMineKeepText",
                &[
                    "REED: HALE took my pay when I lost that slip. Now this shift too!",
                    "FINN: Go south around the machinery bank, then north up the east aisle. Stop the DRILL MOTOR in the northeast corner!",
                ],
            ),
            (
                "MnNDrillReedPostgameText",
                &[
                    "REED: I was here when FINN rang the bell. I cut the cord.",
                    "I can't take that back. The report is going in with my name on it.",
                ],
            ),
        ],
    ),
    (
        "MnGrandRapids",
        &[
            (
                "MN_NEIGHBOR_RAPIDS_REMINDERText",
                &[
                    "My JOTLET keeps copying the old mill drawings. Ask ARLO at the LOGGING MUSEUM northwest of the depot. He teaches how the river powered our town.",
                ],
            ),
            (
                "MN_NEIGHBOR_RAPIDS_NAILSText",
                &[
                    "TACONIB picks up every nail at the mill. The MILLWRIGHT HALL is north of the Mart. Get its model turning and the crew can help a partner recall a lost move.",
                ],
            ),
            (
                "MN_NEIGHBOR_RAPIDS_LINESText",
                &[
                    "PINGLET finds fish in the dark. When our lake freezes, try the small ice holes just off this bank. Don't cast into solid ice!",
                ],
            ),
        ],
    ),
    (
        "MnInternationalFalls",
        &[
            (
                "MN_FALLS_PLOW_DRIVERText",
                &[
                    "A drift buried my plow! I had to follow my own tracks back. The WARMING HOUSE is east of here, south of the WEATHER STATION. We thaw our gloves there.",
                ],
            ),
            (
                "MN_FALLS_THERMOMETER_KEEPERText",
                &[
                    "I told my partner it was warmer. She tapped the minus sign! For a real reading, go northeast to the WEATHER STATION beyond the Mart.",
                ],
            ),
        ],
    ),
    (
        "MnGrandMarais",
        &[
            (
                "MnN2LateAlarmJosieText",
                &[
                    "JOSIE: I heard Mina sneeze in that recording twice. I've got a photo of the dam too. No break.",
                    "I'll get you a ride to SAINT PAUL from the POKEMON CENTER. Go to MINA at UNION DEPOT!",
                ],
            ),
            (
                "MnN2LateGaleHandoffText",
                &[
                    "GALE: The false alarm's off the air. Our rangers are returning. But one station hasn't answered.",
                    "BOUNDARY WATERS. The lake is falling. I saw pipes below CEDAR TACKLE.",
                    "I think ICE wanted those shores empty so nobody would see the intake at work.",
                    "Take the NORTH road out of GRAND MARAIS. Go WEST through the shore gate to ROUTE 12, not up the Kettle steps.",
                    "Take the north fork by the ranger hut. Follow the CANOE LANDING sign west to BOUNDARY WATERS.",
                    "Find HALE in CEDAR TACKLE on the EAST side of the camp lake. I'll stay on the radio.",
                ],
            ),
        ],
    ),
    (
        "MnDuluthOreHold",
        &[
            (
                "MnN2LateFreightText",
                &[
                    "VOSS: LODE wants the ore beneath the lakes. ICE wants the shore houses empty.",
                    "A pump does both. This crate isn't your business. Get off my ship!",
                ],
            ),
            (
                "MnN2LateFreightWon",
                &[
                    "VOSS: Keep the manifest. The first pumps are already drawing water.",
                    "Our crew won't stop for a piece of paper.",
                ],
            ),
        ],
    ),
    (
        "MnMississippiLowerWoodsC00R01",
        &[
            (
                "MnPepinText_artist_foam",
                &[
                    "ARTIST: I counted one boat but two wakes. Check the foam just east of me.",
                    "Stand on the dry bank beside me and face east toward the circle in the water. Did that narrow wake turn with the current?",
                ],
            ),
            (
                "MnPepinText_artist_skipper",
                &[
                    "ARTIST: Straight through the foam, too? The skipper needs to hear this.",
                    "Take a CANOE or SURF north along the river. Follow the broad bend east, then south along the far east bank to his landing.",
                ],
            ),
        ],
    ),
    (
        "MnLayeredFen",
        &[
            (
                "MnFenText_observer_intro",
                &[
                    "Ever hear of a lost mitten that waves back? I waved. A root tipped me in!",
                    "Look for THREE things: a root by the sapling west between the pools, a wet notch south of it on the lower cove's northwest bank, and a low fir east of the cove.",
                    "Examine each from the dry bank. Any order will do. No need to go back to the same spot.",
                ],
            ),
            (
                "MnFenText_hollow_open",
                &[
                    "The pines part just east of the central clearing, at its north end.",
                    "Follow the fresh tracks through the gap into the hollow. Something waves from within.",
                ],
            ),
        ],
    ),
    (
        "MnR03Cave1F",
        &[(
            "MnJawGuideStrengthText",
            &[
                "Show AVRIN's CURRENT BADGE to the mill foreman in MINNEAPOLIS for HM STRENGTH.",
                "From the GYM, cross the brick avenue south. His home is the small house just west of the BATTLE CLUB, east of the mill POKEMON CENTER. Then return here and move the boulder.",
            ],
        )],
    ),
    (
        "MnLeechLake",
        &[
            (
                "MnLoonNorthText",
                &[
                    "ELLE: A LOOBIT calls, then the island answers. Cross northeast to the tiny opening on the north bank.",
                    "Paddle over open water, or cross the ice in winter. Go ashore on the bird's right and face west. Press A to listen.",
                    "Then cross south to the island's west-bank opening. Read the rock above the ledge. Come back and tell me how many birds you found.",
                ],
            ),
            (
                "MnLoonIslandText",
                &[
                    "ELLE: Cross southeast to the island. There is a narrow opening in the trees on its west bank. Land there.",
                    "Walk east to the rock above the ledge. Face it and press A. Don't jump down the ledge. Return to me at the long pier.",
                ],
            ),
        ],
    ),
    (
        "MnR18C00R00",
        &[
            (
                "MN_R18_DOCK_RANGERText",
                &[
                    "RANGER: Boat wakes flooded the grass where chicks nest. I have to hold the boats here.",
                    "Please check the three shore watchers. Walk west off this long pier. The REED watcher is beside the shorter southern dock. The MEADOW watcher is in the grass north of the bay.",
                    "For the BEACH watcher follow the north bank east toward MILLE LACS. All three are reachable on foot. Bring word back and I'll give you fishing gear.",
                ],
            ),
            (
                "MnShoreWatchBeachText",
                &[
                    "RANGER: We still need the beach report. Leave this pier west and walk around the bay.",
                    "Follow the north bank east toward MILLE LACS. The watcher is on the sandy shore at the far east end of ROUTE 18. No CANOE needed.",
                ],
            ),
        ],
    ),
    (
        "MnTallTaleTrail",
        &[(
            "MnTaleText_worker_partial",
            &[
                "A loose log blocks the camp path. The road worker near the southwest entrance needs your findings first.",
                "Tell him what you saw at the pipe, pool and fallen logs. He can tell you which tree is safe to move.",
            ],
        )],
    ),
    (
        "MnFormerShores",
        &[(
            "MnBasinText_surveyor_compare",
            &[
                "SURVEYOR: Level all the way? Old waterlines! Take the stairs into the INNER BASIN.",
                "Set the upper dial in the NORTHWEST to HIGH. Set the center dial on the EAST side to MIDDLE. Set the lower dial in the SOUTHWEST to LOW.",
                "Turn ALL three dials at least once, even if the pointer already looks right. The outlet lever is southeast of the lower dial. Pull it last.",
            ],
        )],
    ),
    (
        "MnBoundaryIntake",
        &[
            (
                "MnArcFinalBeforeText",
                &[
                    "REED: Remember WINONA? I couldn't even afford the nurse's kit. HALE put me in charge here.",
                    "I've come too far to lose it now!",
                ],
            ),
            (
                "MnArcFinalReadyText",
                &[
                    "IVY: REED, did you see FINN on that ladder?",
                    "REED: Third rung from the top.",
                    "IVY: Then why did you write 'Shaft empty'?",
                    "REED: HALE said he'd sign it. I signed first.",
                    "Battle REED for the drill switch?",
                ],
            ),
            (
                "MnArcFinalWonText",
                &[
                    "REED: CROOKVEIL! No. Don't get up, pal.",
                    "REED lets go of the drill switch.",
                ],
            ),
            (
                "MnArcFinalAfterText",
                &[
                    "REED: FINN was down there. I heard him.",
                    "FINN: The drill is still running! Stand below the DRILL DRIVE by REED. Face north and turn it off.",
                ],
            ),
            (
                "MnArcIntakeReedExitText",
                &[
                    "IVY: REED, clear the stairs!",
                    "REED: ...Put my name down. I signed the sheet.",
                    "I'll go to ST CLOUD STATION and tell the clerk what I did.",
                ],
            ),
            (
                "MnArcIntakeEscapeText",
                &[
                    "KETTLURK slips out of the cage. Its wave crest sags.",
                    "IVY: Come on. Find the clean current! Its crest swells. Both horns rise. KETTLURK is free!",
                    "IVY: Dad saw a wave with horns at DEVIL'S KETTLE. I wonder if this one is going home.",
                    "If you want to check later, take the north road out of GRAND MARAIS. Climb the stone steps on the CEDAR APPROACH. Ask the ranger by the falls.",
                ],
            ),
            (
                "MnArcIntakeAfterText",
                &[
                    "IVY: Count us again. I held IVER's hand the whole time. I got to the end and started over. Everyone got out. Even KETTLURK.",
                    "It might be back at DEVIL'S KETTLE. Climb the north steps on the CEDAR APPROACH above GRAND MARAIS if you want to check.",
                ],
            ),
            (
                "MnArcIntakeDoneText",
                &[
                    "IVY: All here.",
                    "IVER: Count us again.",
                    "IVY takes his hand and starts at one.",
                    "FINN: The pumps are quiet. Look at the water flowing past the empty cage!",
                    "Visit me later by the mill bell in GRAND RAPIDS, past the CENTER.",
                    "IVY: When you get back to WINONA, see TAMARACK inside the FIELD STATION. She saved one MASTER BALL for you.",
                    "You can collect it whenever you visit. No need to turn back now.",
                    "NOREK: The boats are afloat! DULUTH GYM is open again.",
                    "IVY: Read CLEAN BYPASS again. The freight lift takes us up to CEDAR TACKLE.",
                    "Ask the clerk for a ride to DULUTH. Win your eighth badge at the harbor.",
                    "Then head north to ELY. The League needs all eight badges.",
                ],
            ),
        ],
    ),
    (
        "MnEly",
        &[(
            "MnAfterChampionReedText",
            &[
                "REED called from ST CLOUD STATION. He handed the clerk his signed report.",
                "He asked for a match with the CHAMPION. Says he'd like one battle with nothing else riding on it.",
            ],
        )],
    ),
    (
        "MnStCloudStation",
        &[
            (
                "MnArcAftermathText",
                &[
                    "REED: I handed the clerk my report. HALE wants me to sign a new one. I won't.",
                    "CROOKVEIL's paw healed. I've got a night loading shift here without that uniform.",
                ],
            ),
            (
                "MnRefineReedOfferText",
                &[
                    "REED: CHAMPION. I heard you made it.",
                    "No job on the line. No orders. Just CROOKVEIL and my other five partners.",
                    "Will you battle me?",
                ],
            ),
            (
                "MnRefineReedLostText",
                &[
                    "REED: We won, pal! All by ourselves.",
                    "...That feels different. Another match sometime?",
                ],
            ),
            (
                "MnRefineReedWonText",
                &[
                    "REED: You got us again.",
                    "Back at the clinic, I wanted VOSS to see me win. Now CROOKVEIL's the only one I need watching.",
                    "Good match.",
                ],
            ),
            (
                "MnRefineReedAfterText",
                &[
                    "REED: Clerk says the report is with MINA. I wrote my real name, not worker twelve.",
                    "I told her I cut the stop bell cord while FINN was below. That was my doing, not just HALE's orders.",
                    "We're loading the ordinary train tonight. CROOKVEIL gets the bench till then.",
                ],
            ),
            (
                "MnRefineReedAfterVisit0Text",
                &[
                    "REED: They heard my voice on that tape. I can't un-say it.",
                    "I told MINA I'd answer her questions. The signed report is at the desk.",
                ],
            ),
            (
                "MnRefineReedAfterVisit1Text",
                &[
                    "REED: JO let me hear the tape. FINN called for me twice.",
                    "I gave MINA the report. I don't want that part left out.",
                ],
            ),
            (
                "MnBluePillowVisit0Text",
                &[
                    "CROOKVEIL offers a paw.",
                    "REED: One minute, pal. That's the trainer who gave me the slip back.",
                    "MINA has the name from it now. No more twelve.",
                ],
            ),
            (
                "MnBluePillowVisit1Text",
                &[
                    "CROOKVEIL leans on your hand.",
                    "REED: You kept my slip. I'm glad MINA saw it.",
                    "He knows you from the clinic. Sit with him if you like.",
                ],
            ),
            (
                "MnBluePlatformAirText",
                &[
                    "REED: HALE heard my voice on the tape. He offered me another shift.",
                    "I told the clerk I'd rather hand over the report than sign up again.",
                ],
            ),
            (
                "MnBluePlatformAirVisit0Text",
                &[
                    "CROOKVEIL noses the empty seat.",
                    "REED: He remembers you from the clinic. He rides with me on the ordinary train now.",
                ],
            ),
            (
                "MnBluePlatformGiveText",
                &[
                    "REED: VOSS signed the pay slip you gave me back. MINA made a copy.",
                    "I put my own name on the report, too.",
                ],
            ),
            (
                "MnBluePlatformGiveVisit0Text",
                &[
                    "REED: The signature on that slip is VOSS's. I used to think that made everything all right.",
                    "MINA's keeping it with the report.",
                ],
            ),
            (
                "MnBluePlatformKeepText",
                &["REED: You kept that pay slip? Show MINA. Don't let them lose it."],
            ),
            (
                "MnBluePlatformKeepVisit0Text",
                &["REED: Keep the slip safe till MINA has it. I was worker twelve. So was IVER."],
            ),
            (
                "MnBluePlatformPrivateText",
                &[
                    "REED: JO invited me to hear the tape. I'm going over after my shift.",
                    "No hiding behind the uniform again.",
                ],
            ),
            (
                "MnBluePlatformPrivateVisit0Text",
                &[
                    "REED: JO saved us a seat. CROOKVEIL fell asleep before the tape ended.",
                    "I stayed. MINA heard the whole report from me.",
                ],
            ),
        ],
    ),
    (
        "MnChampionFinal",
        &[
            (
                "MnCupReedOffer",
                &[
                    "REED: Six partners this time. All of us wanted to come.",
                    "Ready for the Cup final?",
                ],
            ),
            (
                "MnCupReedWin",
                &[
                    "REED: You got me! No excuses. That was a good match.",
                    "Go through the south door here, then the south door of the TRIAL HALL. The prize clerk on the east side of the ANNEX has your SCOPE LENS.",
                ],
            ),
        ],
    ),
    (
        "MnWinona",
        &[
            (
                "MnN2LateHomeText",
                &[
                    "TAMARACK: CHAMPION! Come look at our old stake. Water's up to the mark again.",
                    "Your first partner's grown a bit, too. I'm proud of you.",
                    "Go see your family. When you're ready, come by the FIELD STATION to collect your restoration reward, if you haven't already.",
                ],
            ),
            (
                "MnN2LateHomeJosieText",
                &[
                    "JOSIE: Look! My first nest photo. Same bend in the river. The nest's full again.",
                    "No need to stand still for a photo this time. Let's just look.",
                    "I'm glad you're home.",
                ],
            ),
        ],
    ),
];

fn add_reply(
    room: &mut MapModule,
    caller: &str,
    actor: &str,
    peer: &str,
    label: &str,
    lines: &[&str],
    before: &str,
) -> Result<()> {
    ensure!(
        room.objects
            .iter()
            .any(|o| o.object_identifier.as_deref() == Some(actor)),
        "cast actor {actor}"
    );
    ensure!(
        room.objects
            .iter()
            .any(|o| o.object_identifier.as_deref() == Some(peer)),
        "cast peer {peer}"
    );
    text(room, label, lines);
    // Stage buckets can fit the main witness but not their companion.
    // Route a reply only from a native stage which actually appeared the
    // companion; never face or speak as a concealed actor on a narrow lane.
    let together = format!("{caller}Together");
    let original = room.scripts.get(caller).context("cast base body")?.clone();
    let mut count = 0;
    for rows in room.scripts.values_mut().filter_map(Value::as_array_mut) {
        if rows.iter().any(|r| *r == c("appear", &[actor]))
            && rows.last() == Some(&c("sjump", &[caller]))
        {
            *rows.last_mut().expect("matching stage jump") = c("sjump", &[&together]);
            count += 1;
        }
    }
    ensure!(count > 0, "no local paired stage for {caller}");
    room.scripts.insert(together.clone(), original);
    if room.id == "MnStCloud" {
        // Keep the essential warning even without room to show Reed.
        let solo = "MnCharacterSeraNarrowWarning";
        text(room, solo, &[
            "SERA: I heard FINN's voice on the relay. I got the radio from REED.",
            "I don't know which shaft FINN is in. ICE is taking a drill north. Follow the missing water.",
            "I warned BRAINERD. The ranger needs someone with the WIND BADGE.",
            "If you haven't got it, visit SAVEN at the southwest ST CLOUD GYM. He gives HM FLY to his winners. We may need you to fly back fast.",
            "Then take ROUTE 6 north to BRAINERD. Find the ranger at the lake!",
        ]);
        let original = room.scripts.get_mut(caller).and_then(Value::as_array_mut)
            .context("Sera narrow body")?;
        let old = original.iter_mut().find(|r| **r == c("writetext", &["MnN2NorthMnStCloudArrivalText"]))
            .context("Sera original warning")?;
        *old = c("writetext", &[solo]);
    }
    let rows = room
        .scripts
        .get_mut(&together)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("cast scene {together}"))?;
    let at = rows
        .iter()
        .position(|r| *r == c("disappear", &[before]))
        .with_context(|| format!("cast scene {caller} actor departure"))?;
    rows.splice(
        at..at,
        [
            c("faceobject", &[actor, peer]),
            c("faceobject", &[peer, actor]),
            c("setlasttalked", &[actor]),
            c("opentext", &[]),
            c("writetext", &[label]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("turnobject", &[actor, "UP"]),
            c("setlasttalked", &[peer]),
        ],
    );
    Ok(())
}

const DISPATCH_NOTE: &str = "EVENT_MN_DISPATCH_NOTE";
const DISPATCH_RESCUED: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";

// The baked voices/Beacon editions accidentally award the sketch during
// rescue and again when Ellis gives directions at home. The physical desk
// still owns the real acknowledgement. Remove only the exact extra receipt;
// previously earned save flags are never cleared.
fn remove_dispatch_shortcut(rows: &mut Vec<Value>, before: &[Value], after: &[Value]) -> Result<()> {
    let note=c("setevent", &[DISPATCH_NOTE]);
    let count=rows.iter().filter(|row| **row==note).count();
    let mut expected=before.to_vec();
    expected.push(note);
    expected.extend_from_slice(after);
    if count==1 && rows.ends_with(&expected) {
        let at=rows.len()-after.len()-1;
        rows.remove(at);
    } else {
        let mut corrected=before.to_vec();
        corrected.extend_from_slice(after);
        ensure!(count==0 && rows.ends_with(&corrected), "unexpected dispatch receipt tail");
    }
    Ok(())
}

fn physical_dispatch_receipt(room: &mut MapModule) -> Result<()> {
    if room.id=="MnMinneapolisDispatchOffice" {
        let physical=room.scripts.get("MnMPDispatchCopy").and_then(Value::as_array)
            .context("actual physical dispatch evidence")?;
        for flag in [DISPATCH_RESCUED,"EVENT_MN_ICE_HOLDING_POWER_OFF","EVENT_MN_ICE_ENFORCER_DEFEATED"] {
            ensure!(physical.windows(2).any(|w|w==[c("checkevent",&[flag]),c("iffalse",&["MnMPDispatchLocked"])]),
                "physical dispatch guard {flag}");
        }
        ensure!(room.events.bg_events.iter().any(|e| (e.x,e.y)==(9,11) && e.script=="MnMPDispatchCopy")
            && physical.ends_with(&[c("writetext",&["MnMPDispatchReadText"]),c("promptbutton",&[]),
                c("setevent",&[DISPATCH_NOTE]),c("closetext",&[]),c("end",&[])]),
            "physical dispatch acknowledgement");
        let latch=room.scripts.get_mut("MnMPCellLatch").and_then(Value::as_array_mut)
            .context("actual dispatch rescue")?;
        remove_dispatch_shortcut(latch,&[
            c("applymovement",&["MN_ICE_CAPTIVE_DISPATCHER","MnFlowEllisGoesHome"]),
            c("disappear",&["MN_ICE_CAPTIVE_DISPATCHER"]),
            c("setevent",&[DISPATCH_RESCUED]),
        ],&[c("end",&[])])?;
    } else {
        let ellis=room.scripts.get("MN_MP_RESCUED_DISPATCHER").and_then(Value::as_array)
            .context("actual Ellis home actor")?;
        ensure!(ellis.windows(2).any(|w|w==[c("checkevent",&[DISPATCH_NOTE]),c("iffalse",&["MnSurveyDrawStamp"])]),
            "home directions branch");
        let home=room.scripts.get_mut("MnSurveyDrawStamp").and_then(Value::as_array_mut)
            .context("actual Ellis home directions")?;
        remove_dispatch_shortcut(home,&[c("opentext",&[]),c("writetext",&["MnNICEEllisQuestText"]),c("promptbutton",&[])],
            &[c("closetext",&[]),c("end",&[])])?;
    }
    Ok(())
}

fn scenes(room: &mut MapModule) -> Result<()> {
    match room.id.as_str() {
        "MnMinneapolisDispatchOffice" | "MnMinneapolisDispatcherHouse" => physical_dispatch_receipt(room)?,
        "MnStCloud" => add_reply(
            room,
            "MnN2NorthMnStCloudArrivalBody",
            "MnN2NorthMnStCloudActorReed",
            "MnN2NorthMnStCloudSera",
            "MnCharacterReedSeraReply",
            &[
                "REED: HALE said FINN wasn't down there...",
                "SERA: I know my brother's voice.",
                "REED: All right. Take the radio.",
            ],
            "MnN2NorthMnStCloudActorReed",
        )?,
        "MnBrainerd" => add_reply(
            room,
            "MnN2NorthMnBrainerdCrisisBody",
            "MnN2NorthMnBrainerdActorJosie",
            "MnN2NorthMnBrainerdRanger",
            "MnCharacterJosieLakeReply",
            &[
                "JOSIE: My camera caught the boat on the mud at dawn. I'll leave the print with you.",
                "RANGER: Good. I'll send a copy to MINA.",
            ],
            "MnN2NorthMnBrainerdActorJosie",
        )?,
        _ => {}
    }
    Ok(())
}

// Publish changed script rows only: gameplay, native placement, existing
// collisions, flag IDs, trainer teams, and all unaffected text are preserved.
fn edit(data: &mut GameDataSet, name: &str, updates: &[(&str, &[&str])]) -> Result<()> {
    let mut room = data
        .maps
        .remove(name)
        .with_context(|| format!("Character map {name}"))?;
    let old = room.scripts.clone();
    for (label, lines) in updates {
        ensure!(
            room.scripts.contains_key(*label),
            "missing actual character text {name}/{label}"
        );
        text(&mut room, label, lines);
    }
    scenes(&mut room)?;
    let changed: BTreeSet<_> = room
        .scripts
        .iter()
        .filter(|(k, v)| old.get(k.as_str()) != Some(*v))
        .map(|(k, _)| k.clone())
        .collect();
    let body = &room.scripts;
    macro_rules! update {
        ($field:ident,$parse:ident) => {{
            room.$field.retain(|r| !changed.contains(&r.source_script));
            room.$field.extend(
                crate::$parse(name, body)?
                    .into_iter()
                    .filter(|r| changed.contains(&r.source_script)),
            );
        }};
    }
    update!(script_object_commands, parse_script_object_commands);
    update!(script_flag_commands, parse_script_flag_commands);
    update!(script_control_commands, parse_script_control_commands);
    update!(script_text_commands, parse_script_text_commands);
    update!(script_runtime_commands, parse_script_runtime_commands);
    room.script_text_bodies.extend(
        crate::parse_script_text_bodies(name, body)?
            .into_iter()
            .filter(|(k, _)| changed.contains(k)),
    );
    let names = data
        .runtime_map_metadata
        .values()
        .map(|m| (m.constant.clone(), m.name.clone()))
        .collect::<BTreeMap<_, _>>();
    room.script_map_commands
        .retain(|r| !changed.contains(&r.source_script));
    room.script_map_commands.extend(
        crate::parse_script_map_commands(name, body, &names)?
            .into_iter()
            .filter(|r| changed.contains(&r.source_script)),
    );
    let mut split = room.clone();
    split.scripts.retain(|k, _| changed.contains(k));
    split.script_text_bodies.retain(|k, _| changed.contains(k));
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        name,
        room.attributes
            .map_scripts_label
            .as_deref()
            .context("character script section")?,
        room.attributes
            .map_events_label
            .as_deref()
            .context("character event section")?,
        &split,
    )?;
    data.maps.insert(name.into(), room);
    Ok(())
}

impl GameDataSet {
    /// Preserve every story gate and battle, but give actors a coherent arc at
    /// the already guaranteed encounters and their optional return dialogue.
    pub fn materialize_character_continuity(&mut self) -> Result<()> {
        if !self
            .maps
            .get("MnBrainerd")
            .is_some_and(|m| m.scripts.contains_key("MnN2NorthMnBrainerdCrisisBody"))
        {
            return Ok(());
        }
        for &(name, updates) in LINES {
            edit(self, name, updates)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_dispatch_shortcut_removal_is_exact_and_idempotent() -> Result<()> {
        for (before,after) in [
            (vec![c("applymovement",&["MN_ICE_CAPTIVE_DISPATCHER","MnFlowEllisGoesHome"]),c("disappear",&["MN_ICE_CAPTIVE_DISPATCHER"]),c("setevent",&[DISPATCH_RESCUED])],
                vec![c("end",&[])]),
            (vec![c("opentext",&[]),c("writetext",&["MnNICEEllisQuestText"]),c("promptbutton",&[])],
                vec![c("closetext",&[]),c("end",&[])]),
        ] {
            let mut shortcut=before.clone();
            shortcut.push(c("setevent",&[DISPATCH_NOTE]));
            shortcut.extend(after.clone());
            let mut expected=before.clone();
            expected.extend(after.clone());
            remove_dispatch_shortcut(&mut shortcut,&before,&after)?;
            assert_eq!(shortcut,expected);
            remove_dispatch_shortcut(&mut shortcut,&before,&after)?;
            assert_eq!(shortcut,expected);
            shortcut.insert(0,c("setevent",&[DISPATCH_NOTE]));
            assert!(remove_dispatch_shortcut(&mut shortcut,&before,&after).is_err());
        }
        Ok(())
    }

    #[test]
    fn continuity_omits_retired_exhibit_and_keeps_active_mitwist_clues() -> Result<()> {
        let roster = crate::northstar_regional_roster::RegionalRoster::current()?;
        assert!(!roster.allowed.contains("ICEMYTH"));
        assert!(roster.allowed.contains("MITWIST"));
        assert!(LINES.iter().all(|(_, labels)| labels.iter()
            .all(|(label, _)| !label.starts_with("MnIcemyth"))));
        assert!(LINES.iter().all(|(_, labels)| labels.iter().all(|(label, _)| *label != "MnFenText_folded_path")));
        let (_, labels) = LINES.iter().find(|(map, _)| *map == "MnLayeredFen")
            .context("active MITWIST continuity")?;
        for required in ["MnFenText_observer_intro", "MnFenText_hollow_open"] {
            assert_eq!(labels.iter().filter(|(label, _)| *label == required).count(), 1);
        }
        Ok(())
    }
}
