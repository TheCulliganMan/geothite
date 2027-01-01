# The Northstar Survey

Yesterday Dr Tamarack paddled to a nest. Today she walks. In Winona, Mom
ties a double knot in a bootlace and sends a new trainer down to the river.
Tamarack gives them a chart to carry to Ivy and one question. What time did
the water fall?

Out on Route 1, Lena uses the first of six photos on a shell beside that
boot. The two friends used to swim over it.

In Rochester a Loobit keeps diving off Ivy's wrist. She has to catch it in a
basin. The two river charts line up at dawn. As Tamarack puts it, a dry
spell can't tell time.

The pumps belong to Director Hale's DEEP BORE operation. A forged rail order
leads to the people trying to stop him. At Union Depot, two workers have the
same number. When one answers the radio, who will listen for the other?

## What the player can learn

[Story and dialogue](story.json) supplies the current pages. See the
[chapter sequence](#chapter-sequence) for the journey, [Progression](PROGRESSION.md)
for the gates and [Gym profiles](GYMS.md) for the courses. Earlier editions
below describe how the external parents were built. Their publication
records apply to those releases only.

- Lena shows the player where to meet. The Journal remembers. The Rochester
  Gym knows the Route 1 field test and the paw on the back of photo 02.
  Varel made that stamp from Crookit's muddy footprint.
- Voss takes Ellis's valid permit. Reed sees the lock go on and asks what
  guards earn. Winning the relay fight, cutting power and opening the door
  are distinct acts. Ellis can go home to Jo before the player goes back to
  his desk. The player must see the split ring there to make the sketch.
- Mina can put a date to the flood. A ranger can date a stranded boat. The
  keeper at Itasca supplies an independent observation. The same ink blot
  under two station numbers gives the forgery away in Bemidji.
- Mina can call Reed and Iver by name or give them separate numbers, 12A
  and 12B. Finn calls twice before Reed answers. Sera can hear the pause
  on the recording. The decision to broadcast the tape is independent.
  Keep numbers on the numbers branch and let the evening program play
  if the tape stays private. The evacuation hoax and the all-clear are public news.
- Two taps come from the cold egg in Tamarack's hands, from Finn underground
  and from a fin against the bars. At the last one the player can answer or
  listen. Kettlurk gets to decide when to swim through the open gate.

## Reading the current source

The [runtime catalog](../../crates/crystal-runtime/src/runtime_catalog.rs)
applies the regional conversations and then the Basin scenes. For an
existing pack, `regional_talk` checks the original map, label and text
fingerprint. `inherited_talk` points to existing story pages. The acted
sequences use `scene_dialogue`, the broadcast uses `ice_broadcast`, and
`character_dialogue` supplies the other live character revisions. Use
`field_calls` and `field_radio` for calls and radio. Lena's six prints are
in `field_album`. The player's album uses `field_memories`, indexed by
illustration ID, with a title and two lines per photo. At the Ely induction
Tamarack's three `hall_rating` responses depend on the regional Dex.

Journal entries that follow these scenes live in `field_journal`. The
client still selects the entry from the player's progress. Each card has
four rows. Allow 24 characters per row for side trips and 25 for the main
trail. For a puzzle, give the destination and the person to speak to.
Leave the answer at the scene. Once the player has earned a gift, say who
holds it until there is room in the Pack.

The five station cards in `last_post` share one reply. Keep each
clue in the hall where the player can use it, even when that station is
the first one they visit. The field aides' later offers are in
`postgame_starter_dialogue`.

The first words of a trade also play after the exchange. Keep each
`MN_TRADE_*Text` greeting in `scene_dialogue` true for both visits. The
native offer still reads the partners, nickname and owner from
[the trade list](towns/trades.json). Indoor plans place exhibits and
visitors. Their lines live in `scene_dialogue` under the room's script
labels. Read the sign and the visitor together. At the Keelwing Rowing Club in Duluth
the regatta winner fits in a teacup, and the builder remembers waiting
for Dad to finish his tea before the launch.

The following are static script references from the
[public guide](https://geothite.ryanculligan.com/guide/v1/index.json),
`minnesota-mille-lacs-basin-v01` version `2026122801`, source
`3e84e4b15608e720420aec7a1177a1fee4c26222`. Step numbers refer to that
release. The revised wording lives in this checkout. These references
establish where a line is called. They make no claim about walking a route
or observing a controller session.

| Map | Actor or trigger | Script and steps | Story beat |
| --- | --- | --- | --- |
| MnWinonaHome1F | MN_W_GUARDIAN, object 1 | MnWGrantPokegear 1, 8 | Mom gets the player out the door |
| MnWinona | Trail guide, object 2 | MN_W_TRAIL_GUIDE 6 | The usual morning paddle is off |
| MnWinonaHome1F | Mom, object 1 | MnWinonaReturnForSupper 0–3 | Family supper changes with the tape decision |
| MnWinonaHome2F | Cousin, object 1 | MnWinonaCousinStPaulVisit1 0 | Two pages for two numbers |
| MnR01C00R00 | Lena, object 9 | MnN2SouthJosieEntry 7, 9 | First print and invitation |
| MnMinneapolisDispatchOffice | Reed and Voss, triggers 0 and 1 | MnN2SouthJoinLeft and MnN2SouthJoinRight 10, 18, 22, 26 | Reed's choice |
| MnMinneapolisDispatchOffice | Desk, trigger 3 | MnMPDispatchCopy 9 | Sketch of the split seal |
| MnMinneapolisDispatcherHouse | Jo, object 1 | MnSurveyJoSketch 0 | Ellis is home. His stamp is still at work. |
| MnWinonaFieldStation | Tamarack, object 1 | MnWTamarackGuideDispatch 1 | The desk left of the entrance aisle |
| MnStPaulUnionDepot | Mina, objects 6 and 7 | MnBlueRollAsk 0–3 | Names or numbers |
| MnStCloud | Sera, object 9 and triggers 0 and 1 | MnArcSCScene 9, 13, 18, 23, then MnSeraAtWindow 3 and MnSeraAtWindowReply 1 | Sera gets to the mic and tells Nell how Finn knocks |
| MnStCloud | Sera, object 9 | MnBlueSeraNumbersVisit0 0, 1, 4 | Finn's lamp after a numbers-only call |
| MnLakeItasca | Walker, object 2 and gauge, triggers 0 and 4 | MN_ITASCA_TRAIL_WALKER 6, MnSurveyGauge 0 and MnSurveyLog 0 | The step was exposed by dawn. The water fell again by noon. |
| MnR09Cave1F | Foreman, object 2 | MnIronRangeForemanBadgeDenied 0 | The foreman demands the Pine Badge |
| MnIronDrillApproach | Cart guard, object 1 | MN_LODE_ARC_ACCESS 0 | Hale expects a cart every six minutes |
| MnIronSump | Drain guard, object 2 | MN_LODE_ARC_DRAIN 0 | A parent thinks Hale has sent someone else to open the drain |
| MnIronPumpGallery | Pump operator, object 1 | MN_LODE_ARC_PUMP 0 | The needle was already in the red |
| MnIronDrillCore | East guard, object 5 | MN_LODE_ARC_CORE_EAST 0 and MN_LODE_ARC_CORE_EASTAfter 3 | Finn asked for the only light the guard had |
| MnMinneapolisDispatcherHouse | Interview, object 2 | MnBlueInterview 0–7 | Separate decision about the tape |
| MnDuluthHarborWorkshop | Receiver, object 1 | MnN2LateReceiverAccept 6, 8 | Ivy calls from the intake steps. The engineer sends for Gale. |
| MnGrandRapidsSurveyDepot | Technician, object 1 | MnOverhaulDepotNorth 0 | The technician passes on Ivy's request for a boat |
| MnBoundaryWatersSurveyShelter | Hale, object 1 | MN_SURVEY_CHIEFOnAir 6, 11 | Cost of the pumps |
| MnBoundaryIntake | Reed, object 1 | MN_ARC_INTAKE_REED 6 | Guarding the drive |
| MnBoundaryIntake | Clean bypass, trigger 20 | MnVerdigrimBypass 38, 43, 60, 61, 63, 68, 75 | Gate, escape, rope and crew count |
| MnEly | Lena, object 6 | MnJosieLeagueReady 3 and MnJosieLeagueVictory 3 | Last frame |
| MnEly | Crew, object 11 | MnElyCrewLapReplay 0 | A cheer everybody can answer on either roll call |
| MnLeagueRoom2 | Flint, object 1 | MnLeagueRoom2AfterVisit1 0, 3 | Return conversation independent of the broadcast |
| MnLeagueChampion | Casey, object 1 | MnLeagueChampionChallenge 18 and MnLeagueChampionBattleStart 2 | The partner's cue |
| MnLeagueHallOfFame | Family, object 2 | MnBlueHall 0–4 and MnBlueHallVisit0 or MnBlueHallVisit1 1–4 | The family hears the chosen call |

### Choices with two outcomes

The [field menus](../../crates/crystal-assets/src/character_continuity/story_choices.rs)
use the prompts in `scene_dialogue`. Keep each outcome on its own row. A
save made during a previous prompt can finish it at the original script
and step. Mina needs an explicit answer because the manifest is already
signed. Cancelling her menu keeps the choice open. Ellis can play the
tape again without changing the broadcast decision.

These are static [guide](https://geothite.ryanculligan.com/guide/v1/index.json)
references for the original prompts in release `2026123003`, source
`984cb6f16872f6893f1f9bb51d2d7789818882d7`.

| Map | Actor or trigger | Script and steps | Current choices |
| --- | --- | --- | --- |
| MnIceRelayFloor | Reed, object 2 | MnBlueSlipAsk 0–3 | Give back or keep slip |
| MnStPaulUnionDepot | Mina, objects 6 and 7 | MnBlueRollAsk 0–3 | Names or 12A and 12B |
| MnMinneapolisDispatcherHouse | Ellis, object 2 | MnBlueInterview 4–7 | Broadcast or keep private |
| MnFairGrandstand | Dad, object 1 | MnGrandFirst, MnGrandSecond and MnGrandHold 2–5, MnGrandSilence 0–3 | Nod or wait, open the hand or keep it closed, sing with her or stay quiet |
| MnBoundarySafariC01R01 | Dorothy, object 3 | BWS_ROOT_BEER_LADYRootBeerServiceChoices 0–6 and BWS_ROOT_BEER_LADYRootBeerServiceShop 0–7 | Rest team, buy root beer or leave |
| MnMinneapolisDispatchOffice | Latch, trigger 2 | MnAssistCell 0–5 | Ask a partner or go alone |
| MnLakeItasca | Bank, triggers 0 and 4 | MnAssistBank 0–5 | Ask a partner or go alone |
| MnBoundaryIntake | Snagged rope, trigger 20 | MnAssistRope 0–5 | Ask a partner or go alone |

With several eligible partners, the player can send the named partner,
see the next one or go alone in a single menu.

### Stories off the main route

At the fair, June raises both hands for quiet. When Totlit crosses the
gate, the whole audience waves. In Brainerd a new patrol recruit practices
a wave in the mirror. Come by at night and a boat has sent word back.

The recovery takes longer than the climb to the League. Finn comes home
smelling different. Oatlet needs a moment to recognize him. Anja can
measure the rising lake on her boots. The water has lifted old nets within
reach, and she needs help getting the catch out.

The partner responses come from `beacon_dialogue` and `regional_talk`.
Keep the first line ending in `{name}` on a named response. The printer
uses that spot for the selected partner's nickname. The mine scene now
goes directly from the stopped drill to Finn climbing out. His note for
a partner who helped at the ladder can still appear on an older save.

| Map | Actor or trigger | Script and steps | Story beat |
| --- | --- | --- | --- |
| MnR01Cave1F | Hollow guide, object 1 | MN_R01_HOLLOW_GUIDEFieldHM 8 | Light for the shell bed |
| MnR01Cave1F | Rookie, object 3 | MN_CAVE_DRIFTLESS_ROOKIE 0 | The echo gets the last word, win or lose |
| MnR02ToolShed | Tool keeper, object 1 | MN_R02_TOOL_KEEPERFieldHM 8 | Cut leaves four move slots free |
| MnMinneapolisDispatchOffice | Latch, trigger 2 | MnAssistCellGrass 0 | A root in the lock |
| MnStCloudGym | Saven, object 4 | MnQFlySavenGift 7 | First flight lesson |
| MnLakeItasca | Bank, triggers 0 and 4 | MnAssistBankBug 0 and MnSurveyBank 1 | A line of ants between two waterlines |
| MnIronDrillCore | Motor, trigger 18 | MnNDrillStop 17, 25 | Finn climbs out and listens for the others |
| MnBoundaryIntake | Intake, triggers 0–17 | MnArcIntakeWitness 5, 8 or MnEchoesListen 0 | Tap twice or listen |
| MnBoundaryIntake | Bypass, trigger 20 | MnEchoesReturn 3 and MnAssistRopeWater 0 | A reply out on the lake, then bubbles under the rail |
| MnLeagueHallOfFame | Recorder, object 1 | MnPartnerHonorsMnHonorCellText 0 | Ellis writes to the partner who got him home |
| MnStateFairgrounds | Sprout Guild guide, object 50 | MnFairFourHGuide 2 | The judge notices a trainer letting a tired partner rest |
| MnStPaulFairExhibitionHall | Ribbon desk, object 2 | MnSouthShowPrize 1 | June's quiet crowd |
| MnBrainerd | Lake patrol, objects 7 and 8 | MnShiftBrainerdLakeDayTalk 0 and MnShiftBrainerdLakeNightTalk 0 | Six people wave back |
| MnMoorhead | River neighbor, object 5 | MN_MOORHEAD_RIVER_NEIGHBOR 6 | A flood remembered from Dad's shoulders |
| MnDetroitLakesStation | Porter, object 3 | MN_DETROIT_STATION_PORTER 6 | Sign up and see the warden before fishing |
| MnGrandRapids | Finn, object 9 | MnWqnMillReunion 10 | The mill bell rings twice |
| MnGrandMaraisArtistHouse | Siv, object 1 | MnWqnArtistHarbor 2 | A familiar boat in a postcard for Leif |
| MnWinonaStation | Stamp, triggers 1 and 2 | MnLastPostWINONAStamp 14 | A letter for Elsie if this is the fifth stop |
| MnWinonaFieldStation | Aide, object 2 | MnResearchChoiceAfterPouchid, MnResearchChoiceAfterKindlit or MnResearchChoiceAfterBirchit 5 | The two partners left at the station have grown up too |
| MnElyPokecenter1F | Anja, object 4 and triggers 0 and 1 | MnWatchClinicArrival 8 | The first rescue after the title |
| MnLeagueHallOfFame | Recorder, object 1 and trigger 0 | MnElyRecordVictory 7 | Every team member gets a line, even those who sat out the final |
| MnBrainerdGym | Guide, object 1 | MnBrainerdShoreStart 0, MnBrainerdShoreWestWon 2 and MnBrainerdGymCircuitBeforeChampion 8 | Two ways past the docks and advice on fighting in the rain |
| MnBemidjiGym | Guide, object 1 | MnBemidjiGymGuide 9, MnBemidjiGymCircuitBeforeChampion 6 and MnGardenSawMoslen 2 | The hedge, the gardeners and the sun bed |
| MnStateFairgrounds | Fairgoer, object 84 | MnFairMazeGuest001 2 and MnFairMazeGuest001Visit0 0 | A child gets a spot at the rail and draws the last turn in the dust |
| MnStateFairgrounds | Clerk, object 23 | MnFestivalNeedToss 0 | Where to win the sweet corn for the Blue Ribbon |
| MnR06C00R01 | Warden, object 3 | MN_R06_CAMP_WARDEN 0 | A Lure Ball lost in the flowers |
| MnR13C00R01 | Bird watcher, object 5 | MN_R13_BIRD_WATCHER 0 | A photo catches someone hiding a TM |
| MnWinonaPokecenter1F | Fay, object 3 | MN_TRADE_WINONA 2 | A row of seeds turns up on Route 1 |
| MnMilleLacs | Zed, object 8 | MN_TRADE_MILLE 2 | The biggest dent in the bait tin |
| MnDuluthBoatClub2F | Exhibit, trigger 1 and builder, object 3 | MnDuluthBoatClub2FInteriorDisplay0 0 and MnDuluthBoatClub2FInteriorVisitor 0 | Launching a tiny red boat |
| MnDuluthUnionHall1F | Shift book, trigger 1 and worker, object 3 | MnDuluthUnionHall1FInteriorDisplay0 0 and MnDuluthUnionHall1FInteriorVisitor 0 | The first signature on the job is still upstairs |
| MnMinneapolisGrainExchange | Buyer, object 3 | MN_MP_GRAIN_EXCHANGE_BUYER 0 | SODCALF signals when to bid |
| MnStPaulCapitolHall | Visitors, objects 3 and 7 | MN_SP_CAPITOL_VISITOR 0 and MN_SP_CAPITOL_PUBLIC_GALLERY 0 | A parent questions the badge. Another speaker gets three minutes to describe a lake. |
| MnStPaulCivicMuseum | Exhibits, triggers 0 and 1 | MnStPaulCivicMuseumLandmarkRead0 0 and MnStPaulCivicMuseumLandmarkRead1 0 | Flood levels recorded on a wagon wheel |
| MnR02C00R00 | West board, trigger 4 | MN_R02_WEST_BOARD 0 | A roar from the flowers |
| MnR06C00R00 | Pier sign, trigger 0 | MN_R06_PIER_SIGN 0 | Loose feathers at the bird box |
| MnR15C00R00 | Dam sign, trigger 0 | MN_R15_SIGN_01 0 | A turn in the woods, the Lake Circuit and a lesson on the west bank |
| MnR16C00R00 | Moorhead sign, trigger 0 | MN_R16_SIGN_MOORHEAD 0 | Where to ask about Red River Watch |
| MnR10CaveB1F | Token, triggers 0–3 and wheel, triggers 4–7 | MnTaconiteSignalsWait 0, MnTaconiteSignalsFirst 1 and MnTaconiteSignalsSwitch 5, 13 | A brass stain shows what fits in the wheel. Two clanks signal two open paths. |
| MnR10Cave1F | Nora, object 5 | MN_EXTRA_R10_SPRING 0 and MN_EXTRA_R10_SPRINGAfter 3 | A cold spring, a stuck lid and a missing spoon |
| MnR13CaveB1F | Sluice, triggers 0–3 | MnCedarAquiferSwitch 3, 12 | A wet iron ring and the rush of water |
| MnR17CaveB1F | Marker, triggers 0–3 and latch, triggers 4–7 | MnGraniteSurveyFirst 1 and MnGraniteSurveySwitch 5, 12 | Trace a six under the frost to open the stairs |
| MnR17CaveB2F | Cache, triggers 0–3 | MnGraniteFrostReward 5 | The same curve in a piece of ice |
| MnR20CaveB1F | Pack, triggers 0–3 | MnRainyIceLensReward 5 and MnRainyIceLensEmpty 0 | A note under the flap stays behind |
| MnR04C00R00 | Gardener, object 3 | MN_R04_GARDENER 2 and MnR04TrailFound 0 | A jogger returns with a trowel |
| MnR13C00R01 | Geologist, object 3 | MN_R13_GEOLOGIST 2 and MnR13TrailFound 0 | A student traces the curve of the rock to take home to her father |
| MnR17C00R00 | Pine watcher, object 4 | MN_R17_OLD_PINES_WATCHER 2 and MnR17TrailFound 0 | A saucepan for a hat |
| MnR18C00R00 | Meadow watcher, object 8 | MN_R18_WATCH_MEADOW 4 and MnR18TrailFound 2 | The dock ranger needs to hear where LOOBIT nest |
| MnR19C00R00 | Prairie walker, object 8 | MN_R19_PRAIRIE_WALKER 4 and MnR19TrailFound 2 | The first flowers open on the sunny side |
| MnMankato | Casey, object 6 | MN_CASEY_HILL 4, MnCaseyFinish 0, then MnCaseyTime 0 or MnCaseyBack 0 | Greytag has been training the Champion |
| MnBrainerd | Casey, object 14 | MnCaseyPierStart 0, MnCaseyLine 0, then MnCaseyTaut 0 or MnCaseySlack 0 | How much rope to leave for a falling lake |
| MnGrandMarais | Casey, object 12 and child, object 6 | MN_CASEY_HARBOR 6, 21 and MnCaseyChild 0 | Dad hears the signal all the way out in the fog |
| MnEly | Tamarack, object 10 | MN_ELY_TAMARACK 3 and MnElyTamarackAfter 0 | A window seat on the last bus home |
| MnWinonaHome2F | Cousin, object 1 | MnEchoesLast 2, MnEchoesLastVisit0 0, 3 and MnEchoesLastVisit0No 0 | The child at the window gets a place at the table |
| MnMankatoPrairieLab | Trays and press, triggers 0, 2 and 4 | MnPrairieSand 1, MnPrairieMud 1 and MnPrairiePress 0 | Kit's first pressed flowers |
| MnBrainerdOutfitter | Helper, object 2 | MN_BRAINERD_CAMP_HELPER 2 and MN_BRAINERD_CAMP_HELPERVisit0 0 | The launch sign moves as the lake rises |
| MnNorthShorePieShop | Baker, object 1 and table, triggers 0–3 | MN_SHORE_BAKER 2, 10 and MnShorePieTable 0 | Who cracked the good pies |

### Visiting the same people again

These conversations use the existing story flags. A player can meet a
resident for the first time on the last visit. Each line has to make sense
on its own. A few of the connections span several buildings.

| Map | Actor or trigger | Script and steps | What changes |
| --- | --- | --- | --- |
| MnMankatoPokecenter1F | Patient, object 2 | MN_MK_PATIENTVisit1 0 | A little hand fits inside Dad's outline on the card |
| MnMinneapolisCedarHome | Parent and neighbor, objects 1 and 2 | MN_MP_CEDARHOME_HOSTVisit0 0 and MN_MP_INTERIOR_CEDAR_NEIGHBORVisit0 0 | One child walks ten steps ahead. Another gets seventeen adults to line up. |
| MnMinneapolisCommunityKitchen | Child, object 2 | MN_MP_KITCHEN_DINERVisit0 0 | The cook holds the pepper mill up to the phone |
| MnMinneapolisGrainExchange and MnMinneapolisPrintShop | Millstone clerk and printer, both object 1 | MN_MP_GRAINEXCHANGE_HOST 8 and MN_MP_PRINTSHOP_HOST 11 | The new map sends drivers to Door Two |
| MnMinneapolisArtsStudio and MnMinneapolisMusicRoom | Artist and pianist, both object 1 | MnPoster 0, MnPosterSun 3 or MnPosterRiver 2, then MnSunEcho 0 or MnRiverEcho 0 | The colors on the poster cue the pianist's last three notes |
| MnMinneapolisDepartmentStore1F, 4F and 5F | Shoppers, object 2 on each floor | MN_MP_INTERIOR_DEPT_1_CUSTOMERVisit0 0, MN_MP_INTERIOR_DEPT_4_CUSTOMERVisit0 0 and MN_MP_INTERIOR_DEPT_5_CUSTOMERVisit0 0 | A red shopping list blows upstairs |
| MnMinneapolisMusicRoom | Listeners, objects 2 and 3 | MN_MP_MUSIC_AUDIENCE_1Visit1 0 and MN_MP_MUSIC_AUDIENCE_2Visit1 0, then their Visit0 branches at 0 | A knock from downstairs turns into a part in the band |
| MnStPaulCommunityHall | Host, object 1 | MN_SPX_COMMUNITYHALL_HOSTVisit0 0 | Jo can finally call off the search |
| MnStPaulCapitolArchive, MnStPaulCivicMuseum and MnStPaulArchiveAnnex | Archivist, object 1 and witnesses, object 2 in each building | MN_SPX_ARCHIVENeed 0, MN_SPX_ARCHIVE_RECORD_1, _2 and _3 at 2, then MN_SPX_ARCHIVE_HOST 13 | Two maps and a photograph show an old walk to school |
| MnStPaulCivicMuseum | Chart keeper, object 1 | MnFloodToday 1, MnFloodOld 1 and MnFloodPath 1 | A girl plots a dry route to her aunt's house |
| MnStPaulBoatCoop and MnStPaulCapitolLibrary | Tool, trigger 0 and hosts, object 1 | MnStPaulBoatCoopDisplay 0, MnCoopTrace 2, MnBook 0 and MnBookWin 2 | Three worn grips, a rubbing and three names in the racing book |
| MnStaplesStation | Keeper, object 2 | MN_STAPLES_SIGNAL_KEEPERVisit0 2, 5 and MN_STAPLES_SIGNAL_KEEPERVisit0No 0 | The third lamp at the crossing |
| MnWinonaStation | Mason, object 2 and mail book, trigger 0 | MN_WINONA_STATION_MASON 2 and MN_WINONA_STATION_ICE_LOG 1 | A boot catches in the grooves cut after the fall |
| MnStCloudStation | Passenger, object 3 | MN_ST_CLOUD_STATION_PASSENGER 2 | Elsie draws the missed bridge on a ticket |
| MnBemidjiShelfHouse | Resident, object 1 | MN_BEMIDJI_SHELF_RESIDENTVisit0 0 | This time the faster sibling sees the flowers |
| MnGrandRapidsSurveyDepot | Repairer, object 2 | MN_GR_REPAIRERVisit1 0 | The seed that jammed a meter sprouts |
| MnIronHaulage | Weigher, object 2 | MN_LODE_ARC_WEIGHAfterVisit0 0 | The last cage had room for two |
| MnDuluthOreWarehouse2F | Apprentice, object 2 | MN_DL_INTERIOR_TALLY_APPRENTICEVisit0 0 | Alma taught the new worker how to tally |
| MnDuluthUnionHall1F, MnDuluthOreWarehouse2F and MnDuluthUnionHall2F | Workers, object 1 in each room and open book, trigger 0 | MnUnionFirstVisit 6, MN_DULUTH_X_OREWAREHOUSE_F2_HOST 4, MnUnionWriteNames 2 and MnUnionReadNames 0 | A boy learns where to find his mother's name |
| MnDuluthReadingHall2F, MnDuluthLookoutLodge2F and MnDuluthWeatherStudy2F | Observers and forecaster, each object 1 | MN_DULUTH_X_READINGHALL_F2_HOST 4, MN_DULUTH_X_LOOKOUTLODGE_F2_HOST 4 and MN_DULUTH_X_WEATHERSTUDY_F2_HOST 8 | Two horns at the pier and six chimneys in clear view on the ridge |
| MnDuluthBoatBuilder and MnDuluthHarborHouse | Apprentice, object 2 and host, object 1 | MnCedar 0, MnCedarBend 2, MnLaunch 0 and MnLaunchWin 2 | A strip of cedar bends into a new canoe rib |
| MnDuluthHarborWorkshop | Log, trigger 1 | MnBlueLogAirVisit0 0 or MnBlueLogPrivateVisit0 0 | Callers fill the margins, or the new recording is the crowd at Ely |
| MnWinonaStation | Porter, object 3 | MnWinonaDepotRepeatVisit0 0 | After her last mail run, Elsie's mom still stands at each stop |

### Five optional discoveries

The puzzles have their own outcomes. The road worker learns who kept
the house dry. The seed grower agrees to move a row. The surveyor has a
question mark where a fourth waterline should be. The player can leave
the creature alone after learning what happened.

| Map | Actor or trigger | Script and steps | Story beat |
| --- | --- | --- | --- |
| MnMothlightLodge | Marnie, object 1 and cookbook, trigger 1 | MnMothlightHost 5, MnMothlightBook 1, MnMothlightFindCake 1 and MnMothlightAfter 0 | Six missing layers and a promise of corner pieces on a round cake |
| MnMothlightLodge | Cook, object 4 | MnMothlightCook 6, 12 and MnCafePrize 3 | A daily battle and juice on ice if the pack was full |
| MnTallTaleTrail | Road worker, object 1 and log pile, trigger 2 | MnTaleIntroduction 1, MnTaleStack 1, MnTaleComparisonTextPage 1 and MnTaleAfter 1 | A dry nest saves the dam. Two slices go missing from Dad's pie. |
| MnLayeredFen | Observer, object 1 and MITWIST, object 2 | MnFenHintRoot 0, MnFenRecognizeLayers 7 and MN_FEN_FLARKINDLE 5 | A thumb among the needles waves back |
| MnR16C01R00 | Caretaker, object 8 | MnKensigardCaretakerWaiting 3, MnKensigardCaretaker 12 and MnKensigardReport 1 | The plow crossed the old field line |
| MnFieldMargin | Grooves, trigger 6 and boundary, trigger 7 | MnKensigardGroovesFirst 1, MnKensigardGroovesChanged 1 and MnKensigardBoundary 1 | Leave the field and return to see the soil part around the sprout. Speak to the caretaker before reading the boundary. |
| MnFormerShores | Surveyor, object 1 and shell rows, triggers 0–2 | MnBasinSurveyorWaiting 3, MnBasinHighShore 1, MnBasinMiddleShore 1, MnBasinLowShore 1 and MnBasinSurveyor 10 | Each shell row stays level where the rock dips |
| MnInnerBasin | Lever, trigger 3 and KENSIGARD, object 1 | MnBasinWrong 0, MnBasinLever 23, 27 and MN_BASIN_STRANDRAK 5, 12 | The fourth row blinks |

The field and basin use independent encounters. The old script names
remain in the pack. Follow the current species and the local controls.
The upper dial is northwest, the center dial east and the lower dial
southwest. Set them to HIGH, MIDDLE and LOW. Turn each at least once.
The lever is southeast of the lower dial.

## Earlier editions

The following edition notes describe the parent releases. In the Basin
opening Ivy gives the player her report directly. Taking it back to
Tamarack in Winona replaces the earlier clinic phone sequence.

## Beacon

When Reed asks which law Ellis broke, Voss admits there wasn't one.
Hale wants the copper. Voss wants the people on the lakeshore gone.
The guards put that threat into practice. They send Jo to wait for a
train, strip the inside handles from the vans and save the addresses
from complaints before shredding them.

Six objects in Team ICE headquarters let the player check those stories.
A phone in Cargo shows eighteen missed calls from Mom. A tag on the bars
gives the reason for holding Tess. She asked where Ellis was. Listen to
her again to hear how she learns the other prisoners' names. After the
rescue, the guard who pulled the phone cord reveals who got those names to Jo.
Examining the evidence is optional. The Journal keeps each discovery. After
the rescue, bring any of them to Jo in Minneapolis. She responds to each
new detail once. With all six, she gets the families calling one another.

At Rail Dispatch, the Lake Itasca bank and the intake rope, the player can
choose a healthy Pokémon to help without reordering the party. When several
can help, NEXT PARTNER cycles through them and SEND confirms. In the mine, Finn knocks
twice while the pump ticks steadily. Answer his knocks, ask a partner or
call down the shaft yourself. Each response describes what happened. A wrong
guess identifies the pump and lets the player try again. The rescue still
works with an exhausted team. The officer remembers the reading and the
crew can thank both helpers at the intake. In the Hall of Fame, the
recorder reads every earned note in order. Ellis writes from home,
Bemidji explains the two waterlines, Finn signs with two dots for his
two taps and Iver draws a boot. Each rescue remembers the helper's name at
the time, even after it evolves or leaves the party. An older save with only
the rescue flag still gets the note without guessing which Pokémon helped.

Have the person giving a task explain where to go and what to do there.
Name the menu choice or button when it matters. Sera tells you to listen
for two knocks and knock twice back. The clerk can repeat that instruction.
Keep essential clues in the text even when a sound plays. At Leech
Lake, for example, the island repeats both the bird's call and its cough.
The player can work out the answer without hearing the cry.

In Bemidji, players compare the date and the shape of the ink blot before
the officer explains the forgery. The Mankato notebook and ASK OFFICER
remain available. The Grand Rapids technician can help read Finn's meter.
Players can also read the sun positions themselves. A missed reading
leads to a clue and another look.

In [story.json](story.json), `beacon_dialogue` covers conversations,
choices and signs. `beacon_ice_evidence` supplies the six inspections
in Team ICE headquarters. `polish_world_dialogue` supplies Jo's responses,
the Cut instructions and the alternative gym tests. `beacon_places` covers the new room displays
and returning wildlife. `beacon_trails` covers field skills and rewards.
`beacon_fair` covers the stamp challenges and
ring toss. `grandstand_dialogue` supplies The Last Note, including the
printed taps, the balloon cue and the crowd's response to the ending.
See the [paired build](../../docs/game-content.md#northstar-beacon).

## Returning Current

In Rochester, Ivy has Ellis and the mine crew on the line. Shout Iver's name,
whistle twice or let Ivy take over. All three get him out. His response on
the intake steps remembers what you did. After the line goes dead, Ivy sends
you to Jo's house just south of Rail Dispatch in Minneapolis.

At Union Depot, Mina sends the corrected roll call to the mine. In St. Cloud,
stand beside Sera when Reed blocks her way. She walks to the station window
and warns Nell about the jammed lift. You both hear Nell agree to use the
ladder. Later, the two taps she listens for lead you to Finn.

Finn gives you his meter before he goes back for the crew. The Grand Rapids
technician reads the pump times and tells you Ivy has gone north. In Duluth
the engineer matches both times to the falling lake. Ivy comes through on
the workshop radio from the intake. She and the miners need a boat.

Gale runs the Grand Marais field station. She has a spare part for the
lighthouse keeper if you choose to help the skipper through the fog.
At the Boundary Waters shelter, the assistant gets the radio as soon as
you beat Hale. The skipper explains why the boat can't land. The assistant
opens the lower-right hatch to the crew. At the intake, Finn repeats the
next step if you check a control you already used.

The Pokégear is optional throughout. It previews the caller and topic.
Press B to leave a call for later. The people involved give directions
in person, including on a return visit.

The current sections of [story.json](story.json) supply the authored pages
for these conversations. The [build guide](../../docs/game-content.md#northstar-returning-current)
covers the paired archives. The following release records refer to their
individual parents and outputs.

## Lifeline

Ivy hands you the phone in Rochester. A miner has been left behind because
someone else answered to his number. Use the loudspeaker to call his name,
relay his whistle to the crew, or let Ivy take the call. If the crew gets
the wrong message, they reply and you can try again.

Ellis remembers how you helped when you free him at Rail Dispatch.
At the intake, the miner can tell you what's caught his foot or signal
when to pull the rope. Ivy reminds you what the whistles mean. If she
handled the phone, or you delivered the chart in an earlier edition,
you can hear him directly. Mina still decides how to count the crew with
you in St. Paul.

The `lifeline` section of [story.json](story.json) contains the pages
and menu labels. Build both editions from Curtain using fresh output paths.

```sh
cargo run --locked -p crystal-assets --profile test --bin pack_northstar_dialogue_revision -- \
  --lifeline content-packs/minnesota-curtain-v01.crystalpack \
  content-packs/minnesota-curtain-v01.hosted.crystalpack \
  content-packs/minnesota-lifeline-v01.crystalpack \
  content-packs/minnesota-lifeline-v01.hosted.crystalpack
CRYSTAL_LIFELINE_PACK=content-packs/minnesota-lifeline-v01.crystalpack \
  cargo test --locked -p crystal-runtime --test lifeline -- --ignored --test-threads=1
```

## Voices

Give each request to someone who can explain the problem. Name the person
to meet, where to find them and what to do. A player who talks to the person
first should understand the exchange. Put optional history on signs and in
books. If an action matters, say so before the player leaves.

* In Winona the porter offers an Ice Heal on the first conversation. The
  mason remembers the icy steps. The mail log gives another account of the
  fall. The five red boxes tell Elsie's stories before they ask a question.
* Ellis hands over his sketch during the rescue. If he already went home
  without giving it to the player, talk to him at Jo's in Minneapolis.
  Take it to the courier beside Mina in St. Paul.
* Either person at Lake Itasca can supply the readings. The original gauge
  works too. Bring them to the field officer in Bemidji.
* In Moorhead, beating Lyle, June and Finch on Route 16 earns the Nugget.
  Talk to the helper between the Center and Mart to collect it. The clinic
  volunteer gives out a Full Heal. The flood marker is local history.

The `voices` section in [story.json](story.json) applies to the verified
Field Notes pair. It contains the revised speeches, vendor greetings,
postcard stories and trainer display names. Script changes live in
[northstar_voices.rs](../../crates/crystal-assets/src/northstar_voices.rs)
and its regional modules. Use fresh ignored output names.

```sh
cargo run --locked -p crystal-assets --profile test --bin pack_northstar_dialogue_revision -- \
  --voices content-packs/minnesota-field-notes-v01.crystalpack \
  content-packs/minnesota-field-notes-v01.hosted.crystalpack \
  content-packs/minnesota-voices-v01.crystalpack \
  content-packs/minnesota-voices-v01.hosted.crystalpack
```

Use a client with the Voices save policy. To check a pair, set
`CRYSTAL_VOICES_PARENT` to Field Notes and `CRYSTAL_VOICES_PACK` to Voices
in the same edition. For the isolated controller tests set
`CRYSTAL_INTERIOR_PACK` and `CRYSTAL_ECHOES_PACK` to Voices.

```sh
cargo test --locked -p crystal-assets --lib -- --include-ignored --test-threads=1 northstar_voices::
cargo test --locked -p crystal-bevy --lib --features desktop-app,location-tester -- \
  --ignored --test-threads=1 voices_porter voices_winona_station voices_moorhead \
  last_post_every_box_accepts last_post_final_box_holds
```

## Field Notes

Mom heard the call from the station. The falling river has left nests on dry
ground. Tamarack stays to look after the chicks and asks the trainer to take
her chart west on Route 1. Ivy can compare it with the clinic's readings in
Rochester. If both rivers fell at dawn, other towns need to check their nests.
Keep that question in the journal through Reed's interruption. Lena's field
test has its own page. It becomes the lead assignment after the delivery if
the trainer still needs to finish it.

For each request, introduce the person who needs help, show the problem,
then give the player an action and a destination. On a return visit, use what
the player has already done. A reminder should recover the reason for a job.
A completed job should change what someone says or does.

The Field Notes builder starts from the matching [First Light pair](../../docs/minnesota-score.md#rebuilding-first-light).
It applies the [Encounters conversations](revisions/dialogue-encounters-v01/dialogue.json),
then `return_scenes` and `return_conversations` in [story.json](story.json).
The lighthouse request precedes the item receipt. The last layer,
`field_notes_dialogue`, supplies the revised handoffs and reminders. The
[phone conversations](story.json), journal and
Tamarack's portrait ship with the client. Rebuild it alongside the packs.

```sh
cargo run --locked -p crystal-assets --profile test --bin pack_northstar_dialogue_revision -- \
  --field-notes content-packs/minnesota-first-light-v01.crystalpack \
  content-packs/minnesota-first-light-v01.hosted.crystalpack \
  content-packs/minnesota-field-notes-v01.crystalpack \
  content-packs/minnesota-field-notes-v01.hosted.crystalpack
```

Use unused, ignored output paths. The builder checks both parents and reads
both outputs back. Select the standard output with the desktop client's
`--pack` option. When the new slot is empty, the client can copy a compatible
checkpoint from First Light or an earlier supported edition. The original
slot stays intact.

For a focused check, set `RUST_MIN_STACK=67108864` and point
`CRYSTAL_WINONA_TEST_PACK` and `CRYSTAL_KEEPSAKES_PACK` at the new archive.
These fixtures start directly at the interaction under test.

```sh
cargo test --locked -p crystal-bevy --lib --features desktop-app,location-tester -- \
  --include-ignored --test-threads=1 field_notes_keeps_the_reason \
  ivys_delivery_and_josies tamarack_welcome_station_and_field_match_the_color_cast \
  keepsakes_all_call_branches_and_album_entries_fit keepsakes_real_home_dialogue_owns_art_only_while_open
```

For save checks, set `CRYSTAL_FIELD_NOTES_PACK` to that same archive,
`CRYSTAL_FIELD_NOTES_PARENT` to First Light and `CRYSTAL_ICE_OUT_PARENT`
to Mothlight Wilds. Use matching editions for all three. Run
`cargo test --locked -p crystal-runtime --test harbor_saves -- --ignored --test-threads=1 field_notes_`.
Both fixtures create temporary slots and compare the original bytes after
copying the open assignment.

## Sources and writing conventions

These are the underlying sources for the earlier pack composition.

- [story.json](story.json) supplies the base quest and badge contracts. Its
  `dialogue_overhaul.texts` section holds the earlier dialogue. The story-flow
  release applies `story_flow_revision.dialogue` last.
- [story-events-v2.json](story-events-v2.json) supplies the acted opening,
  optional egg and character requests. [story-arc-v3.json](story-arc-v3.json)
  adds Reed's recurring scenes and the witnessed intake release.
- [story-pokemon.json](story-pokemon.json) binds regional appearances to
  [the roster](pokemon/roster.json), excluding
  [retired families](pokemon/roster-curation.json). Legacy species in base
  records are import inputs, not approved Minnesota teams.
- [world.json](world.json) supplies regional connections and revision pointers.
  The story builder in
  [northstar_current_story.rs](../../crates/crystal-assets/src/northstar_current_story.rs)
  applies the chapter overlays, regional binding, League dialogue and final
  dialogue revision. A Markdown profile cannot override those contracts.

Use ordinary, direct speech. Give each person a reason to speak, a concrete
request and a response to what the player did. Keep directions short enough to
remember. Minnesota identity comes from the river towns, prairie, lake country,
working communities and people helping one another. Avoid forced accents,
catchphrases, invented local customs and biographies unsupported by the source.

Use **St. Paul**, **St. Cloud**, **Dr Tamarack** and **Pokémon** in prose. Preserve
native uppercase text and exact map, trainer, species and event identifiers when
quoting data. Use the supplied character names without respelling them. Halden
is the fourth League trainer; unrelated trainers must not become Reed.

Write a planned scene as a plan, an implemented scene as source behavior, and a
test result as a recorded result tied to its pack. Do not turn a screenshot,
structural audit, boosted party or chapter fixture into a claim of a completed
campaign. Keep historical commands and saves attached to their original version.

### Dialogue edition

The dialogue edition uses the two existing Keepsakes archives. The
[page selection](../../crates/crystal-assets/src/northstar_dialogue_pages.rs)
applies later versions of a conversation in order, including the
[Echoes scenes](revisions/echoes-v01/story.json) and
[Keepsakes choices](revisions/keepsakes-v01/story.json). When changing a
station conversation, keep the answer to its card readable in the hall.
The [original Last Post revision](revisions/echoes-v01/last-post.json)
defines the stamp events. The current card text lives in `last_post` in
[story.json](story.json). The graphical client compiles the phone calls
from `field_calls` separately, so rebuild the client to pick up phone edits.

From the repository root, use fresh ignored output names. The builder checks
both parents, compares the hosted result with an independent application of
the dialogue and reads both files back.

```sh
cargo build --locked -p crystal-assets --bin pack_northstar_dialogue_revision
"${CARGO_TARGET_DIR:-target}/debug/pack_northstar_dialogue_revision" \
  content-packs/minnesota-keepsakes-v01.crystalpack \
  content-packs/minnesota-keepsakes-v01.hosted.crystalpack \
  content-packs/minnesota-dialogue-v01.crystalpack \
  content-packs/minnesota-dialogue-v01.hosted.crystalpack
```

### Return conversations

Dialogue v2 continues from the two dialogue v1 archives. Mom remembers the
partner who went up the hill with you. Reed remembers who kept his pay slip.
When you replay the rescue tape, Iver still asks whether you made it out.
Ellis can tell you what else he heard in the room.

In [story.json](story.json), `return_scenes` revises existing passages.
`return_conversations` names a map, a talk script and the original text label.
The [builder](../../crates/crystal-assets/src/northstar_dialogue_visits.rs)
checks each speaker's `visits` in order just before that line. Put a specific
choice such as airing the tape above the broader event of deciding its fate.
If no condition applies, the speaker gives the original reply. Both answers
to an optional question return to the same scene exit. These exchanges read
existing milestones and leave the original healing, gifts and battles in place.

Use the same builder with fresh output paths.

```sh
"${CARGO_TARGET_DIR:-target}/debug/pack_northstar_dialogue_revision" --visits \
  content-packs/minnesota-dialogue-v01.crystalpack \
  content-packs/minnesota-dialogue-v01.hosted.crystalpack \
  content-packs/minnesota-dialogue-v02.crystalpack \
  content-packs/minnesota-dialogue-v02.hosted.crystalpack
```

## People and their roles

| Character | What the source establishes | Role in the journey |
| --- | --- | --- |
| Mom | Knows how to tie a knot that will last the trip. Birchit has other ideas. | Gives the player a way to call home and sets a place for the whole team |
| Dr Tamarack | Studies river Pokémon and warms the cold egg Reed brings in | Sends the first chart to Ivy and offers the optional Loobit egg |
| Ivy | Catches a diving Loobit in a basin and compares the river charts | Calls for help from the intake and starts the count over when Iver asks |
| Ellis | Rail dispatcher detained while his permit is still valid | Pushes from inside the cell. His desk holds the split ring. |
| Jo | Ellis's partner in Minneapolis | Traces the transfers and helps families find one another |
| Mina | Knows when the mine flooded and recognizes the replacement pump | Separates the two workers on the roll and compares the station readings in Bemidji |
| Nell | Waits above the mine while Finn is still below | Acts on Sera's warning and sends the player to stop the test |
| Finn | Sera's brother, trapped below the drill with a meter that caught both pump starts | Climbs out at shutdown and gives the player the meter. Back home he rings the mill bell. |
| Sera | Saw the lift jam | Gets past Reed to warn Nell and teaches the crew the knock Finn uses at home |
| Iver | Shares a work number with Reed | Asks to be counted again and wants to know whether the player made it out |
| Lena | Shares a roll of film from the old fort | Connects six photos to the people who can help and saves the last frame for the two friends |
| Casey | Trains with Greytag and meets the player away from the League | Notices how the player and their partner talk to each other without words |
| Reed | Wants a strong team, paid work and authority over other people | Repeatedly chooses ICE and Lode despite seeing whom they harm |
| Captain Voss | Leads the ICE operation at Rail Dispatch | Takes Ellis's permit and recruits Reed to defend the lock |
| Director Hale | Runs Team Lode's DEEP BORE project | Signs off on the damage and keeps drilling for copper and nickel |

These are fictional game characters. Do not add a hometown, family connection,
occupation or personal history merely to fill out a profile. Keep art direction
in the [cast records](npcs/cast/README.md); appearance does not establish a new
story role.

## Reed's choices

Reed wants paid work, a better team and the authority to put other people
on the wrong side of a locked door. His six battles trace the jobs he takes.

1. In Winona he wants a price for a cold egg. Tamarack warms it.
2. In Rochester he has heard what Team ICE pays in Minneapolis.
3. At Rail Dispatch he sees Voss pocket a valid permit. He asks for the
   guard rate, accepts the badge and defends the holding relay.
4. In St. Paul he takes Team Lode's freight money. He still has the badge
   when he threatens Sera in St. Cloud.
5. At the mine he cuts the stop bell with Finn below. Hale knows and gives
   him the intake shift.
6. At the Boundary intake he defends the drive. Beating him gets the
   player to the controls. Stopping the machine is still the player's job.

Afterward Reed wants the next paid shift. Even when Hale cheats him, he
blames the player. His station encounters and rematches carry that choice
forward.

### Reed dialogue edition

For the earlier edition, the [Reed script](revisions/reed-v01/dialogue.json) applies to the two Gyms
archives. It follows Crookit from the clinic bench to the platform in St. Cloud.
Reed gives his partner the minute he denies Finn. The roll call, the recording
and the station visits keep their existing choice flags. Reed still guards
the drive until the player defeats him. The player must shut it down separately.

Build from the repository root with fresh output names. The publisher checks
both parents and reads both new archives back. Use a client built from this
revision for the Gyms checkpoint import.

```sh
cargo run --locked -p crystal-assets --bin pack_northstar_reed -- \
  content-packs/minnesota-gyms-v01.crystalpack \
  content-packs/minnesota-gyms-v01.hosted.crystalpack \
  content-packs/minnesota-reed-v01.crystalpack \
  content-packs/minnesota-reed-v01.hosted.crystalpack
cargo run --locked --release -p crystal-bevy --features desktop-app \
  --bin crystal-bevy -- --pack content-packs/minnesota-reed-v01.crystalpack
```

The fixture checks below use temporary checkpoints. Run each against the
matching standard or hosted pair.

```sh
cargo test --locked -p crystal-assets --lib reed_pages_fit
for ext in "" ".hosted"
do
  export CRYSTAL_REED_PARENT="$PWD/content-packs/minnesota-gyms-v01$ext.crystalpack"
  export CRYSTAL_REED_PACK="$PWD/content-packs/minnesota-reed-v01$ext.crystalpack"
  cargo test --locked -p crystal-assets --lib reed_archive_changes -- --ignored
  cargo test --locked -p crystal-runtime --lib northstar_reed_preserves -- --ignored
done
```

## Team Lode and Team ICE

Lode exposes [Verdigrim](pokemon/sprites/mn-f145/DESIGN.md) during excavation.
In the Battles and Roll Call editions the joint splits and green water pours
out. Finn directs the player to stop the drill drive, shut the sump outlet
and open the clean bypass. The [encounter](pokemon/verdigrim-story.json) is
optional. The crew can get out without the player catching Verdigrim.

Hale wants the copper and nickel beneath the lakes. He pays ICE to clear
the shore. The courier gets paid when the train rolls, so he wants the
player to take the blame for the delay. The foreman sees the meter spike
and orders another test. When the pipe tears, his first concern is getting
Hale's drill back intact.

Voss uses a counterfeit badge to claim immigration authority, take permits
and force transfers. Reed sees him do it before he takes the job. The
workers who expose the operation are the people it puts in danger.

## Chapter sequence

| Chapter | What changes | What the player does |
| --- | --- | --- |
| Winona and Rochester | Ivy's Loobit needs water and two charts show the same drop at dawn | Choose Pouchid, Kindlit or Birchit. Meet Lena, finish the Route 1 test, take Ivy's report home and show Varel the stamped print. |
| Mankato and Minneapolis | Farm pumps disappear. Jo's partner Ellis is in ICE custody. | Reach Rail Dispatch, cut holding power, open the cell and sketch the pump seal at the desk. |
| St. Paul and St. Cloud | Mina recognizes the replacement pump. Reed threatens Sera with a counterfeit badge. | Stop the shipment, hear Mina out and intervene for Sera. The roll call and interview have separate choices. |
| Brainerd, Leech Lake, Bemidji and Itasca | A dock hangs over mud. A bird has to drag itself to water. | Bring the river book back from Itasca. Compare the stations and obtain the signature. The Mankato notebook is optional. |
| Iron Range and Grand Rapids | The meter jumps while Finn is still below. The foreman orders another test. | Isolate the feed, get past Reed and stop the motor. Take Finn's meter to the depot technician. |
| Duluth and the North Shore | The North Bell invoice matches the pumps. A spliced evacuation drill empties the shore. | Follow the harbor crew's lead. Get the dam keeper's voice back on the air. One station stays silent. |
| Boundary Waters | Hale knows what the red marks mean. Kettlurk's effort to bring the water back feeds the pumps. | Defeat Hale, reach Ivy by radio and open the route to the intake. Beat Reed, stop the drill, close the dirty outlet and open the clean bypass. Stay for the count. |
| Duluth, Ely and Winona | Water lifts boats against the pier. The last Gym opens. | Earn the eighth badge from Norek. Face Fern, Flint, Veil, Halden and Casey. Record the team in the Hall of Fame and go home. |

The egg, the later photos, the Fair, fishing, cabins and Safari expedition
are optional. None substitutes for a rescue or requires a paid detour to
complete the story.

## Ending and persistence

Iver asks Ivy to count again. She takes his hand and starts at one. At the
harbor, the first sound of recovery is a hull knocking against the pier.
Other places still need people to carry nests, mend equipment and watch
the shore. Kettlurk leaves freely. No main-story battle, catch or Pokédex
entry is required. The Devil's Kettle encounter is a separate invitation.

Casey wants to know how a partner knows when to move. One look answers
the question. The recorder takes every name. Back in Winona, Tamarack
has wet socks and Lena wants to stand at the bend in the river. The
shell in the first print is underwater. For once the camera stays down.

Use persisted `EVENT_MN_*` events and production battle results. Refusal, a
loss, a full party or a full bag must leave the relevant action retryable.
Once-only rewards commit after successful delivery; completed scenes do not
repeat their rewards. Continue must restore opened doors, controls and moved
actors. Keep keyboard and MCP on `VisibleShellController`.

Kettlurk, its returning current and the drainage machinery are game fiction.
Itasca provides independent comparison records; it is not a pipe connecting
Minnesota's separate drainage basins. Do not present the story as an explanation
of real Devil's Kettle hydrology or attribute its crimes to a real company.

## Evidence and remaining work

The [public 2D player](https://geothite.ryanculligan.com/#play) runs a
published release. The revised scenes above are source changes.
The [2026-10-29 release record](../../docs/deployment.md#northstar-native-2d-story-release-2026-10-29)
identifies the v05 pack, final server image, public online opening checks and
remaining validation. This publication preserves the regional world selector;
it does not establish a completed ordinary-party campaign.

The [current composition record](revisions/current-story-v01/README.md) reports
an earned New Game opening, local rival and grunt cases, rescue and release
checks, stdio replays and audio preservation for its named pack. The
[interior composition](interior-life/current-story-v01/README.md) records a
separate child and its own checks. These records retain their stated fixtures,
identities and limits; the current text changes have no new playthrough results.

A full uninterrupted Winona-to-Hall-of-Fame run with an ordinary party and
complete difficulty acceptance remain unclaimed. Changed dialogue also needs
checks against the resulting pack; old page counts and screenshots cannot
certify newly authored pages. Earlier chapter packs and boosted playthroughs
remain historical evidence only.
