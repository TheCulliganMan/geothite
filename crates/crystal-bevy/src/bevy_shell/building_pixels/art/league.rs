//! The Ely League. The doorway and the crest share the axis of the two
//! registered warps. The public stair is a separate, walkable street plot.

use super::{
    BERRY, BRASS, EAVE, GOLD, ICE, LAKE, LIGHT, LINE, LIT, PORCH, SLATE, SNOW, Sprite, TRIM, WALL,
};

const GRANITE: [u32; 5] = [0x27314c, 0x536385, 0x899ebe, 0xc0d5df, 0xf5f1dd];
const BLUE: [u32; 5] = [0x181e40, 0x293677, 0x38589c, 0x5386bb, 0x7db6dc];

impl Sprite {
    pub(super) fn league(&mut self) {
        let c = self.door;
        // A single crown of blue slate climbs above the two lower wings.
        // The stock arena's marquee would obscure both the seal and the arch.
        self.depth = WALL;
        self.rect(1, 39, 126, 57, LINE);
        self.rect(2, 40, 124, 53, GRANITE[2]);
        for y in (45..90).step_by(6) {
            self.rect(2, y, 124, 1, GRANITE[1]);
            for x in (2 + (y / 6 % 2) * 8..126).step_by(16) {
                self.rect(x, y - 5, 1, 5, GRANITE[1]);
            }
        }
        self.courses(
            1,
            87,
            126,
            &[LINE, SNOW, ICE, GRANITE[1], GRANITE[2], GRANITE[1], BLUE[0]],
        );
        for x in [0, 94] {
            self.league_window(x + 16);
            self.league_column(x + 5, 47, 89);
            self.league_column(x + 28, 47, 89);
            self.depth = EAVE;
            for row in 0..19 {
                let inset = (18 - row) / 2;
                self.rect(x + inset, 23 + row, 34 - 2 * inset, 1, BLUE[0]);
                self.rect(
                    x + inset + 1,
                    23 + row,
                    32 - 2 * inset,
                    1,
                    [BLUE[1], BLUE[2], BLUE[2], BLUE[3]][(row % 4) as usize],
                );
            }
            self.courses(x, 41, 34, &[LINE, GOLD, BRASS, BLUE[0], BLUE[2], BLUE[0]]);
            self.courses(x + 7, 22, 20, &[LINE, SNOW, SNOW, ICE]);
            for d in 0..8 {
                let y = 24 + 2 * d;
                self.rect(x + 7 - d, y, 2, 3, SNOW);
                self.rect(x + 25 + d, y, 2, 3, ICE);
            }
        }
        // Go all the way up to the peak on the northern approach. Keep
        // the seal low enough to read when the player stands on the steps.
        self.depth = TRIM;
        self.rect(29, 37, 70, 58, BLUE[0]);
        self.rect(31, 37, 66, 53, BLUE[1]);
        self.league_portal(c);
        for x in [35, 92] {
            self.league_column(x, 43, 95);
        }
        self.depth = EAVE;
        for x in 24..104 {
            let dist = (2 * x + 1 - 2 * c).abs() / 2;
            let top = 6 + dist * 3 / 4;
            self.rect(x, top, 1, 43 - top, BLUE[0]);
            self.rect(x, top + 2, 1, 40 - top, BLUE[2]);
            self.rect(x, top + 6, 1, 36 - top, BLUE[1]);
            self.courses(x, top + 1, 1, &[SNOW, SNOW, ICE, BLUE[0], GOLD, BRASS]);
        }
        self.courses(25, 41, 78, &[LINE, LIGHT, GOLD, BLUE[0], BLUE[2], BLUE[0]]);
        self.depth = PORCH;
        // Snow-dusted shoulders of the gable, with the North Star inset.
        for d in 0..13 {
            let half = if d < 9 { 1 + d / 3 } else { 13 - d };
            self.rect(c - half, 2 + d, half * 2, 1, GOLD);
        }
        self.league_star(c, 26, GOLD | LIT, LIGHT | LIT);
        for x in [38, 89] {
            self.league_banner(x);
        }
        self.league_seal(c, 44);
    }

    fn league_column(&mut self, x: i32, top: i32, foot: i32) {
        self.depth = TRIM;
        self.rect(x - 4, top, 9, foot - top, LINE);
        for (i, ink) in [
            GRANITE[2], GRANITE[4], GRANITE[3], GRANITE[2], GRANITE[3], GRANITE[2], GRANITE[1],
        ]
        .into_iter()
        .enumerate()
        {
            self.rect(x - 3 + i as i32, top, 1, foot - top, ink);
        }
        self.courses(x - 5, top, 11, &[LINE, LIGHT, GOLD, BRASS, LINE]);
        self.courses(
            x - 5,
            foot - 6,
            11,
            &[LINE, GOLD, BRASS, GRANITE[1], GRANITE[3], GRANITE[2], LINE],
        );
    }

    fn league_window(&mut self, c: i32) {
        let glass = if self.night {
            [BRASS | LIT, GOLD | LIT, LIGHT | LIT]
        } else {
            [LAKE[2], LAKE[3], ICE]
        };
        for dx in -6i32..=6 {
            let y = 49 + dx.abs() * dx.abs() / 7;
            self.rect(c + dx, y, 1, 33, BLUE[0]);
            if dx.abs() < 6 && dx != 0 {
                self.rect(c + dx, y + 2, 1, 79 - y, glass[usize::from(dx < 0)]);
                self.rect(c + dx, y + 3, 1, 4, glass[2]);
            }
        }
        for y in [61, 74] {
            self.rect(c - 6, y, 13, 1, BLUE[0]);
        }
        self.courses(c - 7, 82, 15, &[LINE, SNOW, ICE, SLATE[1]]);
    }

    fn league_banner(&mut self, c: i32) {
        self.courses(c - 6, 48, 13, &[LINE, LIGHT, BRASS, LINE]);
        for dx in -5i32..=5 {
            let end = 22 + dx.abs();
            self.rect(c + dx, 52, 1, end, BERRY[0]);
            let color = match dx.abs() {
                5 => BRASS,
                4 => GOLD,
                3 => BERRY[1],
                _ => BERRY[2],
            };
            self.rect(c + dx, 52, 1, end - 2, color);
            self.dot(c + dx, 51 + end, GOLD);
        }
        for i in 0..4 {
            self.rect(c - i, 64 - (3 - i) * 2, 2 * i + 1, 13 - i * 4, GOLD);
        }
        self.lantern(c, 80);
    }

    fn league_portal(&mut self, c: i32) {
        self.depth = TRIM;
        // The two 16-pixel door leaves sit between the gold jambs.
        for dx in -20i32..20 {
            let radial = (2 * dx + 1).abs() / 2;
            let y = 50 + radial * radial / 20;
            self.rect(c + dx, y, 1, 96 - y, LINE);
            if radial >= 16 {
                let ink = [BRASS, GOLD, LIGHT, BLUE[0]][(radial - 16) as usize];
                self.rect(c + dx, y + 2, 1, 93 - y, ink);
            } else {
                self.courses(c + dx, y, 1, &[LINE, GOLD, LIGHT, BRASS]);
                // Fanlight above the doors. Copper ribs divide the glass
                // into sunbeams converging on the central keystone.
                for row in y + 5..70 {
                    let rise = 70 - row;
                    let ink = if radial == 0 || (rise - radial).abs() <= 1 {
                        BLUE[1]
                    } else if radial * radial + rise * rise <= 25 {
                        LIGHT | LIT
                    } else if row <= y + 6 {
                        BRASS
                    } else if radial > rise {
                        BRASS | LIT
                    } else {
                        GOLD | LIT
                    };
                    self.dot(c + dx, row, ink);
                }
            }
        }
        self.courses(c - 16, 70, 32, &[LINE, BRASS, GOLD, LINE]);
        for x in [c - 16, c] {
            self.rect(x + 1, 74, 14, 18, BLUE[2]);
            self.rect(x + 2, 75, 12, 15, BLUE[3]);
            self.rect(x + 3, 76, 10, 14, BLUE[1]);
            self.rect(x + 4, 77, 8, 12, BLUE[0]);
            self.rect(x + 4, 77, 8, 6, BLUE[2]);
            self.rect(x + 4, 78, 8, 1, LAKE[3]);
        }
        for x in [c - 4, c + 2] {
            self.rect(x, 82, 2, 5, BRASS);
            self.rect(x, 82, 1, 4, LIGHT | LIT);
        }
        self.courses(c - 16, 92, 32, &[GOLD, BRASS, BERRY[1], BERRY[2]]);
    }

    fn league_star(&mut self, c: i32, y: i32, edge: u32, face: u32) {
        for d in -9i32..=9 {
            let half = match d.abs() {
                0 => 9,
                1 => 6,
                2 => 4,
                3 => 3,
                4 | 5 => 2,
                _ => 1,
            };
            self.rect(c - half, y + d, 2 * half, 1, edge);
            self.rect(c - half + 1, y + d, half, 1, face);
        }
    }

    fn league_seal(&mut self, c: i32, y: i32) {
        // Two courses of swept, gilded feathers lead into the enamel badge.
        for side in [-1, 1] {
            for d in 7..24 {
                let x = c + side * d - i32::from(side > 0);
                let top = y - (d - 5) / 3;
                self.courses(x, top, 1, &[LINE, LIGHT, GOLD, BRASS, LINE]);
                if d < 18 {
                    self.courses(x, top + 5, 1, &[LIGHT, GOLD, BRASS, LINE]);
                }
            }
        }
        for dy in -11..=11 {
            for dx in -11..11 {
                let d = (2 * dx + 1) * (2 * dx + 1) + 4 * dy * dy;
                let ink = match d {
                    0..=20 => LIGHT | LIT,
                    21..=50 => LINE,
                    51..=240 if dy < -1 => BERRY[2],
                    51..=240 if dy > 1 => SNOW,
                    51..=321 => LINE,
                    322..=399 => {
                        if dy < 0 {
                            LIGHT | LIT
                        } else {
                            GOLD
                        }
                    }
                    400..=471 => LINE,
                    _ => continue,
                };
                self.dot(c + dx, y + dy, ink);
            }
        }
        self.rect(c - 5, y - 5, 3, 2, BERRY[4]);
    }

    pub(super) fn league_steps(&mut self) {
        self.depth = WALL;
        // Keep the lower two rows level for the plaza's standing actors.
        for y in (32..64).step_by(16) {
            for x in (0..128).step_by(16) {
                self.rect(x, y, 16, 16, GRANITE[2]);
                self.rect(x, y, 15, 15, SNOW);
                self.rect(x + 1, y + 1, 14, 14, GRANITE[3]);
                self.rect(x + 2, y + 2, 12, 12, 0xd5dfe1);
            }
        }
        for d in -13i32..=13 {
            let half = 13 - d.abs();
            self.rect(64 - half, 47 + d, half * 2, 1, GRANITE[1]);
            if half > 1 {
                self.rect(65 - half, 47 + d, half * 2 - 2, 1, GRANITE[2]);
            }
        }
        self.league_star(64, 47, LIGHT, GRANITE[4]);

        // Ivory nosings frame a crimson runner, exactly as wide as both
        // door leaves. All four centre squares are walkable on every tread.
        for y in (0..32).step_by(4) {
            self.courses(32, y, 64, &[SNOW, GRANITE[3], GRANITE[2], GRANITE[1]]);
            self.courses(48, y, 32, &[BERRY[3], BERRY[2], BERRY[2], BERRY[1]]);
            for x in [48, 78] {
                self.courses(x, y, 2, &[LIGHT, GOLD, GOLD, BRASS]);
            }
        }
        for (bed, pine, lamp) in [(0, 10, 26), (96, 117, 101)] {
            self.depth = TRIM;
            self.rect(bed, 0, 32, 32, GRANITE[1]);
            self.rect(bed + 1, 0, 30, 25, ICE);
            self.rect(bed + 2, 0, 28, 21, SNOW);
            self.courses(
                bed,
                25,
                32,
                &[LINE, SNOW, ICE, GRANITE[1], GRANITE[2], GRANITE[1], LINE],
            );
            self.depth = PORCH;
            self.spruce(pine, 32);
            self.rect(lamp - 3, 0, 7, 31, BLUE[0]);
            self.rect(lamp - 2, 0, 5, 30, BLUE[2]);
            self.rect(lamp - 1, 0, 2, 30, BLUE[3]);
            self.courses(
                lamp - 4,
                24,
                9,
                &[LINE, GOLD, BRASS, BLUE[0], BLUE[2], BLUE[1], LINE],
            );
            self.rect(lamp - 4, 10, 9, 13, LINE);
            self.rect(lamp - 3, 11, 7, 11, BRASS);
            self.rect(lamp - 2, 12, 5, 9, GOLD | LIT);
            self.rect(lamp - 1, 13, 3, 6, LIGHT | LIT);
            self.courses(lamp - 5, 7, 11, &[SNOW, ICE, BLUE[0], GOLD, LINE]);
            self.courses(lamp - 2, 4, 5, &[LINE, GOLD, BRASS]);
        }
    }
}
