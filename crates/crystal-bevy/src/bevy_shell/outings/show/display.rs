//! Classic artwork and readable text for the handheld view.
use crate::bevy_shell::{battle_panel::Panel, northstar_window};
use crystal_core::state::GameState;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, WHITE, wave};
use super::appeal::{CARE, CLASSES, HINTS, PRIZES, RANKS};
use super::{Phase, STYLES, Show};

const SAWDUST: [u8; 3] = [236, 182, 104];
const SHADE: [u8; 3] = [170, 92, 57];

fn header(c: &mut Canvas, title: &str, status: &str) {
    // Retain the complete spoken labels and use the compact LCD lettering
    // whenever the heavy title face would crowd a long move or nickname.
    let width = title.chars().count() * 7 + status.chars().count() * 6;
    if c.0.pixels.is_empty() || width > 137 {
        c.header(title, status);
        return;
    }
    let mut panel = Panel {
        width: 160,
        pixels: std::mem::take(&mut c.0.pixels),
    };
    panel.rect(0, 0, 160, 14, [9, 18, 36]);
    northstar_window::star(&mut panel, 7, 6, GOLD);
    panel.title(15, 3, &title.to_uppercase(), MINT);
    panel.label(
        155 - status.chars().count() * 6,
        3,
        &status.to_uppercase(),
        PAPER,
    );
    c.0.pixels = panel.pixels;
}
const INK: [[u8; 3]; 7] = [
    [62, 126, 244],
    [92, 166, 255],
    [164, 95, 219],
    [194, 119, 255],
    [149, 66, 223],
    RED,
    PAPER,
];
pub(super) const HELP: [[&str; 5]; 7] = [
    [
        "Fair ribbons",
        "Blue for first place.",
        "Red for second.",
        "White for third.",
        "Champions wear purple!",
    ],
    [
        "Enter any partner",
        "Five classes to master.",
        "Judges ignore level.",
        "Win to move up a rank.",
        "Each class keeps ribbons.",
    ],
    [
        "Inspection   20 pts",
        "Pick three care tasks.",
        "Watch for changes in",
        "posture after each one.",
        "Follow your partner.",
    ],
    [
        "Walk the ring   30 pts",
        "Follow gold markers.",
        "Keep clear of cones.",
        "A steadies a nervous",
        "or rushing partner.",
    ],
    [
        "Showcase   50 pts",
        "Five turns. Match the",
        "theme or build a combo.",
        "Agility then Pose works",
        "with any partner.",
    ],
    [
        "Win the crowd",
        "Fill light five for +3.",
        "Later acts lose 1 focus",
        "unless protected. Repeats",
        "and fatigue cost 4.",
    ],
    [
        "Final touches",
        "20 on the walk or one",
        "combo unlocks signature.",
        "Bow then signature!",
        "Protect then Finale!",
    ],
];

impl Show {
    /// The same nearest-sampled 160 x 144 panel used for the Mart counter.
    pub(in crate::bevy_shell) fn classic(&self, state: &GameState) -> Panel {
        let mut panel = Panel {
            width: 160,
            pixels: self.view(state, true).0.pixels(),
        };
        // The handheld header and footer use the same trim as the counter.
        panel.rect(0, 13, 160, 1, MINT);
        panel.rect(0, 130, 160, 1, SEA);
        panel
    }

    pub(super) fn window(&self) -> Option<(&str, bool)> {
        use Phase::*;
        if self.quit {
            return None;
        }
        let id = match self.phase {
            Guide | Cabinet | Lineup | Standings | Gallery => return None,
            Award => self.podium()[0],
            Act => self.current(),
            _ => 0,
        };
        let e = &self.entrants[id];
        Some((&e.species, e.shiny))
    }

    pub(super) fn draw(&self, c: &mut Canvas, state: &GameState) {
        use Phase::*;
        let player = &self.entrants[0];
        let record = self.record(state);
        let rank = RANKS[self.rank];
        let class = CLASSES[self.class];
        if let Some((species, shiny)) = self.window() {
            let accessory = match self.phase {
                Award => self.rank as u8 + 1,
                Act if self.current() != 0 => 0,
                _ => record.accessory,
            };
            self.arena(c, state, species, shiny, accessory);
        }
        c.rect(0, 94, 160, 36, NAVY);
        c.rect(0, 94, 160, 1, GOLD);
        let option = |c: &mut Canvas, title: &str| {
            c.frame(3, 108, 154, 19, MINT, MINT);
            c.text(8, 114, "<", NIGHT);
            c.text(146, 114, ">", NIGHT);
            c.center(114, title, NIGHT);
        };
        match self.phase {
            Desk => {
                header(c, "BEST IN SHOW", "MN FAIR");
                c.center(
                    98,
                    &format!("{}  /  {} wins", player.name, record.wins),
                    GOLD,
                );
                option(
                    c,
                    [
                        "Enter the ring",
                        "How to compete",
                        "Ribbon case",
                        "Wall of fame",
                        "Talk to judge",
                    ][self.cursor],
                );
                c.footer("L/R PARTNER  ^v MENU  A GO");
            }
            Guide => {
                header(c, "Ring handbook", &format!("{} / 7", self.cursor + 1));
                c.frame(3, 21, 154, 103, SEA, NAVY);
                for (n, line) in HELP[self.cursor].iter().enumerate() {
                    c.center(31 + n as i32 * 18, line, if n == 0 { GOLD } else { PAPER });
                }
                c.footer("<> TURN PAGE    B EXIT");
            }
            Class => {
                header(c, "Choose class", &format!("{} / 5", self.cursor + 1));
                c.center(
                    98,
                    [
                        "Charm and expression",
                        "Grace and precision",
                        "Speed and power",
                        "Clever combinations",
                        "Play to the stands",
                    ][self.cursor],
                    MINT,
                );
                option(c, CLASSES[self.cursor]);
                c.footer("A PICK CLASS     B BACK");
            }
            Rank => {
                header(c, class, "Rank");
                let open = self.cursor <= self.tier(state);
                c.center(
                    98,
                    if open {
                        PRIZES[self.cursor]
                    } else {
                        "Win previous rank first"
                    },
                    if open { GOLD } else { RED },
                );
                option(c, RANKS[self.cursor]);
                c.footer("A REGISTER      B BACK");
            }
            Lineup | Standings => {
                let board = self.phase == Standings;
                if board {
                    header(
                        c,
                        if self.round == 4 { rank } else { "Judge cards" },
                        &format!("Turn {} / 5", self.round + 1),
                    )
                } else {
                    header(c, "Roll call", rank)
                }
                let order = if board { self.podium() } else { self.order };
                c.rect(0, 14, 160, 116, NIGHT);
                for (n, i) in order.into_iter().enumerate() {
                    let e = &self.entrants[i];
                    let y = 15 + n as i32 * 28;
                    c.frame(2, y, 156, 27, if i == 0 { GOLD } else { SEA }, NAVY);
                    if let Some(f) = self.art.portrait(&e.species, e.shiny, 0) {
                        c.portrait(f, 16, y + 26, 25)
                    }
                    c.text(31, y + 4, &e.species, if i == 0 { GOLD } else { PAPER });
                    if board {
                        c.text(
                            108,
                            y + 4,
                            if i == 0 { "You" } else { &e.name },
                            if i == 0 { GOLD } else { MINT },
                        );
                        c.text(
                            31,
                            y + 15,
                            &format!("{} + {} + {}", e.marks[0], e.marks[1], e.marks[2]),
                            SKY,
                        );
                        c.text(132, y + 9, &format!("{:>3}", e.score()), MINT);
                    } else {
                        c.text(111, y + 4, if i == 0 { "You" } else { &e.name }, MINT);
                        c.text(
                            31,
                            y + 15,
                            if i == 0 { class } else { STYLES[e.style] },
                            SKY,
                        );
                    }
                }
                c.footer(if !board {
                    "A PREPARE   B BACK"
                } else if self.round == 4 {
                    "A PRESENT THE AWARD"
                } else {
                    "A NEXT TURN"
                });
            }
            Care => {
                header(
                    c,
                    "Inspection",
                    &format!("Care {} / 3", self.care.len() + 1),
                );
                let desired = self
                    .wanted()
                    .into_iter()
                    .find(|v| !self.care.contains(v))
                    .unwrap_or(0);
                c.center(
                    98,
                    if self.response.is_empty() || self.reduced || self.age() > 70 {
                        HINTS[desired]
                    } else {
                        self.response
                    },
                    MINT,
                );
                option(c, CARE[self.cursor]);
                c.footer("<> CHOOSE   A USE   B QUIT");
            }
            Inspection => {
                header(c, "Inspection", &format!("{} / 20", player.marks[0]));
                c.center(99, self.response, MINT);
                c.center(113, "Lead to the gold marks", PAPER);
                c.footer("A WALK THE RING");
            }
            Walk => {
                let walk = &self.course;
                header(c, "Figure eight", &format!("{} / 13", walk.index + 1));
                c.center(98, walk.instruction(), GOLD);
                c.center(
                    110,
                    if walk.message.is_empty() {
                        "Keep clear of both cones"
                    } else {
                        walk.message
                    },
                    PAPER,
                );
                c.meter(6, 122, 148, i32::from(walk.score()), 30, MINT);
                c.footer("D PAD WALK  A CUE   B QUIT");
                if c.0.pixels.is_empty() {
                    c.0.labels.push(format!(
                        "Trainer {:?}, partner {:?}, mark {:?}, points {}",
                        walk.trainer,
                        walk.partner,
                        walk.target(),
                        walk.score()
                    ));
                }
            }
            WalkScore => {
                header(c, "Handling", &format!("{} / 30", player.marks[1]));
                c.center(
                    99,
                    if player.marks[1] >= 20 {
                        "Signature ready!"
                    } else {
                        "Combo unlocks signature"
                    },
                    GOLD,
                );
                c.center(113, "5 turns to win the crowd", PAPER);
                c.footer("A BEGIN SHOWCASE");
            }
            Choose => {
                let i = self.cursor;
                let p = player.preview(i, self.turn(self.beat));
                let act = player.act(i);
                header(
                    c,
                    CLASSES[self.theme()],
                    &format!("T{}  {} of 4", self.round + 1, self.beat + 1),
                );
                c.text(4, 98, "Crowd", SKY);
                for n in 0..5 {
                    c.oval(
                        40 + 8 * n,
                        101,
                        3,
                        3,
                        if n < i32::from(self.crowd) { GOLD } else { SEA },
                    );
                }
                c.text(88, 98, &format!("Focus {}>{}", player.focus, p.focus), MINT);
                let name = act.replace('_', " ");
                c.center(
                    109,
                    &format!("< {}  +{} >", name, p.points),
                    if p.locked.is_some() { RED } else { GOLD },
                );
                let hint = if let Some(lock) = p.locked {
                    lock
                } else if p.tired {
                    "Low focus -4"
                } else if p.repeat {
                    "Repeat -4"
                } else if p.combo {
                    &p.title
                } else if p.ovation {
                    "Standing ovation +3"
                } else if act == "AGILITY" {
                    "First next / then Pose"
                } else if act == "PROTECT" {
                    "Guard / then Finale"
                } else if act == "BOW" {
                    "Last +3 / then signature"
                } else if act == "SIGNATURE" {
                    &p.title
                } else {
                    CLASSES[p.class]
                };
                c.center(120, hint, PAPER);
                c.footer(&format!("A ACT  APPLAUSE {}>{}", self.crowd, p.crowd));
            }
            Act => {
                if let Some(out) = &self.outcome {
                    let e = &self.entrants[self.current()];
                    header(c, &e.species, &format!("+{} PTS", out.points));
                    c.center(98, &out.title, GOLD);
                    c.center(
                        109,
                        if out.ovation {
                            "Standing ovation!"
                        } else if out.combo {
                            "Combination!"
                        } else if out.repeat {
                            "Seen it before"
                        } else if out.tired {
                            "Out of breath"
                        } else {
                            CLASSES[out.class]
                        },
                        MINT,
                    );
                    c.center(
                        120,
                        &format!("Crowd {}/5   Total {}", self.crowd, e.score()),
                        PAPER,
                    );
                    c.footer("A NEXT PERFORMANCE");
                }
            }
            Award => {
                let slot = self.podium()[0];
                let e = &self.entrants[slot];
                header(
                    c,
                    if slot == 0 { "You win!" } else { "First place" },
                    &format!("{} / 100", e.score()),
                );
                c.center(
                    99,
                    if e.name == e.species {
                        e.name.clone()
                    } else {
                        format!("{}  {}", e.name, e.species)
                    }
                    .as_str(),
                    PAPER,
                );
                let title = match self.rank {
                    2 => "Champion",
                    3 => "Grand",
                    _ => rank,
                };
                let award = if self.rank == 4 {
                    "Best in Show".to_owned()
                } else {
                    format!("{} / {}", title, PRIZES[self.rank])
                };
                c.center(
                    110,
                    &award,
                    if self.rank >= 2 { [212, 163, 255] } else { SKY },
                );
                c.center(
                    121,
                    match self.podium() {
                        [0, ..] if self.rank == 4 => "Purple ribbon rosette",
                        [0, ..] => "New photo in your album",
                        [_, 0, ..] => "You took 2nd / Red ribbon",
                        [_, _, 0, _] => "You took 3rd / White",
                        _ => "Try a different routine",
                    },
                    MINT,
                );
                c.footer("A RETURN TO JUDGE");
            }
            Cabinet => {
                header(c, "Ribbon case", &format!("{} wins", record.wins));
                for (i, rank) in record.ribbons.into_iter().enumerate() {
                    let y = 19 + 15 * i as i32;
                    if i == self.cursor {
                        c.rect(1, y - 3, 158, 14, SEA);
                    }
                    c.text(5, y, CLASSES[i], PAPER);
                    for n in 0..5 {
                        rosette(
                            c,
                            99 + 13 * n,
                            y + 4,
                            if n < i32::from(rank) {
                                INK[n as usize]
                            } else {
                                NAVY
                            },
                        );
                    }
                }
                c.center(
                    97,
                    &format!(
                        "Best {}   Shows {}",
                        record.best[self.cursor], record.entries
                    ),
                    MINT,
                );
                c.center(
                    108,
                    &format!("Red {}    White {}", record.placings[0], record.placings[1]),
                    PAPER,
                );
                c.center(
                    119,
                    if record.accessory == 0 {
                        "No ribbon pinned"
                    } else {
                        [
                            "Open blue ribbon",
                            "Junior blue rosette",
                            "Champion purple ribbon",
                            "Grand champion rosette",
                            "Best in Show rosette",
                            "Second place red",
                            "Third place white",
                        ][usize::from(record.accessory - 1)]
                    },
                    GOLD,
                );
                c.footer("A PIN RIBBON     B BACK");
            }
            Gallery => {
                header(c, "Wall of fame", &format!("{} / 5", self.cursor + 1));
                if let Some(w) = &state.northstar.show.portraits[self.cursor] {
                    self.arena(c, state, &w.species, w.shiny, w.rank + 1);
                    c.center(98, &format!("{}   {}/100", w.name, w.score), MINT);
                    c.center(109, RANKS[usize::from(w.rank)], PAPER);
                } else {
                    c.center(47, "Your champion goes here", PAPER);
                }
                c.center(120, CLASSES[self.cursor], GOLD);
                c.footer("<> PORTRAITS    B BACK");
            }
        }
        if self.quit {
            c.0.labels.clear();
            c.frame(3, 42, 154, 62, GOLD, NIGHT);
            c.center(52, "Leave the ring?", GOLD);
            c.center(67, "No result will be kept", PAPER);
            c.center(85, "A LEAVE   B STAY", MINT);
        }
    }

    fn arena(&self, c: &mut Canvas, state: &GameState, species: &str, shiny: bool, accessory: u8) {
        let tick = if self.reduced {
            0
        } else {
            (self.clock % 65536) as i32
        };
        let walk = self.phase == Phase::Walk;
        // Flat palette bands and the Fair counter's striped awning.
        c.rect(0, 14, 160, 23, SKY);
        c.rect(0, 27, 160, 10, [112, 168, 202]);
        for i in 0..16 {
            let x = 10 * i;
            let (face, hem) = if i % 2 == 0 {
                (RED, [148, 53, 67])
            } else {
                (PAPER, [217, 136, 76])
            };
            c.rect(x, 14, 10, 6, face);
            c.rect(x, 19, 10, 1, hem);
            c.rect(x + 1, 20, 8, 2, hem);
            c.rect(x + 2, 22, 6, 1, NIGHT);
        }
        for i in 0..20 {
            let x = i * 8;
            let y = 30 - wave(tick + i * 17, 15, 2);
            c.rect(x, y, 7, 8, [SEA, RED, NAVY, MINT][i as usize % 4]);
            c.oval(x + 3, y - 2, 3, 3, SHADE);
            c.rect(x + 1, y - 3, 4, 3, SAWDUST);
            c.rect(
                x + 1,
                y - 5,
                5,
                2,
                [NIGHT, SHADE, RED, NAVY][i as usize % 4],
            );
            c.dot(x + 2, y - 2, NIGHT);
            c.dot(x + 4, y - 2, NIGHT);
        }
        c.rect(0, 35, 160, 59, SHADE);
        for x in (0..160).step_by(8) {
            c.rect(x, 35, 1, 56, [132, 67, 49]);
            c.rect(x + 1, 35, 1, 56, [209, 127, 70]);
        }
        c.rect(0, 36, 160, 3, PAPER);
        if walk {
            // Look straight down on the course. Five full sprite rows fit
            // between the header and the cue strip, even at the far turn.
            c.rect(0, 14, 160, 80, SHADE);
            c.frame(2, 15, 156, 78, PAPER, SAWDUST);
            for x in (3..160).step_by(10) {
                for y in [15, 91] {
                    c.rect(x, y, 5, 2, RED);
                }
            }
        } else {
            c.oval(80, 67, 92, 29, SAWDUST);
        }
        for i in 0..75 {
            let y = if walk {
                20 + (i * 19) % 70
            } else {
                44 + (i * 19) % 46
            };
            c.rect(5 + (i * 43) % 149, y, 2, 1, [219, 151, 88]);
        }
        if walk {
            let w = &self.course;
            let at = |(x, y): (i32, i32)| ((80 + 15 * x).clamp(8, 152), 62 + 15 * y.clamp(-2, 2));
            for i in 0..54 {
                let a = i as f32 * std::f32::consts::TAU / 54.;
                c.rect(
                    80 + (60. * a.sin()) as i32,
                    55 + (29. * (2. * a).sin()) as i32,
                    2,
                    1,
                    PAPER,
                );
            }
            for x in [50, 110] {
                c.rect(x - 5, 56, 11, 2, SHADE);
                for i in 0..8 {
                    c.rect(
                        x - i / 2,
                        49 + i,
                        i + 1,
                        1,
                        if i == 4 { PAPER } else { RED },
                    );
                }
            }
            let (x, y) = at(w.target());
            c.oval(x, y - 5, 8, 5, NAVY);
            c.oval(x, y - 5, 7, 4, GOLD);
            c.star(x, y - 6, 4, WHITE);
            let (x, y) = at(w.trainer);
            let (mut px, py) = at(w.partner);
            if (px - x).abs() < 12 && (py - y).abs() < 12 {
                px = if x > 80 { x - 16 } else { x + 16 };
            }
            let partner = |c: &mut Canvas| {
                c.walker(
                    self.art.get(species, shiny),
                    px,
                    py,
                    1,
                    w.facing,
                    w.steps as i32,
                )
            };
            if py < y {
                partner(c);
            }
            use crystal_core::player_appearance::PlayerAppearance;
            use crystal_core::world::map::Direction;
            let look = state.player_appearance.unwrap_or_else(|| {
                PlayerAppearance::field_lead(
                    state.player_gender == crate::bevy_shell::PLAYER_GENDER_FEMALE,
                )
            });
            let facing = [
                Direction::Down,
                Direction::Up,
                Direction::Left,
                Direction::Right,
            ][usize::from(w.facing)];
            let sprite = look.sprite(facing, w.steps % 2 == 1);
            for (i, pixel) in sprite.as_chunks::<4>().0.iter().enumerate() {
                if pixel[3] > 0 {
                    c.dot(
                        x - 8 + (i % 16) as i32,
                        y - 16 + (i / 16) as i32,
                        [pixel[0], pixel[1], pixel[2]],
                    );
                }
            }
            if py >= y {
                partner(c);
            }
            return;
        }
        let prize = matches!(self.phase, Phase::Award | Phase::Gallery);
        if prize && !c.0.pixels.is_empty() {
            c.frame(43, 77, 74, 17, GOLD, SEA);
            c.center(82, "1", PAPER);
        }
        for x in [20, 140] {
            c.rect(x - 8, 40, 16, 4, NAVY);
            c.rect(x - 8, 44, 16, 2, GOLD);
            c.oval(x, 34, 5, 5, SHADE);
            c.rect(x - 3, 33, 7, 4, PAPER);
            if !c.0.pixels.is_empty()
                && self.phase == Phase::Act
                && let Some(out) = &self.outcome
            {
                c.frame(x - 9, 39, 18, 12, NAVY, PAPER);
                c.middle(x, 42, &out.points.to_string(), NIGHT);
            }
        }
        let hop = if self.phase == Phase::Act {
            wave(tick, 13, 7)
        } else {
            wave(tick, 45, 2)
        };
        c.oval(80, if prize { 76 } else { 87 }, 25, 4, SHADE);
        if let Some(f) = self.art.portrait(species, shiny, tick / 16) {
            c.portrait(
                f,
                80,
                if prize { 78 } else { 88 - hop },
                if prize { 59 } else { 68 },
            );
        } else {
            c.walker(self.art.get(species, shiny), 80, 84 - hop, 3, 0, tick / 10);
        }
        if accessory > 0 && !prize {
            rosette(c, 109, 72, INK[usize::from(accessory - 1)]);
        }
        if prize || self.phase == Phase::Act {
            let effect = self.outcome.as_ref().map_or(0, |o| o.effect);
            for n in 0..20 {
                let x = (n * 31 + tick / 4) % 160;
                let y = 19 + (n * 13 + tick / 2) % 69;
                if !(50..110).contains(&x) && !(37..=51).contains(&y) {
                    if matches!(effect, 8 | 11) && !prize {
                        c.oval(x, y, 3, 3, SHADE);
                        c.oval(x, y, 2, 2, GOLD);
                        c.oval(x + 1, y - 1, 2, 1, WHITE);
                        continue;
                    }
                    c.star(
                        x,
                        y,
                        2 + n % 3,
                        [WHITE, GOLD, MINT, RED][(n as usize + effect) % 4],
                    );
                }
            }
        }
        if prize && accessory > 0 {
            let ink = INK[usize::from(accessory - 1)];
            let shade = ink.map(|v| v / 2);
            let glint = ink.map(|v| v.saturating_add(58));
            for s in [-1, 1] {
                for y in 0..33 {
                    let x = 131 + s * (4 + y / 6);
                    c.rect(x - 5, 49 + y, 11, 1, shade);
                    c.rect(x - 4, 49 + y, 9, 1, ink);
                    c.dot(x - 3, 49 + y, glint);
                    c.dot(x + 3, 49 + y, GOLD);
                }
                for y in 0..5 {
                    for side in [-1, 1] {
                        c.rect(
                            131 + s * 9 + side * (y + 1) - if side < 0 { 4 - y } else { 0 },
                            82 + y,
                            5 - y,
                            1,
                            ink,
                        );
                    }
                }
            }
            c.oval(131, 48, 17, 17, shade);
            for i in 0..24 {
                let a = i as f32 * std::f32::consts::TAU / 24.;
                c.oval(
                    131 + (15. * a.cos()).round() as i32,
                    48 + (15. * a.sin()).round() as i32,
                    3,
                    3,
                    if i % 2 == 0 { glint } else { ink },
                );
            }
            c.oval(131, 48, 13, 13, ink);
            c.oval(131, 48, 10, 10, GOLD);
            c.oval(131, 48, 9, 9, shade);
            if !c.0.pixels.is_empty() {
                c.middle(131, 45, "MN", WHITE);
            }
            c.star(131, 42, 2, GOLD);
        }
    }
}

fn rosette(c: &mut Canvas, x: i32, y: i32, ink: [u8; 3]) {
    c.rect(x - 3, y, 2, 6, ink);
    c.rect(x + 1, y, 2, 6, ink);
    c.oval(x, y - 2, 5, 4, ink);
    c.oval(x, y - 2, 2, 2, NIGHT);
    c.dot(x, y - 2, GOLD);
}
