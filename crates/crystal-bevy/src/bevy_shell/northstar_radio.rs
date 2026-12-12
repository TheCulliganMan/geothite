//! Local radio uses the current map, time and quest flags. Reading a bulletin
//! never advances the clock, consumes randomness or changes a quest.
#[path = "northstar_radio_sightings.rs"]
mod sightings;

use std::borrow::Cow;
use std::collections::BTreeSet;

use crystal_core::world::encounters::TimeOfDay;

use super::RuntimeShellSnapshot;

pub(super) const PAGES: usize = 3;
const LAKE_REPORT: usize = 1;
type Program = [&'static str; PAGES];

#[derive(Clone, Copy)]
pub(super) struct Station {
    pub(super) name: &'static str,
    pub(super) frequency: &'static str,
    pub(super) music: &'static str,
    pub(super) fallback_music: &'static str,
    program: fn(&Report<'_>) -> Program,
}

pub(super) const STATIONS: [Station; 5] = [
    Station {
        name: "RIVER WIRE",
        frequency: "88.1",
        music: "MUSIC_MN_RIVER_LIGHTS",
        fallback_music: "MUSIC_POKEMON_TALK",
        program: river_wire,
    },
    Station {
        name: "LAKE REPORT",
        frequency: "92.7",
        music: "MUSIC_MN_FOLLOWING_WAKES",
        fallback_music: "MUSIC_SURF",
        program: lake_report,
    },
    Station {
        name: "GYM DESK",
        frequency: "96.3",
        music: "MUSIC_MN_WARM_UP",
        fallback_music: "MUSIC_POKEMON_MARCH",
        program: gym_desk,
    },
    Station {
        name: "GLACIER FM",
        frequency: "101.5",
        music: "MUSIC_MN_GREEN_LINE",
        fallback_music: "MUSIC_GAME_CORNER",
        program: glacier,
    },
    Station {
        name: "LANTERN HOUR",
        frequency: "106.9",
        music: "MUSIC_MN_ARTIST_POINT",
        fallback_music: "MUSIC_POKEMON_LULLABY",
        program: |r| RIDDLES[usize::from(r.weekday) % RIDDLES.len()],
    },
];

struct Report<'a> {
    events: &'a BTreeSet<String>,
    badges: &'a [bool; 8],
    time: TimeOfDay,
    weekday: u8,
    echoes: bool,
    gyms: bool,
}

pub(super) fn bulletin(
    snapshot: &RuntimeShellSnapshot,
    station: usize,
    page: usize,
) -> Cow<'static, str> {
    let station = station % STATIONS.len();
    let page = page % PAGES;
    if station == LAKE_REPORT
        && page == 0
        && let Some(text) = sightings::report(snapshot)
    {
        return Cow::Owned(text);
    }
    let progress = &snapshot.progression;
    let edition = |tag| snapshot.boot.modpack_id.split('+').any(|part| part == tag);
    let report = Report {
        events: &progress.active_event_flags,
        badges: &progress.badges.johto,
        time: progress.time.time_of_day,
        weekday: progress.time.day_of_week,
        echoes: edition("northstar-echoes-v1"),
        gyms: edition("northstar-gyms-v1"),
    };
    Cow::Borrowed((STATIONS[station].program)(&report)[page])
}

// Public news follows milestones. The private version of the roll call must
// never appear on the air, even once the player has won the League.
fn river_wire(r: &Report<'_>) -> Program {
    let has = |flag: &str| r.events.contains(flag);
    let lead = if has("EVENT_MN_LEAGUE_CHAMPION") {
        "ELY HAS A NEW CHAMPION! WINONA, THAT'S YOUR KID. TURN THE RADIO UP!"
    } else if has("EVENT_MN_SURVEY_RESTORED") {
        "WORD FROM THE INTAKE. EVERYONE MADE IT OUT. YES, THAT INCLUDES THE KID."
    } else if has("EVENT_MN_LIGHTHOUSE_SIGNAL") {
        "THE HARBOR HAS A SIGNAL. IVY NEEDS HELP AT THE BOUNDARY WATERS. TAKE 11, THEN 12."
    } else if has("EVENT_MN_DRILL_STOPPED") {
        "THE IRON RANGE DRILL HAS GONE QUIET. WE CAN HEAR THE DRIP IN THE SHAFT AGAIN."
    } else if has("EVENT_MN_BRAINERD_REPORT") {
        "BRAINERD'S READING IS IN. UP AT ITASCA, THE NEXT GAUGE IS ON THE FOOTBRIDGE."
    } else if has("EVENT_MN_ICE_CAPTIVE_RESCUED") {
        "ELLIS IS OUT! TO THE CREW AT DISPATCH, WE'RE PLAYING YOUR REQUEST TWICE."
    } else if has("EVENT_MN_DELIVERED_ROCHESTER_PARCEL") {
        "THE ORIGINALS REACHED IVY IN ROCHESTER. TO OUR RUNNER FROM WINONA, THANK YOU."
    } else if has("EVENT_MN_R01_PARCEL_RECEIVED") {
        "A NOTE FOR THE RUNNER ON ROUTE 1. IVY IS WAITING AT THE ROCHESTER CLINIC."
    } else {
        "WINONA CALLING. TAMARACK IS DOWN BY THE RIVER AT THE FIELD STATION."
    };
    let voices = if has("EVENT_MN_TAPE_AIRED") {
        "NUMBER TWELVE, TWO VOICES. AFTER THE BROADCAST, IVER GOT HIS OWN PAY ENVELOPE."
    } else if has("EVENT_MN_FAIR_ENCORE") {
        "THE FIDDLER HAS A REQUEST FOR THE GRANDSTAND CROWD. TWO HEEL TAPS. ON THREE!"
    } else if r.echoes {
        "LOST YOUR WAY? OPEN JOURNAL FROM START. FIELD NOTES KEEP YOUR LATEST LEAD."
    } else {
        "THE TWIN CITIES SHARE A ROAD. ROUTE 4 RUNS BETWEEN MINNEAPOLIS AND ST. PAUL."
    };
    let signoff = match r.time {
        TimeOfDay::Morning => {
            "MORNING CREW HERE. IF YOU LEFT A MITTEN ON THE TRAIN, WE'VE GOT THE LEFT ONE."
        }
        TimeOfDay::Day => {
            "LUNCH REQUEST FROM WINONA. PLAY SOMETHING LONG ENOUGH TO FINISH THE DISHES."
        }
        TimeOfDay::Night => {
            "TO THE LAST LIGHT IN THE WINDOW ACROSS THE RIVER, WE'RE STILL HERE TOO."
        }
    };
    [lead, voices, signoff]
}

fn lake_report(r: &Report<'_>) -> Program {
    let casting = if !r.echoes {
        "FROM THE BANK, FACE THE WATER. PICK A ROD FROM KEY ITEMS AND CAST."
    } else if r.badges[1] {
        "BETWEEN THE RIVER VALLEY BRIDGES ON ROUTE 3, A FISHER HAS A GOOD ROD."
    } else {
        "ASK THE FISHER ON ROUTE 1 FOR AN OLD ROD. FACE WATER AND USE IT FROM KEY ITEMS."
    };
    let watch = match r.time {
        TimeOfDay::Morning => {
            "MORNING WATCH ENDS AT 10. TRY THE SAME PATCH OF GRASS AGAIN IN DAYLIGHT."
        }
        TimeOfDay::Day => {
            "NIGHT WATCH STARTS AT 6 PM. MARK A GRASS PATCH AND COME BACK TO COMPARE."
        }
        TimeOfDay::Night => {
            "FIRST LIGHT AT 4 AM. THE MORNING CREW TAKES OVER WHILE THE DOCKS ARE QUIET."
        }
    };
    [
        "WALK THE SAME GRASS AGAIN AFTER DARK. THE NIGHT SHIFT HAS ITS OWN TRACKS.",
        casting,
        watch,
    ]
}

// In badge order, matching planning/minnesota/GYMS.md.
const COURTS: [Program; 8] = [
    [
        "ROCHESTER. VAREL RUNS A NORMAL TEAM. GET IVY HER ENVELOPE BEFORE THE MATCH.",
        "BEAT TAVEL AND TAKE THE WEST STAIRS. ON THE EAST SIDE ELVIK WANTS A MATCH.",
        "VAREL CAN LAND QUICK ATTACK BEFORE YOU MOVE. WATCH YOUR HP IN A CLOSE FINISH.",
    ],
    [
        "MANKATO. TORVEN'S GROUND TEAM CAN THROW OFF YOUR AIM WITH MUD-SLAP.",
        "BEAT CALDREN AND CLIMB WEST. DROP INTO THE QUARRY TO REACH JOREL.",
        "DID YOUR OPPONENT DIG? SWITCH TO A FLYING TYPE BEFORE IT COMES BACK UP.",
    ],
    [
        "MINNEAPOLIS. AVRIN'S ELECTRIC TEAM CAN PARALYZE YOU. PACK A CURE.",
        "WEST FEEDER FIRST. CROSS TO JOSSA, THEN TURN ON THE EAST ONE. LEAVE BOTH ON.",
        "LIGHT SCREEN UP? USE A PHYSICAL MOVE TO GET AROUND IT.",
    ],
    [
        "ST. PAUL. BRANNIC'S STEEL TEAM CAN TURN A DEFENSE CURL INTO A BIG ROLLOUT.",
        "LEFT LIFT TO BELVA, RIGHT TO ORVEN. ONE WIN OPENS THE MIDDLE HALL.",
        "ROLLOUT GETS STRONGER WITH EACH HIT. TRY A PARTNER THAT RESISTS ROCK MOVES.",
    ],
    [
        "ST. CLOUD. SAVEN SPECIALIZES IN FLYING TYPES. SWIFT CAN HIT A SLIPPERY TARGET.",
        "BEAT WYREL. RIDE EAST LOW AND WEST HIGH, OR BEAT HALLEN TO OPEN THE CATWALK.",
        "ROCK TYPES CAN TAKE A FLYING ATTACK. WATCH OUT FOR STEEL WING.",
    ],
    [
        "BRAINERD. SIVREN'S WATER TEAM LOVES RAIN. IT MAKES WATER ATTACKS STRONGER.",
        "WIN ON EITHER BANK TO LIGHT A BUOY. WADE NORTH TO THE SANDBAR. NO CANOE NEEDED.",
        "LIGHT BOTH BUOYS BEFORE YOU BEAT SIVREN. THE GUIDE CAN THEN HEAL YOUR TEAM.",
    ],
    [
        "BEMIDJI. ORLIS TRAINS GRASS TYPES. THE ENTRANCE GUIDE CAN HELP YOU GET CUT.",
        "CUT BOTH HEDGES AND BEAT BOTH KEEPERS. BRINDEL OPENS A SHORTCUT IF YOU WIN.",
        "SUN LETS SOLARBEAM FIRE IN ONE TURN. BRING YOUR OWN FIRE MOVE TO USE THE HEAT.",
    ],
    [
        "DULUTH. NOREK'S ICE TEAM CAN CUT YOUR SPEED WITH ICY WIND. MIND THE NEXT HIT.",
        "BEAT LIVRA ON THE WEST ICE. LOOK FOR ROUGH ICE ON THE EAST RUN TO TORDEL.",
        "FROM TORDEL, TOUCH THE EAST WALL. SLIDE SOUTH TO ROUGH ICE, THEN WEST AND NORTH.",
    ],
];

fn gym_desk(r: &Report<'_>) -> Program {
    if r.gyms
        && let Some(next) = r.badges.iter().position(|won| !won)
    {
        return COURTS[next];
    }
    let lead = if r.gyms && r.events.contains("EVENT_MN_LEAGUE_CHAMPION") {
        "CHAMPION REMATCHES ARE OPEN! ALL EIGHT LEADERS HAVE FIVE PARTNERS EACH."
    } else if r.badges.iter().all(|won| *won) {
        "ALL EIGHT BADGES! BEFORE YOUR NEXT CHALLENGE CHECK YOUR TEAM'S HP AND PP."
    } else {
        "A TIP FROM THE BENCH. CHECK MOVE TYPES AND PP BEFORE CHALLENGING A LEADER."
    };
    [
        lead,
        "A FASTER OPPONENT CAN STILL LOSE THE FIRST MOVE. TRY QUICK ATTACK.",
        "IF THE OTHER SIDE USES LIGHT SCREEN, TRY A PHYSICAL ATTACK.",
    ]
}

fn glacier(r: &Report<'_>) -> Program {
    if !r.echoes {
        return [
            "THIS IS GLACIER FM. A SONG FOR THE LONG WALK FROM WINONA TO ROCHESTER.",
            "ROUTE 2 CARRIES ON FROM ROCHESTER TO MANKATO ACROSS THE PRAIRIE.",
            "HEADING FOR THE CITIES? ROUTE 3 LINKS MANKATO AND MINNEAPOLIS.",
        ];
    }
    let has = |flag: &str| r.events.contains(flag);
    let service = if has("EVENT_MN_COURIER_DEFEATED") {
        "GLACIER LINE IS RUNNING. FREE FARES TO STATIONS YOU'VE VISITED. STEP INSIDE EACH HALL."
    } else {
        "TRAINS ON HOLD. SERVICE STARTS AFTER THE COURIER MATCH AT ST. PAUL UNION DEPOT."
    };
    let post = if has("EVENT_MN_LAST_POST_DELIVERED") {
        "A LETTER FOR OUR LISTENERS. MA GOT ALL FIVE CARDS. THANK YOU FOR THE MILES. ELSIE."
    } else if !has("EVENT_MN_LAST_POST_WINONA") {
        "ELSIE STILL NEEDS WINONA. READ THE REGISTER NEXT TO THE RED BOX FOR A CLUE."
    } else if !has("EVENT_MN_LAST_POST_ST_PAUL") {
        "LOOK FOR THE RED BOX IN ST. PAUL UNION DEPOT. ANY ORDER COUNTS."
    } else if !has("EVENT_MN_LAST_POST_ST_CLOUD") {
        "THERE'S A STAMP WAITING IN ST. CLOUD. LOOK AROUND THE STATION HALL FOR A CLUE."
    } else if !has("EVENT_MN_LAST_POST_STAPLES") {
        "MAIL CALL AT STAPLES. LOOK FOR THE RED BOX IN THE STATION."
    } else if !has("EVENT_MN_LAST_POST_DETROIT_LAKES") {
        "DETROIT LAKES STILL OWES YOU A STAMP. TRY THE RED BOX IN THE STATION."
    } else {
        "FIVE STAMPS! FREE UP AN ITEM SLOT AND RETURN TO ANY RED BOX FOR MA'S REPLY."
    };
    let porter = if has("EVENT_MN_WINONA_DEPOT_DRY_KIT_GIVEN") {
        "THE WINONA PORTER KEEPS A BLANKET BY THE DOOR NOW. NEXT WET CARRIER GETS IT."
    } else {
        "ICE ON THE STEP AT WINONA. READ THE LOG, HEAR MASON OUT AND SPEAK TO THE PORTER."
    };
    [service, post, porter]
}

// One place riddle per weekday. The second page gives a clue and the third
// reveals the answer, so a listener can guess without racing a timer.
const RIDDLES: [Program; 7] = [
    [
        "I'M THE FIRST ROAD UNDER A NEW PAIR OF BOOTS. WHICH ROAD AM I?",
        "MY ENDS ARE WINONA AND ROCHESTER.",
        "ROUTE 1! SAVE SOME ROOM ON THOSE BOOTS FOR PRAIRIE MUD TOMORROW.",
    ],
    [
        "I'M TWO CITIES TIED TOGETHER WITH ONE SHORT ROAD. NAME THE ROAD.",
        "MINNEAPOLIS AT ONE END. ST. PAUL AT THE OTHER.",
        "ROUTE 4! ONE HAT BLEW OFF IN MINNEAPOLIS AND TURNED UP IN ST. PAUL.",
    ],
    [
        "I WEAR A NAME YOU MIGHT PICK UP WHILE WADING. WHICH LAKE AM I?",
        "TAKE ROUTE 7 FROM BRAINERD. ROUTE 8 CARRIES ON TO BEMIDJI.",
        "LEECH LAKE! CHECK YOUR SOCKS BEFORE YOU GO.",
    ],
    [
        "A GREAT RIVER LEAVES MY DOOR SMALL ENOUGH TO STEP ACROSS. NAME MY LAKE.",
        "FOLLOW ROUTE 14 FROM BEMIDJI TO THE HEADWATERS.",
        "LAKE ITASCA. THAT LITTLE STREAM BECOMES THE MISSISSIPPI.",
    ],
    [
        "PART OF MY NAME FLOATS OVER YOUR HEAD ON A RAINY DAY. WHICH TOWN AM I?",
        "I SIT BETWEEN ROUTES 5 AND 6.",
        "ST. CLOUD! IF YOU GUESSED FROM THE NAME, WE'LL STILL COUNT IT.",
    ],
    [
        "I'M A HARBOR WHERE THE ROAD TURNS UP THE NORTH SHORE. WHERE AM I?",
        "ROUTE 10 COMES IN FROM GRAND RAPIDS. ROUTE 11 LEAVES FOR GRAND MARAIS.",
        "DULUTH! GIVE THE NEXT BOAT A WAVE FROM THE HILL.",
    ],
    [
        "I HAVE THREE LETTERS AND A LONG LINE OF CHALLENGERS. WHICH TOWN AM I?",
        "I'M AT THE END OF ROUTE 13 BEYOND THE BOUNDARY WATERS.",
        "ELY! THREE LITTLE LETTERS AND EIGHT BADGES TO SHOW AT THE DOOR.",
    ],
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bevy_shell::northstar_journal::glyph;
    use crate::bevy_shell::northstar_lcd::Screen;

    fn report(events: &BTreeSet<String>) -> Report<'_> {
        Report {
            events,
            badges: &[false; 8],
            time: TimeOfDay::Morning,
            weekday: 0,
            echoes: true,
            gyms: true,
        }
    }

    #[test]
    fn private_tape_stays_off_the_air() {
        let mut events = BTreeSet::from([
            "EVENT_MN_TAPE_DECIDED".to_owned(),
            "EVENT_MN_LEAGUE_CHAMPION".to_owned(),
        ]);
        let private = river_wire(&report(&events));
        assert!(private[0].contains("CHAMPION"));
        assert!(!private.join(" ").contains("IVER GOT"));
        events.insert("EVENT_MN_TAPE_AIRED".to_owned());
        assert!(river_wire(&report(&events))[1].contains("IVER GOT"));
    }

    #[test]
    fn rail_service_and_mail_progress_independently() {
        let mut events = BTreeSet::new();
        let start = glacier(&report(&events));
        assert!(start[0].contains("HOLD"));
        assert!(start[1].contains("WINONA"));
        events.insert("EVENT_MN_LAST_POST_WINONA".into());
        let stamped = glacier(&report(&events));
        assert_eq!(stamped[0], start[0]);
        assert!(stamped[1].contains("ST. PAUL"));
        events.insert("EVENT_MN_COURIER_DEFEATED".into());
        let open = glacier(&report(&events));
        assert!(open[0].contains("FREE FARES"));
        assert_eq!(open[1], stamped[1]);
    }

    fn check(program: Program) {
        for text in program {
            assert!(
                text.bytes().all(|b| b == b' ' || glyph(b) != [0; 7]),
                "{text}"
            );
            Screen::new(false)
                .prose(0, 4, text)
                .expect("radio text fits the LCD");
        }
    }

    #[test]
    fn broadcasts_fit_the_radio_window() {
        let mut events = BTreeSet::new();
        for station in STATIONS {
            assert!(station.name.len() <= 16);
            let mut legacy = report(&events);
            legacy.echoes = false;
            legacy.gyms = false;
            check((station.program)(&legacy));
        }
        for weekday in 0..7 {
            let r = Report {
                weekday,
                ..report(&events)
            };
            check((STATIONS[4].program)(&r));
        }
        let mut badges = [false; 8];
        for (index, program) in COURTS.iter().enumerate() {
            let r = Report {
                badges: &badges,
                ..report(&events)
            };
            assert_eq!(&gym_desk(&r), program);
            check(*program);
            badges[index] = true;
        }
        for time in [TimeOfDay::Morning, TimeOfDay::Day, TimeOfDay::Night] {
            let r = Report {
                time,
                ..report(&events)
            };
            check(lake_report(&r));
            check(river_wire(&r));
            check(lake_report(&Report {
                badges: &badges,
                ..r
            }));
        }
        check(glacier(&report(&events)));
        for event in [
            "R01_PARCEL_RECEIVED",
            "DELIVERED_ROCHESTER_PARCEL",
            "WINONA_DEPOT_DRY_KIT_GIVEN",
            "LAST_POST_WINONA",
            "FAIR_ENCORE",
            "ICE_CAPTIVE_RESCUED",
            "COURIER_DEFEATED",
            "LAST_POST_ST_PAUL",
            "LAST_POST_ST_CLOUD",
            "LAST_POST_STAPLES",
            "LAST_POST_DETROIT_LAKES",
            "LAST_POST_DELIVERED",
            "BRAINERD_REPORT",
            "DRILL_STOPPED",
            "LIGHTHOUSE_SIGNAL",
            "SURVEY_RESTORED",
            "TAPE_AIRED",
            "LEAGUE_CHAMPION",
        ] {
            events.insert(format!("EVENT_MN_{event}"));
            let r = Report {
                badges: &badges,
                ..report(&events)
            };
            check(river_wire(&r));
            check(glacier(&r));
            check(gym_desk(&r));
        }
    }
}
