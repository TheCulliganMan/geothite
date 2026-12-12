//! The fair insert in the field journal, printed at native LCD resolution.

use super::super::FAIR_STOPS;
use super::{BLUE, CORAL, Canvas, Entry, Ink, MINT, NAVY, OCHRE, PAPER, RUST};

const PLUM: Ink = [65, 40, 76];
const STRAW: Ink = [211, 161, 95];
const TEAL: Ink = [16, 99, 92];

impl Canvas {
    pub(super) fn stamp_strip(&mut self, entry: &Entry) {
        self.label(94, 4, &entry.heading, OCHRE);
        for x in [53, 106] {
            for y in (60..79).step_by(3) {
                self.rect(x, y, 1, 2, STRAW);
            }
        }
        for (i, ((place, _), &stamped)) in FAIR_STOPS.iter().zip(&entry.marks).enumerate() {
            let x = 27 + 53 * i as i32;
            let ink = if stamped { TEAL } else { RUST };
            self.label(x - place.len() as i32 * 3, 72, place, ink);
            // Scalloped ink seals replace the empty punch circles.
            self.rect(x - 3, 60, 7, 10, ink);
            self.rect(x - 5, 62, 11, 6, ink);
            self.rect(x - 4, 61, 9, 8, ink);
            if stamped {
                for d in 0..3 {
                    self.rect(x - 3 + d, 64 + d, 2, 2, PAPER);
                }
                for d in 0..5 {
                    self.rect(x + d - 1, 66 - d, 2, 2, PAPER);
                }
                for side in [-1, 1] {
                    self.rect(x + side * 9 - 1, 64, 3, 1, STRAW);
                    self.rect(x + side * 9, 63, 1, 3, STRAW);
                }
            } else {
                self.rect(x - 2, 61, 5, 8, PAPER);
                self.rect(x - 4, 63, 9, 4, PAPER);
                self.rect(x - 3, 62, 7, 6, PAPER);
            }
        }
        for x in (6..154).step_by(4) {
            self.rect(x, 91, 2, 1, STRAW);
        }
    }

    pub(super) fn midway(&mut self, encore: bool) {
        if encore {
            for (x, y, color) in [(56, 26, OCHRE), (92, 22, MINT), (126, 28, PAPER)] {
                self.rect(x - 1, y, 3, 1, PAPER);
                self.rect(x, y - 1, 1, 3, PAPER);
                for (dx, dy) in [(0, 3), (2, 2), (3, 0), (2, -2)] {
                    for sign in [-1, 1] {
                        for r in [1, 2] {
                            self.rect(x + dx * sign * r, y + dy * sign * r, 1, 1, color);
                        }
                    }
                }
            }
        }
        // The midway wheel's seats hang vertically, even at the rim.
        for d in -15i32..=15 {
            for h in -15i32..=15 {
                let radius_squared = d * d + h * h;
                if (195..=230).contains(&radius_squared)
                    || (radius_squared < 195 && (d == 0 || h == 0 || d.abs() == h.abs()))
                {
                    self.rect(28 + d, 34 + h, 1, 1, PLUM);
                }
                if (164..=189).contains(&radius_squared) {
                    self.rect(28 + d, 34 + h, 1, 1, OCHRE);
                }
            }
        }
        for (dx, dy) in [
            (0, 15),
            (6, 14),
            (11, 11),
            (14, 6),
            (15, 0),
            (14, -6),
            (11, -11),
            (6, -14),
        ] {
            for sign in [-1, 1] {
                let (x, y) = (28 + sign * dx, 34 + sign * dy);
                self.rect(x - 1, y - 1, 3, 3, NAVY);
                self.rect(x - 2, y, 5, 2, PLUM);
                self.rect(x - 1, y, 3, 1, if dx % 2 == 0 { MINT } else { CORAL });
                self.rect(x, y - 1, 1, 1, PAPER);
            }
        }
        for i in 0..20 {
            self.rect(27 - i / 2, 34 + i, 2, 1, NAVY);
            self.rect(28 + i / 2, 34 + i, 2, 1, NAVY);
        }
        self.rect(26, 32, 5, 5, PLUM);
        self.rect(27, 33, 3, 3, OCHRE);
        // Two striped tents, pennants and a sagging string of warm bulbs.
        for (x, top, color) in [(74, 28, CORAL), (116, 35, TEAL)] {
            self.rect(x, top - 7, 1, 8, NAVY);
            for i in 0..8 {
                self.rect(x + 1 + i, top - 7 + i / 4, 1, 4 - i / 2, color);
            }
            for y in top..=43 {
                let w = (y - top) * 25 / (43 - top);
                self.rect(x - w, y, 2 * w + 1, 1, color);
                for side in [-1, 1] {
                    self.rect(x + side * w / 2 - w / 8, y, 1 + w / 4, 1, PAPER);
                }
            }
            self.rect(x - 23, 44, 47, 9, PLUM);
            for k in -2i32..=2 {
                let col = x + k * 10;
                self.rect(col - 4, 43, 9, 2, if k % 2 == 0 { color } else { PAPER });
                self.rect(col - 3, 46, 7, 4, OCHRE);
                self.rect(col - 3, 46, 7, 1, PAPER);
            }
        }
        for i in 0i32..=44 {
            let y = 36 - (i - 22).pow(2) / 53;
            self.rect(116 + i, y, 1, 1, PLUM);
            if i % 5 == 0 {
                self.rect(116 + i, y + 1, 1, 2, PAPER);
            }
        }
        // The red balloon above a sea of heads.
        for i in 0..20 {
            self.rect(146 + (i / 4) % 2, 32 + i, 1, 1, NAVY);
        }
        self.rect(142, 22, 9, 8, RUST);
        self.rect(143, 20, 7, 11, RUST);
        self.rect(145, 30, 3, 3, RUST);
        self.rect(142, 22, 8, 6, CORAL);
        self.rect(143, 20, 6, 10, CORAL);
        self.rect(144, 22, 2, 2, PAPER);
        self.rect(0, 52, 160, 5, BLUE);
        for i in 0..26 {
            let x = 6 * i + 4;
            let y = 48 + (i * 7 % 5);
            self.rect(x - 1, y, 3, 4, NAVY);
            self.rect(x - 3, y + 4, 7, 53 - y, NAVY);
            if i % 4 == 0 {
                self.rect(x - 2, y, 5, 1, OCHRE);
            }
        }
    }
}
