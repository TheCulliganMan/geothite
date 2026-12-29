//! Local radio uses the current map, time and quest flags. Reading a bulletin
//! never advances the clock, consumes randomness or changes a quest.
#[path = "northstar_radio_sightings.rs"]
mod sightings;
pub(super) use sightings::local_road;

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use crystal_core::world::encounters::TimeOfDay;

use super::RuntimeShellSnapshot;

pub(super) const PAGES: usize = 3;
const LAKE_REPORT: usize = 1;
type Program = [&'static str; PAGES];

#[derive(serde::Deserialize)]
struct FieldRadio<'a> {
    #[serde(borrow)]
    headlines: Vec<(&'a str, &'a str)>,
    #[serde(borrow)]
    copy: BTreeMap<&'a str, &'a str>,
    #[serde(borrow)]
    courts: [[&'a str; PAGES]; 8],
    #[serde(borrow)]
    riddles: [[&'a str; PAGES]; 7],
}

static RADIO: LazyLock<FieldRadio<'static>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/field_radio.json")))
        .expect("built-in Northstar broadcasts")
});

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
        program: |r| RADIO.riddles[usize::from(r.weekday) % RADIO.riddles.len()],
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
        gyms: edition("northstar-halls-v1"),
    };
    Cow::Borrowed((STATIONS[station].program)(&report)[page])
}

// Public news follows milestones. The private version of the roll call must
// never appear on the air, even once the player has won the League.
fn river_wire(r: &Report<'_>) -> Program {
    let has = |flag: &str| r.events.contains(flag);
    let pages = &RADIO.copy;
    let lead = RADIO.headlines.iter()
        .find_map(|&(flag, line)| has(flag).then_some(line))
        .unwrap_or(pages["start"]);
    let voices = if has("EVENT_MN_TAPE_AIRED") {
        if has("EVENT_MN_ROLL_NAMES") {
            pages["tape_names"]
        } else if has("EVENT_MN_ROLL_DECIDED") {
            pages["tape_numbers"]
        } else {
            // Earlier saves can have a public recording without a roll-call choice.
            pages["tape"]
        }
    } else if has("EVENT_MN_FAIR_ENCORE") {
        pages["fair"]
    } else if r.echoes {
        pages["journal"]
    } else {
        pages["cities"]
    };
    let signoff = match r.time {
        TimeOfDay::Morning => pages["morning"],
        TimeOfDay::Day => pages["day"],
        TimeOfDay::Night => pages["night"],
    };
    [lead, voices, signoff]
}

fn lake_report(r: &Report<'_>) -> Program {
    let pages = &RADIO.copy;
    let casting = if !r.echoes {
        pages["cast"]
    } else if r.badges[1] {
        pages["good_rod"]
    } else {
        pages["old_rod"]
    };
    let watch = match r.time {
        TimeOfDay::Morning => pages["morning_watch"],
        TimeOfDay::Day => pages["day_watch"],
        TimeOfDay::Night => pages["night_watch"],
    };
    [pages["tracks"], casting, watch]
}

fn gym_desk(r: &Report<'_>) -> Program {
    if r.gyms
        && let Some(next) = r.badges.iter().position(|won| !won)
    {
        return RADIO.courts[next];
    }
    let pages = &RADIO.copy;
    let lead = if r.gyms && r.events.contains("EVENT_MN_LEAGUE_CHAMPION") {
        pages["rematches"]
    } else if r.badges.iter().all(|won| *won) {
        pages["league"]
    } else {
        pages["bench"]
    };
    [lead, pages["quick"], pages["screen"]]
}

fn glacier(r: &Report<'_>) -> Program {
    let pages = &RADIO.copy;
    if !r.echoes {
        return [pages["walk"], pages["prairie"], pages["road"]];
    }
    let has = |flag: &str| r.events.contains(flag);
    let post = if has("EVENT_MN_LAST_POST_DELIVERED") {
        pages["ma"]
    } else if !has("EVENT_MN_LAST_POST_WINONA") {
        pages["mail_winona"]
    } else if !has("EVENT_MN_LAST_POST_ST_PAUL") {
        pages["mail_capitol"]
    } else if !has("EVENT_MN_LAST_POST_ST_CLOUD") {
        pages["mail_cloud"]
    } else if !has("EVENT_MN_LAST_POST_STAPLES") {
        pages["mail_staples"]
    } else if !has("EVENT_MN_LAST_POST_DETROIT_LAKES") {
        pages["mail_detroit"]
    } else {
        pages["reply"]
    };
    let porter = if has("EVENT_MN_WINONA_DEPOT_DRY_KIT_GIVEN") {
        pages["blanket"]
    } else {
        pages["porter"]
    };
    [pages["rider"], post, porter]
}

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
            "EVENT_MN_SURVEY_RESTORED".to_owned(),
            "EVENT_MN_LEAGUE_CHAMPION".to_owned(),
        ]);
        let private = river_wire(&report(&events));
        assert!(private[0].contains("CHAMPION"));
        let broadcast = private.join(" ");
        for detail in ["TAPE", "CREAK", "TWELVE", "WHISTLE"] {
            assert!(!broadcast.contains(detail), "{broadcast}");
        }
        events.insert("EVENT_MN_TAPE_AIRED".to_owned());
        assert!(river_wire(&report(&events))[1].contains("A CHAIR CREAKS"));
        events.insert("EVENT_MN_ROLL_DECIDED".to_owned());
        let numbered = river_wire(&report(&events))[1];
        assert!(numbered.contains("TWELVE A") && numbered.contains("TWELVE B"));
        assert!(!numbered.contains("REED") && !numbered.contains("IVER"));
        events.insert("EVENT_MN_ROLL_NAMES".to_owned());
        let named = river_wire(&report(&events))[1];
        assert!(named.contains("REED") && named.contains("IVER"));
        events.remove("EVENT_MN_TAPE_AIRED");
        let private = river_wire(&report(&events))[1];
        assert!(!private.contains("REED") && !private.contains("IVER"));
    }

    #[test]
    fn the_field_test_is_public_but_the_runner_and_the_chart_are_private() {
        let mut events = BTreeSet::from(["EVENT_MN_R01_PARCEL_RECEIVED".to_owned()]);
        let desk = gym_desk(&report(&events)).join(" ");
        assert!(desk.contains("FIELD TEST STARTS ON ROUTE 1"));
        for detail in ["JOSIE", "IVY", "CHART"] {
            assert!(!desk.contains(detail), "{desk}");
        }
        let news = river_wire(&report(&events));
        assert!(news[0].contains("WINONA FIELD STATION"));
        events.insert("EVENT_MN_DELIVERED_ROCHESTER_PARCEL".to_owned());
        let warning = river_wire(&report(&events));
        assert!(warning[0].contains("CHECK FOR NESTS"));
        for item in [news[0], warning[0]] {
            for detail in ["RUNNER", "ORIGINALS", "CHART"] {
                assert!(!item.contains(detail), "{item}");
            }
        }
    }

    #[test]
    fn rail_service_and_mail_progress_independently() {
        let mut events = BTreeSet::new();
        let start = glacier(&report(&events));
        assert!(start[0].contains("WINONA FROM ST. PAUL"));
        assert!(start[1].contains("WINONA"));
        events.insert("EVENT_MN_LAST_POST_WINONA".into());
        let stamped = glacier(&report(&events));
        assert_eq!(stamped[0], start[0]);
        assert!(stamped[1].contains("ST. PAUL"));
        events.insert("EVENT_MN_COURIER_DEFEATED".into());
        let open = glacier(&report(&events));
        assert_eq!(open[0], start[0]);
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
        for &(_, line) in &RADIO.headlines {
            check([line; PAGES]);
        }
        for &line in RADIO.copy.values() {
            check([line; PAGES]);
        }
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
        for (index, program) in RADIO.courts.iter().enumerate() {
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
