//! Echoes field journal. Every page is derived from the current checkpoint.
//! The side trip bookmark belongs to the current session, outside the save.

#[path = "northstar_journal_art.rs"]
mod art;
#[path = "northstar_journal_current.rs"]
mod current;
#[path = "northstar_journal_friend.rs"]
mod friend;
#[path = "northstar_journal_guidance.rs"]
mod guidance;
#[path = "northstar_journal_legends.rs"]
mod legends;
#[path = "northstar_journal_local.rs"]
mod local;
#[path = "northstar_journal_trails.rs"]
mod trails;
#[path = "northstar_journal_waters.rs"]
mod waters;
pub(super) use art::{glyph, panorama};

use std::collections::BTreeSet;

use crystal_assets::northstar_friend::BEACON;

use super::{RuntimeShellSnapshot, afterglow};
use Landscape::{Bluffs, City, Farm, Harbor, Mine, Pines, Rail, Stars};
use guidance::Destination;
use guidance::Destination::{Road, Town};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Section {
    Waters(usize),
    Passport,
    Midway(afterglow::Game),
    Trail,
    Trails(usize),
    Hint(usize),
    Evidence(usize),
    Photos(usize),
    Gyms,
    Mail,
    Detours(usize),
    TripIndex { cursor: usize, origin: usize },
}

const TRIPS_PER_PAGE: usize = 4;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Landscape {
    Lakes { player: Option<[u8; 2]> },
    Midway { encore: bool },
    Bluffs,
    Farm,
    City,
    Pines,
    Mine,
    Harbor,
    Stars,
    Rail,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Entry {
    section: Section,
    view: Landscape,
    heading: String,
    body: [String; 4],
    marks: Vec<bool>,
    circuit: Option<[GymRecord; 8]>,
    trip: Option<TripPosition>,
    position: Option<PagePosition>,
    destination: Option<Destination>,
    hint: Option<usize>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct PagePosition {
    number: usize,
    total: usize,
    next: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct TripPosition {
    number: usize,
    total: usize,
    done: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct GymRecord {
    trainers: Vec<bool>,
    rematch: bool,
}

impl Entry {
    fn page_label(&self) -> String {
        self.position.map_or_else(
            || "PAGE".to_string(),
            |page| format!("{}/{}", page.number, page.total),
        )
    }

    fn photo_status(&self, index: usize) -> String {
        let total = self.marks.len();
        if index == 0 {
            let ready = self.marks.iter().filter(|&&ready| ready).count();
            format!("{ready}/{total} READY")
        } else {
            format!("PRINT {index}/{total}")
        }
    }

    /// A compact reminder for the clock, without journal navigation or stamp rows.
    pub(super) fn reminder(&self) -> (&str, [&str; 4]) {
        let mut lines = self.body.each_ref().map(String::as_str);
        if self.hint == Some(0) {
            lines[3] = "JOURNAL FOR CLUES.";
        }
        (&self.heading, lines)
    }

    /// Returns each stop and its stamp state for a fair passport.
    pub(super) fn passport_stops(&self) -> impl Iterator<Item = (&'static str, bool)> {
        FAIR_STOPS
            .iter()
            .zip(&self.marks)
            .map(|(&(stop, _), &stamped)| (stop, stamped))
    }

    pub(super) fn lines(&self) -> Vec<String> {
        if let Section::Midway(game) = self.section {
            return game.lines(&self.marks);
        }
        let mut lines = vec![self.section.title().to_owned(), self.heading.clone()];
        if let Section::TripIndex { cursor, .. } = self.section {
            let start = cursor / TRIPS_PER_PAGE * TRIPS_PER_PAGE;
            for (row, (title, &done)) in self.body.iter().zip(&self.marks).enumerate() {
                let index = start + row;
                let arrow = if index == cursor { ">" } else { " " };
                let status = if done { " DONE" } else { "" };
                lines.push(format!("{arrow}{:02} {title}{status}", index + 1));
            }
            lines.push("UP/DOWN MOVE  LEFT/RIGHT PAGE".into());
            lines.push("A OPEN AND REMEMBER  B BACK".into());
            return lines;
        }
        if let Section::Photos(index) = self.section {
            lines.push(format!("UP/DOWN PHOTOS  {}", self.photo_status(index)));
        }
        if let Section::Trails(index) = self.section {
            lines.push(format!("UP/DOWN LEAF {}/{}", index + 1, trails::PAGES));
            lines.push(trails::tally(&self.marks));
        }
        if matches!(self.section, Section::Waters(_)) {
            waters::append_camps(self, &mut lines);
        }
        if self.section == Section::Passport {
            for (stop, stamped) in self.passport_stops() {
                let state = if stamped { "STAMPED" } else { "NEEDED" };
                lines.push(format!("{stop} / {state}"));
            }
        }
        lines.extend(self.body.iter().filter(|line| !line.is_empty()).cloned());
        if let Some(circuit) = &self.circuit {
            for (i, record) in circuit.iter().enumerate() {
                let results: String = record
                    .trainers
                    .iter()
                    .map(|&win| if win { '+' } else { '-' })
                    .collect();
                let star = if record.rematch { " STAR" } else { "" };
                lines.push(format!("GYM {} TRAINERS {results}{star}", i + 1));
            }
        }
        if let Some(TripPosition {
            number,
            total,
            done,
        }) = self.trip
        {
            lines.push(format!(
                "UP/DOWN {number}/{total}{}",
                if done { " DONE" } else { "" }
            ));
        }
        if self.destination.is_some() {
            lines.push("SELECT MAP".into());
        }
        if let Some(level) = self.hint {
            lines.push(format!("UP/DOWN HINT {level}/2"));
        }
        if let Section::Evidence(index) = self.section {
            lines.push(format!("UP/DOWN CLUE {}/6", index + 1));
        }
        let position = self.page_label();
        lines.push(if matches!(self.section, Section::Detours(_)) {
            format!("LEFT/RIGHT {position}  A INDEX  B BACK")
        } else if self.section == Section::Passport && self.marks.len() > FAIR_STOPS.len() {
            format!("UP MAP  DOWN GAMES  LEFT/RIGHT {position}  B BACK")
        } else if self.section == Section::Passport {
            format!("LEFT/RIGHT {position}  A NEXT B BACK")
        } else if let Some(next) = self.next_label() {
            format!("LEFT/RIGHT {position}  NEXT {next}  B BACK")
        } else {
            format!("LEFT/RIGHT {position}  B BACK")
        });
        lines
    }

    // The other sections use the right side of the header for local controls.
    fn next_label(&self) -> Option<&'static str> {
        match self.section {
            Section::Trail | Section::Gyms | Section::Mail => Some(self.position?.next),
            _ => None,
        }
    }

    pub(super) fn has_hint(&self) -> bool {
        self.hint.is_some()
    }

    pub(super) fn map_cursor(
        &self,
        stops: &[super::minnesota_atlas_routes::Stop],
    ) -> Option<usize> {
        self.destination?.cursor(stops)
    }

    pub(super) fn render(&self) -> Vec<u8> {
        art::render(self)
    }
}

pub(super) fn has_grandstand(modpack: &str) -> bool {
    modpack
        .split('+')
        .any(|part| part == "northstar-grandstand-v1")
        || current::beacon_midway_or_later(modpack)
}

impl Section {
    pub(super) fn first(modpack: &str, map: &str) -> Self {
        if waters::local(modpack, map) {
            return Self::Waters(0);
        }
        if matches!(
            map,
            "MnStateFairgrounds" | "MnFairGrandstand" | "MnFairBarn" | "MnFairDairy"
        ) && has_grandstand(modpack)
        {
            Self::Passport
        } else {
            Self::Trail
        }
    }

    pub(super) fn next(self, first: Self, modpack: &str) -> Self {
        match self {
            Self::Passport | Self::Waters(_) => Self::Trail,
            Self::Midway(_) => Self::Passport,
            Self::Trail | Self::Hint(_) if trails::enabled(modpack) => Self::Trails(0),
            Self::Trail | Self::Hint(_) | Self::Trails(_) if friend::enabled(modpack) => {
                Self::Photos(0)
            }
            Self::Trail | Self::Hint(_) | Self::Trails(_) | Self::Photos(_) => Self::Gyms,
            Self::Gyms => Self::Mail,
            Self::Mail if guidance::enabled(modpack) => Self::Evidence(0),
            Self::Mail | Self::Evidence(_) => Self::Detours(0),
            Self::Detours(_) => first,
            Self::TripIndex { .. } => self.index_page(1, modpack),
        }
    }

    fn index_page(self, delta: isize, modpack: &str) -> Self {
        let Self::TripIndex { cursor, origin } = self else {
            return self;
        };
        let total = current::trip_count(modpack);
        let pages = total.div_ceil(TRIPS_PER_PAGE);
        let page = ((cursor / TRIPS_PER_PAGE) as isize + delta).rem_euclid(pages as isize);
        let index = page as usize * TRIPS_PER_PAGE + cursor % TRIPS_PER_PAGE;
        Self::TripIndex {
            cursor: index.min(total - 1),
            origin,
        }
    }

    pub(super) fn browse(self, delta: isize, modpack: &str) -> Option<Self> {
        let wrap = |offset: usize, count: usize| {
            (offset as isize + delta).rem_euclid(count as isize) as usize
        };
        match self {
            Self::Evidence(index) => Some(Self::Evidence(wrap(index, guidance::CLUES.len()))),
            Self::Photos(index) => Some(Self::Photos(wrap(index, 7))),
            Self::Trails(index) => Some(Self::Trails(wrap(index, trails::PAGES))),
            Self::Detours(offset) => {
                Some(Self::Detours(wrap(offset, current::trip_count(modpack))))
            }
            Self::TripIndex { cursor, origin } => Some(Self::TripIndex {
                cursor: wrap(cursor, current::trip_count(modpack)),
                origin,
            }),
            Self::Waters(index) => Some(Self::Waters(wrap(
                index,
                1 + crystal_assets::boundary_calls::CAMPS.len(),
            ))),
            _ => None,
        }
    }

    pub(super) fn previous(self, first: Self, modpack: &str) -> Self {
        match self {
            Self::Passport | Self::Waters(_) => Self::Detours(0),
            Self::Midway(_) => Self::Passport,
            Self::Trail | Self::Hint(_) if matches!(first, Self::Passport | Self::Waters(_)) => {
                first
            }
            Self::Trail | Self::Hint(_) => Self::Detours(0),
            Self::Gyms if friend::enabled(modpack) => Self::Photos(0),
            Self::Gyms | Self::Photos(_) if trails::enabled(modpack) => Self::Trails(0),
            Self::Gyms | Self::Photos(_) | Self::Trails(_) => Self::Trail,
            Self::Mail => Self::Gyms,
            Self::Detours(_) if guidance::enabled(modpack) => Self::Evidence(0),
            Self::Detours(_) | Self::Evidence(_) => Self::Mail,
            Self::TripIndex { .. } => self.index_page(-1, modpack),
        }
    }

    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Passport => "FAIR PASSPORT",
            Self::Waters(_) => "BOUNDARY WATERS",
            Self::Midway(_) => "MIDWAY GAMES",
            Self::Trail | Self::Hint(_) => "FIELD NOTES",
            Self::Trails(_) => "TRAILS",
            Self::Evidence(_) => "ICE EVIDENCE",
            Self::Photos(_) => "JOSIE",
            Self::Gyms => "GYM CIRCUIT",
            Self::Mail => "LAST POST",
            Self::Detours(_) => "SIDE TRIPS",
            Self::TripIndex { .. } => "TRIP INDEX",
        }
    }

    // Count the same pages that Left/Right visit. Prints, camps and individual
    // side trips are selections inside a page.
    fn page_position(self, snapshot: &RuntimeShellSnapshot) -> Option<PagePosition> {
        if matches!(self, Self::Hint(_)) {
            return Self::Trail.page_position(snapshot);
        }
        let modpack = &snapshot.boot.modpack_id;
        let first = Self::first(modpack, &snapshot.overworld.map_name);
        let mut page = first;
        let mut number = None;
        let mut count = 0;
        loop {
            count += 1;
            if std::mem::discriminant(&page) == std::mem::discriminant(&self) {
                number = Some(count);
            }
            page = page.next(first, modpack);
            if page == first {
                return Some(PagePosition {
                    number: number?,
                    total: count,
                    next: self.next(first, modpack).title(),
                });
            }
        }
    }

    pub(super) fn entry(self, snapshot: &RuntimeShellSnapshot) -> Entry {
        let flags = &snapshot.progression.active_event_flags;
        let badges = &snapshot.progression.badges.johto;
        let mut page = match self {
            Self::Passport => {
                let mut page = passport(flags);
                if afterglow::enabled(&snapshot.boot.modpack_id) {
                    page.marks.extend(afterglow::marks(flags));
                    if snapshot
                        .boot
                        .modpack_id
                        .split('+')
                        .any(|part| part == "northstar-mille-lacs-basin-v1")
                        && flags.contains("EVENT_MN_FAIR_PRIZE_CLAIMED")
                    {
                        page.body[0] = if flags.contains("EVENT_MN_FAIR_BLUE_RIBBON") {
                            "BLUE RIBBON WON!"
                        } else if flags.contains("EVENT_MN_FAIR_CROP_ART") {
                            "BLUE RIBBON: SEE CLERK"
                        } else {
                            "CROP ART NEXT / NORTH"
                        }
                        .to_owned();
                    }
                }
                page
            }
            Self::Midway(_) => {
                let mut page = passport(flags);
                page.section = self;
                page.marks = afterglow::marks(flags);
                page
            }
            Self::Evidence(index) => guidance::evidence(flags, index),
            Self::Trail | Self::Hint(_) => local::entry(snapshot)
                .unwrap_or_else(|| field_notes(flags, badges, &snapshot.boot.modpack_id)),
            Self::Photos(index) => friend::page(flags, index, &snapshot.boot.modpack_id),
            Self::Trails(index) => trails::page(flags, index),
            Self::Waters(index) => waters::entry(snapshot, index),
            Self::Gyms => gym_circuit(flags, badges, &snapshot.boot.modpack_id),
            Self::Mail => mail(flags),
            Self::Detours(offset) => detours(flags, badges, offset, &snapshot.boot.modpack_id),
            Self::TripIndex { cursor, origin } => {
                trip_index(flags, cursor, origin, &snapshot.boot.modpack_id)
            }
        };
        if let Some(levels) = snapshot.opening_levels {
            if matches!(self, Self::Trail | Self::Photos(0))
                && page.destination == Some(Road(1))
                && flags.contains("EVENT_MN_STARTER_RECEIVED")
                && friend::ready_for_bluff(flags)
                && (self == Self::Photos(0)
                    || (friend::field_test_due(flags, badges, &snapshot.boot.modpack_id)
                        && flags.contains("EVENT_MN_DELIVERED_ROCHESTER_PARCEL")))
            {
                page.body[2] = format!("BEAT JOSIE'S TEAM. LV {}", levels.josie);
            }
            if self == Self::Gyms
                && let Some(leader) = levels.leader
            {
                page.body[0].push_str(&format!(" LV.{leader}"));
            }
        }
        if matches!(self, Self::Trail | Self::Hint(_)) {
            guidance::hints(&mut page, flags, self);
        }
        if !snapshot
            .progression
            .active_engine_flags
            .contains("ENGINE_MAP_CARD")
        {
            page.destination = None;
        }
        page.position = self.page_position(snapshot);
        page
    }
}

pub(super) fn at_fair_gate(snapshot: &RuntimeShellSnapshot) -> bool {
    snapshot.overworld.map_name == "MnStateFairgrounds"
        && Section::first(&snapshot.boot.modpack_id, &snapshot.overworld.map_name)
            == Section::Passport
}

// Directions refer to quadrants of the grounds, including when read indoors.
const FAIR_STOPS: [(&str, &str); 3] = [
    ("BARN SW", "EVENT_MN_FAIR_BARN_STAMP"),
    ("DAIRY SE", "EVENT_MN_FAIR_DAIRY_STAMP"),
    ("QUIZ NW", "EVENT_MN_FAIR_MIDWAY_STAMP"),
];

fn passport(flags: &BTreeSet<String>) -> Entry {
    let marks: Vec<_> = FAIR_STOPS
        .iter()
        .map(|(_, flag)| flags.contains(*flag))
        .collect();
    let count = marks.iter().filter(|&&done| done).count();
    let prize = if flags.contains("EVENT_MN_FAIR_PRIZE_CLAIMED") {
        "POSTCARD AND CANDY WON!"
    } else if count == FAIR_STOPS.len() {
        "CLAIM AT SW PRIZE DESK!"
    } else {
        "3 STAMPS / SW PRIZE DESK"
    };
    let encore = flags.contains("EVENT_MN_FAIR_ENCORE");
    let show = match (
        encore,
        flags.contains("EVENT_MN_FAIR_FIDDLE"),
        flags.contains("EVENT_MN_FAIR_CHORUS"),
    ) {
        (true, _, _) => ["THE LAST NOTE / ENCORE!", "ASK THE HOST TO REPLAY."],
        (_, true, true) => ["BOTH READY! ASK THE HOST", "TO START THE LAST NOTE."],
        (_, true, false) => ["FIDDLE READY. FIND THE", "CHOIR ON THE RIGHT."],
        (_, false, true) => ["CHOIR READY. FIND THE", "FIDDLER ON THE LEFT."],
        (_, false, false) => ["MEET BOTH PERFORMERS.", "FIDDLE LEFT, CHOIR RIGHT."],
    };
    Entry {
        section: Section::Passport,
        view: Landscape::Midway { encore },
        heading: format!("STAMPS {count}/3"),
        body: [prize, "GRANDSTAND / NORTHWEST", show[0], show[1]].map(str::to_owned),
        marks,
        circuit: None,
        trip: None,
        position: None,
        destination: None,
        hint: None,
    }
}

fn note_at(destination: Destination, view: Landscape, heading: &str, lines: [&str; 4]) -> Entry {
    let mut entry = note(view, heading, lines);
    entry.destination = Some(destination);
    entry
}

fn note(view: Landscape, heading: &str, lines: [&str; 4]) -> Entry {
    Entry {
        section: Section::Trail,
        view,
        heading: heading.to_owned(),
        body: lines.map(str::to_owned),
        marks: vec![],
        circuit: None,
        trip: None,
        position: None,
        destination: None,
        hint: None,
    }
}

// Josie already has a separate page. Keep the reason for carrying the chart
// on the first page until Ivy actually receives it, even after a field win.
fn field_notes(flags: &BTreeSet<String>, badges: &[bool; 8], pack: &str) -> Entry {
    if current::enabled(pack) {
        return current::lead(flags, badges, pack);
    }
    if flags.contains("EVENT_MN_DELIVERED_ROCHESTER_PARCEL")
        && friend::field_test_due(flags, badges, pack)
    {
        return friend::assignment(flags);
    }
    trail(
        flags,
        badges,
        pack.split('+').any(|part| part == "northstar-voices-v1"),
    )
}

// Read back from the furthest actual evidence. A public-road visit is never
// treated as proof that the player spoke to someone, or finished a Gym.
fn trail(flags: &BTreeSet<String>, badges: &[bool; 8], voices: bool) -> Entry {
    let has = |flag: &str| flags.contains(flag);
    if has("EVENT_MN_LEAGUE_RUN_ACTIVE") {
        return note_at(
            Town("ELY"),
            Stars,
            "ELY LEAGUE",
            [
                "THE RUN IS LIVE.",
                "CHECK YOUR PARTY AND PP",
                "BEFORE THE NEXT DOOR.",
                "A LOSS RESETS THIS RUN.",
            ],
        );
    }
    if has("EVENT_MN_LEAGUE_CHAMPION") {
        return if !has("EVENT_MN_WINONA_CHAMPION_SUPPER") {
            note_at(
                Town("WINONA"),
                Bluffs,
                "THE LONG WAY HOME",
                [
                    "GO HOME TO WINONA.",
                    "IN THE NORTHWEST HOUSE,",
                    "TALK TO MOM DOWNSTAIRS",
                    "FOR A CHAMPION'S SUPPER.",
                ],
            )
        } else if !has("EVENT_MN_REED_CHAMPION_DEFEATED") {
            note_at(
                Town("ST CLOUD"),
                Rail,
                "ONE MORE TICKET",
                [
                    "ENTER ST. CLOUD STATION.",
                    "REED: LOWER RIGHT CORNER.",
                    "OPTIONAL REMATCH. TALK,",
                    "SAY YES WHEN READY.",
                ],
            )
        } else {
            note_at(
                Town("ELY"),
                Stars,
                "CHAMPION",
                [
                    "THE GYMS ARE OPEN FOR",
                    "REMATCHES. VISIT ELY",
                    "TO SEE YOUR TEAM IN",
                    "THE HALL OF FAME.",
                ],
            )
        };
    }
    if has("EVENT_MN_SURVEY_RESTORED") {
        return if badges.iter().all(|&b| b) {
            note_at(
                Town("ELY"),
                Stars,
                "ROAD TO ELY",
                [
                    "FOLLOW ROUTE 13 TO ELY.",
                    "HEAL AND STOCK UP.",
                    "REGISTER IN THE LOBBY",
                    "FOR THE LEAGUE.",
                ],
            )
        } else {
            note(
                Stars,
                "A SEAT AT ELY",
                [
                    "THE WATER IS MOVING.",
                    "ELY STILL NEEDS ALL",
                    "EIGHT BADGES. TURN TO",
                    "THE GYM PAGE FOR HELP.",
                ],
            )
        };
    }
    if has("EVENT_MN_LIGHTHOUSE_SIGNAL") {
        return intake(flags);
    }
    if has("EVENT_MN_DEPOT_CLEARED") {
        return note_at(
            Town("DULUTH"),
            Harbor,
            "THE TWO TIMES",
            [
                "TAKE ROUTE 10 TO DULUTH.",
                "HARBOR WORKSHOP, SOUTH",
                "OF THE CLINIC. SHOW BOTH",
                "TIMES TO THE ENGINEER.",
            ],
        );
    }
    if has("EVENT_MN_MINE_INSTRUMENT_RECOVERED") {
        return note_at(
            Town("GRAND RAPIDS"),
            Mine,
            "A METER FOR TWO",
            [
                "ROUTE 9 E: GRAND RAPIDS.",
                "SURVEY DEPOT E OF CLINIC",
                "ENTER WITH FINN'S METER.",
                "OR ASK TECH IN MIDDLE.",
            ],
        );
    }
    if has("EVENT_MN_DEPOT_FOREMAN_DEFEATED") {
        return mine(flags);
    }
    if has("EVENT_MN_HEADWATERS_REPORT") {
        return if !badges[6] {
            note(
                Pines,
                "THE SIGNED REPORT",
                [
                    "THE FOREMAN ALSO NEEDS",
                    "THE PINE BADGE. OPEN",
                    "THE GYM PAGE TO FIND",
                    "YOUR NEXT LEADER.",
                ],
            )
        } else {
            note_at(
                Road(9),
                Mine,
                "IRON RANGE",
                [
                    "ROUTE 9 EAST OF BEMIDJI.",
                    "MINE PAST TIMBER CREEK.",
                    "PINE BADGE AND REPORT.",
                    "BATTLE FOREMAN INSIDE.",
                ],
            )
        };
    }
    if has("EVENT_MN_HEADWATERS_READING") {
        return note_at(
            Town("BEMIDJI"),
            Pines,
            "AN INDEPENDENT DATE",
            [
                "BACK VIA ROUTE 14, SHOW",
                "THE BEMIDJI OFFICER YOUR",
                "ITASCA MARKS TO CHECK",
                "LODE'S NUMBERS.",
            ],
        );
    }
    if has("EVENT_MN_BRAINERD_REPORT") {
        return note_at(
            Town("LAKE ITASCA"),
            Pines,
            "AT THE HEADWATERS",
            if voices {
                [
                    "GO WEST FROM BEMIDJI",
                    "TO LAKE ITASCA. ASK",
                    "EITHER PERSON THERE",
                    "FOR THE WATER READINGS.",
                ]
            } else {
                [
                    "VIA LEECH LAKE, FOLLOW",
                    "ROUTES 7 AND 8 TO BEMIDJI",
                    "THEN 14 TO ITASCA. READ",
                    "THE FOOTBRIDGE GAUGE.",
                ]
            },
        );
    }
    if has("EVENT_MN_REED_WORKER_RELEASED") || has("EVENT_MN_DEEP_BORE_MANIFEST_READ") {
        if !has("EVENT_MN_DEEP_BORE_MANIFEST_READ") && has("EVENT_MN_REED_STPAUL_DEFEATED") {
            return note_at(
                Town("ST PAUL"),
                City,
                "MINA'S DATE",
                [
                    "RETURN TO ST. PAUL.",
                    "MINA IS AT UNION DEPOT.",
                    "ASK AGAIN FOR THE DATE",
                    "ON HER RECORD.",
                ],
            );
        }
        if !has("EVENT_MN_REED_WORKER_RELEASED") && has("EVENT_MN_REED_STPAUL_DEFEATED") {
            return note_at(
                Town("ST CLOUD"),
                Rail,
                "THE TRANSFER",
                [
                    "BACK TO MINNEAPOLIS,",
                    "THEN ROUTE 5 TO ST.",
                    "CLOUD. LOOK FOR SERA",
                    "NEAR THE STATION.",
                ],
            );
        }
        return note_at(
            Town("BRAINERD"),
            Pines,
            "TWO REPORTS",
            [
                "ROUTE 6 TO BRAINERD.",
                "ASK THE RANGER AT THE",
                "FISHING PIER WHAT SHE",
                "SAW ON MINA'S DATE.",
            ],
        );
    }
    if has("EVENT_MN_COURIER_DEFEATED") {
        return note_at(
            Town("ST PAUL"),
            City,
            "UNION DEPOT",
            [
                "FIND MINA IN ST. PAUL.",
                "SETTLE THINGS WITH REED",
                "AND ACCEPT HER OFFER",
                "TO COPY THE DATE.",
            ],
        );
    }
    if has("EVENT_MN_DISPATCH_NOTE") {
        return note_at(
            Town("ST PAUL"),
            City,
            "THE RING STAMP",
            [
                "TAKE ROUTE 4 FROM",
                "MINNEAPOLIS TO ST. PAUL.",
                "SHOW YOUR SKETCH TO THE",
                "COURIER AT UNION DEPOT.",
            ],
        );
    }
    if has("EVENT_MN_REED_JOINED_ICE") || has("EVENT_MN_ICE_HOLDING_POWER_OFF") {
        return dispatch(flags);
    }
    first_steps(flags, badges)
}

fn first_steps(flags: &BTreeSet<String>, badges: &[bool; 8]) -> Entry {
    let has = |flag: &str| flags.contains(flag);
    if has("EVENT_MN_DELIVERED_ROCHESTER_PARCEL") {
        return if !badges[0] {
            note_at(
                Town("ROCHESTER"),
                Bluffs,
                "THE CARE BADGE",
                if has("EVENT_MN_ICE_CAPTIVE_RESCUED") {
                    [
                        "ELLIS IS SAFE AT HOME.",
                        "IVY HAS THE CHART.",
                        "BEAT VAREL AT ROCHESTER",
                        "GYM BEFORE HEADING WEST.",
                    ]
                } else {
                    [
                        "BOTH RIVERS FELL AT DAWN.",
                        "IVY LOST CONTACT WITH",
                        "ELLIS. TRY THE ROCHESTER",
                        "GYM BEFORE HEADING WEST.",
                    ]
                },
            )
        } else if !badges[1] {
            note_at(
                Town("MANKATO"),
                Bluffs,
                "ACROSS THE PRAIRIE",
                [
                    "TAKE ROUTE 2 TO MANKATO.",
                    "TORVEN RUNS THE GYM.",
                    "THE NOTEBOOK IS LEFT OF",
                    "THE GARDENER IN TOWN.",
                ],
            )
        } else {
            note_at(
                Town("MINNEAPOLIS"),
                City,
                "WHERE IS ELLIS?",
                [
                    "ELLIS WENT SILENT WHILE",
                    "CALLING THE LAKE TOWNS.",
                    "ROUTE 3 TO MINNEAPOLIS.",
                    "JO'S SOUTH OF DISPATCH.",
                ],
            )
        };
    }
    if has("EVENT_MN_R01_PARCEL_RECEIVED") {
        return note_at(
            Town("ROCHESTER"),
            Bluffs,
            "IVY'S ENVELOPE",
            [
                "ROUTE 1 WEST. GIVE IVY",
                "THE CHART AT ROCHESTER",
                "CLINIC. DID HER RIVER",
                "DROP AT DAWN TOO?",
            ],
        );
    }
    if has("EVENT_MN_STARTER_RECEIVED") {
        return note_at(
            Town("WINONA"),
            Bluffs,
            "THE RIVER CHART",
            [
                "SPEAK TO TAMARACK IN",
                "THE FIELD STATION FOR",
                "IVY'S ENVELOPE BEFORE",
                "LEAVING WINONA.",
            ],
        );
    }
    if has("EVENT_MN_HOME_INTRO") {
        return note_at(
            Town("WINONA"),
            Bluffs,
            "A FIELD PARTNER",
            [
                "WINONA FIELD STATION IS",
                "SOUTHEAST OF HOME.",
                "CHOOSE A PARTNER TO THE",
                "RIGHT OF TAMARACK.",
            ],
        );
    }
    note_at(
        Town("WINONA"),
        Bluffs,
        "FIRST MORNING",
        [
            "GO DOWNSTAIRS AND",
            "TALK TO MOM. TAMARACK",
            "IS WAITING AT WINONA'S",
            "FIELD STATION.",
        ],
    )
}

fn dispatch(flags: &BTreeSet<String>) -> Entry {
    let (heading, body) = if flags.contains("EVENT_MN_ICE_CAPTIVE_RESCUED") {
        (
            "A BROKEN RING",
            [
                "RETURN TO RAIL DISPATCH.",
                "READ ELLIS'S DESK LEFT",
                "OF THE ENTRANCE AISLE.",
                "COPY THE SPLIT O STAMP.",
            ],
        )
    } else if flags.contains("EVENT_MN_ICE_HOLDING_POWER_OFF") {
        (
            "NO POWER",
            if flags.contains("EVENT_MN_ICE_ENFORCER_DEFEATED") {
                [
                    "BACK IN RAIL DISPATCH,",
                    "FIND THE NORTHEAST CELL.",
                    "LIFT THE LATCH ON ITS",
                    "WEST SIDE TO FREE ELLIS.",
                ]
            } else {
                [
                    "RETURN TO RAIL DISPATCH.",
                    "BEAT VOSS WEST OF THE",
                    "ENTRANCE. OPEN ELLIS'S",
                    "CELL TO THE NORTHEAST.",
                ]
            },
        )
    } else if flags.contains("EVENT_MN_REED_RELAY_DEFEATED") {
        (
            "THE RELAY",
            [
                "REED LOST. CUT POWER TO",
                "THE CELL LOCK AT THE",
                "NORTHEAST SWITCH ON",
                "THE RELAY FLOOR.",
            ],
        )
    } else if !flags.contains("EVENT_MN_ICE_CARGO_FEED_OFF") {
        (
            "THE CARGO FEED",
            [
                "NW DISPATCH STAIRS.",
                "PAST THE CARGO GUARD TO",
                "SOUTHEAST BREAKER.",
                "FACE IT: A, SAY YES.",
            ],
        )
    } else if flags.contains("EVENT_MN_ICE_HQ_CARD_RECEIVED") {
        (
            "THE RELAY",
            [
                "PAD H TO OPERATIONS.",
                "USE CARD KEY ON RETURN,",
                "THEN OPERATIONS. GO",
                "SOUTHEAST TO THE RELAY.",
            ],
        )
    } else {
        (
            "BEHIND DISPATCH",
            [
                "CARGO TO OPERATIONS.",
                "NORTH THROUGH RECORDS",
                "TO MAINTENANCE. TAKE PAD",
                "A THEN B TO REACH ADA.",
            ],
        )
    };
    let mut page = note_at(Town("MINNEAPOLIS"), City, heading, body);
    if !flags.contains("EVENT_MN_ICE_CAPTIVE_RESCUED") {
        page.hint = Some(0);
    }
    page
}

fn mine(flags: &BTreeSet<String>) -> Entry {
    let (heading, body) = if flags.contains("EVENT_MN_DRILL_STOPPED") {
        (
            "THE EMPTY CASE",
            [
                "FINN HAS THE METER.",
                "TALK TO HIM IN THE EAST",
                "AISLE OF THE DRILL CORE",
                "AND ACCEPT HIS OFFER.",
            ],
        )
    } else if flags.contains("EVENT_MN_REED_MINE_DEFEATED")
        && flags.contains("EVENT_MN_DRILL_FEED_ISOLATED")
    {
        (
            "THE DRILL CORE",
            [
                "REED LOST. GO SOUTH",
                "AROUND THE MACHINERY.",
                "NORTH UP THE EAST AISLE.",
                "DRILL MOTOR: NE CORNER.",
            ],
        )
    } else if flags.contains("EVENT_MN_DRILL_FEED_ISOLATED") {
        (
            "THE DRILL CORE",
            [
                "FEED OFF. PUMP GALLERY:",
                "NE SHAFT TO DRILL CORE.",
                "BATTLE REED INSIDE.",
                "THEN STOP THE DRIVE.",
            ],
        )
    } else if flags.contains("EVENT_MN_IRON_VENT_PRESSURE_OFF")
        && flags.contains("EVENT_MN_IRON_HAUL_PRESSURE_OFF")
    {
        (
            "THE RED PIPE",
            [
                "FAR NORTHEAST SHAFT IN",
                "HAULAGE TO EAST SUMP.",
                "NORTH TO PUMP GALLERY.",
                "CUT FEED IN SOUTHEAST.",
            ],
        )
    } else if flags.contains("EVENT_MN_IRON_HAUL_PRESSURE_OFF") {
        (
            "VENTILATION",
            [
                "USE THE SHAFT JUST",
                "NORTHWEST OF HAUL VALVE.",
                "SOUTH THEN EAST TO VENT.",
                "SHUT THE VALVE.",
            ],
        )
    } else if flags.contains("EVENT_MN_IRON_VENT_PRESSURE_OFF") {
        (
            "HAULAGE",
            [
                "IN VENTILATION TAKE",
                "THE NORTHWEST SHAFT TO",
                "HAULAGE. CLOSE THE VALVE",
                "JUST SOUTHEAST OF IT.",
            ],
        )
    } else {
        (
            "DOWN THE SHAFT",
            [
                "MINE EAST SHAFT: APPROACH",
                "N TO HAULAGE. NW TO SUMP.",
                "SUMP WEST BANK NORTH.",
                "EAST TO THE VENT VALVE.",
            ],
        )
    };
    let mut page = note_at(Road(9), Mine, heading, body);
    if !flags.contains("EVENT_MN_DRILL_STOPPED") {
        page.hint = Some(0);
    }
    page
}

fn intake(flags: &BTreeSet<String>) -> Entry {
    let (heading, body) = if flags.contains("EVENT_MN_VERDIGRIM_OUTLET_CLOSED") {
        (
            "CLEAN WATER",
            [
                "RETURN TO PANEL 1.",
                "GO FOUR STEPS WEST.",
                "FACE NORTH AT PANEL 3",
                "TO OPEN THE CLEAN BYPASS.",
            ],
        )
    } else if flags.contains("EVENT_MN_VERDIGRIM_DRILL_STOPPED") {
        (
            "THE SUMP",
            [
                "FROM PANEL 1, GO EIGHT",
                "STEPS SOUTH, FOUR EAST.",
                "FACE NORTH AT PANEL 2",
                "TO CLOSE THE OUTLET.",
            ],
        )
    } else if flags.contains("EVENT_MN_REED_BOUNDARY_DEFEATED") {
        (
            "THE DRIVE",
            [
                "PANEL 1 IS SOUTHEAST",
                "OF REED. STAND ON THE",
                "ARROW BELOW THE 1 AND",
                "FACE NORTH TO STOP IT.",
            ],
        )
    } else if flags.contains("EVENT_MN_ARC_LINK_SENT") {
        (
            "THE INTAKE",
            [
                "GO INSIDE THE BOUNDARY",
                "INTAKE. CHECK THE",
                "LANDING AND CONFRONT",
                "REED.",
            ],
        )
    } else if flags.contains("EVENT_MN_SURVEY_CHIEF_DEFEATED") {
        (
            "OPEN THE LINK",
            [
                "FIND THE SKIPPER IN",
                "THE SURVEY SHELTER.",
                "READ THE TWO PUMP TIMES",
                "OVER THE RADIO.",
            ],
        )
    } else {
        (
            "IVY'S CALL",
            [
                "ROUTE 11 TO GRAND MARAIS,",
                "THEN 12 TO BOUNDARY.",
                "FIND HALE AT THE SURVEY",
                "SHELTER. ENTRY IS FREE.",
            ],
        )
    };
    let mut page = note_at(Town("BOUNDARY WATERS"), Harbor, heading, body);
    if flags.contains("EVENT_MN_REED_BOUNDARY_DEFEATED") {
        page.hint = Some(0);
    }
    page
}

const GYM_TOWNS: [&str; 8] = [
    "ROCHESTER",
    "MANKATO",
    "MINNEAPOLIS",
    "ST. PAUL",
    "ST. CLOUD",
    "BRAINERD",
    "BEMIDJI",
    "DULUTH",
];

fn gym_record(flags: &BTreeSet<String>, gym: usize) -> GymRecord {
    let count = if gym < 7 { 2 } else { 3 };
    GymRecord {
        trainers: (1..=count)
            .map(|n| flags.contains(&format!("EVENT_MN_GYM_{gym}_TRAINER_{n}_DEFEATED")))
            .collect(),
        rematch: flags.contains(&format!("EVENT_MN_GYM_{gym}_REMATCH_WON")),
    }
}

fn gym_circuit(flags: &BTreeSet<String>, badges: &[bool; 8], pack: &str) -> Entry {
    let mut page = gyms(flags, badges);
    if friend::field_test_due(flags, badges, pack) {
        page.body[2] = "FIELD TEST ON ROUTE 1".into();
        page.body[3] = "SEE JOSIE'S JOURNAL PAGE.".into();
    }
    if !pack.split('+').any(|part| part == "northstar-halls-v1") {
        return page;
    }
    let records: [GymRecord; 8] = std::array::from_fn(|i| gym_record(flags, i + 1));
    let wins = records
        .iter()
        .flat_map(|r| &r.trainers)
        .filter(|&&won| won)
        .count();
    let stars = records.iter().filter(|r| r.rematch).count();
    // Keep the machine first. A full bag can also leave the buoy prize
    // waiting after the badge has moved the course hints on to the next Gym.
    if page.body[1].is_empty() {
        page.body[1] = if badges[5]
            && flags.contains("EVENT_MN_GYM_6_FLOAT_FOUND")
            && !flags.contains("EVENT_MN_GYM_6_MAGNET")
        {
            "BRAINERD BUOY HAS MAGNET.".into()
        } else {
            format!("TRAINERS {wins}/18  STARS {stars}/8")
        };
    }
    if let Some(slot) = badges.iter().position(|&earned| !earned) {
        page.view = [City, Bluffs, City, City, Rail, Harbor, Pines, Harbor][slot];
        if let Some([first, second]) = course_hint(flags, slot + 1, pack)
            && !friend::field_test_due(flags, badges, pack)
        {
            page.body[2] = first.into();
            page.body[3] = second.into();
        }
    } else if flags.contains("EVENT_MN_LEAGUE_CHAMPION") {
        page.view = Stars;
        page.body[0] = "CHAMPION CIRCUIT".into();
        if let Some(i) = records.iter().enumerate().position(|(i, r)| {
            r.rematch && !flags.contains(&format!("EVENT_MN_GYM_{}_REMATCH_GIFT", i + 1))
        }) {
            page.body[2] = "ASK LEADER FOR YOUR GIFT.".into();
            page.body[3] = format!("GYM {} / {}", i + 1, GYM_TOWNS[i]);
        } else if let Some(i) = records.iter().position(|r| !r.rematch) {
            page.body[2] = "REMATCH FOR A GOLD STAR.".into();
            page.body[3] = format!("GYM {} / {}", i + 1, GYM_TOWNS[i]);
        } else if !flags.contains("EVENT_MN_REMATCH_CIRCUIT_PRIZE") {
            page.body[2] = "FREE AN ITEM SLOT. ASK".into();
            page.body[3] = "ANY GUIDE FOR LEFTOVERS.".into();
        } else if let Some(i) = records.iter().position(|r| r.trainers.contains(&false)) {
            page.body[2] = "TRAINER STILL WAITING!".into();
            page.body[3] = format!("GYM {} / {}", i + 1, GYM_TOWNS[i]);
        } else {
            page.body[2] = "ALL EIGHT STARS!".into();
            page.body[3] = "EVERY TRAINER DEFEATED.".into();
        }
    }
    page.circuit = Some(records);
    page
}

// Use the same receipts that drive the gates. A visit alone cannot complete
// a lesson, and toggling a feeder back off must also change the hint.
fn course_hint(flags: &BTreeSet<String>, gym: usize, pack: &str) -> Option<[&'static str; 2]> {
    if pack
        .split('+')
        .any(|part| part == crystal_assets::northstar_friend::SHORES)
        && !flags.contains("EVENT_MN_SURVEY_RESTORED")
    {
        let signed = flags.contains("EVENT_MN_HEADWATERS_REPORT");
        match gym {
            3 if !signed && !flags.contains("EVENT_MN_ICE_CAPTIVE_RESCUED") => {
                return Some(["BRIDGE ALARM. CHECK RAIL", "DISPATCH WEST OF THE GYM."]);
            }
            5 if !signed && !flags.contains("EVENT_MN_DEEP_BORE_MANIFEST_READ") => {
                return Some(["GET THE FLOOD DATE AT", "UNION DEPOT IN ST PAUL."]);
            }
            5 if !signed && !flags.contains("EVENT_MN_REED_WORKER_RELEASED") => {
                return Some(["FIND SERA JUST WEST OF", "ST CLOUD STATION."]);
            }
            8 => return Some(["NOREK IS ON RESCUE DUTY.", "FOLLOW YOUR FIELD NOTES."]),
            _ => {}
        }
    }
    let has = |suffix: &str| flags.contains(&format!("EVENT_MN_GYM_{gym}_{suffix}"));
    let first = has("TRAINER_1_DEFEATED");
    let second = has("TRAINER_2_DEFEATED");
    let third = has("TRAINER_3_DEFEATED");
    let new_courses = pack.split('+').any(|id| id == BEACON);
    if guidance::enabled(pack) {
        match gym {
            4 if first != second => {
                return Some(if has("STAR_SOLVED") || has("MOON_SOLVED") {
                    ["VOTE AND LESSON DONE.", "CENTER HALL TO BRANNIC."]
                } else if first {
                    ["RIGHT LIFT TO WORKSHOP.", "SOLVE STAR OR WIN THERE."]
                } else {
                    ["LEFT LIFT TO ARCHIVE.", "SOLVE MOON OR WIN THERE."]
                });
            }
            6 if !first && !second => {
                return Some(["WIN ON EITHER SHORE.", "THEN FLOAT OR OTHER WIN."]);
            }
            6 if first != second && !has("FLOAT_FOUND") => {
                return Some(["WIN THE OTHER SHORE OR", "TRY BOTH BUOYS FOR FLOAT."]);
            }
            6 if first != second && has("FLOAT_FOUND") => {
                return Some([
                    "WADE NORTH TO SIVREN.",
                    if has("MAGNET") {
                        "BOTH WINS UNLOCK HEALING."
                    } else {
                        "MAGNET AT EITHER BUOY."
                    },
                ]);
            }
            7 if first && second && !third => {
                return Some(if has("GARDEN_SOLVED") {
                    ["GARDEN LESSON COMPLETE.", "FIND ORLIS UP NORTH."]
                } else {
                    ["SOLVE SUN BY ENTRANCE", "OR WIN AGAINST BRINDEL."]
                });
            }
            7 if first && !second => {
                return Some(["CUT THE NORTH HEDGE.", "ELVREN IS ON THE RIGHT."]);
            }
            7 if !first => return Some(["HM CUT IN PACK. PRESS A", "BY WEST HEDGE FOR MOSLEN."]),
            _ => {}
        }
    }
    Some(match gym {
        1 if first && flags.contains("EVENT_MN_DELIVERED_ROCHESTER_PARCEL") => {
            if second {
                ["BOTH RUNNERS BEATEN.", "TAKE EITHER STAIRCASE."]
            } else {
                ["EAST STAIRS TO ELVIK.", "WIN BEFORE FACING VAREL."]
            }
        }
        2 if first && second => ["EAST STAIRS TO TORVEN.", "FLYERS DODGE DIG."],
        2 if first => ["DROP INTO THE QUARRY.", "BEAT JOREL BY THE STEPS."],
        3 if has("V2_WEST_FEED_ON") && has("V2_EAST_FEED_ON") => {
            ["BOTH FEEDERS LIVE.", "CROSS NORTH TO AVRIN."]
        }
        3 if first && !has("V2_WEST_FEED_ON") => ["WEST POWER OFF.", "USE LENVI'S SWITCH."],
        3 if second => ["EAST POWER OFF.", "USE JOSSA'S SWITCH."],
        3 if first => ["WEST POWER ON.", "CROSS TO JOSSA."],
        4 if new_courses => match (first, second) {
            (false, false) => ["LEFT BUG. RIGHT ICE.", "FIRST VOTE SETS THE LEAD."],
            (true, false) => ["RIGHT LIFT FOR ORVEN.", "BUG/STEEL OPENS."],
            (false, true) => ["LEFT LIFT FOR BELVA.", "ICE/STEEL OPENS."],
            (true, true) if has("WORKSHOP_FIRST") => {
                ["CENTER HALL TO BRANNIC.", "ICE/STEEL OPENS."]
            }
            (true, true) => ["CENTER HALL TO BRANNIC.", "BUG/STEEL OPENS."],
        },
        4 if first && second => ["BOTH VOTES COUNTED.", "CENTER HALL TO BRANNIC."],
        4 if first => ["BELVA VOTED YES.", "RIGHT LIFT FOR ORVEN."],
        4 if second => ["ORVEN VOTED YES.", "LEFT LIFT FOR BELVA."],
        5 if first && second => ["CATWALK OPEN.", "CROSS TO SAVEN'S DECK."],
        5 if first && has("V2_RELAY_EAST") => ["RIDE THE LOW LANE EAST.", "BEAT HALLEN UP TOP."],
        5 if first => ["SET THE LOW FAN EAST.", "FIND HALLEN ACROSS IT."],
        6 if first && second && new_courses && !has("MAGNET") => [
            "WADE NORTH TO SIVREN.",
            match (has("WEST_CALL"), has("EAST_CALL")) {
                _ if has("FLOAT_FOUND") => "MAGNET AT EITHER BUOY.",
                (true, true) => "PLAY THE CALL AT A BUOY.",
                (true, false) => "CHECK THE EAST BUOY.",
                (false, true) => "CHECK THE WEST BUOY.",
                (false, false) => "CHECK BOTH LIT BUOYS.",
            },
        ],
        6 if first && second => ["WADE NORTH TO SIVREN.", "ASK THE GUIDE TO HEAL."],
        6 if first => ["FIND BRAVEL IN THE EAST.", "LIGHT THE SECOND BUOY."],
        6 if second => ["FIND LORLA IN THE WEST.", "LIGHT THE SECOND BUOY."],
        6 => ["WIN ON BOTH SHORES.", "TWO LIGHTS OPEN THE FORD."],
        7 if first && second && third => ["ALL THREE MATCHES WON.", "FIND ORLIS UP NORTH."],
        7 if first && !third => ["BRINDEL IS STILL WEST.", "ONE ROW ABOVE MOSLEN."],
        7 if first => ["CUT THE NORTH HEDGE.", "FIND ELVREN BEYOND IT."],
        7 if third => ["CUT THE SOUTH HEDGE.", "FIND MOSLEN TO THE WEST."],
        7 => ["MOSLEN AND BRINDEL WEST.", "CUT NORTH FOR ELVREN."],
        8 if first && second && third => ["EAST WALL, THEN SOUTH.", "TURN WEST AND GO NORTH."],
        8 if first && second => ["FIND ANVER AT THE WEST", "END OF THE UPPER RINK."],
        8 if first => ["EAST ICE OPEN. SLIDE", "NORTH TO REACH TORDEL."],
        _ => return None,
    })
}

fn gyms(flags: &BTreeSet<String>, badges: &[bool; 8]) -> Entry {
    let next = badges.iter().position(|&b| !b);
    let (place, detail, clues) = match next {
        Some(0) if !flags.contains("EVENT_MN_DELIVERED_ROCHESTER_PARCEL") => (
            GYM_TOWNS[0],
            "VAREL / NORMAL",
            ["DELIVER THE ENVELOPE TO", "IVY BEFORE THE MATCH."],
        ),
        Some(0) => (
            GYM_TOWNS[0],
            "VAREL / NORMAL",
            ["BEAT TAVEL AT THE GATE.", "CLIMB EAST TO ELVIK."],
        ),
        Some(1) => (
            GYM_TOWNS[1],
            "TORVEN / GROUND",
            ["CLIMB WEST. DROP INTO", "THE PIT TO FIND JOREL."],
        ),
        Some(2) => (
            GYM_TOWNS[2],
            "AVRIN / ELECTRIC",
            ["WEST FEEDER FIRST. KEEP", "BOTH BRIDGES POWERED."],
        ),
        Some(3) => (
            GYM_TOWNS[3],
            "BRANNIC / STEEL",
            ["WIN IN BOTH WINGS.", "THEN TAKE THE CENTER."],
        ),
        Some(4) => (
            GYM_TOWNS[4],
            "SAVEN / FLYING",
            ["BEAT WYREL. RIDE EAST", "BELOW TO REACH HALLEN."],
        ),
        Some(5) => (
            GYM_TOWNS[5],
            "SIVREN / WATER",
            ["WIN ON BOTH SHORES.", "LIGHT BOTH BUOYS."],
        ),
        Some(6) => (
            GYM_TOWNS[6],
            "ORLIS / GRASS",
            ["ASK FOR CUT. FIND BOTH", "KEEPERS PAST THE TREES."],
        ),
        Some(7) => (
            GYM_TOWNS[7],
            "NOREK / ICE",
            ["BEAT LIVRA, TORDEL AND", "ANVER. AIM FOR ROUGH ICE."],
        ),
        _ => (
            "ALL EIGHT BADGES",
            "ELY LEAGUE",
            ["CHECK YOUR FIELD NOTES", "FOR THE NEXT STEP."],
        ),
    };
    let mut page = note(City, place, [detail, "", clues[0], clues[1]]);
    page.destination = next.map(|i| Town(GYM_TOWNS[i]));
    page.section = Section::Gyms;
    page.marks = badges.to_vec();
    for (i, earned) in badges.iter().enumerate() {
        if *earned && !flags.contains(&format!("EVENT_MN_GYM_{}_TM_RECEIVED", i + 1)) {
            page.body[1] = format!("GYM {} STILL HAS YOUR TM.", i + 1);
            break;
        }
    }
    page
}

fn mail(flags: &BTreeSet<String>) -> Entry {
    let stops = [
        "WINONA",
        "ST. PAUL",
        "ST. CLOUD",
        "STAPLES",
        "DETROIT LAKES",
    ];
    let marks: Vec<_> = ["WINONA", "ST_PAUL", "ST_CLOUD", "STAPLES", "DETROIT_LAKES"]
        .iter()
        .map(|id| flags.contains(&format!("EVENT_MN_LAST_POST_{id}")))
        .collect();
    let missing: Vec<_> = stops
        .into_iter()
        .zip(&marks)
        .filter_map(|(name, done)| (!done).then_some(name))
        .collect();
    let mut page = if flags.contains("EVENT_MN_LAST_POST_DELIVERED") {
        note(
            Rail,
            "DELIVERED",
            [
                "ELSIE'S MOM READ ALL",
                "FIVE CARDS ON HER LAST",
                "MAIL RUN. SHE PACKED",
                "YOU LUNCH TO SAY THANKS.",
            ],
        )
    } else if missing.is_empty() {
        note(
            Rail,
            "READY TO SEND",
            [
                "ALL FIVE CARDS STAMPED!",
                "ELSIE'S MOM LEFT YOU",
                "LUNCH. FREE AN ITEM SLOT",
                "AND CHECK ANY RED BOX.",
            ],
        )
    } else {
        let mut lines = [
            "RED BOXES FOR ELSIE".into(),
            String::new(),
            String::new(),
            "ANY ORDER.".into(),
        ];
        for (row, pair) in missing.chunks(2).enumerate() {
            lines[row + 1] = pair.join(", ");
        }
        Entry {
            section: Section::Mail,
            view: Rail,
            heading: format!("{}/5 STATION STAMPS", 5 - missing.len()),
            body: lines,
            marks: vec![],
            circuit: None,
            trip: None,
            position: None,
            destination: None,
            hint: None,
        }
    };
    if marks.iter().any(|&mark| mark) && !flags.contains("EVENT_MN_LAST_POST_BALLS") {
        page.body[0] = "MAKE ROOM FOR TWO BALLS.".into();
        if missing.is_empty() {
            page.body[1..].clone_from_slice(&[
                "YOUR FIRST GIFT IS AT".into(),
                "ANY STAMPED BOX ON THE".into(),
                "GLACIER LINE.".into(),
            ]);
        }
    }
    page.destination = missing.first().map(|&place| {
        if place == "STAPLES" {
            Road(15)
        } else {
            Town(place)
        }
    });
    page.section = Section::Mail;
    page.marks = marks;
    page
}

// Use the same flags as each local activity. The recommended trip is offset
// zero. Keep the complete list available, including past stops and unclaimed
// rewards, when the player browses with Up or Down.
#[derive(Clone, Copy)]
struct Trip {
    destination: Destination,
    view: Landscape,
    title: &'static str,
    flag: Option<&'static str>,
    clues: [&'static str; 4],
}

const TRIPS: &[Trip] = &[
    Trip {
        destination: Road(1),
        view: Farm,
        title: "DRIFTLESS TRAIL",
        flag: None,
        clues: [
            "THE GRASS BY THE BLUFF",
            "HAS STRONGER PARTNERS.",
            "LOOK FOR DRIPTIP. REST",
            "FOR FREE AT NELSON FARM.",
        ],
    },
    Trip {
        destination: Town("WINONA"),
        view: Rail,
        title: "THE ICY STEP",
        flag: Some("EVENT_MN_WINONA_DEPOT_DRY_KIT_GIVEN"),
        clues: [
            "AT WINONA STATION, ASK",
            "THE PORTER NORTHWEST OF",
            "THE DOOR FOR AN ICE HEAL.",
            "MASON'S STORY IS EXTRA.",
        ],
    },
    Trip {
        destination: Town("ROCHESTER"),
        view: Bluffs,
        title: "FIRST STEPS",
        flag: Some("EVENT_MN_PIPULSE_COMPANION_RECEIVED"),
        clues: [
            "DELIVER THE FIRST PARCEL",
            "TO ROCHESTER'S CLINIC.",
            "THEN RESTING HOUSE SW",
            "FOR A PIPULSE OFFER.",
        ],
    },
    Trip {
        destination: Town("MANKATO"),
        view: Farm,
        title: "THE GARDEN",
        flag: Some("EVENT_MN_PRAIRIE_NOTEBOOK"),
        clues: [
            "SOUTH MANKATO GARDEN:",
            "PAPER WEST OF GARDENER.",
            "FACE IT FROM BELOW; A.",
            "OPTIONAL SURVEY CLUE.",
        ],
    },
    Trip {
        destination: Town("MINNEAPOLIS"),
        view: City,
        title: "TWO WHEELS",
        flag: Some("EVENT_MN_BICYCLE_RECEIVED"),
        clues: [
            "TAKE YOUR FIRST BADGE",
            "TO THE TOOL WORKSHOP IN",
            "MINNEAPOLIS. ASK ABOUT",
            "THE REBUILT BICYCLE.",
        ],
    },
    Trip {
        destination: Town("MINNEAPOLIS"),
        view: City,
        title: "THE WRONG DOOR",
        flag: Some("EVENT_MN_MP_PRINT_MAIL_DELIVERED"),
        clues: [
            "MINNEAPOLIS NW: GO EAST",
            "FROM THE SUPPLY CO-OP TO",
            "MILLSTONE EXCHANGE.",
            "ASK FOR THE PRINT ORDER.",
        ],
    },
    Trip {
        destination: Town("ST PAUL"),
        view: Farm,
        title: "FAIR QUIZ",
        flag: Some("EVENT_MN_SPX_QUIZ_REWARDED"),
        clues: [
            "ST. PAUL, NORTHEAST OF",
            "FESTIVAL MAIL. VISIT THE",
            "FAIR QUIZ PAVILION. GET",
            "THREE ANSWERS RIGHT.",
        ],
    },
    Trip {
        destination: Town("ST CLOUD"),
        view: Rail,
        title: "A CALL FOR SERA",
        flag: Some("EVENT_MN_SERA_RADIO_REPORTED"),
        clues: [
            "AFTER HELPING SERA, ASK",
            "THE ST. CLOUD CLERK TO",
            "RADIO NELL. FIND SERA",
            "EAST OF THE STATION.",
        ],
    },
    Trip {
        destination: Town("DETROIT LAKES"),
        view: Pines,
        title: "A CROOKED ARROW",
        flag: Some("EVENT_MN_LAKE_OBSERVATIONS_REWARDED"),
        clues: [
            "LAKE BADGE: ASK RANGER",
            "AT DETROIT LAKES CABIN.",
            "NORTH GATE TO ROUTE 19.",
            "READ PINE, POND, PRAIRIE",
        ],
    },
    Trip {
        destination: Town("BEMIDJI"),
        view: Pines,
        title: "TALL TALES",
        flag: Some(legends::PAIR),
        clues: [
            "IN BEMIDJI'S NORTHWOODS",
            "FIND THE ROAD WORKER.",
            "CHECK THE PIPE, PRINT",
            "AND FALLEN WOOD.",
        ],
    },
    Trip {
        destination: Town("DULUTH"),
        view: Harbor,
        title: "THE NIGHT SHIFT",
        flag: Some("EVENT_MN_INTERIOR_UNION_REWARD"),
        clues: [
            "DULUTH ORE WAREHOUSE:",
            "ASK TALLY KEEPER ON 2F.",
            "TAKE THE NIGHT CREW LIST",
            "TO UNION HALL RECORDER.",
        ],
    },
    Trip {
        destination: Town("GRAND MARAIS"),
        view: Stars,
        title: "THE MISSING CAKE",
        flag: Some("EVENT_MN_MOTHLIGHT_CAKE_REWARD"),
        clues: [
            "N OF GRAND MARAIS: EAST",
            "CEDAR TO MOTHLIGHT LODGE",
            "ASK MARNIE IN MAIN HALL.",
            "CHECK CRUMBS WITH A.",
        ],
    },
    Trip {
        destination: Town("GRAND MARAIS"),
        view: Harbor,
        title: "DEVIL'S KETTLE",
        flag: Some(legends::KETTLE),
        clues: [
            "AFTER THE RESCUE, GO",
            "NORTH OF GRAND MARAIS.",
            "TAKE THE NORTHWEST TRAIL.",
            "KETTLURK CAN STAY WILD.",
        ],
    },
];

impl Trip {
    fn at(index: usize, flags: &BTreeSet<String>, pack: &str) -> Self {
        let Some(mut trip) = TRIPS.get(index).copied() else {
            return current::trip(index - TRIPS.len(), flags, pack);
        };
        match trip.flag {
            Some(legends::PAIR) if legends::enabled(pack) => {
                trip.clues = legends::tall_tales(flags);
            }
            Some(legends::KETTLE) if legends::enabled(pack) => {
                trip.clues = legends::falls(flags);
            }
            Some("EVENT_MN_INTERIOR_UNION_REWARD") if trip.completed(flags, pack) => {
                trip.clues = [
                    "THE CREW NAMES ARE IN",
                    "THE UNION HALL BOOK.",
                    "CHECK THE BOOK ON 2F.",
                    "YOU RECEIVED AN ETHER.",
                ];
            }
            Some("EVENT_MN_INTERIOR_UNION_REWARD")
                if flags.contains("EVENT_MN_INTERIOR_UNION_NAMES_ENTERED") =>
            {
                trip.clues = [
                    "THE CREW BOOK IS FILLED.",
                    "FREE AN ITEM SLOT FOR",
                    "AN ETHER. SEE RECORDER",
                    "IN UNION HALL ON 2F.",
                ];
            }
            Some("EVENT_MN_INTERIOR_UNION_REWARD")
                if flags.contains("EVENT_MN_INTERIOR_SHIFT_NAMES") =>
            {
                trip.clues = [
                    "YOU HAVE THE CREW LIST.",
                    "VISIT UNION HALL.",
                    "GO UPSTAIRS AND TALK",
                    "TO THE RECORDER ON 2F.",
                ];
            }
            Some("EVENT_MN_MP_PRINT_MAIL_DELIVERED") if trip.completed(flags, pack) => {
                trip.clues = [
                    "THE PRINT ORDER REACHED",
                    "THE PRINT SHOP.",
                    "THE PRESS IS READY.",
                    "YOU GOT 3 SUPER POTIONS.",
                ];
            }
            Some("EVENT_MN_MP_PRINT_MAIL_DELIVERED")
                if flags.contains("EVENT_MN_MP_PRINT_MAIL_GIVEN") =>
            {
                trip.clues = [
                    "UPPER BRIDGE EAST: PRINT",
                    "SHOP. FLOWER MAIL + ROOM",
                    "FOR 3 SUPER POTIONS.",
                    "LOST? ST PAUL FAIR ANNEX",
                ];
            }
            Some("EVENT_MN_PIPULSE_COMPANION_RECEIVED") if trip.completed(flags, pack) => {
                trip.clues = [
                    "PIPULSE JOINED YOUR TEAM",
                    "AT THE RESTING HOUSE.",
                    "THE FRIEND WILL STILL",
                    "WELCOME YOU FOR A VISIT.",
                ];
            }
            Some("EVENT_MN_PIPULSE_COMPANION_RECEIVED")
                if flags.contains("EVENT_MN_DELIVERED_ROCHESTER_PARCEL") =>
            {
                trip.clues = [
                    "ROCHESTER: SW OF CLINIC",
                    "VISIT RESTING HOUSE.",
                    "ASK FRIEND. SAY YES WITH",
                    "ONE FREE PARTY SLOT.",
                ];
            }
            Some("EVENT_MN_LAKE_OBSERVATIONS_REWARDED") if trip.completed(flags, pack) => {
                trip.clues = [
                    "THE RANGER CHECKED YOUR",
                    "THREE FINDINGS AT DAWN.",
                    "THE ARROW IS CORRECTED.",
                    "YOU RECEIVED MAX REPEL.",
                ];
            }
            Some("EVENT_MN_LAKE_OBSERVATIONS_REWARDED")
                if [
                    "EVENT_MN_LAKE_OBSERVATION_01",
                    "EVENT_MN_LAKE_OBSERVATION_02",
                    "EVENT_MN_LAKE_OBSERVATION_03",
                ].iter().any(|flag| flags.contains(*flag)) =>
            {
                trip.clues = if !flags.contains("EVENT_MN_LAKE_OBSERVATION_01") {
                    [
                        "ROUTE 19: STILL NEED",
                        "PINE EDGE SIGN ON THE",
                        "EAST ROAD TO ITASCA.",
                        "READ AND ACKNOWLEDGE IT.",
                    ]
                } else if !flags.contains("EVENT_MN_LAKE_OBSERVATION_02") {
                    [
                        "ROUTE 19: STILL NEED",
                        "WETLAND SIGN NORTHEAST",
                        "OF THE FLOWER BEND.",
                        "READ AND ACKNOWLEDGE IT.",
                    ]
                } else if !flags.contains("EVENT_MN_LAKE_OBSERVATION_03") {
                    [
                        "ROUTE 19: STILL NEED",
                        "FLOWER PRAIRIE SIGN.",
                        "SOUTHWEST OF THE POND.",
                        "READ AND ACKNOWLEDGE IT.",
                    ]
                } else {
                    [
                        "ALL THREE FINDINGS.",
                        "BRING LAKE BADGE TO THE",
                        "DETROIT RANGER CABIN.",
                        "FREE SLOT FOR MAX REPEL.",
                    ]
                };
            }
            Some("EVENT_MN_PRAIRIE_NOTEBOOK") if trip.completed(flags, pack) => {
                trip.clues = if flags.contains("EVENT_MN_HEADWATERS_REPORT") {
                    [
                        "YOU READ THE MANKATO",
                        "COPY IN THE GARDEN.",
                        "YOUR SURVEY REPORT HAS",
                        "NOW BEEN FILED.",
                    ]
                } else {
                    [
                        "YOU READ BOTH PAGES.",
                        "KEEP THIS MANKATO COPY",
                        "IN MIND WHEN COMPARING",
                        "EVIDENCE WITH OFFICER.",
                    ]
                };
            }
            Some("EVENT_MN_MOTHLIGHT_CAKE_REWARD") if trip.completed(flags, pack) => {
                trip.clues = [
                    "MARNIE HAS HER CAKE.",
                    "THE COOK AT MOTHLIGHT",
                    "LODGE HAD HIDDEN IT",
                    "HIMSELF!",
                ];
            }
            Some("EVENT_MN_MOTHLIGHT_CAKE_REWARD")
                if flags.contains("EVENT_MN_MOTHLIGHT_CAKE_FOUND") =>
            {
                trip.clues = [
                    "YOU FOUND THE CAKE!",
                    "KEEP AN ITEM SLOT FREE.",
                    "RETURN TO MARNIE IN THE",
                    "MAIN HALL, NOT UPSTAIRS.",
                ];
            }
            Some(legends::KETTLE) if trip.completed(flags, pack) => {
                trip.clues = [
                    "YOU CAUGHT KETTLURK AT",
                    "DEVIL'S KETTLE. THE POOL",
                    "IS QUIET AGAIN. THE",
                    "CURRENT STILL FLOWS.",
                ];
            }
            Some("EVENT_MN_SERA_RADIO_REPORTED") if current::enabled(pack) => {
                (trip.title, trip.clues) = current::radio(flags);
            }
            Some("EVENT_MN_SERA_RADIO_REPORTED") if flags.contains("EVENT_MN_DRILL_STOPPED") => {
                trip.clues = [
                    "THE DRILL HAS STOPPED.",
                    "VISIT SERA JUST EAST",
                    "OF ST. CLOUD STATION",
                    "TO SHARE THE NEWS.",
                ];
            }
            _ => {}
        }
        trip
    }

    fn completed(&self, flags: &BTreeSet<String>, pack: &str) -> bool {
        self.flag.is_some_and(|flag| flags.contains(flag))
            || (self.flag == Some("EVENT_MN_SERA_RADIO_REPORTED")
                && current::enabled(pack)
                && current::radio_closed(flags))
    }
}

fn recommended_trip(flags: &BTreeSet<String>, badges: &[bool; 8], pack: &str) -> usize {
    let preferred = if flags.contains("EVENT_MN_SURVEY_RESTORED") {
        12
    } else if badges[7] {
        11
    } else if flags.contains("EVENT_MN_DEPOT_CLEARED") {
        10
    } else if badges[6] {
        9
    } else if badges[5] {
        8
    } else if flags.contains("EVENT_MN_REED_WORKER_RELEASED")
        && !flags.contains("EVENT_MN_DRILL_STOPPED")
    {
        7
    } else if badges[2] {
        6
    } else if badges[1] {
        4
    } else if badges[0] {
        3
    } else if flags.contains("EVENT_MN_DELIVERED_ROCHESTER_PARCEL") {
        2
    } else if flags.contains("EVENT_MN_STARTER_RECEIVED") {
        1
    } else {
        0
    };
    current::recommend(pack, flags, badges).unwrap_or_else(|| {
        (0..=preferred)
            .rev()
            .find(|&i| !TRIPS[i].completed(flags, pack))
            .unwrap_or(0)
    })
}

fn trip_index(flags: &BTreeSet<String>, cursor: usize, origin: usize, pack: &str) -> Entry {
    let total = current::trip_count(pack);
    let page = cursor / TRIPS_PER_PAGE;
    let start = page * TRIPS_PER_PAGE;
    let mut entry = note(Trip::at(cursor, flags, pack).view, "", [""; TRIPS_PER_PAGE]);
    entry.section = Section::TripIndex { cursor, origin };
    entry.heading = format!("{}/{}", page + 1, total.div_ceil(TRIPS_PER_PAGE));
    for index in start..(start + TRIPS_PER_PAGE).min(total) {
        let trip = Trip::at(index, flags, pack);
        entry.body[index - start] = trip.title.into();
        entry.marks.push(trip.completed(flags, pack));
    }
    entry
}

// Cards wrap relative to the current recommendation. Keep an absolute index
// in the bookmark so earning a badge cannot silently swap the chosen trip.
pub(super) fn first_trip(snapshot: &RuntimeShellSnapshot, bookmark: &mut Option<usize>) -> Section {
    let flags = &snapshot.progression.active_event_flags;
    let badges = &snapshot.progression.badges.johto;
    let pack = &snapshot.boot.modpack_id;
    let total = current::trip_count(pack);
    if let Some(index) = *bookmark
        && (index >= total || Trip::at(index, flags, pack).completed(flags, pack))
    {
        *bookmark = None;
    }
    let Some(index) =
        bookmark.or_else(|| current::nearby_trip(pack, &snapshot.overworld.map_name, flags))
    else {
        return Section::Detours(0);
    };
    Section::Detours((index + total - recommended_trip(flags, badges, pack)) % total)
}

impl Section {
    pub(super) fn open_index(
        self,
        snapshot: &RuntimeShellSnapshot,
        bookmark: &mut Option<usize>,
    ) -> Self {
        let flags = &snapshot.progression.active_event_flags;
        let badges = &snapshot.progression.badges.johto;
        let pack = &snapshot.boot.modpack_id;
        let total = current::trip_count(pack);
        let start = recommended_trip(flags, badges, pack);
        match self {
            Self::Detours(origin) => Self::TripIndex {
                cursor: (start + origin) % total,
                origin,
            },
            Self::TripIndex { cursor, .. } => {
                let trip = Trip::at(cursor, flags, pack);
                *bookmark = (trip.flag.is_some() && !trip.completed(flags, pack)).then_some(cursor);
                Self::Detours((cursor + total - start) % total)
            }
            _ => self,
        }
    }
}

fn detours(flags: &BTreeSet<String>, badges: &[bool; 8], offset: usize, pack: &str) -> Entry {
    let total = current::trip_count(pack);
    let i = (recommended_trip(flags, badges, pack) + offset) % total;
    let trip = Trip::at(i, flags, pack);
    let mut page = note(trip.view, trip.title, trip.clues);
    page.destination = Some(trip.destination);
    page.section = Section::Detours(offset);
    page.trip = Some(TripPosition {
        number: i + 1,
        total,
        done: trip.completed(flags, pack),
    });
    page
}

#[cfg(test)]
mod tests {
    use super::Trip;
    use super::{
        Entry, FAIR_STOPS, Section, TRIPS, course_hint, current, detours, field_notes, gyms, mail,
        passport, trail,
    };
    use crystal_assets::northstar_friend::{
        BEACON, BEACON_V2, BEACON_V3, BEACON_V4, BEACON_V5, BEACON_V6, CURRENT,
    };
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn native(entry: &Entry) {
        assert!(
            entry.heading.len() <= 25 && entry.body.iter().all(|s| s.len() <= 25),
            "{entry:?}"
        );
        assert_eq!(entry.render().len(), 160 * 144 * 4);
    }

    #[test]
    fn trip_index_shows_each_card_once_and_wraps_short_pages() {
        use super::{TRIPS_PER_PAGE, Trip, trip_index};
        let flags = BTreeSet::from([
            "EVENT_MN_DRILL_STOPPED".to_owned(),
            "EVENT_MN_BICYCLE_RECEIVED".to_owned(),
        ]);
        let beacon = format!("{CURRENT}+{BEACON}");
        let trails = format!("{beacon}+{}", crystal_assets::northstar_friend::TRAILS);
        for pack in ["", CURRENT, beacon.as_str(), trails.as_str()] {
            let total = current::trip_count(pack);
            let pages = total.div_ceil(TRIPS_PER_PAGE);
            let mut index = Section::TripIndex {
                cursor: 0,
                origin: 1,
            };
            let last = Section::TripIndex {
                cursor: total - 1,
                origin: 1,
            };
            assert_eq!(index.browse(-1, pack), Some(last));
            assert_eq!(last.browse(1, pack), Some(index));
            let mut names = BTreeSet::new();
            for page in 0..pages {
                let Section::TripIndex { cursor, origin } = index else {
                    panic!("turning a page must stay in the trip index");
                };
                assert_eq!(cursor, page * TRIPS_PER_PAGE);
                let entry = trip_index(&flags, cursor, origin, pack);
                native(&entry);
                assert_eq!(entry.heading, format!("{}/{}", page + 1, pages));
                assert!(entry.lines()[2].starts_with('>'));
                for (row, &done) in entry.marks.iter().enumerate() {
                    let trip = Trip::at(cursor + row, &flags, pack);
                    assert_eq!(entry.body[row], trip.title);
                    assert!(trip.title.len() <= 17, "overlaps DONE: {}", trip.title);
                    assert!(names.insert(trip.title));
                    assert_eq!(done, matches!(trip.title, "TWO WHEELS" | "SERA'S WARNING"));
                }
                let next = index.next(Section::Trail, pack);
                assert_eq!(next.previous(Section::Trail, pack), index);
                index = next;
            }
            assert_eq!(names.len(), total);
        }
    }

    #[test]
    fn trail_rumors_follow_discoveries_and_independent_catches() {
        let pack = format!(
            "{CURRENT}+{BEACON}+{}",
            crystal_assets::northstar_friend::TRAILS
        );
        let mut flags = BTreeSet::new();
        let card = |map: &str, flags: &BTreeSet<String>| {
            // Reopen the same card from the index even after it is marked done.
            let index = current::nearby_trip(&pack, map, &BTreeSet::new()).expect("local rumor");
            let total = current::trip_count(&pack);
            let start = super::recommended_trip(flags, &[false; 8], &pack);
            let offset = (index + total - start) % total;
            let page = detours(flags, &[false; 8], offset, &pack);
            native(&page);
            page.body.join(" ")
        };
        let trail = "MnTallTaleTrail";
        assert!(!card(trail, &flags).contains("BUNJANT"));
        flags.insert("EVENT_MN_TALL_TALE_LOG_ACCOUNT_READ".into());
        assert!(card(trail, &flags).contains("ROAD WORKER"));
        flags.insert(super::legends::PAIR.into());
        assert!(card(trail, &flags).contains("BY THE POOL"));
        assert!(card(trail, &flags).contains("OLD CAMP"));
        for (caught, remaining) in [("BUNJANT", "BY THE POOL"), ("BABEHEMOTH", "OLD CAMP")] {
            let mut visit = flags.clone();
            visit.insert(format!("EVENT_MN_TALL_TALE_{caught}_CAUGHT"));
            let text = card(trail, &visit);
            assert!(text.contains(&format!("{caught} CAUGHT")));
            assert!(text.contains(remaining));
        }

        let route = "MnR08C00R00";
        let grove = "MnStillrootGrove";
        let tracks = "EVENT_MN_ANCIENT_MIRE_TRACKS_READ";
        let caught = "EVENT_MN_ANCIENT_MIRE_VERGLOOM_CAUGHT";
        let mut visit = BTreeSet::new();
        let closed = card(route, &visit);
        assert!(closed.contains("BIRCH BANK") && closed.contains("WIN THE LEAGUE"));
        assert!(!closed.contains("VERGLOOM"));
        visit.insert(tracks.into());
        assert_eq!(card(route, &visit), closed);
        visit.insert(caught.into());
        assert!(card(route, &visit).contains("YOU CAUGHT VERGLOOM"));

        let mut champion = BTreeSet::from(["EVENT_MN_LEAGUE_CHAMPION".to_owned()]);
        let directions = card(route, &champion);
        assert!(directions.contains("TRAILHEAD") && directions.contains("STILLROOT GROVE"));
        assert!(!directions.contains("VERGLOOM"));
        champion.insert(tracks.into());
        assert!(current::nearby_trip(&pack, grove, &champion).is_some());
        assert!(card(grove, &champion).contains("VERGLOOM"));
        champion.insert(caught.into());
        assert!(current::nearby_trip(&pack, grove, &champion).is_none());
        assert!(card(grove, &champion).contains("YOU CAUGHT VERGLOOM"));

        let intake = "MnBoundaryIntake";
        assert!(!card(intake, &flags).contains("VERDIGRIM"));
        flags.insert("EVENT_MN_VERDIGRIM_EXPOSED".into());
        assert!(card(intake, &flags).contains("CREW"));
        flags.insert("EVENT_MN_VERDIGRIM_CONTAINED".into());
        assert!(card(intake, &flags).contains("NORTHEAST CUT"));

        let falls = "MnDevilsKettle";
        let rescue = ["EVENT_MN_KETTLURK_RELEASED", "EVENT_MN_SURVEY_RESTORED"];
        for flag in rescue {
            let mut partial = flags.clone();
            partial.insert(flag.into());
            assert!(!card(falls, &partial).contains("KETTLURK"));
        }
        flags.extend(rescue.map(str::to_owned));
        assert!(card(falls, &flags).contains("STAY WILD"));
    }

    #[test]
    fn neighborhood_cards_work_from_either_room_and_retain_unclaimed_gifts() {
        let pack = format!("{CURRENT}+{BEACON}");
        let old = format!("{CURRENT}+{BEACON_V6}");
        assert_eq!(current::trip_count(&old), 20);
        assert_eq!(current::trip_count(&pack), 23);
        let jobs = [
            (
                [
                    "MnMinneapolis",
                    "MnMinneapolisArtsStudio",
                    "MnMinneapolisMusicRoom",
                ],
                "ARTS STUDIO",
                [
                    ("ENCORE_POSTER", "MUSIC ROOM"),
                    ("ENCORE_PLAYED", "MYSTERYBERRY"),
                    ("ENCORE_GIFT", "BAND"),
                ],
            ),
            (
                ["MnStPaul", "MnStPaulBoatCoop", "MnStPaulCapitolLibrary"],
                "BOAT CO-OP",
                [
                    ("COOP_RUBBING", "CAPITOL LIBRARY"),
                    ("COOP_BOOK", "ETHER"),
                    ("COOP_GIFT", "CREW"),
                ],
            ),
            (
                ["MnDuluth", "MnDuluthBoatBuilder", "MnDuluthHarborHouse"],
                "BOAT BUILDER",
                [
                    ("CEDAR_RIB", "HARBOR HOUSE"),
                    ("CEDAR_LAUNCH", "MAX REPEL"),
                    ("CEDAR_GIFT", "HELD"),
                ],
            ),
        ];
        for (row, (maps, first, stages)) in jobs.into_iter().enumerate() {
            let mut flags = BTreeSet::new();
            let index = 20 + row;
            for map in maps {
                assert_eq!(current::nearby_trip(&old, map, &flags), None);
                assert_eq!(current::nearby_trip(&pack, map, &flags), Some(index));
            }
            let card = |flags: &BTreeSet<String>| {
                let offset = (index + 23 - super::recommended_trip(flags, &[false; 8], &pack)) % 23;
                let page = detours(flags, &[false; 8], offset, &pack);
                native(&page);
                let text = page.body.join(" ");
                for answer in ["HIGH LOW", "LOW HIGH", "MINNOW", "STEAM IT", "PUBLIC PIER"] {
                    assert!(!text.contains(answer), "{text}");
                }
                text
            };
            assert!(card(&flags).contains(first));
            for (stage, (flag, expected)) in stages.into_iter().enumerate() {
                flags.insert(format!("EVENT_MN_{flag}"));
                let text = card(&flags);
                assert!(text.contains(expected), "{flag}: {text}");
                if flag == "ENCORE_POSTER" {
                    assert!(text.contains("GRAY RIVER"));
                    flags.insert("EVENT_MN_ENCORE_SUN".into());
                    assert!(card(&flags).contains("COPPER SUN"));
                }
                if stage == 1 {
                    assert!(text.contains("ITEM"));
                }
                let entry = super::trip_index(&flags, index, 0, &pack);
                native(&entry);
                assert_eq!(entry.heading, "6/6");
                assert_eq!(entry.marks.len(), 3);
                assert_eq!(entry.marks[row], stage == 2);
                assert_eq!(
                    current::nearby_trip(&pack, maps[2], &flags),
                    (stage < 2).then_some(index)
                );
            }
        }
    }

    #[test]
    fn night_shift_receipt_notes_follow_list_book_and_saved_ether() {
        let mut flags = BTreeSet::new();
        let index = TRIPS.iter().position(|trip| trip.title == "THE NIGHT SHIFT").unwrap();
        let initial: super::Trip = super::Trip::at(index, &flags, CURRENT);
        assert!(initial.clues.join(" ").contains("ASK TALLY KEEPER ON 2F."));
        for (flag, cue) in [
            ("EVENT_MN_INTERIOR_SHIFT_NAMES", "RECORDER ON 2F."),
            ("EVENT_MN_INTERIOR_UNION_NAMES_ENTERED", "FREE AN ITEM SLOT"),
            ("EVENT_MN_INTERIOR_UNION_REWARD", "YOU RECEIVED AN ETHER."),
        ] {
            flags.insert(flag.to_owned());
            let trip: super::Trip = super::Trip::at(index, &flags, CURRENT);
            assert!(trip.clues.join(" ").contains(cue), "{:?}", trip.clues);
            assert!(trip.clues.iter().all(|line| line.len() <= 24));
            assert_eq!(trip.completed(&flags, CURRENT), flag.ends_with("REWARD"));
            assert!(!trip.clues.join(" ").contains("TALLY KEEPER"));
        }
    }

    #[test]
    fn mothlight_hints_keep_the_hiding_place_a_secret_and_follow_the_reward() {
        let mut flags = BTreeSet::new();
        let cake = |flags: &BTreeSet<String>| {
            (0..current::trip_count(CURRENT))
                .map(|offset| detours(flags, &[false; 8], offset, CURRENT))
                .find(|card| card.heading == "THE MISSING CAKE")
                .expect("Mothlight side trip")
        };
        let first = cake(&flags);
        native(&first);
        assert!(first.body.join(" ").contains("ASK MARNIE IN MAIN HALL."));
        assert!(first.body.join(" ").contains("CHECK CRUMBS WITH A."));
        assert!(!first.body.join(" ").contains("BOOK"));
        flags.insert("EVENT_MN_MOTHLIGHT_CAKE_FOUND".to_owned());
        let found = cake(&flags);
        native(&found);
        assert!(found.body.join(" ").contains("RETURN TO MARNIE IN THE MAIN HALL"));
        assert!(!found.trip.expect("found").done);
        flags.insert("EVENT_MN_MOTHLIGHT_CAKE_REWARD".to_owned());
        let paid = cake(&flags);
        native(&paid);
        assert!(paid.trip.expect("reward").done);
        assert!(!paid.body.join(" ").contains("ITEM SLOT"));
    }

    #[test]
    fn print_order_notes_follow_given_mail_and_retryable_delivery() {
        let mut flags = BTreeSet::new();
        let index = TRIPS.iter().position(|trip| trip.title == "THE WRONG DOOR").unwrap();
        let initial: super::Trip = super::Trip::at(index, &flags, CURRENT);
        assert!(initial.clues.join(" ").contains("MILLSTONE EXCHANGE."));
        assert!(initial.clues.join(" ").contains("ASK FOR THE PRINT ORDER."));
        flags.insert("EVENT_MN_MP_PRINT_MAIL_GIVEN".to_owned());
        let transit: super::Trip = super::Trip::at(index, &flags, CURRENT);
        assert!(transit.clues.join(" ").contains("UPPER BRIDGE EAST: PRINT SHOP."));
        assert!(transit.clues.join(" ").contains("FLOWER MAIL + ROOM FOR 3 SUPER POTIONS."));
        assert!(transit.clues.join(" ").contains("ST PAUL FAIR ANNEX"));
        assert!(transit.clues.iter().all(|line| line.len() <= 24));
        assert!(!transit.completed(&flags, CURRENT));
        flags.insert("EVENT_MN_MP_PRINT_MAIL_DELIVERED".to_owned());
        let paid: super::Trip = super::Trip::at(index, &flags, CURRENT);
        assert!(paid.completed(&flags, CURRENT));
        assert!(paid.clues.join(" ").contains("YOU GOT 3 SUPER POTIONS."));
    }

    #[test]
    fn crooked_arrow_notes_follow_each_actual_observation() {
        let flags = BTreeSet::new();
        let index = TRIPS.iter().position(|trip| trip.title == "A CROOKED ARROW").unwrap();
        let initial: super::Trip = super::Trip::at(index, &flags, CURRENT);
        assert!(initial.clues.join(" ").contains("READ PINE, POND, PRAIRIE"));
        let observations = [
            "EVENT_MN_LAKE_OBSERVATION_01",
            "EVENT_MN_LAKE_OBSERVATION_02",
            "EVENT_MN_LAKE_OBSERVATION_03",
        ];
        for (missing, cue) in ["PINE EDGE", "WETLAND SIGN", "FLOWER PRAIRIE SIGN"].iter().enumerate() {
            let mut flags: BTreeSet<String> = observations.iter().enumerate()
                .filter(|(index, _)| *index != missing)
                .map(|(_, flag)| (*flag).to_owned()).collect();
            let trip: super::Trip = super::Trip::at(index, &flags, CURRENT);
            assert!(trip.clues.join(" ").contains(*cue), "{:?}", trip.clues);
            assert!(!trip.completed(&flags, CURRENT));
            assert!(trip.clues.iter().all(|line| line.len() <= 24));
            flags.insert(observations[missing].to_owned());
            let complete: super::Trip = super::Trip::at(index, &flags, CURRENT);
            assert!(complete.clues.join(" ").contains("FREE SLOT FOR MAX REPEL."));
            assert!(!complete.completed(&flags, CURRENT));
            flags.insert("EVENT_MN_LAKE_OBSERVATIONS_REWARDED".to_owned());
            let paid: super::Trip = super::Trip::at(index, &flags, CURRENT);
            assert!(paid.completed(&flags, CURRENT));
            assert!(paid.clues.join(" ").contains("YOU RECEIVED MAX REPEL."));
        }
    }

    #[test]
    fn first_steps_notes_follow_actual_parcel_and_optional_pipulse_offer() {
        let mut flags = BTreeSet::new();
        let index = TRIPS.iter().position(|trip| trip.title == "FIRST STEPS").unwrap();
        let initial: super::Trip = super::Trip::at(index, &flags, CURRENT);
        assert!(initial.clues.join(" ").contains("DELIVER THE FIRST PARCEL"));
        flags.insert("EVENT_MN_DELIVERED_ROCHESTER_PARCEL".to_owned());
        let offer: super::Trip = super::Trip::at(index, &flags, CURRENT);
        assert!(offer.clues.join(" ").contains("SW OF CLINIC"));
        assert!(offer.clues.join(" ").contains("SAY YES WITH ONE FREE PARTY SLOT."));
        assert!(!offer.completed(&flags, CURRENT));
        flags.insert("EVENT_MN_PIPULSE_COMPANION_RECEIVED".to_owned());
        let paid: super::Trip = super::Trip::at(index, &flags, CURRENT);
        assert!(paid.completed(&flags, CURRENT));
        assert!(paid.clues.join(" ").contains("PIPULSE JOINED YOUR TEAM"));
        for trip in [initial, offer, paid] {
            assert!(trip.clues.iter().all(|line| line.len() <= 24));
        }
    }

    #[test]
    fn mankato_garden_note_preserves_optional_evidence_and_report_receipt() {
        let mut flags = BTreeSet::new();
        let index = TRIPS.iter().position(|trip| trip.title == "THE GARDEN").unwrap();
        let first: super::Trip = super::Trip::at(index, &flags, CURRENT);
        assert!(first.clues.join(" ").contains("FACE IT FROM BELOW; A."));
        assert!(first.clues.join(" ").contains("OPTIONAL SURVEY CLUE."));
        flags.insert("EVENT_MN_PRAIRIE_NOTEBOOK".to_owned());
        let read: super::Trip = super::Trip::at(index, &flags, CURRENT);
        assert!(read.completed(&flags, CURRENT));
        assert!(read.clues.join(" ").contains("COMPARING EVIDENCE WITH OFFICER."));
        flags.insert("EVENT_MN_HEADWATERS_REPORT".to_owned());
        let filed: super::Trip = super::Trip::at(index, &flags, CURRENT);
        assert!(filed.clues.join(" ").contains("NOW BEEN FILED."));
        for trip in [first, read, filed] {
            assert!(trip.clues.iter().all(|line| line.len() <= 24));
        }
    }

    #[test]
    fn care_badge_remembers_an_early_rescue() {
        let mut flags = BTreeSet::from(["EVENT_MN_DELIVERED_ROCHESTER_PARCEL".to_owned()]);
        let page = |flags: &BTreeSet<String>| field_notes(flags, &[false; 8], CURRENT);
        assert!(page(&flags).body.join(" ").contains("LOST CONTACT"));
        flags.insert("EVENT_MN_ICE_CAPTIVE_RESCUED".into());
        let rescued = page(&flags);
        assert_eq!(rescued.heading, "THE CARE BADGE");
        let text = rescued.body.join(" ");
        assert!(text.contains("ELLIS") && text.contains("HOME"), "{text}");
        assert!(text.contains("ROCHESTER GYM"));
        native(&rescued);
    }

    #[test]
    fn ice_broadcast_notes_follow_the_alarm_through_the_works() {
        let pack = format!(
            "{CURRENT}+northstar-halls-v1+northstar-shores-v1+northstar-mille-lacs-basin-v1"
        );
        let mut badges = std::array::from_fn(|i| i < 6);
        let mut flags = BTreeSet::from([
            "EVENT_MN_HEADWATERS_REPORT".to_string(),
            "EVENT_MN_ICE_CAPTIVE_RESCUED".into(),
        ]);
        let gym = super::gym_circuit(&flags, &badges, &pack);
        assert!(gym.body[0].contains("ORLIS"));
        assert!(!gym.body.join(" ").contains("SHELTER"));
        assert_eq!(
            field_notes(&flags, &badges, &pack).heading,
            "THE SIGNED REPORT"
        );
        badges[6] = true;
        flags.insert("EVENT_MN_GYM_7_DEFEATED".into());
        flags.insert("EVENT_MN_DEPOT_FOREMAN_DEFEATED".into());
        flags.insert("EVENT_MN_DEPOT_CLEARED".into());
        assert_eq!(field_notes(&flags, &badges, &pack).heading, "THE TWO TIMES");
        for (receipt, heading) in [
            ("LIGHTHOUSE_SIGNAL", "THE NORTH SHORE"),
            ("RADIO_ICE_ALERT", "ST. PAUL UNION DEPOT"),
            ("RADIO_ICE_PASS", "THE CREW PASS"),
            ("RADIO_ICE_ROOK", "THE BREAKER"),
            ("RADIO_ICE_POWER", "UNION RADIO"),
            ("RADIO_ICE_GUARD", "THE WEST STAIRS"),
            ("RADIO_ICE_TECH", "THE THREE DECKS"),
            ("RADIO_ICE_FIRST", "SILENT TAPE"),
            ("RADIO_ICE_SECOND", "THE LAKE LINE"),
            ("RADIO_ICE_TUNED", "THE RECORDER"),
            ("RADIO_ICE_FEED", "THE MAIL YARD"),
            ("RADIO_ICE_TOKEN", "THE TRAIN TOKEN"),
            ("RADIO_ICE_TRAIN", "ACROSS THE TRACKS"),
            ("RADIO_ICE_BELL", "GO LIVE"),
            ("RADIO_ICE_CLEAR", "IVY'S CALL"),
            ("SURVEY_CHIEF_DEFEATED", "RESCUE BOAT"),
            ("BASIN_LATCH", "THE SHORT PADDLE"),
            ("ARC_LINK_SENT", "THE HATCH"),
            ("BASIN_GUARD", "THE LIFT WORKER"),
            ("BASIN_WORKER", "THE WEST GATE"),
            ("BASIN_DIVERTED", "SLACK WATER"),
            ("BASIN_RESCUE", "THE RESERVOIR"),
            ("BASIN_WATCH", "TWO SWITCHES"),
            ("BASIN_ISOLATED", "THE WEST LAMP"),
            ("BASIN_POWER", "THE DRAIN"),
            ("BASIN_DRAINED", "THE DOCKS"),
            ("BASIN_PONTOON", "THE NORTH PIER"),
            ("BASIN_EVAC", "THE MOTOR GATE"),
            ("BASIN_WEST", "THE OTHER CREEK"),
            ("BASIN_EAST", "THE CENTER BRIDGE"),
            ("BASIN_KEEPER", "THE OLD MARSH"),
            ("BASIN_REEDBED", "CLEAR WATER"),
            ("BASIN_LAKE", "BACK TO THE MOTOR"),
            ("BASIN_FOREMAN", "THE INTAKE"),
            ("INTAKE_FIRST_SEEN", "AT THE CONTROLS"),
            ("REED_BOUNDARY_DEFEATED", "THE DRIVE"),
            ("VERDIGRIM_DRILL_STOPPED", "THE SUMP"),
            ("VERDIGRIM_OUTLET_CLOSED", "CLEAN WATER"),
            ("SURVEY_RESTORED", "THE BOATS ARE BACK"),
        ] {
            flags.insert(format!("EVENT_MN_{receipt}"));
            let page = field_notes(&flags, &badges, &pack);
            native(&page);
            assert_eq!(page.heading, heading, "{receipt}");
            if receipt == "ARC_LINK_SENT" {
                assert!(page.body.join(" ").contains(
                    "STAIRS BEHIND PADDLE RACK TO B1 FREIGHT LANDING. BATTLE GRIT JUST AHEAD."
                ));
            }
        }
    }

    #[test]
    fn radio_field_notes_follow_real_exchange_lift_breaker_and_vault() {
        let pack = format!("{CURRENT}+northstar-mille-lacs-basin-v1");
        let badges = std::array::from_fn(|i| i < 7);
        let mut flags = BTreeSet::from(["EVENT_MN_LIGHTHOUSE_SIGNAL".into()]);
        for (receipt, heading, phrase) in [
            ("RADIO_ICE_ALERT", "ST. PAUL UNION DEPOT", "DEPOT WEST STAIRS TO B1. NW STAIR, LIFT A THEN B. BEAT PAX FOR CREW PASS."),
            ("RADIO_ICE_PASS", "THE CREW PASS", "SOUTHEAST RED SHUTTER. LIFT C TO EAST B2. BATTLE ROOK"),
            ("RADIO_ICE_ROOK", "THE BREAKER", "FACE NORTH AT BREAKER. PRESS A AND ANSWER YES."),
            ("RADIO_ICE_POWER", "UNION RADIO", "B2 NORTH-CENTER STAIR TO B3 VAULT. USE THE NORTH B4 STUDIO STAIR."),
            ("RADIO_ICE_GUARD", "THE WEST STAIRS", "DAX IS OUT OF THE WAY."),
        ] {
            flags.insert(format!("EVENT_MN_{receipt}"));
            let page = field_notes(&flags, &badges, &pack);
            native(&page);
            assert_eq!(page.heading, heading);
            assert!(page.body.join(" ").contains(phrase), "{page:?}");
        }
    }

    #[test]
    fn radio_field_notes_preserve_actual_studio_exit_and_token_return() {
        let pack = format!("{CURRENT}+northstar-mille-lacs-basin-v1");
        let badges = std::array::from_fn(|i| i < 7);
        let mut flags = BTreeSet::from(["EVENT_MN_LIGHTHOUSE_SIGNAL".into(), "EVENT_MN_RADIO_ICE_TUNED".into()]);
        let recorder = field_notes(&flags, &badges, &pack);
        native(&recorder);
        assert_eq!(recorder.heading, "THE RECORDER");
        assert!(recorder.body.join(" ").contains("NE STUDIO: RED REC TAG. FACE RECORDER FROM BELOW. PRESS A, YES TO SEND."));
        flags.insert("EVENT_MN_RADIO_ICE_FEED".into());
        let yard = field_notes(&flags, &badges, &pack);
        native(&yard);
        assert_eq!(yard.heading, "THE MAIL YARD");
        assert_eq!(yard.body[0], "SW STUDIO STAIR TO B4.");
        assert_eq!(yard.body[1], "NE MAIL YARD STAIR: B5.");
        assert!(yard.body.join(" ").contains("LIFT E. MOSS HAS TOKEN, EAST B7."));
        flags.insert("EVENT_MN_RADIO_ICE_TOKEN".into());
        let token = field_notes(&flags, &badges, &pack);
        native(&token);
        assert_eq!(token.heading, "THE TRAIN TOKEN");
        assert!(token.body.join(" ").contains("SE LIFT E BACK TO B6. LOWER SHORTCUT TO SW B5 STAIR."));
        assert!(token.body.join(" ").contains("RED SLOT, SOUTH PLATFORM."));
        flags.insert("EVENT_MN_RADIO_ICE_TRAIN".into());
        assert_eq!(field_notes(&flags, &badges, &pack).heading, "ACROSS THE TRACKS");
    }

    #[test]
    fn radio_field_notes_follow_real_uplink_pilot_and_gale_receipts() {
        let pack = format!("{CURRENT}+northstar-mille-lacs-basin-v1");
        let badges = std::array::from_fn(|i| i < 7);
        let mut flags = BTreeSet::from([
            "EVENT_MN_LIGHTHOUSE_SIGNAL".into(),
            "EVENT_MN_RADIO_ICE_TRAIN".into(),
        ]);
        let page = field_notes(&flags, &badges, &pack);
        native(&page);
        assert_eq!(page.heading, "ACROSS THE TRACKS");
        assert!(page.body.join(" ").contains("NORTH PLATFORM EAST TO NE B7"));
        assert!(page.body.join(" ").contains("B8 STAIR IS NORTH-CENTER."));
        flags.insert("EVENT_MN_RADIO_ICE_BELL".into());
        let page = field_notes(&flags, &badges, &pack);
        native(&page);
        assert_eq!(page.heading, "GO LIVE");
        assert!(page.body.join(" ").contains("B8 MIC NORTH OF BELL. FACE IT FROM BELOW, A. ANSWER YES TO GO LIVE."));
        flags.insert("EVENT_MN_RADIO_ICE_CLEAR".into());
        let page = field_notes(&flags, &badges, &pack);
        native(&page);
        assert_eq!(page.heading, "IVY'S CALL");
        assert!(page.body.join(" ").contains("PILOT WAITS JUST WEST OF DOOR."));
        assert!(page.body.join(" ").contains("GALE MEETS YOU ON ENTRY."));
        flags.insert("EVENT_MN_N2_GALE_RESCUE_HANDOFF".into());
        let page = field_notes(&flags, &badges, &pack);
        native(&page);
        assert_eq!(page.heading, "IVY'S CALL");
        assert!(page.body.join(" ").contains("NORTH FROM GRAND MARAIS. WEST TO ROUTE 12"));
        assert!(page.body.join(" ").contains("CEDAR ON EAST LAKE SHORE."));
        assert!(!page.body.join(" ").contains("PILOT"));
        flags.insert("EVENT_MN_SURVEY_CHIEF_DEFEATED".into());
        assert_eq!(field_notes(&flags, &badges, &pack).heading, "RESCUE BOAT");
    }

    #[test]
    fn harbor_restoration_note_follows_actual_cedar_shuttle_and_return_scene() {
        let pack = format!("{CURRENT}+northstar-shores-v1+northstar-mille-lacs-basin-v1");
        let mut badges = std::array::from_fn(|i| i < 7);
        let mut flags = BTreeSet::from(["EVENT_MN_SURVEY_RESTORED".into(), "EVENT_MN_ICE_CAPTIVE_RESCUED".into()]);
        let before = field_notes(&flags, &badges, &pack);
        native(&before);
        assert_eq!(before.heading, "THE BOATS ARE BACK");
        assert!(before.body.join(" ").contains("NW COUNTER: YES, DULUTH."));
        assert!(before.body.join(" ").contains("ENGINEER MEETS YOU THERE."));
        flags.insert("EVENT_MN_N2_HARBOR_RESTORED_SEEN".into());
        let after = field_notes(&flags, &badges, &pack);
        native(&after);
        assert_eq!(after.heading, "THE BOATS ARE BACK");
        assert!(after.body.join(" ").contains("NOREK REOPENED THE GYM. GYM WEST OF MAIN CENTER."));
        assert!(!after.body.join(" ").contains("CEDAR"));
        badges[7] = true;
        assert_eq!(field_notes(&flags, &badges, &pack).heading, "ROAD TO ELY");
    }

    #[test]
    fn basin_fork_notes_follow_both_float_orders_then_vale() {
        let pack = format!("{CURRENT}+northstar-mille-lacs-basin-v1");
        let badges = std::array::from_fn(|i| i < 7);
        let start: BTreeSet<String> = [
            "EVENT_MN_LIGHTHOUSE_SIGNAL",
            "EVENT_MN_RADIO_ICE_CLEAR",
            "EVENT_MN_ARC_LINK_SENT",
            "EVENT_MN_BASIN_EVAC",
        ].into_iter().map(str::to_owned).collect();
        let first = field_notes(&start, &badges, &pack);
        assert_eq!(first.heading, "THE MOTOR GATE");
        native(&first);
        assert!(first.body.join(" ").contains("NE LIFT TO B1 LANDING. FORK WEST OF THE MOTOR. WEST WHEEL, EAST LADDER. RAISE BOTH FLOATS."));
        for (side, remaining) in [("WEST", "FIND THE FISH LADDER."), ("EAST", "FIND THE BRASS WHEEL.")] {
            let mut flags = start.clone();
            flags.insert(format!("EVENT_MN_BASIN_{side}"));
            let other = field_notes(&flags, &badges, &pack);
            assert_eq!(other.heading, "THE OTHER CREEK");
            assert!(other.body.join(" ").contains(remaining));
            flags.insert(format!("EVENT_MN_BASIN_{}", if side == "WEST" { "EAST" } else { "WEST" }));
            let span = field_notes(&flags, &badges, &pack);
            assert_eq!(span.heading, "THE CENTER BRIDGE");
            native(&span);
            assert!(span.body.join(" ").contains("CROSS NORTH CENTER SPAN. BATTLE VALE AT THE LOCKS."));
            flags.insert("EVENT_MN_BASIN_KEEPER".into());
            let marsh = field_notes(&flags, &badges, &pack);
            assert_eq!(marsh.heading, "THE OLD MARSH");
        }
    }

    #[test]
    fn basin_field_notes_require_worker_valve_fish_then_wick() {
        let pack = format!("{CURRENT}+northstar-mille-lacs-basin-v1");
        let badges = std::array::from_fn(|i| i < 7);
        let mut flags = BTreeSet::from([
            "EVENT_MN_LIGHTHOUSE_SIGNAL".into(),
            "EVENT_MN_SURVEY_CHIEF_DEFEATED".into(),
            "EVENT_MN_ARC_LINK_SENT".into(),
            "EVENT_MN_RADIO_ICE_CLEAR".into(),
        ]);
        for (receipt, heading, phrase) in [
            ("BASIN_GUARD", "THE LIFT WORKER", "WORKER AT THE WEST LOCK"),
            ("BASIN_WORKER", "THE WEST GATE", "OPEN WEST PATH. FACE THE BRASS VALVE. PRESS A AND ANSWER YES."),
            ("BASIN_DIVERTED", "SLACK WATER", "WEST BASIN TO BARBELISK BELOW FALLS. FACE FISH, A, SAY YES."),
            ("BASIN_RESCUE", "THE RESERVOIR", "NW DAM STAIRS TO B2. BATTLE WICK FIRST."),
            ("BASIN_WATCH", "TWO SWITCHES", "1: E CUT"),
        ] {
            flags.insert(format!("EVENT_MN_{receipt}"));
            let page = field_notes(&flags, &badges, &pack);
            native(&page);
            assert_eq!(page.heading, heading);
            assert!(page.body.join(" ").contains(phrase), "{page:?}");
        }
    }

    #[test]
    fn basin_field_notes_name_actual_numbered_controls_and_shortcut() {
        let pack = format!("{CURRENT}+northstar-mille-lacs-basin-v1");
        let badges = std::array::from_fn(|i| i < 7);
        let mut flags = BTreeSet::from([
            "EVENT_MN_LIGHTHOUSE_SIGNAL".into(),
            "EVENT_MN_SURVEY_CHIEF_DEFEATED".into(),
            "EVENT_MN_ARC_LINK_SENT".into(),
            "EVENT_MN_RADIO_ICE_CLEAR".into(),
        ]);
        for (receipt, instruction) in [
            ("BASIN_WATCH", "1: E CUT"),
            ("BASIN_ISOLATED", "2: W START"),
            ("BASIN_POWER", "3: USE DRAIN"),
            ("BASIN_DRAINED", "4: USE WINCH"),
            ("BASIN_PONTOON", "SPEAK BEFORE THE NE LIFT."),
            ("BASIN_KEEPER", "FOLLOW WEST BANK NORTH."),
            ("BASIN_REEDBED", "CROSS NORTH OF VALE'S"),
            ("BASIN_LAKE", "USE LAKE PANEL AGAIN."),
        ] {
            flags.insert(format!("EVENT_MN_{receipt}"));
            let page = field_notes(&flags, &badges, &pack);
            native(&page);
            assert!(page.body.iter().any(|line| line.contains(instruction)), "{page:?}");
            if receipt == "BASIN_KEEPER" {
                assert_eq!(page.heading, "THE OLD MARSH");
                assert!(page.body.join(" ").contains(
                    "FOLLOW WEST BANK NORTH. FACE REEDS FROM BELOW. PRESS A, SAY YES FIRST."
                ));
            }
            if receipt == "BASIN_LAKE" {
                assert!(page.body.join(" ").contains(
                    "USE LAKE PANEL AGAIN. YES: B1 SERVICE LIFT. DEFEAT RUSK BY MOTOR."
                ));
            }
            if receipt == "BASIN_REEDBED" {
                // Native REEDS (41,9) and LAKE (57,11) share no east-west
                // passage at that latitude. Return south to the north side
                // of VALE's lock bridge before crossing to the east walkway.
                assert_eq!(
                    page.body,
                    [
                        "SOUTH ON WEST PATH.",
                        "CROSS NORTH OF VALE'S",
                        "BRIDGE. UP EAST WALK.",
                        "LAKE: FACE NORTH A, YES.",
                    ]
                );
            }
        }
    }

    #[test]
    fn ice_broadcast_notes_respect_old_passage_and_reset_switches() {
        let pack = format!("{CURRENT}+northstar-mille-lacs-basin-v1");
        let badges = std::array::from_fn(|i| i < 7);
        let mut flags = BTreeSet::from([
            "EVENT_MN_LIGHTHOUSE_SIGNAL".into(),
            "EVENT_MN_SURVEY_CHIEF_DEFEATED".into(),
            "EVENT_MN_ARC_LINK_SENT".into(),
        ]);
        let heading = |flags: &BTreeSet<String>| field_notes(flags, &badges, &pack).heading;
        assert_eq!(heading(&flags), "THE NORTH SHORE");
        assert_eq!(field_notes(&flags, &badges, CURRENT).heading, "THE INTAKE");
        for bypass in ["EVENT_MN_GYM_8_DEFEATED", "EVENT_MN_BASIN_BACKSTAIR"] {
            flags.insert(bypass.into());
            assert_eq!(heading(&flags), "THE INTAKE");
            flags.remove(bypass);
        }
        assert_eq!(field_notes(&flags, &[true; 8], &pack).heading, "THE INTAKE");
        flags.insert("EVENT_MN_INTAKE_FIRST_SEEN".into());
        assert_eq!(heading(&flags), "AT THE CONTROLS");
        flags.remove("EVENT_MN_INTAKE_FIRST_SEEN");
        flags.insert("EVENT_MN_RADIO_ICE_CLEAR".into());
        flags.insert("EVENT_MN_BASIN_WATCH".into());
        flags.insert("EVENT_MN_BASIN_ISOLATED".into());
        assert_eq!(heading(&flags), "THE WEST LAMP");
        flags.remove("EVENT_MN_BASIN_ISOLATED");
        assert_eq!(heading(&flags), "TWO SWITCHES");
    }

    #[test]
    fn badge_six_keeps_the_unclaimed_buoy_prize_visible() {
        let pack = format!("northstar-halls-v1+{BEACON}");
        let badges = std::array::from_fn(|i| i < 6);
        let page = |flags: &BTreeSet<String>| super::gym_circuit(flags, &badges, &pack);
        let mut flags: BTreeSet<_> = (1..=5)
            .map(|gym| format!("EVENT_MN_GYM_{gym}_TM_RECEIVED"))
            .collect();
        flags.insert("EVENT_MN_GYM_6_FLOAT_FOUND".into());
        assert!(page(&flags).body[1].contains("YOUR TM"));
        flags.insert("EVENT_MN_GYM_6_TM_RECEIVED".into());
        let pending = page(&flags);
        native(&pending);
        assert!(pending.body[1].contains("MAGNET"), "{pending:?}");
        assert!(pending.body[1].contains("BUOY"));
        assert!(pending.body[0].contains("ORLIS"));
        flags.insert("EVENT_MN_GYM_6_MAGNET".into());
        assert!(page(&flags).body[1].starts_with("TRAINERS"));
    }

    #[test]
    fn gym_notes_follow_the_first_vote_and_only_offer_an_unclaimed_magnet() {
        let pack = format!("northstar-halls-v1+{CURRENT}+{BEACON}");
        let votes = std::array::from_fn(|i| i < 3);
        let mut flags = BTreeSet::new();
        let card = |flags: &BTreeSet<String>| {
            let entry = super::gym_circuit(flags, &votes, &pack);
            native(&entry);
            entry.body[3].clone()
        };
        assert!(card(&flags).contains("FIRST VOTE"));
        flags.insert("EVENT_MN_GYM_4_TRAINER_2_DEFEATED".to_owned());
        assert_eq!(card(&flags), "ICE/STEEL OPENS.");
        flags.insert("EVENT_MN_GYM_4_TRAINER_1_DEFEATED".to_owned());
        assert_eq!(card(&flags), "BUG/STEEL OPENS.");
        flags.insert("EVENT_MN_GYM_4_WORKSHOP_FIRST".to_owned());
        assert_eq!(card(&flags), "ICE/STEEL OPENS.");
        for n in 1..=2 {
            flags.insert(format!("EVENT_MN_GYM_6_TRAINER_{n}_DEFEATED"));
        }
        let hint = |flags: &BTreeSet<String>, pack| course_hint(flags, 6, pack).expect("buoys")[1];
        assert_eq!(hint(&flags, &pack), "CHECK BOTH LIT BUOYS.");
        assert_eq!(hint(&flags, BEACON_V6), "ASK THE GUIDE TO HEAL.");
        for (event, expected) in [
            ("EAST_CALL", "CHECK THE WEST BUOY."),
            ("WEST_CALL", "PLAY THE CALL AT A BUOY."),
            ("FLOAT_FOUND", "MAGNET AT EITHER BUOY."),
            ("MAGNET", "ASK THE GUIDE TO HEAL."),
        ] {
            flags.insert(format!("EVENT_MN_GYM_6_{event}"));
            assert_eq!(hint(&flags, &pack), expected);
        }
    }

    #[test]
    fn mille_lacs_derby_notes_explain_real_bites_and_seasonal_holes() {
        let pack = format!("{CURRENT}+{}+northstar-mille-lacs-basin-v1", crystal_assets::northstar_friend::BEACON);
        let mut flags = BTreeSet::new();
        let start = (0..super::current::trip_count(&pack)).map(|i| Trip::at(i, &flags, &pack))
            .find(|trip| trip.title == "MILLE LACS DERBY").expect("actual derby");
        assert_eq!(start.clues[0], "DOT: SE LONG DOCK.");
        assert_eq!(start.clues[2], "PIER OR MARKED ICE HOLE.");
        assert!(start.clues.join(" ").contains("BITES COUNT, NO CATCH."));
        for flag in ["EVENT_MN_LAKE_DERBY", "EVENT_MN_LAKE_KEYPOUT", "EVENT_MN_LAKE_CRAPPELLER", "EVENT_MN_LAKE_PRIZE", "EVENT_MN_SURVEY_RESTORED"] {
            flags.insert(flag.to_owned());
        }
        let index=(0..super::current::trip_count(&pack)).find(|&i| Trip::at(i, &flags, &pack).title=="MILLE LACS DERBY").expect("actual derby index");
        let night = Trip::at(index, &flags, &pack);
        assert_eq!(night.clues[0], "AT NIGHT, USE SUPER ROD.");
        assert!(night.clues.join(" ").contains("MARKED ICE HOLE. NO CATCH NEEDED."));
        flags.insert("EVENT_MN_LAKE_LATCHUSK".into());
        let prize = Trip::at(index, &flags, &pack);
        assert!(prize.clues.join(" ").contains("KING'S ROCK"));
        flags.insert("EVENT_MN_LAKE_RIBBON".into());
        let done = Trip::at(index, &flags, &pack);
        assert!(done.clues.join(" ").contains("THREE BITES"));
        for page in [start, night, prize, done] {
            assert!(page.clues.iter().all(|line| line.len() <= 24), "{:?}",page.clues);
        }
    }

    #[test]
    fn granite_den_note_names_active_flash_and_researcher_consent() {
        let pack = format!("{CURRENT}+{}", crystal_assets::northstar_friend::BEACON);
        let mut flags = BTreeSet::new();
        let index = (0..super::current::trip_count(&pack)).find(|&i| Trip::at(i,&flags,&pack).title=="GRANITE DEN").expect("actual Granite Den trip");
        let start = Trip::at(index,&flags,&pack);
        assert_eq!(start.clues[0], "ROUTE 1 CAVE: GET FLASH.");
        assert_eq!(start.clues[1], "ROUTE 17 WEST: GRANITE.");
        assert!(start.clues.join(" ").contains("USE FLASH. EAST THEN N. ASK RESEARCHER, SAY YES."));
        flags.insert("EVENT_MN_GRANITE_STUDY".into());
        let retry = Trip::at(index,&flags,&pack);
        assert!(retry.clues.join(" ").contains("QUICK CLAW"));
        assert!(!retry.clues.join(" ").contains("USE FLASH"));
        flags.insert("EVENT_MN_GRANITE_CLAW".into());
        let done = Trip::at(index,&flags,&pack);
        assert!(done.clues.join(" ").contains("YOU A QUICK CLAW."));
        for page in [start,retry,done] {
            assert!(page.clues.iter().all(|line| line.len()<=24));
        }
    }

    #[test]
    fn leech_echo_notes_identify_real_approaches_in_either_order() {
        let pack = format!("{CURRENT}+{}", crystal_assets::northstar_friend::BEACON);
        let mut flags = BTreeSet::new();
        let index=(0..super::current::trip_count(&pack)).find(|&i| Trip::at(i,&flags,&pack).title=="LEECH LAKE LOOBIT").expect("actual Leech echo");
        let start=Trip::at(index,&flags,&pack);
        assert!(start.clues.join(" ").contains("NORTH BANK. LAND RIGHT OF LOOBIT. FACE WEST; PRESS A."));
        flags.insert("EVENT_MN_LOON_NORTH".into());
        let island=Trip::at(index,&flags,&pack);
        assert!(island.clues.join(" ").contains("LAND AT WEST BANK GAP. FACE ROCK EAST, PRESS A."));
        assert!(island.clues.join(" ").contains("DON'T JUMP DOWN LEDGE."));
        flags.insert("EVENT_MN_LOON_ISLAND".into());
        let answer=Trip::at(index,&flags,&pack);
        assert!(answer.clues.join(" ").contains("HOW MANY? RETURN TO ELLE AT LONG LEECH LAKE PIER."));
        let reverse= BTreeSet::from(["EVENT_MN_LOON_ISLAND".to_owned()]);
        let north=Trip::at(index,&reverse,&pack);
        assert_eq!(north.clues,start.clues);
        flags.insert("EVENT_MN_LOON_RETURN".into());
        let prize=Trip::at(index,&flags,&pack);
        assert!(prize.clues.join(" ").contains("BRIGHTPOWDER"));
        for page in [start,island,answer,north,prize] {
            assert!(page.clues.iter().all(|line| line.len()<=24));
        }
    }

    #[test]
    fn mill_bell_notes_name_actual_observations_and_finn_consent() {
        let pack = format!("{CURRENT}+{}", crystal_assets::northstar_friend::BEACON);
        let mut flags = BTreeSet::new();
        let index=(0..super::current::trip_count(&pack)).find(|&i| super::Trip::at(i,&flags,&pack).title=="THE MILL BELL").expect("actual Mill Bell trip");
        let west=super::Trip::at(index,&flags,&pack);
        assert!(west.clues.join(" ").contains("FACE BELL ROPE, PRESS A."));
        flags.insert("EVENT_MN_MILL_EAST".into());
        let west_after_east=super::Trip::at(index,&flags,&pack);
        assert_eq!(west_after_east.clues[3],"THEN RETURN TO MIRI.");
        flags.remove("EVENT_MN_MILL_EAST");
        flags.insert("EVENT_MN_MILL_WEST".into());
        let east=super::Trip::at(index,&flags,&pack);
        assert!(east.clues.join(" ").contains("FACE SACK AND PRESS A."));
        flags.insert("EVENT_MN_MILL_EAST".into());
        assert!(super::Trip::at(index,&flags,&pack).clues.join(" ").contains("TELL THE WOMAN"));
        for flag in ["EVENT_MN_MILL_BELL", "EVENT_MN_MILL_COAT", "EVENT_MN_SURVEY_RESTORED"] {flags.insert(flag.into());}
        let reunion=super::Trip::at(index,&flags,&pack);
        assert!(reunion.clues.join(" ").contains("TALK TO FINN, SAY YES."));
        flags.insert("EVENT_MN_MILL_HOME".into());
        assert!(super::Trip::at(index,&flags,&pack).clues.join(" ").contains("TWO RINGS"));
        for page in [west,west_after_east,east,reunion] {
            assert!(page.clues.iter().all(|line| line.len()<=24));
        }
    }

    #[test]
    fn prairie_lab_note_explains_actual_trays_and_wet_ditch_choice() {
        let pack = format!("{CURRENT}+{}", crystal_assets::northstar_friend::BEACON);
        let mut flags = BTreeSet::new();
        let index = (0..super::current::trip_count(&pack)).find(|&i| super::Trip::at(i,&flags,&pack).title=="THE PRAIRIE LAB").expect("actual Prairie Lab");
        let west=super::Trip::at(index,&flags,&pack);
        assert!(west.clues.join(" ").contains("FACE TRAY LEFT OF DOOR. PRESS A"));
        flags.insert("EVENT_MN_PRAIRIE_SAND".into());
        let east=super::Trip::at(index,&flags,&pack);
        assert!(east.clues.join(" ").contains("TRAY RIGHT OF THE DOOR. PRESS A"));
        flags.insert("EVENT_MN_PRAIRIE_MUD".into());
        let test=super::Trip::at(index,&flags,&pack);
        assert!(test.clues.join(" ").contains("TALK TO KIT IN THE LAB. ANSWER HIS QUESTION."));
        for flag in ["EVENT_MN_PRAIRIE_STUDY", "EVENT_MN_PRAIRIE_SEED", "EVENT_MN_SURVEY_RESTORED"] {flags.insert(flag.into());}
        let ditch=super::Trip::at(index,&flags,&pack);
        assert!(ditch.clues.join(" ").contains("READ THE SIGN SOUTHEAST OF THE MANKATO LAB. WHICH PLANT LIKES WET?"));
        assert!(!ditch.clues.join(" ").contains("MARIGOLD"));
        flags.insert("EVENT_MN_PRAIRIE_BLOOM".into());
        let prize=super::Trip::at(index,&flags,&pack);
        assert!(prize.clues.join(" ").contains("SUN STONE"));
        for page in [west,east,test,ditch,prize] {
            assert!(page.clues.iter().all(|line| line.len()<=24));
        }
    }

    #[test]
    fn encore_note_keeps_both_poster_choices_and_repeatable_puzzle() {
        let pack = format!("{CURRENT}+{}", crystal_assets::northstar_friend::BEACON);
        let mut flags = BTreeSet::new();
        let index=(0..super::current::trip_count(&pack)).find(|&i| super::Trip::at(i,&flags,&pack).title=="A PAINTED ENCORE").expect("actual Encore trip");
        let start=super::Trip::at(index,&flags,&pack);
        assert!(start.clues.join(" ").contains("ASK HOST TO PAINT. CHOOSE EITHER POSTER."));
        flags.insert("EVENT_MN_ENCORE_POSTER".into());
        for (sun, poster) in [(false,"GRAY RIVER"),(true,"COPPER SUN")] {
            if sun { flags.insert("EVENT_MN_ENCORE_SUN".into()); }
            let music=super::Trip::at(index,&flags,&pack);
            let clue=music.clues.join(" ");
            assert!(clue.contains(poster));
            assert!(clue.contains("ASK PIANIST. ECHO TUNE OR PLAY AGAIN."));
            assert!(!clue.contains("HIGH LOW") && !clue.contains("LOW HIGH"));
            assert!(music.clues.iter().all(|line| line.len()<=24));
        }
        flags.insert("EVENT_MN_ENCORE_PLAYED".into());
        assert!(super::Trip::at(index,&flags,&pack).clues.join(" ").contains("MYSTERYBERRY"));
        flags.insert("EVENT_MN_ENCORE_GIFT".into());
        assert!(super::Trip::at(index,&flags,&pack).clues.join(" ").contains("BAND"));
        assert!(start.clues.iter().all(|line| line.len()<=24));
    }

    #[test]
    fn boat_coop_note_names_actual_trace_menu_and_library_host() {
        let pack = format!("{CURRENT}+{}", crystal_assets::northstar_friend::BEACON);
        let mut flags = BTreeSet::new();
        let index=(0..super::current::trip_count(&pack)).find(|&i| super::Trip::at(i,&flags,&pack).title=="TWO LOST VOWELS").expect("actual rubbing quest");
        let start=super::Trip::at(index,&flags,&pack);
        assert!(start.clues.join(" ").contains("TALK TO HOST. CHOOSE TRACE THE NAME."));
        flags.insert("EVENT_MN_COOP_RUBBING".into());
        let match_name=super::Trip::at(index,&flags,&pack);
        assert!(match_name.clues.join(" ").contains("ASK LIBRARIAN TO MATCH RUBBING TO A BOAT NAME."));
        for answer in ["MIRROR", "MINNOW", "WILLOW"] {assert!(!match_name.clues.join(" ").contains(answer));}
        flags.insert("EVENT_MN_COOP_BOOK".into());
        let prize=super::Trip::at(index,&flags,&pack);
        assert!(prize.clues.join(" ").contains("ETHER"));
        flags.insert("EVENT_MN_COOP_GIFT".into());
        assert!(super::Trip::at(index,&flags,&pack).clues.join(" ").contains("CREW"));
        for page in [start,match_name,prize] {assert!(page.clues.iter().all(|line|line.len()<=24));}
    }

    #[test]
    fn cedar_rib_note_names_actual_apprentice_and_launch_host() {
        let pack = format!("{CURRENT}+{}", crystal_assets::northstar_friend::BEACON);
        let mut flags = BTreeSet::new();
        let index=(0..super::current::trip_count(&pack)).find(|&i| super::Trip::at(i,&flags,&pack).title=="A CEDAR RIB").expect("actual cedar rib quest");
        let builder=super::Trip::at(index,&flags,&pack);
        assert!(builder.clues.join(" ").contains("ASK APPRENTICE HOW TO BEND THE CEDAR RIB."));
        assert!(!builder.clues.join(" ").contains("STEAM"));
        flags.insert("EVENT_MN_CEDAR_RIB".into());
        let launch=super::Trip::at(index,&flags,&pack);
        assert!(launch.clues.join(" ").contains("HARBOR HOUSE: WEST OF HISTORY HOUSE."));
        assert!(launch.clues.join(" ").contains("ASK HOST WHERE TO LAUNCH THE CANOE. PICK A SITE."));
        assert!(!launch.clues.join(" ").contains("PUBLIC PIER"));
        flags.insert("EVENT_MN_CEDAR_LAUNCH".into());
        let prize=super::Trip::at(index,&flags,&pack);
        assert!(prize.clues.join(" ").contains("MAX REPEL"));
        flags.insert("EVENT_MN_CEDAR_GIFT".into());
        assert!(super::Trip::at(index,&flags,&pack).clues.join(" ").contains("HELD"));
        for page in [builder,launch,prize] {assert!(page.clues.iter().all(|line|line.len()<=24));}
    }

    #[test]
    fn beacon_routes_follow_the_player_in_either_order() {
        let pack = format!("{CURRENT}+{BEACON}");
        let badges = [true; 8];
        let mut flags = BTreeSet::from(["EVENT_MN_SURVEY_RESTORED".to_owned()]);
        let count = current::trip_count(&pack);
        let trip = |flags: &BTreeSet<String>, title: &str| {
            let entry = (0..count)
                .map(|offset| detours(flags, &badges, offset, &pack))
                .find(|page| page.heading == title)
                .expect("Beacon trip");
            native(&entry);
            entry
        };
        assert_eq!(count, current::trip_count(CURRENT) + 5);
        assert!(trip(&flags, "FAIR QUIZ").body[0].contains("ST. PAUL"));
        assert!(
            trip(&flags, "THE ICY STEP")
                .body
                .join(" ")
                .contains("PORTER")
        );
        assert_eq!(detours(&flags, &badges, 0, &pack).heading, "DEVIL'S KETTLE");
        flags.insert("EVENT_MN_DEVILS_KETTLE_CAUGHT".to_owned());
        assert_ne!(detours(&flags, &badges, 0, &pack).heading, "DEVIL'S KETTLE");
        assert!(trip(&flags, "DEVIL'S KETTLE").trip.expect("Kettle").done);
        flags.insert("EVENT_MN_GYM_7_DEFEATED".to_owned());
        for (first, next) in [("ITASCA", "MILLE LACS"), ("MILLE", "ITASCA")] {
            let mut visit = flags.clone();
            visit.insert(format!("EVENT_MN_CANOE_{first}"));
            let first_page = detours(&visit, &badges, 0, &pack);
            native(&first_page);
            assert!(first_page.body.join(" ").contains(next));
        }
        for (event, title, expected) in [
            ("CANOE_ITASCA", "TWO CARVINGS", "MILLE LACS"),
            ("CANOE_MILLE", "TWO CARVINGS", "SCOPE LENS"),
            ("CANOE_LENS", "TWO CARVINGS", "CRITICAL HITS"),
            ("CANOE_LENS", "TWO CARVINGS", "NOTES UNDER EACH BOW"),
            ("GRANITE_STUDY", "GRANITE DEN", "ITEM SLOT"),
            ("GRANITE_CLAW", "GRANITE DEN", "QUICK CLAW"),
            ("LAKE_DERBY", "MILLE LACS DERBY", "ROUTE 3"),
            ("LAKE_CRAPPELLER", "MILLE LACS DERBY", "GOOD ROD"),
            ("LAKE_KEYPOUT", "MILLE LACS DERBY", "FOCUS BAND"),
            ("LOON_NORTH", "LEECH LAKE LOOBIT", "ISLAND"),
            ("LOON_ISLAND", "LEECH LAKE LOOBIT", "ELLE"),
            ("LOON_RETURN", "LEECH LAKE LOOBIT", "BRIGHTPOWDER"),
        ] {
            flags.insert(format!("EVENT_MN_{event}"));
            assert!(
                trip(&flags, title).body.join(" ").contains(expected),
                "{event}"
            );
        }
    }

    #[test]
    fn journal_respects_the_ranger_badge_and_the_remaining_garden_trainer() {
        let mut flags: BTreeSet<_> = [
            "DELIVERED_ROCHESTER_PARCEL",
            "ICE_CAPTIVE_RESCUED",
            "DISPATCH_NOTE",
            "COURIER_DEFEATED",
            "REED_STPAUL_DEFEATED",
            "DEEP_BORE_MANIFEST_READ",
            "REED_WORKER_RELEASED",
            "GYM_7_TRAINER_1_DEFEATED",
            "GYM_7_TRAINER_2_DEFEATED",
        ]
        .iter()
        .map(|flag| format!("EVENT_MN_{flag}"))
        .collect();
        let mut badges = std::array::from_fn(|i| i < 5);
        let next = field_notes(&flags, &badges, CURRENT);
        native(&next);
        assert_eq!(next.heading, "THE LAKE BADGE");
        badges[5] = true;
        assert_eq!(field_notes(&flags, &badges, CURRENT).heading, "TWO REPORTS");
        badges[5] = false;
        flags.insert("EVENT_MN_HEADWATERS_READING".to_owned());
        assert_eq!(field_notes(&flags, &badges, CURRENT).heading, "TWO LAKES");
        let hint = course_hint(&flags, 7, BEACON)
            .expect("garden hint")
            .join(" ");
        assert!(hint.contains("BRINDEL") && hint.contains("WEST") && !hint.contains("NORTH"));
    }

    #[test]
    fn fair_passport_is_a_local_insert_and_wraps_both_ways() {
        use Section::{Detours, Gyms, Mail, Passport, Trail};

        let new = "minnesota+northstar-grandstand-v1+realtime-clock+player-customization";
        for map in [
            "MnStateFairgrounds",
            "MnFairBarn",
            "MnFairDairy",
            "MnFairGrandstand",
        ] {
            assert_eq!(Section::first(new, map), Passport);
            for marker in [
                BEACON_V2, BEACON_V3, BEACON_V4, BEACON_V5, BEACON_V6, BEACON,
            ] {
                let beacon = format!("{CURRENT}+{marker}+realtime-clock+player-customization");
                assert_eq!(Section::first(&beacon, map), Passport, "{marker} {map}");
            }
            assert_eq!(Section::first("minnesota+northstar-beacon-v1", map), Trail);
            assert_eq!(
                Section::first("minnesota+northstar-keepsakes-v1", map),
                Trail
            );
            assert_eq!(
                Section::first("minnesota+northstar-grandstand-v10", map),
                Trail
            );
        }
        for map in ["MnR05C00R02", "MnStPaulFairQuizPavilion", "MnWinonaHome1F"] {
            assert_eq!(Section::first(new, map), Trail);
        }
        let pages = [Passport, Trail, Gyms, Mail, Detours(0)];
        for sequence in [&pages[..], &pages[1..]] {
            let first = sequence[0];
            for (i, page) in sequence.iter().enumerate() {
                let next = sequence[(i + 1) % sequence.len()];
                assert_eq!(page.next(first, new), next);
                assert_eq!(next.previous(first, new), *page);
            }
            assert_eq!(Detours(3).next(first, new), first);
        }
    }

    #[test]
    fn fair_passport_progress() {
        for mask in 0u8..8 {
            let mut flags = BTreeSet::new();
            for (i, (_, flag)) in FAIR_STOPS.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    flags.insert((*flag).to_owned());
                }
            }
            let page = passport(&flags);
            native(&page);
            assert_eq!(page.heading, format!("STAMPS {}/3", mask.count_ones()));
            assert_eq!(page.body[0].contains("CLAIM"), mask == 7);
            for (i, line) in page.lines()[2..5].iter().enumerate() {
                assert_eq!(line.ends_with("STAMPED"), mask & (1 << i) != 0);
            }
        }

        let flags = BTreeSet::from(["EVENT_MN_FAIR_CHORUS".to_owned()]);
        assert!(
            passport(&flags)
                .lines()
                .join(" ")
                .contains("FIDDLER ON THE LEFT")
        );
        let mut flags = BTreeSet::new();
        for (stage, additions, expected) in [
            ("open", &[][..], "MEET BOTH"),
            ("half", &["DAIRY_STAMP", "FIDDLE"], "CHOIR ON THE RIGHT"),
            (
                "ready",
                &["BARN_STAMP", "MIDWAY_STAMP", "CHORUS"],
                "ASK THE HOST",
            ),
            ("encore", &["PRIZE_CLAIMED", "ENCORE"], "REPLAY"),
        ] {
            flags.extend(additions.iter().map(|s| format!("EVENT_MN_FAIR_{s}")));
            let page = passport(&flags);
            native(&page);
            let text = page.lines().join(" ");
            assert!(text.contains(expected), "{text}");
            assert_eq!(text.contains("POSTCARD"), stage == "encore");
            if let Some(dir) = std::env::var_os("CRYSTAL_GRANDSTAND_CAPTURE") {
                image::save_buffer(
                    PathBuf::from(dir).join(format!("passport-{stage}.png")),
                    &page.render(),
                    160,
                    144,
                    image::ColorType::Rgba8,
                )
                .expect("write the optional native passport frame");
            }
        }
    }

    #[test]
    fn journal_all_mail_subsets_and_pending_rewards_fit() {
        for mask in 0u8..32 {
            let mut flags = BTreeSet::new();
            for (i, stop) in ["WINONA", "ST_PAUL", "ST_CLOUD", "STAPLES", "DETROIT_LAKES"]
                .iter()
                .enumerate()
            {
                if mask & (1 << i) != 0 {
                    flags.insert(format!("EVENT_MN_LAST_POST_{stop}"));
                }
            }
            for gift in [
                "",
                "EVENT_MN_LAST_POST_BALLS",
                "EVENT_MN_LAST_POST_DELIVERED",
            ] {
                flags.insert(gift.to_owned());
                let page = mail(&flags);
                native(&page);
                assert_eq!(
                    page.marks.iter().filter(|&&v| v).count(),
                    mask.count_ones() as usize
                );
            }
        }
    }

    #[test]
    fn hall_directions_keep_the_field_test_and_follow_shore_wins() {
        const PACK: &str = "mn+northstar-friend-v1+northstar-halls-v1+realtime-clock";
        let mut flags = BTreeSet::from([
            "EVENT_MN_R01_PARCEL_RECEIVED".into(),
            "EVENT_MN_DELIVERED_ROCHESTER_PARCEL".into(),
            "EVENT_MN_GYM_1_TRAINER_1_DEFEATED".into(),
        ]);
        let first = super::gym_circuit(&flags, &[false; 8], PACK);
        assert_eq!(first.body[2], "FIELD TEST ON ROUTE 1");
        assert!(first.circuit.is_some());
        let badges = std::array::from_fn(|i| i < 5);
        let beach = super::gym_circuit(&flags, &badges, PACK);
        assert_eq!(beach.body[2], "WIN ON BOTH SHORES.");
        flags.insert("EVENT_MN_GYM_6_TRAINER_2_DEFEATED".into());
        let west = super::gym_circuit(&flags, &badges, PACK);
        assert_eq!(west.body[2], "FIND LORLA IN THE WEST.");
        flags.insert("EVENT_MN_GYM_6_TRAINER_1_DEFEATED".into());
        let open = super::gym_circuit(&flags, &badges, PACK);
        assert_eq!(open.body[2], "WADE NORTH TO SIVREN.");
        native(&open);
    }

    #[test]
    fn mine_directions_change_with_either_valve() {
        let haul = "EVENT_MN_IRON_HAUL_PRESSURE_OFF".to_owned();
        let vent = "EVENT_MN_IRON_VENT_PRESSURE_OFF".to_owned();
        for (flags, expected) in [
            (BTreeSet::new(), "MINE EAST SHAFT: APPROACH N TO HAULAGE. NW TO SUMP. SUMP WEST BANK NORTH."),
            (BTreeSet::from([vent.clone()]), "NORTHWEST SHAFT"),
            (BTreeSet::from([haul.clone()]), "EAST TO VENT"),
            (BTreeSet::from([haul, vent]), "EAST SUMP"),
        ] {
            let page = super::mine(&flags);
            native(&page);
            assert!(page.body.join(" ").contains(expected));
        }
    }

    #[test]
    fn mine_notes_follow_reeds_yielded_aisle_to_motor_and_finn() {
        let mut flags = BTreeSet::from(["EVENT_MN_DRILL_FEED_ISOLATED".to_owned()]);
        let before = super::mine(&flags);
        native(&before);
        assert!(before.body.join(" ").contains("PUMP GALLERY: NE SHAFT TO DRILL CORE."));
        assert!(before.body.join(" ").contains("BATTLE REED INSIDE. THEN STOP THE DRIVE."));
        flags.insert("EVENT_MN_REED_MINE_DEFEATED".to_owned());
        let after = super::mine(&flags);
        native(&after);
        assert_eq!(after.heading, "THE DRILL CORE");
        assert!(after.body.join(" ").contains("GO SOUTH AROUND THE MACHINERY"));
        assert!(after.body.join(" ").contains("NORTH UP THE EAST AISLE"));
        assert!(after.body.join(" ").contains("DRILL MOTOR: NE CORNER"));
        flags.insert("EVENT_MN_DRILL_STOPPED".to_owned());
        let done = super::mine(&flags);
        native(&done);
        assert_eq!(done.heading, "THE EMPTY CASE");
        assert!(done.body.join(" ").contains("FINN HAS THE METER"));
    }

    #[test]
    fn polish_alternatives_follow_actual_lessons_and_buoys() {
        let mut flags = BTreeSet::new();
        let pack = format!(
            "{}+{}",
            super::BEACON,
            crystal_assets::northstar_friend::POLISH
        );
        for (gym, event, phrase) in [
            (6, "", "EITHER SHORE"),
            (6, "TRAINER_2_DEFEATED", "BOTH BUOYS"),
            (6, "FLOAT_FOUND", "SIVREN"),
            (4, "TRAINER_1_DEFEATED", "SOLVE STAR"),
            (4, "STAR_SOLVED", "BRANNIC"),
            (7, "TRAINER_1_DEFEATED", "ELVREN"),
            (7, "TRAINER_2_DEFEATED", "SOLVE SUN"),
            (7, "GARDEN_SOLVED", "ORLIS"),
        ] {
            if !event.is_empty() {
                flags.insert(format!("EVENT_MN_GYM_{gym}_{event}"));
            }
            let lines = super::course_hint(&flags, gym, &pack).expect("course");
            assert!(lines.join(" ").contains(phrase), "{lines:?}");
            assert!(lines.iter().all(|line| line.len() <= 25), "{lines:?}");
        }
    }

    #[test]
    fn gym_circuit_marks_trainers_and_rematches_independently() {
        let badges = [true; 8];
        let mut flags = BTreeSet::from(["EVENT_MN_LEAGUE_CHAMPION".to_owned()]);
        let journal = |flags: &BTreeSet<String>| {
            let page = super::gym_circuit(flags, &badges, "northstar-halls-v1");
            native(&page);
            page
        };
        assert!(journal(&flags).body[1].contains("YOUR TM"));
        for gym in 1..=8 {
            flags.insert(format!("EVENT_MN_GYM_{gym}_TM_RECEIVED"));
            flags.insert(format!("EVENT_MN_GYM_{gym}_REMATCH_WON"));
            flags.insert(format!("EVENT_MN_GYM_{gym}_REMATCH_GIFT"));
            for n in 1..=if gym < 7 { 2 } else { 3 } {
                flags.insert(format!("EVENT_MN_GYM_{gym}_TRAINER_{n}_DEFEATED"));
            }
        }
        assert!(journal(&flags).body[3].contains("LEFTOVERS"));
        flags.remove("EVENT_MN_GYM_6_REMATCH_GIFT");
        let pending = journal(&flags);
        assert!(pending.body[2].contains("GIFT"));
        assert_eq!(pending.body[3], "GYM 6 / BRAINERD");
        flags.insert("EVENT_MN_GYM_6_REMATCH_GIFT".into());
        flags.insert("EVENT_MN_REMATCH_CIRCUIT_PRIZE".into());
        let complete = journal(&flags);
        assert_eq!(complete.body[2], "ALL EIGHT STARS!");
        assert_eq!(complete.body[1], "TRAINERS 18/18  STARS 8/8");
        assert!(
            complete
                .lines()
                .iter()
                .any(|line| line == "GYM 8 TRAINERS +++ STAR")
        );
        flags.remove("EVENT_MN_GYM_8_TRAINER_3_DEFEATED");
        let missing = journal(&flags);
        assert_eq!(missing.body[3], "GYM 8 / DULUTH");
        assert_ne!(complete.render(), missing.render());
        flags.remove("EVENT_MN_GYM_6_REMATCH_WON");
        let rematch = journal(&flags);
        assert_eq!(rematch.body[1], "TRAINERS 17/18  STARS 7/8");
        assert_eq!(rematch.body[3], "GYM 6 / BRAINERD");
        if let Some(dir) = std::env::var_os("CRYSTAL_GYM_CAPTURE") {
            let first = super::gym_circuit(&BTreeSet::new(), &[false; 8], "northstar-halls-v1");
            for (name, page) in [
                ("first", first),
                ("rematch", rematch),
                ("complete", complete),
            ] {
                image::save_buffer(
                    PathBuf::from(&dir).join(format!("circuit-{name}.png")),
                    &page.render(),
                    160,
                    144,
                    image::ColorType::Rgba8,
                )
                .expect("write optional Gym Circuit frame");
            }
        }
    }

    #[test]
    fn gym_hints_follow_the_switches_and_remaining_trainers() {
        for (relay, expected) in [("EAST", "LOW LANE"), ("WEST", "LOW FAN EAST")] {
            let flags = BTreeSet::from([
                "EVENT_MN_GYM_5_TRAINER_1_DEFEATED".into(),
                format!("EVENT_MN_GYM_5_V2_RELAY_{relay}"),
            ]);
            let lines = course_hint(&flags, 5, BEACON).expect("relay directions");
            assert!(lines[0].contains(expected));
            assert!(lines.iter().all(|line| line.len() <= 25));
        }
        for gym in 1..=8 {
            for mask in 0..16 {
                let mut flags = BTreeSet::from(["EVENT_MN_DELIVERED_ROCHESTER_PARCEL".into()]);
                for (i, suffix) in [
                    "TRAINER_1_DEFEATED",
                    "TRAINER_2_DEFEATED",
                    "V2_WEST_FEED_ON",
                    "V2_EAST_FEED_ON",
                ]
                .into_iter()
                .enumerate()
                {
                    if mask & (1 << i) != 0 {
                        flags.insert(format!("EVENT_MN_GYM_{gym}_{suffix}"));
                    }
                }
                if let Some(lines) = course_hint(&flags, gym, BEACON) {
                    assert!(lines.iter().all(|s| s.len() <= 25), "{lines:?}");
                    if gym == 6 {
                        let key = match mask & 3 {
                            0 => "BOTH",
                            1 => "BRAVEL",
                            2 => "LORLA",
                            _ => "SIVREN",
                        };
                        assert!(lines[0].contains(key));
                    }
                    if gym == 3 && mask == 11 {
                        assert!(lines[0].contains("WEST POWER OFF"));
                    }
                }
            }
        }
    }

    #[test]
    fn ivys_delivery_and_josies_field_test_have_independent_pages() {
        let badges = [false; 8];
        let pack = crystal_assets::northstar_friend::MANIFEST;
        let mut flags = BTreeSet::from([
            "EVENT_MN_STARTER_RECEIVED".to_owned(),
            "EVENT_MN_R01_PARCEL_RECEIVED".to_owned(),
        ]);
        for visit in crystal_assets::northstar_friend::STOPS.iter().take(3) {
            let task = super::field_notes(&flags, &badges, pack);
            native(&task);
            assert!(
                task.body
                    .join(" ")
                    .contains("DID HER RIVER DROP AT DAWN TOO?")
            );
            assert!(task.body.join(" ").contains("ROCHESTER CLINIC"));
            let test = super::friend::page(&flags, 0, pack);
            native(&test);
            assert_ne!(task.heading, test.heading);
            flags.insert("EVENT_MN_DELIVERED_ROCHESTER_PARCEL".into());
            assert_eq!(
                super::field_notes(&flags, &badges, pack).heading,
                test.heading
            );
            assert_eq!(
                super::field_notes(&flags, &badges, "older").heading,
                "THE CARE BADGE"
            );
            flags.remove("EVENT_MN_DELIVERED_ROCHESTER_PARCEL");
            flags.insert(visit.done.into());
        }
        assert_eq!(
            super::field_notes(&flags, &badges, pack).heading,
            "IVY'S ENVELOPE"
        );
        flags.insert("EVENT_MN_DELIVERED_ROCHESTER_PARCEL".into());
        let badge = super::field_notes(&flags, &badges, pack);
        native(&badge);
        assert_eq!(badge.heading, "THE CARE BADGE");
    }

    #[test]
    fn champion_reed_note_preserves_optional_battle_consent_and_receipt() {
        let badges = [true; 8];
        let mut flags = BTreeSet::from([
            "EVENT_MN_LEAGUE_CHAMPION".to_owned(),
            "EVENT_MN_WINONA_CHAMPION_SUPPER".to_owned(),
        ]);
        let page = super::trail(&flags, &badges, true);
        native(&page);
        assert_eq!(page.heading, "ONE MORE TICKET");
        assert!(page.body.join(" ").contains("REED: LOWER RIGHT CORNER. OPTIONAL REMATCH. TALK, SAY YES WHEN READY."));
        flags.insert("EVENT_MN_REED_CHAMPION_DEFEATED".to_owned());
        let after = super::trail(&flags, &badges, true);
        native(&after);
        assert_eq!(after.heading, "CHAMPION");
        assert!(!after.body.join(" ").contains("REMATCH. TALK"));
    }

    #[test]
    fn journal_adapts_to_incomplete_badges_and_evidence_out_of_order() {
        let mut flags = BTreeSet::new();
        let mut badges = [false; 8];
        for i in 0..8 {
            let page = gyms(&flags, &badges);
            native(&page);
            // The live snapshot supplies the actual team level.
            assert!(!page.body[0].contains("LV."));
            flags.insert("EVENT_MN_DELIVERED_ROCHESTER_PARCEL".into());
            badges[i] = true;
        }
        native(&gyms(&flags, &badges));
        for (milestone, expected) in [
            ("HEADWATERS_READING", "AN INDEPENDENT DATE"),
            ("HEADWATERS_REPORT", "IRON RANGE"),
            ("DEPOT_FOREMAN_DEFEATED", "DOWN THE SHAFT"),
            ("DRILL_STOPPED", "THE EMPTY CASE"),
            ("MINE_INSTRUMENT_RECOVERED", "A METER FOR TWO"),
            ("DEPOT_CLEARED", "THE TWO TIMES"),
            ("LIGHTHOUSE_SIGNAL", "IVY'S CALL"),
            ("SURVEY_CHIEF_DEFEATED", "OPEN THE LINK"),
            ("ARC_LINK_SENT", "THE INTAKE"),
            ("REED_BOUNDARY_DEFEATED", "THE DRIVE"),
            ("VERDIGRIM_DRILL_STOPPED", "THE SUMP"),
            ("VERDIGRIM_OUTLET_CLOSED", "CLEAN WATER"),
            ("SURVEY_RESTORED", "ROAD TO ELY"),
            ("LEAGUE_CHAMPION", "THE LONG WAY HOME"),
        ] {
            flags.insert(format!("EVENT_MN_{milestone}"));
            let entry = trail(&flags, &badges, false);
            assert_eq!(entry.heading, expected);
            native(&entry);
            if milestone == "MINE_INSTRUMENT_RECOVERED" {
                assert!(entry.body.join(" ").contains("ROUTE 9 E: GRAND RAPIDS. SURVEY DEPOT E OF CLINIC"));
                assert!(entry.body.join(" ").contains("ENTER WITH FINN'S METER. OR ASK TECH IN MIDDLE."));
            }
            if milestone == "HEADWATERS_REPORT" {
                assert_eq!(
                    trail(&flags, &[false; 8], false).heading,
                    "THE SIGNED REPORT"
                );
            }
        }
    }

    #[test]
    fn journal_every_optional_stop_is_browsable_before_and_after_awards() {
        let mut flags = BTreeSet::new();
        for done in [false, true] {
            if done {
                flags.extend(TRIPS.iter().filter_map(|trip| trip.flag).map(str::to_owned));
            }
            let mut found = BTreeSet::new();
            for offset in 0..TRIPS.len() {
                let entry = detours(&flags, &[done; 8], offset, "");
                native(&entry);
                let super::TripPosition {
                    number,
                    total,
                    done: marked,
                } = entry.trip.expect("trip number");
                assert_eq!(total, TRIPS.len());
                assert_eq!(marked, done && TRIPS[number - 1].flag.is_some());
                assert!(found.insert(number));
            }
        }
        assert_eq!(
            Section::Detours(0).browse(-1, ""),
            Some(Section::Detours(TRIPS.len() - 1))
        );
        assert_eq!(
            Section::Detours(TRIPS.len() - 1).browse(1, ""),
            Some(Section::Detours(0))
        );
    }

    #[test]
    fn current_early_comparison_keeps_the_missing_witness_in_view() {
        let mut flags = BTreeSet::from([
            "EVENT_MN_DELIVERED_ROCHESTER_PARCEL".to_owned(),
            "EVENT_MN_HEADWATERS_READING".to_owned(),
            "EVENT_MN_SURVEY_PROVEN".to_owned(),
        ]);
        assert_eq!(
            field_notes(&flags, &[false; 8], CURRENT).heading,
            "THE CARE BADGE"
        );
        let badges = [true; 8];
        assert_eq!(
            field_notes(&flags, &badges, "northstar-daybreak-v1").heading,
            "AN INDEPENDENT DATE"
        );
        for (heading, milestone) in [
            ("WHERE IS ELLIS?", "EVENT_MN_REED_JOINED_ICE"),
            ("THE CARGO FEED", "EVENT_MN_ICE_CARGO_FEED_OFF"),
            ("BEHIND DISPATCH", "EVENT_MN_ICE_HQ_CARD_RECEIVED"),
            ("THE RELAY", "EVENT_MN_ICE_HOLDING_POWER_OFF"),
            ("NO POWER", "EVENT_MN_ICE_CAPTIVE_RESCUED"),
            ("A BROKEN RING", "EVENT_MN_DISPATCH_NOTE"),
            ("THE RING STAMP", "EVENT_MN_COURIER_DEFEATED"),
            ("UNION DEPOT", "EVENT_MN_REED_STPAUL_DEFEATED"),
            ("MINA'S DATE", "EVENT_MN_DEEP_BORE_MANIFEST_READ"),
            ("WHO WAS ON THE LIFT?", "EVENT_MN_REED_WORKER_RELEASED"),
            ("THE LAST SIGNATURE", "EVENT_MN_HEADWATERS_REPORT"),
        ] {
            let page = field_notes(&flags, &badges, CURRENT);
            native(&page);
            assert_eq!(page.heading, heading);
            if heading == "THE CARGO FEED" {
                assert!(page.body.join(" ").contains(
                    "PAST THE CARGO GUARD TO SOUTHEAST BREAKER. FACE IT: A, SAY YES."
                ));
            }
            if heading == "THE RING STAMP" {
                assert!(page.body.join(" ").contains(
                    "ENTER NW UNION DEPOT. COURIER SEES YOUR SKETCH. WIN HIS BATTLE FOR LEAD."
                ));
            }
            if heading == "A BROKEN RING" {
                // The captive has been freed, but the authenticated desk
                // copy at (9,11) is still outstanding. Home dialogue only
                // redirects to Rail Dispatch; it does not grant the flag.
                assert!(!flags.contains("EVENT_MN_DISPATCH_NOTE"));
                assert_eq!(
                    page.body,
                    [
                        "RETURN TO RAIL DISPATCH.",
                        "READ ELLIS'S DESK LEFT",
                        "OF THE ENTRANCE AISLE.",
                        "COPY THE SPLIT O STAMP.",
                    ]
                );
            }
            flags.insert(milestone.to_owned());
        }
        let iron = field_notes(&flags, &badges, CURRENT);
        native(&iron);
        assert_eq!(iron.heading, "IRON RANGE");
        assert!(iron.body.join(" ").contains("ROUTE 9 EAST OF BEMIDJI. MINE PAST TIMBER CREEK."));
        assert!(iron.body.join(" ").contains("PINE BADGE AND REPORT. BATTLE FOREMAN INSIDE."));
        flags.remove("EVENT_MN_HEADWATERS_REPORT");
        flags.remove("EVENT_MN_SURVEY_PROVEN");
        let compare = field_notes(&flags, &badges, CURRENT);
        native(&compare);
        assert!(compare.body.join(" ").contains("ASK FOR HELP"));
        flags.insert("EVENT_MN_PRAIRIE_NOTEBOOK".to_owned());
        let copy = field_notes(&flags, &badges, CURRENT);
        native(&copy);
        assert!(copy.body.join(" ").contains("MANKATO COPY"));
        flags.remove("EVENT_MN_HEADWATERS_READING");
        assert_eq!(field_notes(&flags, &badges, CURRENT).heading, "TWO REPORTS");
        flags.insert("EVENT_MN_BRAINERD_REPORT".to_owned());
        assert_eq!(
            field_notes(&flags, &badges, CURRENT).heading,
            "AT THE HEADWATERS"
        );
    }

    #[test]
    fn current_field_note_matches_mandatory_st_cloud_arrival() {
        let badges = std::array::from_fn(|i| i < 4);
        let mut flags = BTreeSet::from([
            "EVENT_MN_DELIVERED_ROCHESTER_PARCEL".to_owned(),
            "EVENT_MN_ICE_CAPTIVE_RESCUED".into(),
            "EVENT_MN_DISPATCH_NOTE".into(),
            "EVENT_MN_COURIER_DEFEATED".into(),
            "EVENT_MN_REED_STPAUL_DEFEATED".into(),
            "EVENT_MN_DEEP_BORE_MANIFEST_READ".into(),
        ]);
        let pack = format!("{CURRENT}+northstar-mille-lacs-basin-v1");
        let page = field_notes(&flags, &badges, &pack);
        native(&page);
        assert_eq!(page.heading, "WHO WAS ON THE LIFT?");
        assert_eq!(page.body[0], "ROUTE 4 W TO MINNEAPOLIS.");
        assert_eq!(page.body[1], "ROUTE 5 N TO ST. CLOUD.");
        assert!(page.body.join(" ").contains("SERA MEETS YOU ON ENTRY."));
        assert!(page.body.join(" ").contains("WEST OF THE STATION."));
        // The mandatory town approach grants the worker receipt and sends
        // the radio warning. Progress immediately to the next badge.
        flags.insert("EVENT_MN_REED_WORKER_RELEASED".into());
        flags.insert("EVENT_MN_SERA_RADIO_SENT".into());
        let next = field_notes(&flags, &badges, &pack);
        native(&next);
        assert_eq!(next.heading, "THE WIND BADGE");
        assert!(next.body.join(" ").contains("SAVEN"));
    }

    #[test]
    fn current_eighth_badge_notes_use_real_split_rock_shore_pass() {
        let pack = format!("{CURRENT}+{}", crystal_assets::northstar_friend::SHORES);
        let mut flags = BTreeSet::from([
            "EVENT_MN_ICE_CAPTIVE_RESCUED".to_owned(),
            "EVENT_MN_SURVEY_RESTORED".into(),
        ]);
        let page = field_notes(&flags, &[true; 8], &pack);
        native(&page);
        assert_eq!(page.heading, "ROAD TO ELY");
        assert!(page.body.join(" ").contains("ROUTE 11 NORTH OF DULUTH."));
        assert!(page.body.join(" ").contains("SPLIT ROCK: WEST PAST CLINIC TO ELY SHORE PASS."));
        assert!(page.body.join(" ").contains("LEAGUE IN TOWN SQUARE."));
        assert!(!page.body.join(" ").contains("ROUTE 13"));
        // Keep prior edition guidance and the actual active League run
        // authoritative, rather than sending an enrolled player outside.
        let old = field_notes(&flags, &[true; 8], CURRENT);
        assert_eq!(old.heading, "ROAD TO ELY");
        assert!(old.body.join(" ").contains("ROUTE 13"));
        flags.insert("EVENT_MN_LEAGUE_RUN_ACTIVE".into());
        assert_eq!(field_notes(&flags, &[true; 8], &pack).heading, "ELY LEAGUE");
    }

    #[test]
    fn current_prior_reports_and_league_runs_remain_valid() {
        let mut flags = BTreeSet::from(["EVENT_MN_HEADWATERS_REPORT".to_owned()]);
        let heading = |flags: &BTreeSet<String>| field_notes(flags, &[true; 8], CURRENT).heading;
        assert_eq!(heading(&flags), "IRON RANGE");
        flags.insert("EVENT_MN_SURVEY_RESTORED".to_owned());
        assert_eq!(heading(&flags), "WHERE IS ELLIS?");
        flags.insert("EVENT_MN_ICE_CAPTIVE_RESCUED".to_owned());
        assert_eq!(heading(&flags), "ROAD TO ELY");
        flags.remove("EVENT_MN_ICE_CAPTIVE_RESCUED");
        flags.insert("EVENT_MN_LEAGUE_RUN_ACTIVE".to_owned());
        assert_eq!(heading(&flags), "ELY LEAGUE");
        flags.remove("EVENT_MN_LEAGUE_RUN_ACTIVE");
        flags.insert("EVENT_MN_LEAGUE_CHAMPION".to_owned());
        assert_eq!(heading(&flags), "THE LONG WAY HOME");
    }

    #[test]
    fn current_shelter_never_sends_the_player_to_find_a_skipper() {
        let mut flags = BTreeSet::new();
        for (event, heading) in [
            ("LIGHTHOUSE_SIGNAL", "IVY NEEDS HELP"),
            ("SURVEY_CHIEF_DEFEATED", "RESCUE BOAT"),
            ("ARC_LINK_SENT", "THE INTAKE"),
            ("REED_BOUNDARY_DEFEATED", "THE DRIVE"),
        ] {
            flags.insert(format!("EVENT_MN_{event}"));
            let page = field_notes(&flags, &[true; 8], CURRENT);
            assert_eq!(page.heading, heading);
            native(&page);
            if let Some(dir) = std::env::var_os("CRYSTAL_RESCUE_CAPTURE") {
                std::fs::create_dir_all(&dir).expect("journal capture directory");
                image::save_buffer(
                    PathBuf::from(dir).join(format!("journal-{event}.png")),
                    &page.render(),
                    160,
                    144,
                    image::ColorType::Rgba8,
                )
                .expect("save the shelter directions");
            }
        }
    }

    fn current_trip(flags: &BTreeSet<String>, title: &str) -> Entry {
        let entry = (0..current::trip_count(CURRENT))
            .map(|offset| detours(flags, &[false; 8], offset, CURRENT))
            .find(|page| page.heading == title)
            .expect("trip in Current journal");
        native(&entry);
        assert!(entry.heading.len() <= 19, "must clear DONE stamp");
        entry
    }

    #[test]
    fn current_warning_records_the_reply_and_preserves_older_station_directions() {
        let mut flags = BTreeSet::from(["EVENT_MN_REED_WORKER_RELEASED".to_owned()]);
        let older = "northstar-daybreak-v1";
        let manual = (0..TRIPS.len())
            .map(|offset| detours(&flags, &[false; 8], offset, older))
            .find(|entry| entry.heading == "A CALL FOR SERA")
            .expect("original station directions");
        assert!(manual.body.join(" ").contains("CLERK TO RADIO NELL"));
        let first = current_trip(
            &BTreeSet::from(["EVENT_MN_DEEP_BORE_MANIFEST_READ".to_owned()]),
            "SERA'S WARNING",
        );
        assert!(first.body.join(" ").contains("SERA MEETS YOU ON ENTRY TO ST. CLOUD."));
        assert!(first.body.join(" ").contains("WEST OF THE STATION."));
        assert!(!first.trip.expect("awaiting Sera").done);
        for milestone in ["EVENT_MN_REED_WORKER_RELEASED", "EVENT_MN_SERA_RADIO_SENT"] {
            flags.insert(milestone.into());
            let visit = current_trip(&flags, "SERA'S WARNING");
            let directions = visit.body.join(" ");
            assert!(directions.contains("SERA OUTSIDE OR THE CLERK INSIDE"));
            assert!(!visit.trip.expect("unfinished warning").done);
        }
        flags.insert("EVENT_MN_SERA_RADIO_REPORTED".into());
        let done = current_trip(&flags, "SERA'S WARNING");
        assert!(done.trip.expect("warning complete").done);
        assert!(done.body.join(" ").contains("SERA HEARD HER REPLY"));
    }

    #[test]
    fn current_trip_navigation_wraps_and_renders_each_page_once() {
        let pack = format!("northstar-daybreak-v1+{CURRENT}+realtime-clock");
        assert_eq!(current::trip_count("northstar-current-v10"), TRIPS.len());
        let count = current::trip_count(&pack);
        assert_eq!(count, TRIPS.len() + 5);
        assert_eq!(
            Section::Detours(0).browse(-1, &pack),
            Some(Section::Detours(count - 1))
        );
        assert_eq!(
            Section::Detours(count - 1).browse(1, &pack),
            Some(Section::Detours(0))
        );
        let mut found = BTreeSet::new();
        for offset in 0..count {
            let entry = detours(&BTreeSet::new(), &[false; 8], offset, &pack);
            native(&entry);
            let trip = entry.trip.expect("trip number");
            assert_eq!(trip.total, count);
            assert!(
                entry
                    .lines()
                    .contains(&format!("UP/DOWN {}/{count}", trip.number))
            );
            assert!(entry.lines().iter().any(|line| line.contains("A INDEX")));
            assert!(found.insert(entry.heading));
        }
    }

    #[test]
    fn current_clues_and_pack_full_retries_follow_local_progress() {
        type ClueSteps<'a> = &'a [(&'a str, &'a str)];
        let scenarios: &[(&str, ClueSteps<'_>)] = &[
            (
                "THE PRAIRIE LAB",
                &[
                    ("EVENT_MN_PRAIRIE_MUD", "LEFT"),
                    ("EVENT_MN_PRAIRIE_SAND", "TAGS"),
                    ("EVENT_MN_PRAIRIE_STUDY", "MIRACLE SEED"),
                    ("EVENT_MN_PRAIRIE_SEED", "DITCH IS STILL DRY"),
                    ("EVENT_MN_SURVEY_RESTORED", "WHICH PLANT LIKES WET?"),
                    ("EVENT_MN_PRAIRIE_BLOOM", "SUN STONE"),
                    ("EVENT_MN_PRAIRIE_STONE", "IN BLOOM"),
                ],
            ),
            (
                "LEECH LAKE LOOBIT",
                &[
                    ("EVENT_MN_LOON_ISLAND", "NORTH BANK"),
                    ("EVENT_MN_LOON_NORTH", "HOW MANY"),
                    ("EVENT_MN_LOON_RETURN", "MYSTIC WATER"),
                    ("EVENT_MN_LOON_CHARM", "AN ECHO"),
                ],
            ),
            (
                "THE MILL BELL",
                &[
                    ("EVENT_MN_MILL_EAST", "WEST"),
                    ("EVENT_MN_MILL_WEST", "TELL THE WOMAN"),
                    ("EVENT_MN_MILL_BELL", "METAL COAT"),
                    ("EVENT_MN_MILL_COAT", "FLOWING AGAIN"),
                    ("EVENT_MN_SURVEY_RESTORED", "FINN IS HOME"),
                    ("EVENT_MN_MILL_HOME", "TWO RINGS"),
                ],
            ),
            (
                "MILLE LACS DERBY",
                &[
                    ("EVENT_MN_LAKE_DERBY", "GOOD ROD"),
                    ("EVENT_MN_LAKE_KEYPOUT", "SUPER ROD"),
                    ("EVENT_MN_LAKE_CRAPPELLER", "MYSTIC WATER"),
                    ("EVENT_MN_LAKE_PRIZE", "WATER RISES"),
                    ("EVENT_MN_SURVEY_RESTORED", "NIGHT"),
                    ("EVENT_MN_LAKE_LATCHUSK", "KING'S ROCK"),
                    ("EVENT_MN_LAKE_RIBBON", "THREE BITES"),
                ],
            ),
            (
                "CASEY ON THE ROAD",
                &[
                    ("EVENT_MN_CASEY_HILL", "BRAINERD"),
                    ("EVENT_MN_GYM_4_DEFEATED", "BRAINERD"),
                    ("EVENT_MN_GYM_7_DEFEATED", "GRAND MARAIS"),
                    ("EVENT_MN_GRAND_MARAIS_SIGNAL", "WHISTLE"),
                    ("EVENT_MN_SURVEY_RESTORED", "LEAGUE"),
                    ("EVENT_MN_LEAGUE_CHAMPION", "FIRST LAP"),
                    ("EVENT_MN_ELY_CHEER", "ELY CHEERED"),
                ],
            ),
            (
                "SERA'S WARNING",
                &[
                    ("EVENT_MN_DEEP_BORE_MANIFEST_READ", "STAND WITH SERA"),
                    ("EVENT_MN_REED_WORKER_RELEASED", "SERA OUTSIDE OR"),
                    ("EVENT_MN_SERA_RADIO_SENT", "NELL ANSWERED"),
                    ("EVENT_MN_SERA_RADIO_REPORTED", "SERA HEARD HER REPLY"),
                ],
            ),
        ];
        for &(title, steps) in scenarios {
            let mut flags = BTreeSet::new();
            for (index, &(event, clue)) in steps.iter().enumerate() {
                flags.insert(event.to_owned());
                let entry = current_trip(&flags, title);
                assert!(entry.body.join(" ").contains(clue), "{entry:?}");
                assert_eq!(
                    entry.trip.expect("trip number").done,
                    index + 1 == steps.len()
                );
            }
        }
        for (title, first, second) in [
            ("THE PRAIRIE LAB", "EVENT_MN_PRAIRIE_SAND", "RIGHT"),
            ("THE MILL BELL", "EVENT_MN_MILL_WEST", "EAST"),
            ("LEECH LAKE LOOBIT", "EVENT_MN_LOON_NORTH", "ISLAND"),
        ] {
            let entry = current_trip(&BTreeSet::from([first.to_owned()]), title);
            assert!(entry.body.join(" ").contains(second));
        }
        for event in ["EVENT_MN_DRILL_STOPPED", "EVENT_MN_SURVEY_RESTORED"] {
            let entry = current_trip(&BTreeSet::from([event.to_owned()]), "SERA'S WARNING");
            assert!(entry.trip.expect("trip number").done);
        }
    }

    #[test]
    fn browsing_side_trips_cannot_reveal_future_contacts_or_the_pumps() {
        let flags = BTreeSet::from(["EVENT_MN_REED_STPAUL_DEFEATED".to_owned()]);
        let radio = current_trip(&flags, "STATION RADIO").body.join(" ");
        assert!(!radio.contains("SERA") && !radio.contains("NELL"));
        let road = current_trip(&flags, "ON THE ROAD").body.join(" ");
        assert!(!road.contains("CASEY"));

        let mut garden = BTreeSet::from([
            "EVENT_MN_PRAIRIE_SAND".to_owned(),
            "EVENT_MN_PRAIRIE_MUD".to_owned(),
            "EVENT_MN_PRAIRIE_STUDY".to_owned(),
            "EVENT_MN_PRAIRIE_SEED".to_owned(),
        ]);
        let clue = |flags: &BTreeSet<String>| current_trip(flags, "THE PRAIRIE LAB").body.join(" ");
        let dry = clue(&garden);
        assert!(dry.contains("DITCH") && !dry.contains("PUMP") && !dry.contains("BOUNDARY"));
        garden.insert("EVENT_MN_LIGHTHOUSE_SIGNAL".to_owned());
        assert!(clue(&garden).contains("BOUNDARY WATERS"));
        garden.insert("EVENT_MN_SURVEY_RESTORED".to_owned());
        assert!(clue(&garden).contains("PLANT BOTH POTS"));
    }
}
