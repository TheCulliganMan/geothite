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
        if let Round::Guide { here, stop } = game.round {
            let (name, destination, hint) = afterglow::STOPS[stop];
            self.fair_map(here, destination);
            self.rect(0, 0, 160, 16, NAVY);
            self.label(5, 4, "FAIR MAP", PAPER);
            self.label(
                109,
                4,
                &format!("{:02} / {:02}", stop + 1, afterglow::STOPS.len()),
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
                let hint = afterglow::aim(tx - x, ty - y);
                let focused = hint == "IN FRAME";
                self.label(5, 4, "GIANT WHEEL", MINT);
                self.label(106, 4, &count, STRAW);
                self.center(14, &format!("FIND THE {name}"), PAPER);
                self.brackets(65, 49, 31, 31, if focused { MINT } else { PAPER });
                self.rect(79, 64, 3, 1, PAPER);
                self.rect(80, 63, 1, 3, PAPER);
                for i in 0..3 {
                    self.rect(
                        62 + 13 * i,
                        108,
                        10,
                        3,
                        if i < i32::from(taken) { MINT } else { PLUM },
                    );
                }
                let tip = if focused {
                    "IN FRAME! PRESS A".to_owned()
                } else if miss {
                    format!("MISSED / PAN {hint}")
                } else {
                    format!("PAN {hint}")
                };
                self.center(116, &tip, if focused { MINT } else { STRAW });
                self.center(132, "MOVE   A SNAP   B BACK", PAPER);
            }
            Round::Photo | Round::Menu | Round::Guide { .. } => {}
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
        self.center(18, "TURN ALL NINE GOLD", STRAW);
        self.rect(3, 28, 154, 82, BARK);
        self.rect(5, 30, 150, 78, [45, 30, 46]);
        for row in 0..15 {
            let y = 32 + 5 * row;
            for k in 0..22 {
                let color = if (row * 5 + k * 3) % 7 < 2 {
                    RUST
                } else {
                    PLUM
                };
                self.rect(6 + 7 * k, y, 5, 3, color);
            }
            self.rect(5, y + 3, 150, 1, [116, 84, 88]);
        }
        for tile in 0u8..9 {
            let x = 10 + 49 * i32::from(tile % 3);
            let y = 34 + 25 * i32::from(tile / 3);
            let pale = raw & (1 << tile) != 0;
            let (edge, kernel, light) = if pale {
                ([66, 139, 125], [164, 217, 177], [218, 252, 201])
            } else {
                ([199, 90, 41], OCHRE, [255, 243, 140])
            };
            if afterglow::cross(cursor) & (1 << tile) != 0 {
                self.rect(
                    x - 2,
                    y - 2,
                    45,
                    21,
                    if cursor == tile { BLUE } else { NAVY },
                );
                self.rect(x + 17, y + 16, 7, 2, MINT);
            }
            self.rect(x, y + 8, 41, 3, [212, 146, 84]);
            self.rect(x + 3, y + 5, 33, 9, NIGHT);
            self.rect(x + 6, y + 3, 27, 12, edge);
            self.rect(x + 4, y + 5, 31, 8, edge);
            for i in 0..9 {
                for j in 0..3 {
                    if (i == 0 || i == 8) && j == 0 {
                        continue;
                    }
                    self.rect(
                        x + 6 + i * 3,
                        y + 4 + j * 3,
                        2,
                        2,
                        if j == 0 { light } else { kernel },
                    );
                }
            }
            for j in 0..3 {
                self.rect(x + 2 + j * 2, y + 5 + j * 2, 4, 2, [74, 160, 95]);
            }
            if !pale {
                self.rect(x + 33, y + 4, 6, 1, PAPER);
                self.rect(x + 35, y + 2, 1, 5, PAPER);
            }
            if tile == cursor {
                self.brackets(x - 3, y - 3, 47, 23, PAPER);
            }
        }
        self.center(114, "A FLIPS A + OF CORN", MINT);
        self.center(131, "MOVE   A TURN   B BACK", PAPER);
    }

    fn barn(&mut self, at: u8, feed: u64, gold: bool) {
        self.center(
            18,
            &format!("OATLET / {} HAY LEFT", feed.count_ones()),
            STRAW,
        );
        self.rect(5, 28, 150, 83, BARK);
        self.rect(6, 29, 148, 81, STRAW);
        for i in 0u8..40 {
            let x = 8 + 18 * i32::from(i % 8);
            let y = 30 + 16 * i32::from(i / 8);
            let light = (i + i / 8) % 2 == 0;
            self.rect(
                x,
                y,
                18,
                16,
                if light {
                    [78, 141, 164]
                } else {
                    [71, 128, 154]
                },
            );
            self.rect(x + 2, y + 11, 6, 1, GLASS);
            self.rect(x + 10, y + 3, 3, 1, GLASS);
            if afterglow::fences(gold).contains(&i) {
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
            } else if feed & (1u64 << i) != 0 {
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
        self.center(115, "SLIDE UNTIL A FENCE", MINT);
        self.center(131, "MOVE   A RESET   B BACK", PAPER);
    }
}
