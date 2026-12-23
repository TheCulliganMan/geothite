//! Open deck, structural walls and movement cues shared across the complex.

use super::{
    AMBER, BLUE, CORAL, Color, DARK, GOLD, ICE, INK, IRON, LIGHT, MINT, Plan, RED, Room, SLATE,
    STEEL, TEAL, WHITE,
};

impl Plan<'_> {
    pub(super) fn deck(&mut self) {
        for j in 0..self.height {
            for i in 0..self.width {
                let (x, y) = (i * 16, j * 16);
                if self.solid(i, j) {
                    self.rect(x, y, 16, 16, DARK);
                    self.rect(x + 1, y + 1, 14, 14, IRON);
                    self.rect(x + 1, y + 1, 14, 1, SLATE);
                    continue;
                }
                let (main, trim) = match self.room {
                    Room::Dispatch => (0x9baec3, 0x889eb8),
                    Room::Cargo => (0x929da7, 0x7d8d9b),
                    Room::Operations => (0x84b6c3, 0x74a6b5),
                    Room::Records => (0xb0adbd, 0x999aad),
                    Room::Maintenance => (0xa8ada9, 0x909b9c),
                    Room::Transfer => (0x98a6bf, 0x8293af),
                    Room::Relay => (0x8299b5, 0x7089a9),
                    Room::Intake => (0x91b4b7, 0x7da1aa),
                };
                self.rect(x, y, 16, 16, main);
                if i % 2 == 0 {
                    self.rect(x, y, 1, 16, trim);
                    if j % 2 == 0 {
                        self.rect(x + 1, y + 1, 1, 6, STEEL);
                    }
                }
                if j % 2 == 0 {
                    self.rect(x, y, 16, 1, trim);
                    if i % 2 == 0 {
                        self.rect(x + 1, y + 1, 6, 1, STEEL);
                    }
                    let bolt = x + if i % 2 == 0 { 3 } else { 13 };
                    self.dot(bolt, y + 3, trim);
                    self.dot(bolt, y + 4, STEEL);
                }
                if self.solid(i, j + 1) {
                    self.rect(x, y + 15, 16, 1, trim);
                }
            }
        }
        // Cutaway outer walls. In cargo and relay the lower lining is
        // stepped back from the hall except at the original corner vents.
        let w = self.width * 16;
        let h = self.height * 16;
        let (side, top) = match self.room {
            Room::Cargo | Room::Relay => (48, 48),
            _ => (32, 32),
        };
        for x in (0..w).step_by(32) {
            self.rect(x, 0, 32, top, INK);
            self.rect(x, 2, 32, 7, IRON);
            self.rect(x + 1, 2, 30, 1, BLUE);
            self.rect(x + 1, 5, 30, 3, SLATE);
            if top == 48 {
                self.pipe(x, 10, 32, false, TEAL);
            }
            let y = top - 22;
            self.bevel(x, y, 32, 21, [SLATE, IRON, DARK]);
            self.rect(x + 2, y + 2, 28, 2, BLUE);
            for u in (x + 5..x + 28).step_by(4) {
                self.rect(u, y + 7, 2, 8, DARK);
                self.rect(u, y + 15, 2, 1, SLATE);
            }
            if x % 128 == 32 || x % 128 == 64 {
                self.bevel(x + 3, y + 6, 26, 7, [INK, ICE, TEAL]);
                self.rect(x + 6, y + 8, 20, 2, WHITE);
            }
            self.rect(x, h - 32, 32, 32, INK);
            self.rect(x, h - 32, 32, 2, BLUE);
            self.bevel(x, h - 30, 32, 10, [SLATE, IRON, DARK]);
            self.pipe(x, h - 18, 32, false, IRON);
            if x % 128 == 96 {
                self.bevel(x + 4, h - 19, 24, 14, [SLATE, DARK, INK]);
                for u in (x + 8..x + 23).step_by(3) {
                    self.rect(u, h - 16, 1, 7, SLATE);
                }
            }
        }
        for x in [0, w - side] {
            self.rect(x, 0, side, h, INK);
            let inner = if x == 0 { side - 16 } else { x };
            let outer = if x == 0 { 3 } else { w - 15 };
            let metal = if self.room == Room::Intake {
                super::RUST
            } else {
                IRON
            };
            self.pipe(outer, 0, h, true, metal);
            if side == 48 {
                self.pipe(if x == 0 { 18 } else { w - 30 }, 0, h, true, TEAL);
            }
            for y in (0..h).step_by(32) {
                self.bevel(inner, y, 16, 32, [SLATE, IRON, DARK]);
                self.rect(inner + 4, y + 3, 8, 26, DARK);
                self.rect(inner + 5, y + 4, 6, 22, IRON);
                if y % 96 == 32 {
                    self.rect(inner + 6, y + 7, 4, 16, TEAL);
                    self.rect(inner + 7, y + 8, 2, 14, MINT);
                }
            }
        }
    }

    // Tall objects cast short shadows into neighbouring aisles.
    // Keep the sill and the pads legible without filling other cells.
    pub(super) fn shade(&mut self) {
        for j in 1..self.height - 1 {
            for i in 1..self.width - 1 {
                if self.cell(i, j).1 != "FLOOR" {
                    continue;
                }
                let top = self.solid(i, j - 1);
                let left = self.solid(i - 1, j);
                if !top && !left {
                    continue;
                }
                for v in 0..16 {
                    for u in 0..16 {
                        let shade = match (top, left) {
                            (true, _) if v < 2 => 155,
                            (true, _) if v < 5 => 208,
                            (_, true) if u < 3 => 211,
                            _ => continue,
                        };
                        let tile = &mut self.tiles
                            [((j * 2 + v / 8) * self.width * 2 + i * 2 + u / 8) as usize];
                        let pixel = &mut tile.pixels[(v % 8 * 8 + u % 8) as usize];
                        for channel in &mut pixel[..3] {
                            *channel = (i32::from(*channel) * shade / 255) as u8;
                        }
                    }
                }
            }
        }
    }

    // An inlaid walking lane with recessed seams. Keep any live equipment
    // clear even when a door closes through this stretch of deck.
    pub(super) fn lane(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        for j in y..y + h {
            for i in x..x + w {
                if self.solid(i, j) {
                    continue;
                }
                let (u, v) = (i * 16, j * 16);
                self.rect(u, v, 16, 16, color);
                if i == x || i == x + w - 1 {
                    let a = if i == x { u } else { u + 14 };
                    self.rect(a, v, 2, 16, SLATE);
                    self.rect(a, v + 2, 1, 11, STEEL);
                }
                if j == y || j == y + h - 1 {
                    let a = if j == y { v } else { v + 14 };
                    self.rect(u, a, 16, 2, SLATE);
                    self.rect(u + 2, a, 11, 1, STEEL);
                }
                if (i + j) % 2 == 0 {
                    self.rect(u + 6, v + 7, 4, 1, SLATE);
                    self.rect(u + 6, v + 8, 4, 1, STEEL);
                }
            }
        }
    }

    pub(super) fn label(&mut self, x: i32, y: i32, letter: u8, scale: i32, color: Color) {
        let rows = match letter {
            b'A' => [2, 5, 7, 5, 5],
            b'B' => [6, 5, 6, 5, 6],
            b'C' => [7, 4, 4, 4, 7],
            b'D' => [6, 5, 5, 5, 6],
            b'E' => [7, 4, 6, 4, 7],
            b'F' => [7, 4, 6, 4, 4],
            b'G' => [7, 4, 5, 5, 7],
            b'H' => [5, 5, 7, 5, 5],
            b'I' => [7, 2, 2, 2, 7],
            b'1' => [2, 6, 2, 2, 7],
            b'2' => [7, 1, 7, 4, 7],
            b'3' => [7, 1, 7, 1, 7],
            _ => [2, 2, 2, 0, 2],
        };
        for (j, row) in rows.into_iter().enumerate() {
            for i in 0..3 {
                if row & (4 >> i) != 0 {
                    self.rect(x + i * scale, y + j as i32 * scale, scale, scale, color);
                }
            }
        }
    }

    pub(super) fn badge(&mut self, x: i32, y: i32) {
        self.bevel(x, y, 32, 18, [BLUE, DARK, INK]);
        for (i, &c) in b"ICE".iter().enumerate() {
            let u = x + 5 + i as i32 * 8;
            self.label(u, y + 5, c, 2, TEAL);
            self.label(u, y + 3, c, 2, WHITE);
        }
        self.rect(x + 3, y + 14, 26, 1, ICE);
    }

    pub(super) fn access(&mut self) {
        for j in 0..self.height {
            for i in 0..self.width {
                let (x, y) = (i * 16, j * 16);
                let (id, kind) = self.cell(i, j);
                match kind {
                    "WARP_PANEL" => {
                        let letter = match id {
                            0x67 => b'A',
                            0x70..=0x76 => b'B' + (id - 0x70) as u8,
                            _ => continue,
                        };
                        let glow = match letter {
                            b'A' | b'B' => GOLD,
                            b'C' | b'D' => MINT,
                            b'E' | b'F' => 0xffa1cc,
                            _ => WHITE,
                        };
                        self.rect(x - 3, y - 2, 22, 22, SLATE);
                        self.bevel(x - 2, y - 2, 20, 20, [WHITE, TEAL, DARK]);
                        self.rect(x + 1, y + 1, 14, 14, INK);
                        self.label(x + 5, y + 3, letter, 2, glow);
                        for u in [0, 14] {
                            for v in [0, 14] {
                                self.rect(x + u, y + v, 2, 2, glow);
                            }
                        }
                        for u in [x - 5, x + 18] {
                            self.rect(u, y + 2, 3, 12, DARK);
                            for v in [3, 7, 11] {
                                self.rect(u + 1, y + v, 1, 2, glow);
                            }
                        }
                    }
                    "LADDER" | "STAIRCASE" | "STAIRCASE_73" => {
                        let up = match self.room {
                            Room::Cargo => i == 5,
                            Room::Operations => matches!(i, 5 | 15),
                            Room::Records => i == 13,
                            Room::Intake | Room::Relay => true,
                            _ => false,
                        };
                        self.rect(x - 1, y, 18, 16, INK);
                        for n in 0..5 {
                            let span = if up { n } else { 4 - n };
                            self.rect(x + 5 - span, y + 1 + n * 3, 6 + 2 * span, 2, SLATE);
                            self.rect(x + 5 - span, y + 1 + n * 3, 6 + 2 * span, 1, WHITE);
                        }
                        for u in [x - 1, x + 15] {
                            self.rect(u, y, 2, 14, AMBER);
                            self.rect(u, y, 2, 3, GOLD);
                        }
                        for n in 0..4 {
                            let v = if up { n } else { 3 - n };
                            self.rect(x + 6 - n, y + 19 + v, 4 + n * 2, 1, DARK);
                        }
                        for n in 0..4 {
                            let v = if up { n } else { 3 - n };
                            self.rect(x + 7 - n, y + 19 + v, 2 + n * 2, 1, WHITE);
                        }
                    }
                    "WARP_CARPET_DOWN" => {
                        self.rect(x, y - 4, 16, 20, RED);
                        self.rect(x, y - 3, 16, 2, CORAL);
                        for k in 0..5 {
                            self.rect(x + 3 + k, y + 4 + k, 10 - 2 * k, 1, WHITE);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    pub(super) fn shutter(&mut self, i: i32, j: i32, card: bool) {
        let (x, y) = (i * 16, j * 16);
        if !self.solid(i, j) {
            for u in [x, x + 29] {
                self.rect(u, y, 3, 32, IRON);
                self.rect(u, y + 13, 3, 6, MINT);
            }
            self.rect(x + 3, y + 29, 26, 2, SLATE);
            return;
        }
        self.bevel(x, y, 32, 32, [LIGHT, IRON, DARK]);
        for v in (y + 4..y + 26).step_by(4) {
            self.rect(x + 4, v, 24, 3, SLATE);
            self.rect(x + 4, v, 24, 1, BLUE);
        }
        self.rect(x + 15, y + 3, 2, 25, INK);
        self.stripes(x + 2, y + 26, 28, 5, GOLD);
        self.bevel(x + 9, y + 7, 14, 15, [STEEL, DARK, INK]);
        self.rect(x + 12, y + 10, 8, 2, CORAL);
        if card {
            self.rect(x + 12, y + 14, 8, 5, WHITE);
            self.rect(x + 12, y + 15, 8, 1, RED);
        } else {
            self.label(x + 14, y + 14, b'!', 1, GOLD);
        }
    }
}
