//! Native-size ink and sky bands for the notebook leaves.
//! Every stroke is authored in LCD pixels. This screen never samples world art.

#[path = "afterglow_canvas.rs"]
mod games;
#[path = "afterglow_guide.rs"]
mod guide;
#[path = "northstar_journal_lakes.rs"]
mod lakes;
#[path = "northstar_journal_midway.rs"]
mod midway;
#[path = "northstar_journal_photos.rs"]
mod photos;
#[path = "afterglow_sky.rs"]
mod sky;

use super::{Entry, Landscape, Section, TRIPS_PER_PAGE, trails};

type Ink = [u8; 3];
const NAVY: Ink = [24, 39, 67];
const BLUE: Ink = [37, 69, 90];
const PAPER: Ink = [252, 244, 213];
const OCHRE: Ink = [255, 195, 91];
const RUST: Ink = [146, 52, 39];
const CORAL: Ink = [228, 92, 69];
const MINT: Ink = [121, 218, 191];

struct Canvas(Vec<u8>);

/// Field menus use the full 160 × 41 strip. The Fly thumbnail centers on
/// the subject, keeping both the roof of a tower and a low canoe in frame.
pub(in crate::bevy_shell) struct Panorama {
    pub(in crate::bevy_shell) pixels: Vec<u8>,
    pub(in crate::bevy_shell) focus: (usize, usize),
}

pub(in crate::bevy_shell) fn panorama(landmark: &str) -> Panorama {
    let view = match landmark.strip_prefix("LANDMARK_MN_").unwrap_or(landmark) {
        "WINONA" | "WINONA_STATION" | "DRIFTLESS" | "RIVER_VALLEY" | "RIVER_BLUFFS" => {
            Landscape::Bluffs
        }
        "PRAIRIE_FARM" | "MANKATO" | "PRAIRIE_FOREST_LINK" | "RED_RIVER_PRAIRIE" | "MOORHEAD" => {
            Landscape::Farm
        }
        "ST_PAUL" | "MINNEAPOLIS" | "TWIN_CITIES" | "ROCHESTER" | "ST_CLOUD" => Landscape::City,
        "DULUTH" | "GRAND_MARAIS" | "NORTH_SHORE" | "MARAIS_GATE" | "SHORE_GATE"
        | "SPLIT_ROCK_CLINIC" => Landscape::Harbor,
        "IRON_RANGE" | "IRON_RANGE_DESCENT" | "GRAND_RAPIDS" | "ELY" => Landscape::Mine,
        "CENTRAL_LAKES" | "BRAINERD" | "STAPLES_JUNCTION" => Landscape::Rail,
        "GUNFLINT"
        | "BORDER_PINES"
        | "VOYAGEURS_BORDER_LOOP"
        | "BOUNDARY_WATERS"
        | "INTERNATIONAL_FALLS"
        | "LEAGUE_APPROACH"
        | "VOYAGEURS_ICE"
        | "BOUNDARY_BASECAMP"
        | "BOUNDARY_SAFARI" => Landscape::Stars,
        _ => Landscape::Pines,
    };
    let mut lcd = Canvas(vec![0; 57 * 640]);
    lcd.landscape(view);
    lcd.0.drain(..16 * 640);
    let focus = match view {
        Landscape::Bluffs => (89, 9),
        Landscape::Pines | Landscape::Stars => (72, 9),
        Landscape::City => (90, 1),
        Landscape::Mine => (96, 1),
        Landscape::Rail => (104, 7),
        _ => (107, 1),
    };
    Panorama {
        pixels: lcd.0,
        focus,
    }
}

pub(super) fn render(entry: &Entry) -> Vec<u8> {
    let mut lcd = Canvas(vec![0; 160 * 144 * 4]);
    if let Section::Midway(game) = entry.section {
        lcd.game(game, &entry.marks);
        return lcd.0;
    }
    lcd.rect(0, 0, 160, 144, PAPER);
    if let Landscape::Lakes { player } = entry.view {
        lcd.lakes(&entry.marks, player);
    } else {
        lcd.landscape(entry.view);
    }
    if let Some(records) = &entry.circuit {
        lcd.gym_pennants(records, &entry.marks);
    }
    lcd.rect(0, 0, 160, 15, NAVY);
    lcd.rect(0, 15, 160, 1, OCHRE);
    lcd.label(6, 4, entry.section.title(), PAPER);
    if !matches!(entry.section, Section::Waters(_)) {
        lcd.rect(0, 57, 160, 2, NAVY);
    }
    match entry.section {
        Section::Waters(_) => {
            lcd.label(100, 4, &entry.heading, OCHRE);
            lcd.rect(0, 74, 160, 2, NAVY);
        }
        Section::Passport => lcd.stamp_strip(entry),
        Section::Trails(index) => {
            let counter = format!("^v LEAF {:02}/{}", index + 1, trails::PAGES);
            lcd.label(80, 4, &counter, MINT);
            lcd.trail_stamps(entry, index);
            lcd.subtitle(&entry.heading);
        }
        Section::Midway(_) => unreachable!("midway games use the entire page"),
        Section::Evidence(index) => {
            lcd.label(90, 4, &format!("^v CLUE {}/6", index + 1), MINT);
            lcd.subtitle(&entry.heading);
        }
        Section::Trail | Section::Hint(_) | Section::Gyms | Section::Mail => {
            if let Some(next) = entry.next_label() {
                let label = format!("{next} >");
                let x = 154 - label.len() as i32 * 6;
                lcd.rect(x - 3, 2, 160 - x, 11, BLUE);
                lcd.label(x, 4, &label, MINT);
            }
            lcd.subtitle(&entry.heading);
        }
        Section::Photos(index) => {
            if (1..=6).contains(&index) && entry.marks.get(index - 1) == Some(&true) {
                photos::draw(&mut lcd, index);
            }
            let status = entry.photo_status(index);
            let label = if index == 0 {
                format!("^v ALBUM {status}")
            } else {
                format!("^v {status}")
            };
            lcd.label(154 - label.len() as i32 * 6, 4, &label, OCHRE);
            lcd.subtitle(&entry.heading);
        }
        Section::Detours(_) => {
            lcd.rect(100, 2, 55, 12, OCHRE);
            lcd.label(107, 4, "A INDEX", NAVY);
            lcd.subtitle(&entry.heading);
        }
        Section::TripIndex { cursor, .. } => {
            lcd.trip_index(entry, cursor);
            return lcd.0;
        }
    }
    for (i, text) in entry.body.iter().enumerate() {
        let accent = matches!(
            entry.section,
            Section::Gyms | Section::Passport | Section::Waters(_)
        ) && i == 1;
        let (x, y) = if entry.section == Section::Passport {
            (80 - text.len() as i32 * 3, [82, 95, 106, 117][i])
        } else {
            (6, 80 + 11 * i as i32)
        };
        let ink = match entry.section {
            Section::Trails(index) => match trails::results(&entry.marks, index) {
                Some(results) if results[i] => [19, 100, 84],
                Some(_) => BLUE,
                None if i == 1 => RUST,
                None => NAVY,
            },
            _ if accent => RUST,
            _ => NAVY,
        };
        lcd.label(x, y, text, ink);
    }
    lcd.rect(0, 128, 160, 16, NAVY);
    lcd.label(6, 133, "< >", OCHRE);
    let position = entry.page_label();
    lcd.label(30, 133, &position, PAPER);
    lcd.label(116, 133, "B", OCHRE);
    lcd.label(128, 133, "BACK", PAPER);
    if entry.destination.is_some() {
        lcd.label(61, 133, "SEL MAP", MINT);
    }
    if let Some(level) = entry.hint {
        lcd.rect(44, 44, 72, 12, NAVY);
        lcd.label(47, 46, &format!("^v HINT {level}/2"), MINT);
    }
    if matches!(entry.section, Section::Waters(_)) {
        lcd.label(61, 133, "^v CAMPS", MINT);
        return lcd.0;
    }
    if let Some(trip) = entry.trip {
        if entry.destination.is_some() {
            lcd.rect(55, 44, 59, 12, NAVY);
        }
        lcd.label(
            59,
            if entry.destination.is_some() { 46 } else { 133 },
            &format!("^v {:02}/{}", trip.number, trip.total),
            MINT,
        );
        if trip.done {
            lcd.rect(124, 61, 30, 12, BLUE);
            lcd.label(127, 64, "DONE", MINT);
        }
    }
    if entry.section == Section::Passport {
        if entry.marks.len() > super::FAIR_STOPS.len() {
            lcd.rect(0, 128, 160, 16, NAVY);
            lcd.label(4, 133, "^ MAP", MINT);
            lcd.label(42, 133, "v GAMES", OCHRE);
            lcd.label(92, 133, &format!("<> {position}"), PAPER);
            lcd.label(149, 133, "B", OCHRE);
        } else {
            lcd.label(67, 133, "A", OCHRE);
            lcd.label(79, 133, "NEXT", PAPER);
        }
        return lcd.0;
    }
    // Gym pennants already display each badge and trainer win.
    if entry.circuit.is_some() && entry.destination.is_some() {
        return lcd.0;
    }
    if entry.destination.is_some() && !entry.marks.is_empty() {
        lcd.rect(54, 46, 52, 11, NAVY);
    }
    let mark_y = if entry.destination.is_some() { 49 } else { 134 };
    let n = entry.marks.len() as i32;
    for (i, &marked) in entry.marks.iter().enumerate() {
        let x = 83 - n * 3 + (i as i32 * 6);
        lcd.rect(x, mark_y, 5, 5, if marked { MINT } else { [110, 129, 149] });
        if !marked {
            lcd.rect(x + 1, mark_y + 1, 3, 3, NAVY);
        }
    }
    lcd.0
}

impl Canvas {
    fn trip_index(&mut self, entry: &Entry, cursor: usize) {
        self.label(110, 4, &format!("< {} >", entry.heading), OCHRE);
        let start = cursor / TRIPS_PER_PAGE * TRIPS_PER_PAGE;
        for (row, (title, &done)) in entry.body.iter().zip(&entry.marks).enumerate() {
            let index = start + row;
            let y = 64 + 17 * row as i32;
            let active = cursor == index;
            if active {
                self.rect(0, y - 4, 160, 16, BLUE);
                self.rect(0, y - 4, 3, 16, OCHRE);
            }
            let number = format!("{:02}", index + 1);
            self.label(6, y, &number, if active { OCHRE } else { RUST });
            self.label(24, y, title, if active { PAPER } else { NAVY });
            if done {
                self.label(130, y, "DONE", if active { MINT } else { BLUE });
            }
        }
        self.rect(0, 128, 160, 16, NAVY);
        self.label(6, 133, "^v MOVE", MINT);
        self.label(66, 133, "A OPEN", OCHRE);
        self.label(118, 133, "B BACK", PAPER);
    }

    fn gym_pennants(&mut self, records: &[super::GymRecord; 8], badges: &[bool]) {
        // Nine-pixel silhouettes in badge order. The small lamps below each
        // emblem correspond to the trainers in that hall, including guests
        // the player can pass without battling.
        const CRESTS: [[u16; 9]; 8] = [
            [198, 495, 511, 495, 455, 238, 124, 56, 16],
            [16, 146, 84, 56, 146, 84, 56, 16, 16],
            [28, 56, 112, 254, 60, 24, 48, 96, 64],
            [16, 56, 124, 254, 0, 170, 170, 170, 511],
            [0, 63, 124, 240, 159, 248, 192, 128, 0],
            [16, 48, 116, 246, 16, 511, 254, 0, 198],
            [16, 56, 124, 56, 254, 124, 511, 16, 16],
            [16, 146, 84, 56, 511, 56, 84, 146, 16],
        ];
        for (i, record) in records.iter().enumerate() {
            let x = 13 + 19 * i as i32;
            let edge = if badges[i] { OCHRE } else { BLUE };
            let ink = if badges[i] { PAPER } else { [111, 139, 156] };
            self.rect(x - 8, 23, 17, 22, edge);
            self.rect(x - 7, 24, 15, 20, NAVY);
            for j in 0..4 {
                self.rect(x - 7 + 2 * j, 45 + j, 15 - 4 * j, 1, edge);
            }
            for (row, bits) in CRESTS[i].iter().enumerate() {
                for col in 0..9 {
                    if bits & (256 >> col) != 0 {
                        self.rect(x - 4 + col, 26 + row as i32, 1, 1, ink);
                    }
                }
            }
            for (index, won) in record.trainers.iter().enumerate() {
                let dx = x + 5 * index as i32 - if record.trainers.len() == 3 { 6 } else { 4 };
                self.rect(dx, 38, 3, 4, if *won { MINT } else { BLUE });
                if !won {
                    self.rect(dx + 1, 39, 1, 2, NAVY);
                }
            }
            if record.rematch {
                for (row, width) in [1, 3, 7, 5, 3, 5].into_iter().enumerate() {
                    self.rect(x - width / 2, 17 + row as i32, width, 1, NAVY);
                    self.rect(x - width / 2, 16 + row as i32, width, 1, OCHRE);
                }
            }
        }
    }

    fn trail_stamps(&mut self, entry: &Entry, selected: usize) {
        // Two rows of brass-rimmed route shields. A punched point and an
        // inverted numeral distinguish earned stamps even without color.
        if selected < trails::PATHS {
            self.rect(0, 16, 160, 30, BLUE);
            for (i, &won) in entry.marks[..trails::PATHS].iter().enumerate() {
                let x = 5 + (i % 10) as i32 * 15;
                let y = 18 + (i / 10) as i32 * 14;
                let rim = if i == selected {
                    OCHRE
                } else if won {
                    MINT
                } else {
                    [93, 121, 136]
                };
                self.rect(x, y, 14, 11, rim);
                if won {
                    self.rect(x + 3, y + 11, 8, 1, rim);
                    self.rect(x + 5, y + 12, 4, 1, rim);
                } else {
                    self.rect(x + 1, y + 1, 12, 9, NAVY);
                }
                let ink = if won { NAVY } else { PAPER };
                self.label(x + 1, y + 2, &format!("{:02}", i + 1), ink);
                if i == selected {
                    self.rect(x, y - 1, 14, 2, OCHRE);
                    self.rect(x, y + 10, 14, 2, OCHRE);
                    self.rect(x + 4, y + 12, 6, 1, OCHRE);
                }
            }
        }
        self.rect(0, 46, 160, 11, NAVY);
        let status = trails::tally(&entry.marks);
        self.label(80 - 3 * status.len() as i32, 48, &status, OCHRE);
    }

    fn subtitle(&mut self, heading: &str) {
        self.label(6, 64, heading, RUST);
        self.rect(6, 74, 148, 1, [215, 183, 137]);
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        for row in y.max(0)..(y + h).min((self.0.len() / 640) as i32) {
            for col in x.max(0)..(x + w).min(160) {
                let i = ((row * 160 + col) * 4) as usize;
                self.0[i..i + 4].copy_from_slice(&[ink[0], ink[1], ink[2], 255]);
            }
        }
    }

    fn label(&mut self, x: i32, y: i32, text: &str, color: Ink) {
        debug_assert!(
            text.is_ascii() && x + text.len() as i32 * 6 <= 160,
            "{text}"
        );
        for (i, c) in text.bytes().enumerate() {
            for (r, bits) in glyph(c).into_iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) != 0 {
                        self.rect(x + i as i32 * 6 + col, y + r as i32, 1, 1, color);
                    }
                }
            }
        }
    }

    fn fir(&mut self, x: i32, y: i32, h: i32, ink: Ink) {
        self.rect(x, y - h, 1, h, ink);
        for step in 2..h - 1 {
            let w = (step + step % 4 * 2) / 5;
            self.rect(x - w, y - h + step, 2 * w + 1, 1, ink);
        }
    }

    fn landscape(&mut self, view: Landscape) {
        use Landscape::{Bluffs, City, Farm, Harbor, Midway, Mine, Pines, Rail, Stars};
        let (sky, haze, edge, water, sun) = match view {
            Landscape::Lakes { .. } => return,
            Midway { encore: false } => (
                [119, 96, 158],
                [250, 154, 109],
                [119, 69, 102],
                [92, 58, 93],
                104,
            ),
            Midway { encore: true } => {
                ([43, 44, 93], [81, 66, 126], [59, 46, 97], [39, 42, 80], 104)
            }
            Farm => (
                [103, 175, 193],
                [255, 212, 133],
                [115, 146, 104],
                [94, 122, 77],
                45,
            ),
            Bluffs => (
                [239, 119, 98],
                [255, 176, 111],
                [148, 85, 108],
                [66, 103, 137],
                100,
            ),
            City => (
                [126, 124, 177],
                [255, 164, 118],
                [114, 77, 124],
                [57, 89, 123],
                116,
            ),
            Pines => (
                [52, 126, 155],
                [142, 211, 190],
                [59, 117, 128],
                [48, 96, 123],
                57,
            ),
            Mine => (
                [169, 91, 97],
                [255, 154, 90],
                [140, 72, 73],
                [73, 67, 92],
                52,
            ),
            Harbor => (
                [68, 121, 172],
                [252, 158, 124],
                [79, 98, 148],
                [37, 79, 119],
                52,
            ),
            Stars => (
                [41, 46, 90],
                [96, 121, 170],
                [57, 78, 113],
                [66, 85, 127],
                99,
            ),
            Rail => (
                [97, 159, 179],
                [252, 207, 138],
                [74, 121, 131],
                [66, 99, 131],
                119,
            ),
        };
        self.rect(0, 16, 160, 27, sky);
        self.rect(0, 28, 160, 15, haze);
        for (x, y, w) in [
            (15, 22, 17),
            (20, 21, 5),
            (6, 24, 12),
            (68, 25, 23),
            (72, 24, 10),
            (127, 22, 19),
            (130, 21, 9),
            (111, 26, 17),
        ] {
            self.rect(x, y, w, 1, haze);
        }
        if matches!(view, Stars | Pines) {
            for i in 0..19 {
                self.rect((i * 67 + 23) % 160, 17 + (i * 19) % 12, 1, 1, PAPER);
            }
        }
        for dy in -8i32..=8 {
            let w = (0..=8).rev().find(|x| x * x + dy * dy <= 68).unwrap_or(0);
            self.rect(sun - w, 32 + dy, 2 * w + 1, 1, PAPER);
        }
        self.rect(0, 43, 160, 14, water);
        for i in 0..36 {
            self.rect((i * 43 + 5) % 157, 44 + (i * 7) % 13, 2 + i % 5, 1, edge);
        }
        for dy in [0, 1, 3, 5, 8, 11] {
            self.rect(
                sun - 8 + dy % 4 + dy / 2,
                43 + dy,
                15 - dy,
                1,
                if dy % 2 == 0 { PAPER } else { haze },
            );
        }
        for x in 0i32..160 {
            let ridge = ((x + 17) % 53 - 26).abs() / 6 + ((x % 21) - 10).abs() / 4;
            self.rect(x, 42 - ridge, 1, ridge + 1, edge);
        }
        match view {
            Landscape::Lakes { .. } => return,
            Midway { encore } => self.midway(encore),
            Farm => self.farm(),
            Rail => self.mail_train(),
            City => self.skyline(),
            Harbor => self.beacon(),
            Mine => self.headframe(),
            Stars | Pines | Bluffs => {
                for i in 0..25 {
                    let x = (i * 37) % 160;
                    if (x - sun).abs() > 17 {
                        self.fir(x, 42, 6 + i % 8, edge);
                    }
                }
                if view == Bluffs {
                    for (x, y, w) in [
                        (0, 31, 44),
                        (0, 28, 29),
                        (0, 35, 56),
                        (0, 39, 64),
                        (136, 35, 24),
                        (124, 41, 36),
                    ] {
                        self.rect(x, y, w, 44 - y, BLUE);
                        self.rect(x, y, w, 1, edge);
                    }
                    for i in 0..9 {
                        self.rect(4 + i * 5, 34 + i / 2, 2, 7 - i / 2, edge);
                    }
                }
                for i in 0..10 {
                    self.fir(136 + i * 3, 48, 7 + (i * 5) % 13, BLUE);
                    self.fir(i * 3, 49, 8 + (i * 7) % 21, NAVY);
                }
                self.rect(0, 48, 37, 2, NAVY);
                self.rect(128, 47, 32, 2, BLUE);
                self.rect(0, 50, 22, 2, NAVY);
                self.rect(137, 49, 23, 2, BLUE);
                // A lone canoe and its reflection.
                self.rect(69, 51, 19, 2, NAVY);
                self.rect(68, 50, 21, 2, CORAL);
                for x in [67, 88] {
                    self.rect(x, 49, 2, 2, CORAL);
                }
                self.rect(77, 47, 4, 3, NAVY);
                self.rect(78, 45, 2, 2, NAVY);
                for i in 0..6 {
                    self.rect(81 + i, 47 + i, 1, 2, OCHRE);
                }
                self.rect(74, 54, 8, 1, edge);
            }
        }
        for x in 0..28 {
            let h = (28 - x) / 8 + (x * 5) % 3;
            self.rect(x, 57 - h, 1, h, NAVY);
            self.rect(159 - x, 57 - h, 1, h, NAVY);
        }
    }

    fn farm(&mut self) {
        for x in 0i32..160 {
            let y = 43 + (x - 50).abs() / 18;
            self.rect(x, y, 1, 57 - y, [183, 162, 82]);
            let roll = 45 + (x - 117).abs() / 14;
            self.rect(x, roll, 1, 57 - roll, [110, 137, 75]);
        }
        for i in 0..6 {
            self.fir(132 + i * 6, 46, 12 + i % 3 * 5, BLUE);
        }
        self.rect(112, 23, 12, 21, BLUE);
        self.rect(113, 26, 8, 18, PAPER);
        self.rect(116, 26, 2, 18, [210, 183, 128]);
        for i in 0..4 {
            self.rect(115 - i, 20 + i, 6 + 2 * i, 1, BLUE);
        }
        self.rect(84, 33, 29, 13, RUST);
        self.rect(85, 34, 18, 12, CORAL);
        for i in 0..9 {
            self.rect(91 - i, 25 + i, 21 + i, 1, NAVY);
            self.rect(93 - i, 26 + i, 2 + i * 2, 1, PAPER);
        }
        self.rect(92, 30, 4, 3, BLUE);
        self.rect(90, 37, 8, 9, PAPER);
        self.rect(91, 38, 6, 8, RUST);
        for i in 0..6 {
            self.rect(91 + i, 39 + i, 1, 1, PAPER);
            self.rect(96 - i, 39 + i, 1, 1, PAPER);
        }
        self.rect(0, 49, 66, 2, BLUE);
        for i in 0..6 {
            self.rect(2 + i * 12, 46, 3, 9, NAVY);
        }
        for x in [0, 9, 20, 152, 159] {
            self.fir(x, 52, 18 + x % 11, NAVY);
        }
        for i in 0..10 {
            self.rect(71 + (i * 17) % 60, 49 + i % 6, 2, 1, OCHRE);
        }
    }

    fn mail_train(&mut self) {
        for x in (1..160).step_by(7) {
            self.fir(x, 44, 9 + x % 8, BLUE);
        }
        self.rect(0, 46, 160, 3, NAVY);
        for x in (0..160).step_by(20) {
            self.rect(x, 49, 4, 8, NAVY);
            for t in 1..5 {
                self.rect(x - t, 48 + t, 4 + 2 * t, 1, NAVY);
            }
        }
        for x in [-7, 26, 59, 92] {
            self.rect(x, 42, 34, 2, NAVY);
            self.rect(x, 31, 31, 14, NAVY);
            self.rect(x + 2, 30, 27, 2, NAVY);
            self.rect(x + 1, 33, 29, 10, CORAL);
            self.rect(x + 1, 34, 29, 6, PAPER);
            self.rect(x + 1, 41, 29, 1, OCHRE);
            for wx in (3..28).step_by(5) {
                self.rect(x + wx, 35, 4, 4, BLUE);
                self.rect(x + wx, 35, 3, 3, OCHRE);
            }
            for dx in [4, 23] {
                self.rect(x + dx, 44, 4, 2, NAVY);
            }
        }
        self.rect(123, 36, 6, 9, NAVY);
        self.rect(122, 37, 6, 5, CORAL);
        self.rect(126, 38, 2, 2, PAPER);
        self.rect(135, 30, 2, 16, NAVY);
        self.rect(133, 27, 6, 9, NAVY);
        self.rect(135, 29, 2, 2, MINT);
        for x in [147, 154, 159] {
            self.fir(x, 54, x - 127, NAVY);
        }
    }

    fn skyline(&mut self) {
        for (x, h, w) in [
            (0, 10, 10),
            (12, 14, 9),
            (23, 9, 13),
            (40, 17, 8),
            (55, 11, 10),
            (69, 19, 10),
            (81, 12, 8),
            (91, 9, 11),
            (138, 12, 11),
            (152, 17, 9),
        ] {
            self.rect(x, 43 - h, w, h, BLUE);
            self.rect(x + 2, 41 - h, w - 4, 2, BLUE);
            for dy in (3..h).step_by(4) {
                for dx in (1..w - 1).step_by(3) {
                    if (dx + dy) % 3 != 0 {
                        self.rect(x + dx, 43 - h + dy, 1, 2, OCHRE);
                    }
                }
            }
        }
        self.rect(73, 19, 1, 6, NAVY);
        self.rect(72, 19, 3, 1, CORAL);
        self.rect(0, 42, 160, 3, NAVY);
        for x in (0..160).step_by(22) {
            for i in 0..7 {
                self.rect(x - i / 2, 45 + i, 3 + i, 1, NAVY);
            }
        }
        for x in [12, 36, 60, 84, 108, 132, 156] {
            self.rect(x, 37, 1, 6, NAVY);
            self.rect(x - 1, 36, 3, 2, PAPER);
        }
    }

    fn beacon(&mut self) {
        for i in 0..53 {
            self.rect(104 - i, 25 - i / 14, 1, 1 + i / 8, [255, 214, 145]);
        }
        self.rect(89, 43, 61, 4, NAVY);
        self.rect(100, 47, 60, 3, BLUE);
        for i in 0..16 {
            let d = i / 6;
            self.rect(105 - d, 28 + i, 8 + 2 * d, 1, NAVY);
            self.rect(
                106 - d,
                28 + i,
                5 + 2 * d,
                1,
                if (4..9).contains(&i) { CORAL } else { PAPER },
            );
        }
        self.rect(104, 23, 10, 5, NAVY);
        self.rect(105, 24, 7, 3, OCHRE);
        self.rect(106, 24, 3, 3, PAPER);
        self.rect(103, 28, 12, 2, NAVY);
        for i in 0..4 {
            self.rect(108 - i, 19 + i, 2 + 2 * i, 1, CORAL);
        }
        self.rect(119, 37, 15, 6, PAPER);
        self.rect(123, 39, 3, 4, BLUE);
        for i in 0..4 {
            self.rect(121 - i, 33 + i, 11 + 2 * i, 1, CORAL);
        }
        for i in 0..6 {
            self.fir(137 + 4 * i, 46, 13 + i * 2, NAVY);
        }
        for (x, y) in [(24, 25), (33, 29), (15, 28)] {
            self.rect(x, y, 2, 1, NAVY);
            self.rect(x + 2, y + 1, 1, 1, NAVY);
            self.rect(x + 3, y, 2, 1, NAVY);
        }
    }

    fn headframe(&mut self) {
        for x in (0..160).step_by(5) {
            self.fir(x, 48, 7 + (x * 7) % 11, BLUE);
        }
        for i in 0..23 {
            self.rect(88 - i / 2, 25 + i, 2, 1, NAVY);
            self.rect(97 + i / 2, 25 + i, 2, 1, NAVY);
            self.rect(98 + i * 2, 25 + i, 3, 1, NAVY);
            if i % 6 == 0 {
                self.rect(88 - i / 2, 25 + i, 10 + i, 2, NAVY);
            }
        }
        self.rect(85, 21, 16, 7, NAVY);
        self.rect(88, 22, 3, 3, OCHRE);
        self.rect(93, 22, 3, 3, OCHRE);
        self.rect(0, 48, 160, 9, NAVY);
        for x in [12, 31, 50] {
            self.rect(x, 41, 17, 6, NAVY);
            self.rect(x + 3, 39, 9, 3, NAVY);
            self.rect(x + 1, 42, 15, 2, RUST);
            for w in [2, 11] {
                self.rect(x + w, 46, 4, 3, NAVY);
            }
        }
        self.rect(0, 51, 160, 1, BLUE);
        for i in 0..7 {
            self.rect(i * 29, 52, 13, 1, BLUE);
        }
    }
}

pub(in crate::bevy_shell) fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [14, 17, 16, 16, 16, 17, 14],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [14, 17, 16, 23, 17, 17, 15],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [14, 4, 4, 4, 4, 4, 14],
        b'J' => [7, 2, 2, 2, 2, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 25, 21, 19, 19, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 21, 10],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b'0' => [14, 17, 19, 21, 25, 17, 14],
        b'1' => [4, 12, 4, 4, 4, 4, 14],
        b'2' => [14, 17, 1, 2, 4, 8, 31],
        b'3' => [30, 1, 1, 14, 1, 1, 30],
        b'4' => [2, 6, 10, 18, 31, 2, 2],
        b'5' => [31, 16, 16, 30, 1, 1, 30],
        b'6' => [14, 16, 16, 30, 17, 17, 14],
        b'7' => [31, 1, 2, 4, 8, 8, 8],
        b'8' => [14, 17, 17, 14, 17, 17, 14],
        b'9' => [14, 17, 17, 15, 1, 1, 14],
        b'.' => [0, 0, 0, 0, 0, 6, 6],
        b',' => [0, 0, 0, 0, 6, 6, 4],
        b'\'' => [6, 6, 4, 0, 0, 0, 0],
        b'!' => [4, 4, 4, 4, 4, 0, 4],
        b'-' => [0, 0, 0, 31, 0, 0, 0],
        b':' => [0, 4, 4, 0, 4, 4, 0],
        b'+' => [0, 4, 4, 31, 4, 4, 0],
        b'?' => [14, 17, 1, 2, 4, 0, 4],
        b'/' => [1, 1, 2, 4, 8, 16, 16],
        b'^' => [4, 14, 31, 4, 4, 4, 0],
        b'v' => [0, 4, 4, 4, 31, 14, 4],
        b'<' => [2, 6, 14, 30, 14, 6, 2],
        b'>' => [8, 12, 14, 15, 14, 12, 8],
        _ => [0; 7],
    }
}
