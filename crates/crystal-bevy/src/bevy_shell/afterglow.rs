//! Input-paced midway games in the Fair Passport. The current puzzle lives
//! only on its journal page. Ribbons are ordinary, persistent story events.
pub(super) mod slide;

use std::collections::BTreeSet;

use anyhow::Result;
use crystal_core::input::GameButton;

use super::northstar_journal::Section;
use super::{BevyRuntimeShell, VisibleTrainerCardPage, turn_journal_page};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Booth {
    Roast,
    Herd,
    Sky,
}

pub(super) const ROWS: [Booth; 3] = [Booth::Roast, Booth::Herd, Booth::Sky];
pub(super) const FLAGS: [&str; 8] = [
    "EVENT_MN_FAIR_ROAST",
    "EVENT_MN_FAIR_HERD",
    "EVENT_MN_FAIR_SKY",
    "EVENT_MN_FAIR_ROAST_GOLD",
    "EVENT_MN_FAIR_HERD_GOLD",
    "EVENT_MN_FAIR_SKY_GOLD",
    "EVENT_MN_FAIR_ENCORE",
    "EVENT_MN_FAIR_FAMILY",
];

pub(super) fn enabled(id: &str) -> bool {
    id.split('+').any(|part| part == "northstar-afterglow-v1") || basin_festival(id)
}

fn basin_festival(id: &str) -> bool {
    id.split('+')
        .any(|part| part == "northstar-mille-lacs-basin-v1")
}

impl Booth {
    fn festival_stop(self) -> usize {
        match self {
            Self::Roast => 3,
            Self::Herd => 5,
            Self::Sky => 1,
        }
    }

    /// The new fair games belong to their actual attractions, rather than
    /// playing a carnival from an arbitrary place elsewhere in the region.
    fn at_festival_booth(self, map: &str, x: i16, y: i16) -> bool {
        if self == Self::Herd && map == "MnFairBarn" {
            return true;
        }
        if map != "MnStateFairgrounds" {
            return false;
        }
        let (_, (tx, ty), _) = guide_stop(self.festival_stop(), true);
        let radius = match self {
            Self::Roast => 9,
            Self::Herd => 12,
            Self::Sky => 8,
        };
        x.abs_diff(tx) + y.abs_diff(ty) <= radius
    }

    pub(super) fn index(self) -> usize {
        match self {
            Self::Roast => 0,
            Self::Herd => 1,
            Self::Sky => 2,
        }
    }
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Roast => "CORN ROAST",
            Self::Herd => "HAY SLIDE",
            Self::Sky => "GIANT WHEEL",
        }
    }
    fn begin(self, gold: bool) -> Round {
        match self {
            Self::Roast => {
                // Construct the starting grid by playing legal, reversible moves.
                let turns: &[u8] = if gold { &[0, 1, 3, 5, 7, 8] } else { &[1, 7] };
                let raw = turns.iter().fold(0, |mask, &cell| mask ^ cross(cell));
                Round::Grill { cursor: 4, raw }
            }
            Self::Herd => Round::Slide {
                at: 0,
                feed: hay(gold).iter().fold(0, |mask, tile| mask | (1u64 << tile)),
            },
            Self::Sky => Round::Lens {
                x: 192,
                y: 80,
                taken: 0,
                miss: false,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Round {
    Menu,
    Guide {
        here: (i16, i16),
        stop: usize,
        gate_five: bool,
    },
    Grill {
        cursor: u8,
        raw: u16,
    },
    Slide {
        at: u8,
        feed: u64,
    },
    Lens {
        x: i16,
        y: i16,
        taken: u8,
        miss: bool,
    },
    Photo,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) struct Game {
    pub(super) booth: Booth,
    pub(super) gold: bool,
    pub(super) round: Round,
    pub(super) moves: u16,
}

/// Landmark pins in exterior collision tiles. The hall pins sit on their
/// door warps and the vendor pins sit on the people, not their approaches.
pub(super) const STOPS: [(&str, (i16, i16), &str); 11] = [
    ("GRANDSTAND", (11, 17), "CONDUCT THE LAST NOTE"),
    ("GIANT WHEEL", (9, 24), "QUIZ FOR A STAMP"),
    ("RING TOSS", (17, 24), "TRY FOR A PRIZE"),
    ("CORN ROAST", (59, 10), "FOOD ROW / HOT CORN"),
    ("DAIRY HALL", (75, 51), "STAMP AND BUTTER ART"),
    ("BARN", (7, 51), "OATLET AND A STAMP"),
    ("PRIZE DESK", (21, 64), "BRING THREE STAMPS"),
    ("RED BALLOON", (24, 42), "THREE WINS AND THE SHOW"),
    ("STAR GARDEN", (14, 4), "CHECK THE FOUNTAIN"),
    ("LEMONADE LOOKOUT", (92, 6), "CHECK THE BENCH"),
    ("GATE 5", (92, 70), "SOUTH TO ST. PAUL"),
];

/// Basin's Gate 5 edition has different landmarks than the old Afterglow
/// archive. Never direct a new player to a retired garden or lookout.
pub(super) fn guide_stop(
    index: usize,
    gate_five: bool,
) -> (&'static str, (i16, i16), &'static str) {
    if gate_five {
        match index {
            1 => return ("GIANT WHEEL", (6, 15), "THREE PHOTOS / NW LANE"),
            3 => return ("CORN ROAST", (59, 12), "ROAST NINE EARS HERE"),
            5 => return ("BARN", (7, 51), "HAY SLIDE AND A STAMP"),
            8 => return ("CROP ART", (41, 12), "JUDGE BY THE NORTH STALL"),
            9 => return ("SHOW RING", (28, 49), "BEST IN SHOW / BATTLES"),
            _ => {}
        }
    }
    STOPS[index]
}

pub(super) fn stop_count(gate_five: bool) -> usize {
    STOPS.len() - usize::from(!gate_five)
}

pub(super) fn cross(cell: u8) -> u16 {
    let mut mask = 1 << cell;
    if !cell.is_multiple_of(3) {
        mask |= 1 << (cell - 1);
    }
    if cell % 3 != 2 {
        mask |= 1 << (cell + 1);
    }
    if cell >= 3 {
        mask |= 1 << (cell - 3);
    }
    if cell < 6 {
        mask |= 1 << (cell + 3);
    }
    mask
}

pub(super) fn roast_counts(cursor: u8, raw: u16) -> (u32, u32) {
    (9 - raw.count_ones(), 9 - (raw ^ cross(cursor)).count_ones())
}

pub(super) fn fences(gold: bool) -> [u8; 8] {
    if gold {
        [3, 9, 14, 20, 24, 26, 31, 37]
    } else {
        [4, 10, 14, 17, 21, 27, 34, 38]
    }
}

fn hay(gold: bool) -> &'static [u8] {
    if gold { &[32, 5, 21, 39] } else { &[19, 5, 39] }
}

pub(super) const SIGHTS: [(&str, i16, i16); 6] = [
    ("RED BALLOON", 112, 48),
    ("STRIPED TENT", 272, 112),
    ("CLOCK TOWER", 200, 64),
    ("PINK KITE", 288, 40),
    ("BLUE CABLE CAR", 152, 72),
    ("GOLD STAR", 96, 112),
];

pub(super) fn target(gold: bool, taken: u8) -> (&'static str, i16, i16) {
    SIGHTS[usize::from(gold) * 3 + usize::from(taken)]
}

pub(super) fn focused(dx: i16, dy: i16) -> bool {
    dx.abs() <= 8 && dy.abs() <= 8
}

pub(super) fn aim(dx: i16, dy: i16) -> &'static str {
    if focused(dx, dy) {
        "IN FRAME"
    } else if dx.abs() > dy.abs() {
        if dx < 0 { "LEFT" } else { "RIGHT" }
    } else if dy < 0 {
        "UP"
    } else {
        "DOWN"
    }
}

impl Game {
    fn play(&mut self, key: GameButton) {
        use GameButton::{A, B, Down, Left, Right, Up};
        let (dx, dy): (i16, i16) = match key {
            Left => (-1, 0),
            Right => (1, 0),
            Up => (0, -1),
            Down => (0, 1),
            _ => (0, 0),
        };
        if key == B || self.round == Round::Photo {
            if matches!(key, A | B) {
                self.round = Round::Menu;
                self.moves = 0;
            }
            return;
        }
        match &mut self.round {
            Round::Guide {
                stop, gate_five, ..
            } => {
                let delta = if dx + dy < 0 { -1 } else { 1 };
                *stop =
                    (*stop as isize + delta).rem_euclid(stop_count(*gate_five) as isize) as usize;
            }
            Round::Menu => {
                let i = (self.booth.index() as i16 + dy).rem_euclid(3) as usize;
                self.booth = ROWS[i];
                if dx != 0 {
                    self.gold = !self.gold;
                }
                if key == A {
                    self.round = self.booth.begin(self.gold);
                }
            }
            Round::Grill { cursor, raw } => {
                let x = (i16::from(*cursor % 3) + dx).rem_euclid(3);
                let y = (i16::from(*cursor / 3) + dy).rem_euclid(3);
                *cursor = (x + 3 * y) as u8;
                if key == A {
                    *raw ^= cross(*cursor);
                    self.moves = self.moves.saturating_add(1);
                    if *raw == 0 {
                        self.round = Round::Photo;
                    }
                }
            }
            Round::Slide { at, feed } => {
                if key == A {
                    self.round = self.booth.begin(self.gold);
                    self.moves = 0;
                    return;
                }
                if let Some(path) = slide::trace(*at, self.gold, key) {
                    *at = path.stop;
                    *feed &= !path.tiles;
                    self.moves = self.moves.saturating_add(1);
                    if *feed == 0 {
                        self.round = Round::Photo;
                    }
                }
            }
            Round::Lens { x, y, taken, miss } => {
                *x = (*x + 8 * dx).clamp(80, 304);
                *y = (*y + 8 * dy).clamp(40, 120);
                *miss = false;
                if key == A {
                    self.moves = self.moves.saturating_add(1);
                    let (_, tx, ty) = target(self.gold, *taken);
                    if focused(tx - *x, ty - *y) {
                        *taken += 1;
                        if *taken == 3 {
                            self.round = Round::Photo;
                        }
                    } else {
                        *miss = true;
                    }
                }
            }
            Round::Photo => {}
        }
    }

    pub(super) fn lines(self, marks: &[bool]) -> Vec<String> {
        if let Round::Guide {
            here,
            stop,
            gate_five,
        } = self.round
        {
            let (title, (x, y), hint) = guide_stop(stop, gate_five);
            return vec![
                "FAIR MAP".into(),
                format!("YOU {} / {}", here.0, here.1),
                format!("{title} {x} / {y}"),
                hint.to_owned(),
                "LEFT/RIGHT STOP   A NEXT   B BACK".into(),
            ];
        }
        let mut lines = vec![
            self.booth.name().to_owned(),
            format!(
                "{} / {}",
                if self.gold { "GOLD" } else { "OPEN" },
                self.moves
            ),
        ];
        match self.round {
            Round::Guide { .. } => unreachable!("map has a separate legend"),
            Round::Menu => {
                lines[0] = "MIDWAY GAMES".to_owned();
                for booth in ROWS {
                    lines.push(format!(
                        "{} {} / {}",
                        if booth == self.booth { ">" } else { " " },
                        booth.name(),
                        medal(marks, booth)
                    ));
                }
                lines.push(next_stop(marks).to_owned());
                lines.push("UP/DOWN PICK   LEFT/RIGHT COURSE   A PLAY".into());
            }
            Round::Grill { cursor, raw } => {
                let (gold, next) = roast_counts(cursor, raw);
                lines.push(format!("GOLD {gold}/9  NEXT {next}/9"));
                lines.push("A FLIPS + TO GOLD AND - TO RAW.".into());
                let flip = cross(cursor);
                for y in 0..3 {
                    lines.push(
                        (0..3)
                            .map(|x| {
                                let i = x + 3 * y;
                                let selected = if cursor == i { '>' } else { ' ' };
                                let uncooked = raw & (1 << i) != 0;
                                let mark = match (flip & (1 << i) != 0, uncooked) {
                                    (true, true) => '+',
                                    (true, false) => '-',
                                    (false, _) => ' ',
                                };
                                let ear = if uncooked { "RAW" } else { "GOLD" };
                                format!("{selected}{mark}{ear:<4}")
                            })
                            .collect::<Vec<_>>()
                            .join(" "),
                    );
                }
            }
            Round::Slide { at, feed } => {
                lines.push(slide::hint(at, feed, self.gold));
                lines.push("SLIDE TO ALL HAY. # FENCE, O OATLET, + HAY. A RESET".into());
                for y in 0..5 {
                    lines.push(
                        (0..8)
                            .map(|x| {
                                let i = x + 8 * y;
                                if i == at {
                                    'O'
                                } else if fences(self.gold).contains(&i) {
                                    '#'
                                } else if feed & (1 << i) != 0 {
                                    '+'
                                } else {
                                    '.'
                                }
                            })
                            .collect(),
                    );
                }
            }
            Round::Lens { x, y, taken, miss } => {
                let (subject, tx, ty) = target(self.gold, taken);
                lines.push(format!(
                    "SHOT {}/3  {subject}  {}  A SNAP",
                    taken + 1,
                    aim(tx - x, ty - y)
                ));
                if focused(tx - x, ty - y) {
                    lines.push("FOCUS LOCKED. PRESS A.".into());
                } else if miss {
                    lines.push("MISSED. TRY AGAIN.".into());
                }
            }
            Round::Photo => {
                if self.booth == Booth::Sky {
                    lines.push("3/3 PHOTOS IN FOCUS".into());
                }
                lines.push("RIBBON WON / PHOTO ALBUM".into());
                lines.push(next_stop(marks).into());
            }
        }
        lines.push("B BACK".into());
        lines
    }
}

pub(super) fn medal(marks: &[bool], booth: Booth) -> &'static str {
    if marks[booth.index() + 3] {
        "GOLD"
    } else if marks[booth.index()] {
        "BLUE"
    } else {
        "OPEN"
    }
}

pub(super) fn next_stop(marks: &[bool]) -> &'static str {
    if marks[7] {
        if marks[3..6].iter().all(|&won| won) {
            "ALL GOLD! FAMILY PHOTO"
        } else {
            "FAMILY PHOTO IN ALBUM"
        }
    } else if !marks[..3].iter().all(|&won| won) {
        "3 WINS + SHOW FOR PHOTO"
    } else if !marks[6] {
        "NEXT: LEAD THE NW SHOW"
    } else {
        "RED BALLOON / WEST LAWN"
    }
}

pub(super) fn marks(flags: &BTreeSet<String>) -> Vec<bool> {
    FLAGS.iter().map(|flag| flags.contains(*flag)).collect()
}

/// Handle the passport insert using the normal trainer-card input path.
/// Only a completed round awards flags. Backing out discards the puzzle.
pub(super) fn handle(shell: &mut BevyRuntimeShell, key: GameButton) -> Result<bool> {
    let VisibleTrainerCardPage::Journal(section) = shell.trainer_card_page else {
        return Ok(false);
    };
    let next = match section {
        Section::Passport
            if matches!(key, GameButton::Down | GameButton::Up)
                && enabled(shell.shell.runtime().modpack().id()) =>
        {
            let round = if key == GameButton::Up {
                let snapshot = shell.shell.snapshot()?;
                let world = &snapshot.overworld;
                let here = match world.map_name.as_str() {
                    "MnFairGrandstand" => STOPS[0].1,
                    "MnFairDairy" => STOPS[4].1,
                    "MnFairBarn" => STOPS[5].1,
                    _ => (world.tile.x, world.tile.y),
                };
                let flags = &snapshot.progression.active_event_flags;
                let ready = FLAGS[..3].iter().all(|flag| flags.contains(*flag))
                    && flags.contains(FLAGS[6])
                    && !flags.contains(FLAGS[7]);
                Round::Guide {
                    here,
                    stop: if ready { 7 } else { 0 },
                    gate_five: shell
                        .minnesota_atlas
                        .iter()
                        .find_map(|stop| stop.fair)
                        .is_some_and(|gates| gates.st_paul),
                }
            } else {
                Round::Menu
            };
            Section::Midway(Game {
                booth: Booth::Roast,
                gold: false,
                round,
                moves: 0,
            })
        }
        Section::Midway(game)
            if key == GameButton::B && matches!(game.round, Round::Menu | Round::Guide { .. }) =>
        {
            Section::Passport
        }
        Section::Midway(mut game) => {
            if game.round == Round::Menu
                && key == GameButton::A
                && basin_festival(shell.shell.runtime().modpack().id())
            {
                let world = shell.shell.snapshot()?.overworld;
                if !game
                    .booth
                    .at_festival_booth(&world.map_name, world.tile.x, world.tile.y)
                {
                    let here = match world.map_name.as_str() {
                        "MnFairGrandstand" => STOPS[0].1,
                        "MnFairDairy" => STOPS[4].1,
                        "MnFairBarn" => STOPS[5].1,
                        _ => (world.tile.x, world.tile.y),
                    };
                    game.round = Round::Guide {
                        here,
                        stop: game.booth.festival_stop(),
                        gate_five: true,
                    };
                    turn_journal_page(shell, Section::Midway(game))?;
                    return Ok(true);
                }
            }
            let before = game.round;
            game.play(key);
            if before != Round::Photo && game.round == Round::Photo {
                let flags = &mut shell.shell.session_mut().state_mut().flags;
                flags.set_event_flag(FLAGS[game.booth.index()], true)?;
                if game.gold {
                    flags.set_event_flag(FLAGS[game.booth.index() + 3], true)?;
                }
            }
            Section::Midway(game)
        }
        _ => return Ok(false),
    };
    turn_journal_page(shell, next)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use crystal_core::input::GameButton::{A, Down, Left, Right, Up};

    use super::{Booth, Game, Round, SIGHTS, aim, roast_counts};

    #[test]
    fn grill_preview_matches_the_next_board_for_every_handle() {
        for cursor in 0..9 {
            for raw in 1..512 {
                let mut game = Game {
                    booth: Booth::Roast,
                    gold: false,
                    round: Round::Grill { cursor, raw },
                    moves: 0,
                };
                let (_, next) = roast_counts(cursor, raw);
                game.play(A);
                assert_eq!(game.moves, 1);
                match game.round {
                    Round::Photo => assert_eq!(next, 9),
                    Round::Grill { raw, .. } => assert_eq!(9 - raw.count_ones(), next),
                    _ => panic!("leaving the grill without a photo"),
                }
            }
        }
    }

    #[test]
    fn lens_shutter_accepts_exactly_the_focus_box() {
        for (index, &(name, tx, ty)) in SIGHTS.iter().enumerate() {
            let taken = (index % 3) as u8;
            for x in (80..=304).step_by(8) {
                for y in (40..=120).step_by(8) {
                    let mut game = Game {
                        booth: Booth::Sky,
                        gold: index >= 3,
                        round: Round::Lens {
                            x,
                            y,
                            taken,
                            miss: false,
                        },
                        moves: 0,
                    };
                    let lock = (tx - x).abs() <= 8 && (ty - y).abs() <= 8;
                    assert_eq!(game.lines(&[]).join(" ").contains("FOCUS LOCKED"), lock);
                    game.play(A);
                    let expected = if lock && taken == 2 {
                        Round::Photo
                    } else {
                        Round::Lens {
                            x,
                            y,
                            taken: taken + u8::from(lock),
                            miss: !lock,
                        }
                    };
                    assert_eq!(game.round, expected, "{name} at ({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn afterglow_gold_corn_and_camera_have_playable_solutions() {
        let mut game = Game {
            booth: Booth::Roast,
            gold: true,
            round: Round::Menu,
            moves: 0,
        };
        // Use all six handles in a different order from setup.
        for key in [A, Left, A, Up, A, Right, A, Up, A, Right, A, Up, A] {
            game.play(key);
        }
        assert_eq!(game.round, Round::Photo);
        assert_eq!(game.moves, 6);
        game.play(A);
        game.play(Up);
        assert_eq!(game.booth, Booth::Sky);
        game.play(A);
        for &(_, tx, ty) in &SIGHTS[3..] {
            for _ in 0..40 {
                let Round::Lens { x, y, .. } = game.round else {
                    panic!("expected another subject");
                };
                match aim(tx - x, ty - y) {
                    "IN FRAME" => break,
                    "LEFT" => game.play(Left),
                    "RIGHT" => game.play(Right),
                    "UP" => game.play(Up),
                    "DOWN" => game.play(Down),
                    hint => panic!("unrecognized viewfinder direction {hint}"),
                }
            }
            game.play(A);
        }
        assert_eq!(game.round, Round::Photo);
        assert_eq!(game.moves, 3);
    }
}
