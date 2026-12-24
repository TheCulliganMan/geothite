//! North Bell, a Great Lakes ore carrier. Each plan uses the house bank.
//! The catwalks, machinery and gangways share the same movement grid
//! as the classic drawings.

pub(crate) use super::st_cloud::Plan;

pub(crate) fn plan(name: &str) -> Option<Plan> {
    Some(match name {
        "MnDuluthOreDeck" => DECK,
        "MnDuluthOreBridge" => BRIDGE,
        "MnDuluthOreHold" => HOLD,
        "MnDuluthOreMess" => MESS,
        _ => return None,
    })
}

// Three stairways open onto the same unobstructed promenade. The gangway
// is the only break in the hull and returns the crew to the city.
const DECK: Plan = Plan {
    bank: "house",
    width: 18,
    exit: (4, 13),
    blocks: &[
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // y = 0–1
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // y = 2–3
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // y = 4–5
        0x0a, 0x0f, 0x0f, 0x25, 0x0f, 0x0a, 0x0a, 0x0a, 0x0f, 0x25, 0x0a, 0x0a, 0x0a, 0x0f, 0x25, 0x0f, 0x07, 0x0a, // y = 6–7
        0x0a, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x07, 0x0a, // y = 8–9
        0x0a, 0x0a, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0a, 0x0a, 0x0a, // y = 10–11
        0x0a, 0x0a, 0x0b, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // y = 12–13
    ],
    palette: "oreCarrier",
    floor: ["bellWeatherDeck4", "bellWeatherDeck4"],
    drawing: &[
        "bellLake1 bellLake1 bellLake2 bellFunnel1 bellFunnel2 bellFunnel3 bellLake1 bellFunnel1 bellLake2 bellFunnel1 bellLake1 bellLake1 bellLake2 bellFunnel1 bellLake2 bellLake1 bellLake1 bellFunnel1 bellLake2 bellFunnel1 bellLake1 bellLake1 bellLake2 bellFunnel1 bellLake2 bellLake1 bellLake1 bellMast1 bellMast2 bellMast3 bellMast4 bellLake1 bellLake2 bellFunnel1 bellLake2 bellLake1",
        "bellLake1 bellLake2 bellFunnel1 bellFunnel4 bellFunnel5 bellFunnel6 bellFunnel1 bellLake3 bellLake4 bellLake5 bellLake1 bellLake2 bellFunnel1 bellLake2 bellLake1 bellLake1 bellFunnel1 bellLake2 bellFunnel1 bellLake1 bellLake1 bellLake2 bellFunnel1 bellLake2 bellLake1 bellLake1 bellFunnel1 bellMast5 bellMast6 bellMast7 bellMast8 bellLake2 bellFunnel1 bellLake2 bellLake1 bellLake1",
        "bellLake2 bellLake6 bellCabin1 bellCabin2 bellCabin3 bellCabin4 bellCabin5 bellCabin6 bellCabin7 bellCabin8 bellGunwale1 bellGunwale2 bellGunwale1 bellGunwale3 bellGunwale4 bellGunwale2 bellGunwale1 bellGunwale2 bellGunwale4 bellGunwale4 bellGunwale1 bellGunwale2 bellGunwale1 bellGunwale3 bellGunwale4 bellGunwale2 bellPilotHouse1 bellPilotHouse2 bellPilotHouse3 bellPilotHouse4 bellPilotHouse5 bellPilotHouse6 bellLake2 bellLake1 bellLake1 bellFunnel1",
        "bellFunnel1 bellStern1 bellCabin9 bellCabin10 bellCabin11 bellCabin11 bellCabin12 bellCabin11 bellCabin13 bellCabin14 bellGunwale5 bellGunwale6 bellGunwale7 bellGunwale8 bellGunwale6 bellGunwale7 bellTrunk1 bellTrunk2 bellTrunk3 bellTrunk4 bellGunwale6 bellGunwale7 bellGunwale5 bellGunwale8 bellGunwale7 bellGunwale5 bellPilotHouse7 bellPilotHouse8 bellPilotHouse8 bellPilotHouse9 bellPilotHouse8 bellPilotHouse10 bellProw1 bellLake1 bellFunnel1 bellLake2",
        "bellStern2 bellStern3 bellCabin15 bellCabin16 bellGalleySign1 bellCabin17 bellCompanionway1 bellCabin18 bellCabin19 bellCabin20 bellHatch1 bellHatch2 bellHatch3 bellHatch4 bellHatch5 bellHatch6 bellCargoSign1 bellTrunk5 bellCompanionway2 bellTrunk6 bellHatch1 bellHatch2 bellHatch3 bellHatch4 bellHatch5 bellHatch6 bellPilotHouse11 bellPilotHouse12 bellCompanionway3 bellHelmSign1 bellPilotHouse13 bellPilotHouse14 bellProw2 bellProw3 bellLake2 bellFunnel1",
        "bellStern4 bellStern5 bellCabin21 bellCabin22 bellCabin23 bellCabin24 bellCompanionway4 bellCabin25 bellCabin26 bellCabin27 bellHatch7 bellHatch8 bellHatch9 bellHatch10 bellHatch11 bellHatch12 bellTrunk7 bellTrunk8 bellCompanionway4 bellTrunk9 bellHatch7 bellHatch8 bellHatch9 bellHatch13 bellHatch11 bellHatch12 bellPilotHouse15 bellPilotHouse16 bellCompanionway5 bellPilotHouse17 bellPilotHouse18 bellPilotHouse19 bellProw4 bellProw5 bellProw6 bellLake1",
        "bellStern6 bellStern5 bellWeatherDeck1 bellWeatherDeck1 bellWeatherDeck1 bellWeatherDeck2 bellCompanionway6 bellWeatherDeck3 bellWeatherDeck1 bellWeatherDeck1 bellHatch14 bellHatch15 bellHatch16 bellHatch17 bellHatch18 bellHatch19 bellWeatherDeck1 bellWeatherDeck2 bellCompanionway6 bellWeatherDeck3 bellHatch14 bellHatch15 bellHatch16 bellHatch20 bellHatch18 bellHatch19 bellWeatherDeck1 bellWeatherDeck2 bellCompanionway6 bellWeatherDeck3 bellWeatherDeck1 bellWeatherDeck1 bellAnchor1 bellAnchor2 bellProw7 bellProw8",
        "bellStern7 bellStern5 . . . . . . . . bellHatch21 bellHatch22 bellHatch23 bellHatch24 bellHatch25 bellHatch26 . . . . bellHatch21 bellHatch22 bellHatch23 bellHatch24 bellHatch25 bellHatch26 . . . . . . bellAnchor1 bellAnchor3 bellProw9 bellProw10",
        "bellStern8 bellStern5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellWeatherDeck5 bellAnchor1 bellProw11 bellProw12 bellProw13",
        "bellStern9 bellStern5 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck7 bellWeatherDeck7 bellWeatherDeck6 bellWeatherDeck7 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck7 bellWeatherDeck7 bellWeatherDeck6 bellWeatherDeck7 bellWeatherDeck7 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellWeatherDeck6 bellAnchor1 bellProw14 bellProw15 bellProw16",
        "bellStern10 bellStern5 bellWinch1 bellWinch2 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWeatherDeck8 bellWinch1 bellWinch2 bellProw17 bellProw18 bellProw19 bellLake1",
        "bellStern11 bellStern12 bellWinch3 bellWinch4 bellWeatherDeck9 bellWeatherDeck10 bellWeatherDeck11 bellWeatherDeck12 bellWeatherDeck11 bellWeatherDeck12 bellWeatherDeck11 bellWeatherDeck13 bellWeatherDeck14 bellWeatherDeck12 bellWeatherDeck11 bellWeatherDeck12 bellWeatherDeck11 bellWeatherDeck12 bellWeatherDeck11 bellWeatherDeck12 bellWeatherDeck11 bellWeatherDeck13 bellWeatherDeck14 bellWeatherDeck12 bellWeatherDeck11 bellWeatherDeck12 bellWeatherDeck11 bellWeatherDeck12 bellWeatherDeck11 bellWeatherDeck12 bellWinch3 bellWinch4 bellProw20 bellProw21 bellLake1 bellLake1",
        "bellLake7 bellTopsides1 bellTopsides2 bellTopsides3 bellGangplank1 bellGangplank2 bellTopsides4 bellTopsides5 bellTopsides6 bellTopsides3 bellTopsides7 bellTopsides8 bellTopsides4 bellTopsides5 bellTopsides7 bellTopsides3 bellTopsides6 bellTopsides8 bellTopsides4 bellTopsides5 bellTopsides7 bellTopsides3 bellTopsides7 bellTopsides8 bellTopsides4 bellTopsides5 bellTopsides6 bellTopsides3 bellTopsides7 bellTopsides8 bellTopsides4 bellTopsides9 bellProw22 bellLake1 bellLake1 bellFunnel1",
        "bellFunnel1 bellTopsides10 bellTopsides11 bellTopsides11 bellGangway1 bellGangway2 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides11 bellTopsides12 bellLake1 bellLake1 bellFunnel1 bellLake2",
    ],
};

// The helm faces the lift bridge. The chart table leaves the starboard
// passage open all the way to the forward glass.
const BRIDGE: Plan = Plan {
    bank: "house",
    width: 6,
    exit: (4, 9),
    blocks: &[
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // y = 0–1
        0x06, 0x0f, 0x0a, 0x0a, 0x0f, 0x07, // y = 2–3
        0x06, 0x0f, 0x0f, 0x0f, 0x0a, 0x07, // y = 4–5
        0x06, 0x0a, 0x0f, 0x0f, 0x0f, 0x07, // y = 6–7
        0x0f, 0x0f, 0x0b, 0x0f, 0x0f, 0x0f, // y = 8–9
    ],
    palette: "orePilot",
    floor: ["bellBridge3", "bellBridge3"],
    drawing: &[
        "bellWindshield1 bellWindshield2 bellWindshield3 bellWindshield4 bellWindshield5 bellWindshield6 bellWindshield7 bellWindshield8 bellWindshield9 bellWindshield10 bellWindshield11 bellWindshield12",
        "bellWindshield13 bellWindshield14 bellWindshield15 bellWindshield16 bellWindshield17 bellWindshield18 bellWindshield19 bellWindshield20 bellWindshield21 bellWindshield22 bellWindshield23 bellWindshield24",
        "bellBridge1 bellShadow1 bellShadow2 bellShadow1 bellHelm1 bellHelm2 bellRadar1 bellRadar2 bellShadow2 bellShadow1 bellShadow2 bellBridge1",
        "bellBridge2 . bellBridge4 . bellHelm3 bellHelm4 bellRadar3 bellRadar4 bellBridge4 . bellBridge4 bellBridge5",
        "bellBridge6 . bellBridge4 . bellBridge4 . bellBridge4 . bellCharts1 bellCharts2 bellBridge4 bellBridge1",
        "bellBridge1 . bellBridge4 . bellBridge4 . bellBridge4 . bellCharts3 bellCharts4 bellBridge4 bellBridge1",
        "bellBridge1 . bellWireless1 bellWireless2 bellBridgeRunner1 bellBridgeRunner2 bellBridge4 bellCompass1 bellCompass2 bellCompass3 bellCompass4 bellBridge7",
        "bellBridge1 . bellWireless3 bellWireless4 bellBridgeRunner3 bellBridgeRunner4 bellBridge4 bellCompass5 bellCompass6 bellCompass7 bellCompass8 bellBridge1",
        "bellBridge8 . bellBridge4 . bellBridgeRunner5 bellBridgeRunner6 bellBridge4 bellCompass9 bellCompass10 bellCompass11 bellCompass12 bellBridge9",
        "bellBridge10 bellBridge11 bellBridge12 bellBridge11 bellGangway3 bellGangway4 bellBridge12 bellBridge11 bellBridge12 bellBridge11 bellBridge12 bellBridge13",
    ],
};

// Three independently colored signal lamps hang directly above the levers.
// The working aisle spans the entire machine bank between the ore carts.
const HOLD: Plan = Plan {
    bank: "house",
    width: 10,
    exit: (8, 11),
    blocks: &[
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // y = 0–1
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // y = 2–3
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // y = 4–5
        0x0a, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, 0x0a, // y = 6–7
        0x0a, 0x0f, 0x0a, 0x0f, 0x0f, 0x0f, 0x0f, 0x0a, 0x0f, 0x0a, // y = 8–9
        0x0f, 0x0f, 0x0f, 0x0f, 0x0b, 0x0f, 0x0f, 0x0f, 0x0f, 0x0f, // y = 10–11
    ],
    palette: "oreMill",
    floor: ["bellWeatherDeck4", "bellWeatherDeck4"],
    drawing: &[
        "bellStringer1 bellStringer2 bellStringer3 bellStringer4 bellStringer5 bellStringer6 bellStringer1 bellStringer2 bellStringer3 bellStringer4 bellStringer5 bellStringer6 bellStringer1 bellStringer2 bellStringer3 bellStringer4 bellStringer5 bellStringer6 bellStringer1 bellStringer2",
        "bellStringer7 bellStringer8 bellFeed1 bellFeed2 bellFeed3 bellFeed4 bellFeed5 bellStringer8 bellFeed1 bellFeed2 bellFeed3 bellFeed4 bellFeed5 bellStringer8 bellFeed1 bellFeed2 bellFeed3 bellFeed4 bellFeed5 bellStringer8",
        "bellBelt1 bellBelt2 bellFeed6 bellFeed7 bellFeed8 bellFeed9 bellFeed10 bellBelt2 bellFeed6 bellFeed7 bellScreen1 bellFeed9 bellFeed10 bellBelt2 bellFeed6 bellLoader1 bellLoader2 bellLoader3 bellFeed10 bellBelt2",
        "bellBelt3 bellBelt4 bellBelt3 bellFeed11 bellFeed12 bellFeed13 bellBelt3 bellBelt4 bellBelt3 bellFeed11 bellScreen2 bellFeed13 bellBelt3 bellBelt4 bellBelt3 bellFeed11 bellLoader4 bellFeed13 bellBelt3 bellBelt4",
        "bellShaft1 bellShaft2 bellShaft1 bellFeed14 bellFeed15 bellFeed16 bellShaft1 bellShaft2 bellShaft1 bellFeed14 bellScreen3 bellFeed16 bellShaft1 bellShaft2 bellShaft1 bellFeed14 bellLoader5 bellFeed16 bellShaft1 bellShaft2",
        "bellShaft3 bellShaft3 bellShaft3 bellFeed17 bellFeed18 bellFeed19 bellShaft3 bellShaft3 bellShaft3 bellFeed17 bellScreen4 bellFeed19 bellShaft3 bellShaft3 bellShaft3 bellFeed17 bellLoader6 bellFeed19 bellShaft3 bellShaft3",
        "bellGrille1 bellGrille2 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellHold1 bellGrille1 bellGrille2",
        "bellGrille1 bellGrille2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellHold2 bellGrille1 bellGrille2",
        "bellGrille1 bellGrille2 . . bellOreCart1 bellOreCart2 . . bellHold3 bellHold4 . . . . bellOreCart1 bellOreCart2 . . bellGrille1 bellGrille2",
        "bellGrille1 bellGrille2 . . bellOreCart3 bellOreCart4 . . bellHold5 bellHold6 . . . . bellOreCart3 bellOreCart4 . . bellGrille1 bellGrille2",
        "bellHold7 . . . . . . . . . . . . . . . . . . bellHold8",
        "bellHold9 bellHold10 bellHold10 bellHold10 bellHold10 bellHold10 bellHold10 bellHold10 bellGangway3 bellGangway4 bellHold10 bellHold10 bellHold10 bellHold10 bellHold10 bellHold10 bellHold10 bellHold10 bellHold10 bellHold11",
    ],
};

// The pantry and range face the dining table. A second aisle runs past
// the bunks, so the off-watch crew can get by the galley.
const MESS: Plan = Plan {
    bank: "house",
    width: 7,
    exit: (6, 9),
    blocks: &[
        0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, // y = 0–1
        0x0a, 0x0a, 0x0f, 0x0f, 0x0f, 0x0a, 0x0a, // y = 2–3
        0x0a, 0x0f, 0x0a, 0x0a, 0x0f, 0x0a, 0x0a, // y = 4–5
        0x0a, 0x0f, 0x0f, 0x0f, 0x0f, 0x0a, 0x07, // y = 6–7
        0x0f, 0x0f, 0x0f, 0x0b, 0x0f, 0x0f, 0x0f, // y = 8–9
    ],
    palette: "oreGalley",
    floor: ["bellBridge4", "bellBridge4"],
    drawing: &[
        "bellGalley1 bellGalley2 bellGalley1 bellGalley2 bellPortholes1 bellPortholes2 bellPortholes3 bellPortholes1 bellPortholes2 bellPortholes4 bellGalley1 bellGalley2 bellGalley1 bellGalley2",
        "bellGalley3 bellGalley4 bellGalley3 bellGalley4 bellPortholes5 bellPortholes6 bellPortholes7 bellPortholes5 bellPortholes6 bellPortholes8 bellGalley3 bellGalley4 bellGalley3 bellGalley4",
        "bellGalley5 bellGalley6 bellGalley7 bellGalley8 . bellBridge3 . bellBridge3 . bellBridge3 bellBerth1 bellBerth2 bellBerth3 bellBerth4",
        "bellGalley9 bellGalley10 bellGalley11 bellGalley12 . bellBridge3 . bellBridge3 . bellBridge3 bellBerth5 bellBerth6 bellBerth7 bellBerth8",
        "bellCooktop1 bellCooktop2 . bellBridge3 bellBanquette1 bellBanquette2 bellBanquette3 bellBanquette4 . bellBridge3 bellBerth3 bellBerth4 bellBerth1 bellBerth2",
        "bellCooktop3 bellCooktop4 . bellBridge3 bellBanquette5 bellBanquette6 bellBanquette7 bellBanquette8 . bellBridge3 bellBerth7 bellBerth8 bellBerth5 bellBerth6",
        "bellCooktop5 bellCooktop6 . bellBridge3 bellMess1 bellMess2 bellMess3 bellMess4 . bellBridge3 bellGalley1 bellGalley2 . bellBridge1",
        "bellCooktop7 bellCooktop8 . bellBridge3 bellMess5 bellMess6 bellMess6 bellMess7 . bellBridge3 bellGalley3 bellGalley4 . bellBridge1",
        "bellBridge8 bellBridge3 . bellBridge3 bellMess8 bellMess9 bellMess10 bellMess11 . bellBridge3 . bellBridge3 . bellBridge9",
        "bellBridge10 bellBridge11 bellBridge12 bellBridge11 bellBridge12 bellBridge11 bellGangway3 bellGangway4 bellBridge12 bellBridge11 bellBridge12 bellBridge11 bellBridge12 bellBridge13",
    ],
};
