//! Pocket guide to the Fair, with a north-up 5:4 print of the grounds.

use super::{BLUE, CORAL, Canvas, Ink, MINT, NAVY, OCHRE, PAPER, RUST};

const MEADOW: Ink = [143, 184, 116];
const PINE: Ink = [44, 108, 96];
const STRAW: Ink = [244, 211, 140];
const VERMILION: Ink = [255, 71, 40];

fn project((x, y): (i16, i16)) -> (i32, i32) {
    (
        4 + (5 * i32::from(x) + 2) / 4,
        18 + (5 * i32::from(y) + 2) / 4,
    )
}

impl Canvas {
    pub(super) fn fair_map(&mut self, here: (i16, i16), there: (i16, i16), gate_five: bool) {
        self.rect(0, 16, 160, 94, NAVY);
        self.rect(2, 17, 124, 92, PAPER);
        self.rect(4, 18, 120, 90, PINE);
        self.rect(27, 21, 89, 17, MEADOW);
        self.rect(9, 36, 112, 69, MEADOW);
        self.rect(9, 23, 18, 13, MEADOW);
        self.rect(115, 23, 7, 13, MEADOW);
        for (x, y) in [(6, 28), (18, 34), (25, 22), (119, 22), (122, 35)] {
            self.fir(x, y, 8, BLUE);
            self.rect(x - 1, y - 5, 2, 1, MINT);
        }
        self.guide_streets();
        if gate_five {
            self.guide_block(92, 64, 2, 6, OCHRE);
            self.guide_block(92, 70, 2, 2, PAPER);
            for x in [117, 122] {
                self.rect(x, 104, 2, 4, BLUE);
                self.rect(x, 104, 2, 1, CORAL);
            }
        }
        self.guide_venues();
        if gate_five {
            // The two flat seed pictures sit above the north stalls. The
            // graphic is a location pin, not a promise of a shortcut.
            self.guide_block(23, 2, 8, 4, OCHRE);
            self.guide_block(35, 2, 8, 4, MINT);
        } else {
            self.rect(20, 22, 5, 5, BLUE);
            self.rect(21, 23, 3, 3, MINT);
            self.rect(22, 22, 1, 5, OCHRE);
            self.rect(20, 24, 5, 1, OCHRE);
            self.rect(118, 26, 4, 2, RUST);
            self.rect(118, 25, 4, 1, STRAW);
        }
        self.souvenirs();
        self.guide_key();
        let (x, y) = project(here);
        let (u, v) = project(there);
        self.guide_pin(x, y, MINT, if y < 26 { 1 } else { -1 });
        self.guide_pin(u, v, VERMILION, if v > 99 { -1 } else { 1 });
    }

    fn guide_streets(&mut self) {
        // The gold walk turns south at the end of the plaza for Gate 5.
        for (x, y, w, h) in [
            (6, 6, 16, 2),
            (6, 6, 2, 14),
            (88, 8, 6, 2),
            (92, 8, 2, 8),
            (20, 4, 68, 2),
            (20, 10, 22, 4),
            (48, 4, 2, 30),
            (52, 12, 36, 6),
            (6, 26, 36, 6),
            (6, 34, 38, 2),
            (6, 44, 42, 2),
            (6, 52, 16, 4),
            (6, 60, 14, 2),
            (6, 64, 42, 2),
            (18, 34, 4, 30),
            (8, 18, 14, 4),
            (36, 20, 6, 12),
            (52, 24, 36, 4),
            (54, 30, 22, 2),
            (50, 34, 38, 2),
            (54, 42, 34, 4),
            (54, 54, 14, 2),
            (74, 52, 14, 2),
            (66, 46, 4, 18),
            (88, 4, 2, 60),
            (74, 28, 2, 14),
            (10, 26, 2, 18),
            (52, 44, 2, 20),
        ] {
            self.guide_block(x, y, w, h, PAPER);
        }
        for (x, y, w, h) in [
            (48, 64, 46, 2),
            (48, 34, 2, 32),
            (20, 34, 28, 2),
            (20, 18, 2, 16),
            (10, 18, 10, 2),
        ] {
            self.guide_block(x, y, w, h, OCHRE);
        }
    }

    fn guide_block(&mut self, x: i16, y: i16, w: i16, h: i16, color: Ink) {
        let (a, b) = project((x, y));
        let (u, v) = project((x + w, y + h));
        self.rect(a, b, u - a, v - b, color);
    }

    fn guide_venues(&mut self) {
        for (x, y, w, c) in [
            (10, 14, 14, BLUE),
            (28, 14, 16, CORAL),
            (54, 8, 32, RUST),
            (6, 48, 10, RUST),
            (74, 48, 12, BLUE),
            (36, 60, 12, CORAL),
            (52, 60, 14, BLUE),
        ] {
            self.guide_block(x, y, w, 4, NAVY);
            let (u, v) = project((x, y));
            self.rect(u, v - 2, 5 * i32::from(w) / 4, 4, c);
            self.rect(u + 1, v - 1, 5 * i32::from(w) / 4 - 2, 1, PAPER);
            self.rect(u + 1, v + 3, 2, 2, STRAW);
        }
        for (x, y) in [
            (25, 8),
            (35, 8),
            (7, 38),
            (15, 38),
            (9, 24),
            (17, 24),
            (25, 24),
            (33, 24),
            (57, 22),
            (65, 22),
            (73, 22),
            (81, 22),
            (55, 40),
            (63, 40),
            (71, 40),
            (79, 40),
            (7, 58),
            (15, 58),
            (21, 64),
            (79, 58),
            (87, 58),
        ] {
            let (u, v) = project((x, y));
            self.rect(u - 2, v - 3, 6, 5, NAVY);
            self.rect(u - 2, v - 3, 6, 2, CORAL);
            self.rect(u, v - 3, 2, 2, PAPER);
            self.rect(u - 1, v, 4, 1, OCHRE);
        }
        self.guide_block(24, 46, 16, 12, RUST);
        self.guide_block(25, 47, 14, 10, STRAW);
        self.guide_block(30, 56, 4, 2, PAPER);
        self.guide_block(54, 48, 14, 4, PINE);
        self.guide_block(54, 56, 14, 4, PINE);
        for (x, y) in [
            (29, 49),
            (35, 49),
            (29, 53),
            (35, 53),
            (57, 49),
            (65, 49),
            (57, 57),
            (65, 57),
        ] {
            let (u, v) = project((x, y));
            self.rect(u - 1, v - 1, 3, 3, CORAL);
            self.rect(u, v, 1, 1, PAPER);
        }
        let (x, y) = project((24, 42));
        self.rect(x, y - 4, 1, 6, NAVY);
        self.rect(x - 2, y - 8, 5, 5, RUST);
        self.rect(x - 1, y - 9, 3, 7, VERMILION);
        self.rect(x - 1, y - 8, 1, 2, PAPER);
    }

    fn souvenirs(&mut self) {
        // Marquee pennants, a gambrel and a pale blue milk bottle.
        for x in [17, 31] {
            self.rect(x, 30, 1, 5, NAVY);
            self.rect(x + 1, 30, 3, 2, CORAL);
        }
        for i in 0..4 {
            self.rect(17 - i, 33 + i, 12 + 2 * i, 1, BLUE);
            self.rect(11 - i, 72 + i, 5 + 2 * i, 1, RUST);
            self.rect(101 - i, 72 + i, 5 + 2 * i, 1, BLUE);
        }
        self.rect(18, 38, 11, 1, OCHRE);
        for x in [18, 22, 26] {
            self.rect(x, 39, 2, 2, PAPER);
        }
        for i in 0..5 {
            self.rect(11 + i, 77 + i, 1, 1, PAPER);
            self.rect(15 - i, 77 + i, 1, 1, PAPER);
        }
        self.rect(100, 77, 6, 5, MINT);
        self.rect(102, 74, 2, 3, PAPER);
        self.rect(101, 74, 4, 1, CORAL);
        self.rect(101, 77, 4, 5, PAPER);
        self.rect(102, 78, 3, 2, BLUE);
        self.rect(102, 89, 3, 4, PAPER);
        self.rect(101, 90, 5, 2, PAPER);
        self.rect(103, 89, 1, 4, CORAL);
        self.rect(102, 90, 3, 1, CORAL);
        // The long concession row, with a roast corn sign at the counter.
        for x in (72..111).step_by(4) {
            self.rect(x, 26, 2, 4, CORAL);
        }
        for i in 0..8 {
            let y = 27 - i / 2;
            self.rect(75 + i, y, 1, 4, NAVY);
            self.rect(75 + i, y + 1, 1, 2, OCHRE);
            if i % 2 == 0 {
                self.rect(75 + i, y + 1, 1, 1, PAPER);
            }
        }
        self.rect(74, 28, 3, 2, MINT);
        // The wheel beside the game booths and the ring toss pegs.
        for dy in -5..=5 {
            for dx in -5..=5 {
                let r = dx * dx + dy * dy;
                if (17..=27).contains(&r)
                    || (r < 17 && (dx == 0 || dy == 0 || dx == dy || dx == -dy))
                {
                    self.rect(15 + dx, 47 + dy, 1, 1, NAVY);
                }
            }
        }
        for (dx, dy) in [(0, -5), (-4, -3), (-4, 3), (0, 5), (4, 3), (4, -3)] {
            self.rect(14 + dx, 47 + dy, 2, 2, CORAL);
            self.rect(14 + dx, 47 + dy, 1, 1, STRAW);
        }
        self.rect(14, 46, 3, 3, OCHRE);
        for x in [23, 26, 29] {
            self.rect(x, 44, 1, 4, NAVY);
        }
        self.rect(24, 45, 5, 1, OCHRE);
        for (x, y) in [
            (20, 61),
            (38, 54),
            (89, 53),
            (59, 68),
            (55, 89),
            (111, 43),
            (108, 69),
            (44, 28),
        ] {
            self.fir(x, y, 5, PINE);
            self.fir(x + 3, y + 1, 4, PINE);
        }
    }

    fn guide_key(&mut self) {
        self.label(140, 19, "N", PAPER);
        for i in 0..5 {
            self.rect(142 - i, 28 + i, 2 * i + 1, 1, OCHRE);
        }
        self.rect(141, 33, 3, 4, OCHRE);
        self.guide_pin(142, 49, MINT, -1);
        self.label(134, 52, "YOU", MINT);
        self.guide_pin(142, 65, VERMILION, 1);
        self.label(137, 77, "GO", PAPER);
        self.rect(133, 89, 19, 2, OCHRE);
        self.label(131, 95, "MAIN", OCHRE);
    }

    fn guide_pin(&mut self, x: i32, y: i32, color: Ink, side: i32) {
        for i in 0..=10 {
            let width = if i <= 6 { i } else { 5 - (i - 7).max(0) };
            let row = y + side * i;
            if (16..110).contains(&row) {
                self.rect(x - width - 1, row, 2 * width + 3, 1, NAVY);
                if width >= 2 && i < 10 {
                    self.rect(x - width + 1, row, 2 * width - 1, 1, color);
                }
                if (5..=7).contains(&i) {
                    self.rect(x - 1, row, 3, 1, NAVY);
                }
            }
        }
    }
}
