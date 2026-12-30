//! Camps and forest clearings along the Boundary Waters portages.

use super::super::{CLAY, COPPER, EAVE, GOLD, ICE, IVORY, LINE, PORCH, Plot, SLATE, SNOW, Sprite};

// A low backpacking fly over the southeast doorway.
const FLY: &[&str] = &[
    "......######",
    "....##+****+##",
    "...#**o+oo+oo*#",
    "..#*oo+****+oor#",
    ".#*oo+o####o+orr#",
    ".#oo+o#snnn#o+rr#",
    "#*o+o#ssgnnn#o+rr#",
    "#oo+o#s|nnnn#o+rr#",
    "#o+oo#s|nnnn#or+r#",
    "#r+or#s|nnnn#rr+d#",
    "#d+rr#=|nnnn#rd+d#",
    ".##dd#=|nnnn#dd##",
    "...############",
];

impl Sprite {
    // Let nearby trail art show through the moss and pine duff at the edges.
    // On islands there may be no dry tile to sample.
    pub(in crate::bevy_shell::building_pixels::art) fn pine_clearing(
        &mut self,
        plot: Plot,
        isolated: bool,
    ) {
        let [shade, moss, light, needles, stone] = if self.snow {
            [0x8aa6b9, 0xc1d9df, 0xd9ebed, 0xb7ced9, SNOW]
        } else {
            [0x426957, 0x789454, 0x9db567, 0xb09b63, 0xc2c1a7]
        };
        let (w, h) = (self.w, self.h);
        for y in 0..h {
            let v = plot.y * 8 + y;
            for x in 0..w {
                let u = plot.x * 8 + x;
                let across = (u + v / 3).rem_euclid(29);
                let edge = x.min(w - x - 1).min(y).min(h - y - 1);
                if !isolated && edge < 2 + (across / 4 + v / 5) % 6 {
                    continue;
                }
                let band = (v + u / 7 + across / 8).rem_euclid(17);
                let ink = match (band, across) {
                    (0, 2..=6) | (12, 20..=22) => stone,
                    (1, 1..=6) | (13, 20..=23) => shade,
                    (4..=6, 8..=17) | (14..=15, 4..=8) => needles,
                    (3..=7, 6..=22) | (13..=16, 1..=10) => light,
                    _ if y < h / 5 && band > 5 => shade,
                    _ => moss,
                };
                self.dot(x, y, ink);
            }
        }
        // A low fan of blueberry leaves on each side of the clearing.
        for (x, y) in [(4, h / 3), (w - 6, 2 * h / 3), (w / 3, h - 3)] {
            for (dx, rise) in [(-3, 3), (0, 5), (3, 2)] {
                self.girder((x, y), (x + dx, y - rise), shade);
                self.rect(x + dx - 1, y - rise - 1, 3, 1, light);
            }
        }
    }

    pub(super) fn camp(&mut self) {
        self.depth = EAVE;
        for (y, row) in FLY.iter().enumerate() {
            for (x, pixel) in row.bytes().enumerate() {
                let ink = match pixel {
                    b'#' => LINE,
                    b'+' => IVORY[4],
                    b'*' if self.snow && y < 3 => SNOW,
                    b'*' if self.snow && (y == 3 || y == 4 && x < 11) => ICE,
                    b'*' => 0xffb43d,
                    b'o' => 0xf56926,
                    b'r' => CLAY[2],
                    b'd' => CLAY[0],
                    b'n' => 0x1d2a40,
                    b's' => SLATE[2],
                    b'=' => SLATE[1],
                    b'|' => IVORY[2],
                    b'g' => GOLD,
                    _ => continue,
                };
                self.dot(x as i32 + 12, y as i32 + 12, ink);
            }
        }
        for (shoulder, peg) in [(15, 8), (27, 31)] {
            self.girder((shoulder, 18), (peg, 25), IVORY[3]);
            self.rect(peg, 24, 1, 3, LINE);
        }

        // The bedroll and rock explain the blocked ground beside the fly.
        self.depth = PORCH;
        for y in 24..31 {
            let x = 20 + (y - 24) / 3;
            self.rect(x, y, 6, 1, CLAY[1]);
            self.rect(x + 1, y, 4, 1, GOLD);
        }
        for x in 5..=13 {
            let roll = match x {
                5 | 13 => [COPPER[2], COPPER[1], COPPER[0]],
                7 | 11 => [SLATE[2], SLATE[0], LINE],
                _ => [COPPER[4], COPPER[3], COPPER[2]],
            };
            let y = 24 + i32::from(x == 5 || x == 13);
            self.courses(x, y, 1, &[LINE, roll[0], roll[1], roll[2], LINE]);
        }
        for x in 1_i32..13 {
            let v = (x - 6).abs();
            self.courses(x, 11 + v / 2, 1, &[SLATE[3], SLATE[2], SLATE[1], SLATE[0]]);
        }
    }
}
