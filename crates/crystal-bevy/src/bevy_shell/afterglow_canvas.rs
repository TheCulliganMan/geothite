//! Native LCD panels for the fair. All movement follows discrete button presses.
use super::{BLUE, CORAL, Canvas, Ink, MINT, NAVY, OCHRE, PAPER, RUST};
use crate::bevy_shell::afterglow::{self, Booth, Game, ROWS, Round};
use crate::bevy_shell::keepsakes_illustrations;

const NIGHT: Ink = [33, 23, 54];
const PLUM: Ink = [85, 44, 76];
const STRAW: Ink = [252, 212, 102];
const BARK: Ink = [132, 68, 49];
const GLASS: Ink = [73, 196, 201];

impl Canvas {
    pub(super) fn game(&mut self, game: Game, marks: &[bool]) {
        self.rect(0, 0, 160, 144, NIGHT);
        if let Round::Guide {
            here,
            stop,
            gate_five,
        } = game.round
        {
            let (name, destination, hint) = afterglow::guide_stop(stop, gate_five);
            self.fair_map(here, destination, gate_five);
            self.rect(0, 0, 160, 16, NAVY);
            self.label(5, 4, "FAIR MAP", PAPER);
            self.label(
                109,
                4,
                &format!("{:02} / {:02}", stop + 1, afterglow::stop_count(gate_five)),
                STRAW,
            );
            self.rect(0, 110, 160, 34, NIGHT);
            self.center(112, name, STRAW);
            self.center(122, hint, PAPER);
            self.center(134, "< > STOP   A NEXT   B BACK", MINT);
            return;
        }
        if game.round == Round::Menu {
            self.bill(game, marks);
            return;
        }
        if game.round == Round::Photo {
            let image = keepsakes_illustrations::render(18 + game.booth.index());
            self.0[640 * 14..640 * 110].copy_from_slice(&image);
            if game.booth == Booth::Sky {
                self.film_strip(game.gold, 3, 48, 86);
            }
            self.label(
                5,
                4,
                if game.gold {
                    "GOLD RIBBON"
                } else {
                    "BLUE RIBBON"
                },
                if game.gold { STRAW } else { MINT },
            );
            let unit = if game.booth == Booth::Sky {
                "SHOTS"
            } else {
                "MOVES"
            };
            self.label(86, 4, &format!("{unit} {:05}", game.moves), PAPER);
            self.center(115, afterglow::next_stop(marks), STRAW);
            self.center(131, "PHOTO ALBUM    A OK", PAPER);
            return;
        }
        self.rect(0, 0, 160, 14, if game.gold { RUST } else { BLUE });
        self.label(5, 4, game.booth.name(), PAPER);
        let count = match game.round {
            Round::Lens { taken, .. } => format!("SHOT {}/3", taken + 1),
            _ => format!(
                "{} {:03}",
                if game.gold { "GOLD" } else { "OPEN" },
                game.moves.min(999)
            ),
        };
        self.label(106, 4, &count, STRAW);
        match game.round {
            Round::Grill { cursor, raw } => self.roast(cursor, raw),
            Round::Slide { at, feed } => self.barn(at, feed, game.gold),
            Round::Lens { x, y, taken, miss } => {
                self.panorama(x, y);
                self.rect(0, 0, 160, 24, NIGHT);
                self.rect(0, 104, 160, 40, NIGHT);
                let (name, tx, ty) = afterglow::target(game.gold, taken);
                self.label(5, 4, "GIANT WHEEL", MINT);
                self.label(106, 4, &count, STRAW);
                self.center(14, &format!("FIND THE {name}"), PAPER);
                self.viewfinder(tx - x, ty - y, miss);
                self.film_strip(game.gold, taken, 2, 105);
                self.center(132, "PAN   A SNAP   B BACK", PAPER);
            }
            Round::Photo | Round::Menu | Round::Guide { .. } => {}
        }
    }

    fn viewfinder(&mut self, dx: i16, dy: i16, miss: bool) {
        let ready = afterglow::focused(dx, dy);
        let hint = afterglow::aim(dx, dy);
        let ink = if ready {
            MINT
        } else if miss {
            CORAL
        } else {
            STRAW
        };
        let reach = i32::from(dx.abs().max(dy.abs()));
        let radius = 12 + (reach / 24).min(6);
        let side = radius * 2 + 1;
        self.brackets(80 - radius, 65 - radius, side, side, NIGHT);
        self.brackets(
            80 - radius,
            64 - radius,
            side,
            side,
            if ready { MINT } else { PAPER },
        );
        if !ready {
            self.rect(77, 63, 7, 3, NIGHT);
            self.rect(79, 61, 3, 7, NIGHT);
            self.rect(78, 64, 5, 1, PAPER);
            self.rect(80, 62, 1, 5, PAPER);
            // The arrow rides the approaching subject. Off camera it stays
            // against the edge, pointing in the next useful pan direction.
            let (u, v): (i32, i32) = match hint {
                "LEFT" => (-1, 0),
                "RIGHT" => (1, 0),
                "UP" => (0, -1),
                _ => (0, 1),
            };
            let x = (80 + i32::from(dx) - 10 * u).clamp(5, 154);
            let y = (64 + i32::from(dy) - 10 * v).clamp(29, 98);
            for step in 0..5 {
                let cx = x - step * u;
                let cy = y - step * v;
                self.rect(
                    cx - step * v.abs() - 1,
                    cy - step * u.abs() - 1,
                    3 + 2 * step * v.abs(),
                    3 + 2 * step * u.abs(),
                    NIGHT,
                );
            }
            for step in 0..4 {
                self.rect(
                    x - step * u - step * v.abs(),
                    y - step * v - step * u.abs(),
                    1 + 2 * step * v.abs(),
                    1 + 2 * step * u.abs(),
                    ink,
                );
            }
        }
        let tip = if ready {
            "FOCUS LOCKED".to_owned()
        } else if miss {
            format!("MISSED! {hint}")
        } else {
            format!("PAN {hint}")
        };
        self.label(111 - tip.len() as i32 * 3, 108, &tip, ink);
        for i in 0..14 {
            let height = 2 + i / 3;
            let lit = ready || (13 - i) * 16 >= reach;
            self.rect(
                69 + 6 * i,
                125 - height,
                5,
                height,
                if lit { ink } else { BLUE },
            );
        }
    }

    fn film_strip(&mut self, gold: bool, taken: u8, left: i32, top: i32) {
        self.rect(left, top, 64, 23, NIGHT);
        for i in 0..15 {
            for row in [1, 21] {
                self.rect(left + 3 + 4 * i, top + row, 2, 1, PAPER);
            }
        }
        for i in 0..3 {
            let x = left + 3 + 20 * i32::from(i);
            let edge = match i.cmp(&taken) {
                std::cmp::Ordering::Less => MINT,
                std::cmp::Ordering::Equal => STRAW,
                std::cmp::Ordering::Greater => BLUE,
            };
            self.rect(x, top + 3, 18, 17, edge);
            self.rect(x + 1, top + 4, 16, 15, NAVY);
            if i < taken {
                let (_, tx, ty) = afterglow::target(gold, i);
                self.subject_print(tx, ty, x + 1, top + 4);
            } else {
                self.label(
                    x + 6,
                    top + 8,
                    &(i + 1).to_string(),
                    if i == taken { STRAW } else { PAPER },
                );
            }
        }
    }

    fn center(&mut self, y: i32, text: &str, ink: Ink) {
        self.label(80 - text.len() as i32 * 3, y, text, ink);
    }

    fn bill(&mut self, game: Game, marks: &[bool]) {
        for i in 0..16 {
            let x = i * 10;
            let ink = if i % 2 == 0 { CORAL } else { PAPER };
            self.rect(x, 0, 10, 6, ink);
            self.rect(x + 1, 6, 8, 2, ink);
            self.rect(x + 2, 8, 6, 1, ink);
        }
        self.label(5, 14, "MIDWAY GAMES", STRAW);
        self.label(
            98,
            14,
            if game.gold { "< GOLD >" } else { "< OPEN >" },
            MINT,
        );
        for booth in ROWS {
            let active = game.booth == booth;
            let y = 26 + 28 * booth.index() as i32;
            self.rect(5, y, 150, 25, if active { STRAW } else { BLUE });
            self.rect(6, y + 1, 148, 23, if active { PAPER } else { NAVY });
            let art = keepsakes_illustrations::render(18 + booth.index());
            for dy in 0..21 {
                for dx in 0..36 {
                    let src = ((dy * 4 + 6) * 160 + dx * 4 + 8) * 4;
                    let dest = ((y as usize + dy + 2) * 160 + dx + 8) * 4;
                    self.0[dest..dest + 4].copy_from_slice(&art[src..src + 4]);
                }
            }
            let fg = if active { NAVY } else { PAPER };
            self.label(49, y + 4, booth.name(), fg);
            let goal = match booth {
                Booth::Roast => "TURN CORN",
                Booth::Herd => "FEED OATLET",
                Booth::Sky => "SNAP 3 PICS",
            };
            self.label(49, y + 14, goal, if active { RUST } else { MINT });
            let rank = afterglow::medal(marks, booth);
            if rank != "OPEN" {
                let color = if rank == "GOLD" {
                    [215, 116, 35]
                } else {
                    [56, 102, 190]
                };
                self.rect(132, y + 12, 4, 10, color);
                self.rect(139, y + 12, 4, 10, color);
                self.rect(130, y + 5, 15, 9, color);
                self.rect(133, y + 2, 9, 15, color);
                self.label(135, y + 6, if rank == "GOLD" { "G" } else { "B" }, PAPER);
            } else if active {
                self.label(137, y + 9, ">", RUST);
            }
        }
        self.center(114, afterglow::next_stop(marks), STRAW);
        self.rect(0, 127, 160, 17, NAVY);
        self.center(132, "^v PICK   A PLAY   B BACK", PAPER);
    }

    fn brackets(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        for a in [0, 1] {
            for b in [0, 1] {
                self.rect(x + a * (w - 6), y + b * (h - 2), 6, 2, ink);
                self.rect(x + a * (w - 2), y + b * (h - 6), 2, 6, ink);
            }
        }
    }

    fn roast(&mut self, cursor: u8, raw: u16) {
        let affected = afterglow::cross(cursor);
        let (gold, next) = afterglow::roast_counts(cursor, raw);
        self.label(5, 18, &format!("GOLD {gold}/9"), STRAW);
        self.label(107, 18, &format!("NEXT {next}/9"), PAPER);
        for i in 0..9 {
            let color = match (i < gold, i < next) {
                (true, true) => STRAW,
                (false, true) => MINT,
                (true, false) => CORAL,
                (false, false) => PLUM,
            };
            self.rect(58 + i as i32 * 5, 19, 4, 5, color);
        }
        self.grill();
        for tile in 0u8..9 {
            let x = 10 + 49 * i32::from(tile % 3);
            let y = 34 + 25 * i32::from(tile / 3);
            let pale = raw & (1 << tile) != 0;
            let turns = affected & (1 << tile) != 0;
            if turns {
                let color = if cursor == tile { BLUE } else { NAVY };
                self.rect(x - 2, y - 1, 45, 19, color);
                self.rect(x, y - 2, 41, 21, color);
            }
            self.cob(x, y, pale);
            if turns {
                // The sign on each handle previews its change in gold ears.
                let color = if pale { MINT } else { [255, 138, 103] };
                self.rect(x + 33, y + 4, 9, 9, NIGHT);
                self.rect(x + 34, y + 5, 7, 7, color);
                self.rect(x + 35, y + 8, 5, 1, NIGHT);
                if pale {
                    self.rect(x + 37, y + 6, 1, 5, NIGHT);
                }
            }
            if tile == cursor {
                self.brackets(x - 3, y - 3, 47, 23, PAPER);
            }
        }
        if next == 9 {
            self.center(115, "ONE FLIP TO ALL GOLD!", STRAW);
        } else {
            self.center(
                115,
                &format!("FLIP {} MARKED EARS", affected.count_ones()),
                MINT,
            );
        }
        self.center(131, "MOVE   A FLIP   B BACK", PAPER);
    }

    fn grill(&mut self) {
        // A copper firebox with riveted cheeks and glowing coals below the grate.
        self.rect(1, 30, 158, 79, BARK);
        self.rect(3, 28, 154, 83, CORAL);
        self.rect(4, 29, 152, 1, OCHRE);
        self.rect(5, 31, 150, 77, NIGHT);
        self.rect(4, 109, 152, 2, RUST);
        for x in [1, 155] {
            for y in [33, 67, 101] {
                self.rect(x, y, 4, 4, RUST);
                self.rect(x + 1, y + 1, 2, 2, STRAW);
            }
        }
        for row in 0..15 {
            let y = 32 + 5 * row;
            for k in 0..21 {
                let x = 7 + 7 * k;
                let heat = (row * 5 + k * 3 + row * k) % 11;
                self.rect(x, y, 5, 3, if heat < 5 { RUST } else { PLUM });
                if heat < 3 {
                    self.rect(x + 1, y + 1, 3, 1, CORAL);
                    self.rect(x + 2, y, 1, 1, OCHRE);
                }
            }
            self.rect(6, y + 3, 148, 1, [117, 87, 96]);
        }
    }

    fn cob(&mut self, x: i32, y: i32, pale: bool) {
        let (edge, bright, middle, shade) = if pale {
            (
                [61, 136, 121],
                [229, 255, 196],
                [174, 228, 172],
                [115, 195, 152],
            )
        } else {
            ([202, 85, 32], [255, 249, 154], STRAW, [255, 157, 48])
        };
        self.rect(x, y + 7, 41, 5, NIGHT);
        self.rect(x, y + 8, 41, 2, OCHRE);
        self.rect(x + 5, y + 3, 26, 13, NIGHT);
        self.rect(x + 7, y + 2, 22, 15, NIGHT);
        self.rect(x + 5, y + 4, 26, 10, edge);
        self.rect(x + 7, y + 2, 22, 14, edge);
        self.rect(x + 30, y + 6, 2, 6, shade);
        for col in 0..8 {
            for row in 0..4 {
                let end = match (col, row) {
                    (7, 0) => 1,
                    (7, 3) => -1,
                    _ => 0,
                };
                let color = match row {
                    0 => bright,
                    1 if !pale && col % 4 == 1 => edge,
                    1 | 2 => middle,
                    _ => shade,
                };
                self.rect(x + 7 + 3 * col, y + 3 + 3 * row + end, 2, 2, color);
            }
        }
        for i in 0..5 {
            self.rect(x + 2 + 2 * i, y + 4 + i * 2, 4, 3, [43, 122, 81]);
            self.rect(x + 2 + 2 * i, y + 3 + i * 2, 3, 1, [153, 221, 104]);
            self.rect(x + 2 + 2 * i, y + 13 - i, 4, 2, [74, 167, 88]);
        }
        if !pale {
            self.rect(x + 28, y + 2, 7, 1, PAPER);
            self.rect(x + 31, y, 1, 6, PAPER);
        }
    }

    fn barn(&mut self, at: u8, feed: u64, gold: bool) {
        let mut trails = 0u64;
        let mut stops = 0u64;
        let mut pickups = 0u64;
        for (_, path) in afterglow::slide::paths(at, gold) {
            trails |= path.tiles;
            stops |= 1u64 << path.stop;
            if path.tiles & feed != 0 {
                pickups |= 1u64 << path.stop;
            }
        }
        self.label(
            6,
            18,
            &format!("OATLET  {} HAY LEFT", feed.count_ones()),
            STRAW,
        );
        for i in 0..feed.count_ones() as i32 {
            let x = 146 - 10 * i;
            self.rect(x, 20, 8, 5, OCHRE);
            self.rect(x + 1, 18, 6, 3, STRAW);
            self.rect(x + 3, 18, 2, 7, BARK);
        }
        self.rect(4, 27, 152, 86, BARK);
        self.rect(5, 28, 150, 84, OCHRE);
        self.rect(6, 29, 148, 82, BLUE);
        for y in 0..5 {
            for x in [4, 153] {
                self.rect(x, 32 + 16 * y, 3, 12, BARK);
                self.rect(x, 31 + 16 * y, 3, 3, STRAW);
            }
        }
        let fences = afterglow::fences(gold);
        for i in 0u8..40 {
            let x = 8 + 18 * i32::from(i % 8);
            let y = 30 + 16 * i32::from(i / 8);
            let bit = 1u64 << i;
            let light = (i + i / 8) % 2 == 0;
            if trails & bit != 0 {
                self.rect(x, y, 18, 16, [29, 99, 113]);
                if stops & bit != 0 {
                    let tint = if pickups & bit != 0 { STRAW } else { MINT };
                    self.brackets(x, y, 18, 16, tint);
                    if feed & bit == 0 {
                        self.rect(x + 6, y + 6, 6, 4, tint);
                        self.rect(x + 7, y + 5, 4, 6, tint);
                        self.rect(x + 8, y + 7, 2, 2, NIGHT);
                    }
                } else {
                    for d in [2, 8, 14] {
                        if i / 8 == at / 8 {
                            self.rect(x + d, y + 7, 2, 2, MINT);
                        } else {
                            self.rect(x + 8, y + d - 1, 2, 2, MINT);
                        }
                    }
                }
            } else {
                let ice = if light {
                    [78, 141, 164]
                } else {
                    [71, 128, 154]
                };
                self.rect(x, y, 18, 16, ice);
                self.rect(x + 2, y + 11, 6, 1, GLASS);
                self.rect(x + 10, y + 3, 3, 1, GLASS);
            }
            if fences.contains(&i) {
                self.rect(x + 1, y + 1, 16, 15, NIGHT);
                self.rect(x + 2, y + 1, 14, 13, BARK);
                for k in 0..2 {
                    self.rect(x + 3, y + 2 + 9 * k, 12, 2, OCHRE);
                    self.rect(x + 2 + k * 12, y + 1, 2, 13, [224, 134, 64]);
                }
                for z in 0..8 {
                    self.rect(x + 4 + z, y + 4 + z, 2, 1, OCHRE);
                    self.rect(x + 4 + z, y + 11 - z, 2, 1, CORAL);
                }
            } else if feed & bit != 0 {
                self.rect(x + 2, y + 11, 14, 3, BLUE);
                self.rect(x + 2, y + 6, 13, 6, OCHRE);
                self.rect(x + 3, y + 4, 12, 4, STRAW);
                for j in 0..3 {
                    self.rect(x + 1 + 5 * j, y + 5 + j * 2, 5, 1, PAPER);
                }
                for k in 0..2 {
                    self.rect(x + 5 + 6 * k, y + 4, 2, 8, BARK);
                }
            } else if at == i {
                self.rect(x + 2, y + 12, 14, 3, BLUE);
                for k in 0..2 {
                    let ear = x + 3 + 9 * k;
                    self.rect(ear, y, 3, 6, STRAW);
                    self.rect(ear + 1, y + 1, 1, 4, PAPER);
                }
                self.rect(x + 2, y + 5, 14, 8, BARK);
                self.rect(x + 4, y + 3, 10, 11, BARK);
                self.rect(x + 3, y + 5, 12, 7, STRAW);
                self.rect(x + 5, y + 4, 8, 9, STRAW);
                self.rect(x + 4, y + 7, 10, 5, PAPER);
                self.rect(x + 6, y + 8, 2, 3, NIGHT);
                self.rect(x + 10, y + 8, 2, 3, NIGHT);
            }
        }
        self.center(116, "SLIDE TO A MARKED STOP", MINT);
        self.center(131, "D-PAD   A RESET   B BACK", PAPER);
    }
}
