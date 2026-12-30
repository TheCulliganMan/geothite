//! Two workshops flanking the mill clinic and the barrel vaults by Ore Scale.
//! The display bays face the two outdoor vendors. The eastern bay is a door.

use super::{
    BEAM, BERRY, BRASS, BRICK, COPPER, EAVE, GOLD, IVORY, LAKE, LIGHT, LINE, LIT, PINE, PORCH,
    SLATE, STONE, Sprite, TRIM, WALL,
};

impl Sprite {
    pub(super) fn berry_bins(&mut self) {
        self.depth = EAVE;
        for x in [6, 26] {
            self.rect(x, 44, 2, 16, BEAM);
            self.rect(x, 44, 1, 14, BRASS);
        }
        self.rect(7, 51, 20, 10, LINE);
        for i in 0..7 {
            let x = 6 + i * 3;
            let cloth = if i % 2 == 0 { PINE } else { IVORY };
            self.rect(x, 43, 3, 6, cloth[2]);
            self.rect(x, 43, 3, 2, cloth[4]);
            self.rect(x, 46, 3, 2, cloth[3]);
            self.rect(x + 1, 49, 1, 1, cloth[1]);
        }
        for (x, light, dark) in [
            (8, BERRY[3], BERRY[2]),
            (14, LAKE[4], LAKE[2]),
            (20, GOLD, BRASS),
        ] {
            for y in [51, 55] {
                for dx in [0, 3] {
                    self.rect(x + dx, y, 2, 2, dark);
                    self.dot(x + dx, y, light);
                    self.dot(x + dx + 1, y - 1, PINE[3]);
                }
                self.courses(x, y + 2, 5, &[BRASS, BEAM]);
            }
        }
    }

    pub(super) fn mill_row(&mut self) {
        let soda = self.is_site("MN_MINNEAPOLIS_SODA_WORKS");
        let trim = if soda { PINE } else { SLATE };
        self.wall = BRICK;
        self.roof = trim;
        self.front(16);
        self.depth = EAVE;
        if soda {
            for (x, y) in [(2, 9), (9, 5), (20, 1)] {
                self.rect(x, y, 64 - 2 * x, 18 - y, LINE);
                self.rect(x + 1, y + 1, 62 - 2 * x, 17 - y, BRICK[2]);
                self.courses(x, y, 64 - 2 * x, &[LINE, STONE[4], STONE[2]]);
            }
            for x in (23..43).step_by(4) {
                self.rect(x, 6, 2, 5, BRICK[0]);
                self.rect(x, 6, 2, 1, BRICK[4]);
            }
        } else {
            for x in 1..63 {
                let pane = (x - 1) % 21;
                let y = 1 + pane / 2;
                self.rect(x, y, 1, 19 - y, LINE);
                if pane % 7 > 1 {
                    self.rect(x, y + 4, 1, 14 - y, COPPER[1]);
                    self.dot(x, y + 4, COPPER[3]);
                    if self.night {
                        self.rect(x, 15, 1, 2, GOLD | LIT);
                    }
                }
                self.courses(x, y, 1, &[LINE, COPPER[4], COPPER[2], LINE]);
            }
        }
        self.courses(1, 18, 62, &[LINE, trim[3], trim[1], LINE]);
        self.depth = TRIM;
        for left in [7, 36] {
            self.window(left, 23, 20, 9, false);
            self.courses(left - 1, 32, 22, &[LINE, STONE[4], STONE[2]]);
        }
        self.depth = PORCH;
        self.window(6, 40, 21, 17, false);
        self.rect(6, 54, 21, 3, BEAM);
        if soda {
            for x in (8..25).step_by(4) {
                self.rect(x, 49, 3, 6, LINE);
                self.rect(x + 1, 47, 1, 6, LAKE[3]);
                self.rect(x, 51, 3, 2, if x % 8 == 0 { BERRY[3] } else { GOLD });
                self.dot(x + 1, 48, LIGHT);
            }
            for x in (3..57).step_by(6) {
                let swatch = if x % 12 == 3 { PINE } else { IVORY };
                self.courses(x, 35, 6, &[LINE, swatch[4], swatch[3], swatch[2], swatch[1], LINE]);
                self.courses(x + 1, 39, 4, &[swatch[2], swatch[1], LINE]);
            }
            self.motif(24, 20, &[
                "   ooooo   +  ",
                "   o###o      ",
                "    o+o   +   ",
                "    o+o       ",
                "   o+=.o   +  ",
                "  o+===.o     ",
                "  o+===.o     ",
                "  o#####o     ",
                "  o#+++#o    ",
                "  o#####o     ",
                "  o====.o     ",
                "  o.....o     ",
                "   ooooo      ",
            ], [LINE, LAKE[1], LAKE[3], BERRY[3], LIGHT | LIT]);
        } else {
            self.courses(3, 35, 56, &[LINE, COPPER[4], COPPER[3], COPPER[1], LINE]);
            for x in [11, 20] {
                self.lantern(x, 44);
            }
            self.motif(24, 19, &[
                "    ooooo    ",
                "   o=====o   ",
                "   o=   =o   ",
                "  oooooooo   ",
                " o########o  ",
                "o==========o ",
                " oo#++++#oo  ",
                " oo#++++#oo  ",
                " oo#++++#oo  ",
                " oo#++++#oo  ",
                " oo#++++#oo  ",
                " o========o  ",
                "o==========o ",
                "oooooooooooo ",
            ], [LINE, SLATE[1], BRASS, GOLD | LIT, LIGHT | LIT]);
        }
        self.courses(4, 56, 25, &[LINE, STONE[4], STONE[2], BEAM]);
        self.oak_door();
        self.lantern(54, 42);
    }

    pub(super) fn josies_porch(&mut self) {
        self.wall = IVORY;
        self.roof = LAKE;
        self.front(28);
        self.depth = TRIM;
        self.window(6, 38, 8, 15, false);
        self.window(37, 37, 19, 16, false);
        for x in [4, 33, 57] {
            self.rect(x, 33, 3, 27, BEAM);
            self.rect(x, 34, 1, 25, LIGHT);
            self.courses(x - 1, 55, 5, &[LINE, IVORY[4], IVORY[3], IVORY[2], LINE]);
        }
        self.depth = EAVE;
        for x in 0..64 {
            let delta = (x - 31i32).abs();
            let top = 1 + delta * 2 / 3;
            self.rect(x, top, 1, 31 - top, LINE);
            for y in top + 1..26 {
                let ink = if self.snow {
                    if x < 32 { super::SNOW } else { super::ICE }
                } else {
                    LAKE[1 + ((x / 5 + y / 4) % 3) as usize]
                };
                self.dot(x, y, ink);
            }
            self.courses(x, top, 1, &[LINE, LAKE[3], LAKE[1], LINE, LIGHT, IVORY[3]]);
            self.courses(x, 27, 1, &[LINE, LIGHT, IVORY[3], BEAM]);
        }
        self.motif(23, 10, &[
            "       oooo      ",
            "    ooo====ooo   ",
            "   o==oooooo==o  ",
            "  o=o....++++o=o ",
            " o=o..++####+.o=o",
            " o=o.+######+.o=o",
            " o=o.+#####+..o=o",
            " o=o..++++....o=o",
            "  o=o......+.o=o ",
            "   o==oooooo==o  ",
            "    ooo====ooo   ",
            "       oooo      ",
        ], [LINE, LAKE[0], BRASS, GOLD, LIGHT]);
        self.depth = PORCH;
        self.kind = super::Kind::House;
        self.oak_door();
        self.courses(13, 34, 23, &[LINE, PINE[4], PINE[2], PINE[1], LINE]);
        self.lantern(34, 36);
        self.courses(37, 54, 20, &[LINE, PINE[3], PINE[2], BEAM]);
        self.motif(40, 44, &[
            "    ooooo     ",
            " oooo###ooo##o",
            "o====ooo=====o",
            "o===o+++o===.o",
            "o==o+..==o==.o",
            "o==o+...=o==.o",
            "o===o===o===.o",
            "o....ooo.....o",
            " oooooooooooo ",
        ], [LINE, SLATE[1], LAKE[2], GOLD, LIGHT]);
        self.greenery(8, 60, 1);
    }

    pub(super) fn rigging_loft(&mut self) {
        self.roof = COPPER;
        self.wall = BRICK;
        self.front(30);
        self.depth = WALL;
        for x in [6, 29, 62, 85] {
            self.courses(x - 2, 1, 9, &[LINE, SLATE[3], SLATE[1], LINE]);
            self.rect(x, 5, 5, 18, SLATE[0]);
            self.rect(x + 1, 5, 2, 15, SLATE[2]);
        }
        self.depth = EAVE;
        for center in [25, 70] {
            for i in -23i32..=22 {
                let top = 7 + i * i / 50;
                let x = center + i;
                self.rect(x, top, 1, 34 - top, LINE);
                self.rect(x, top + 1, 1, 31 - top, BERRY[if i % 6 == 0 { 1 } else { 2 }]);
                self.courses(x, top + 7, 1, &[BERRY[4], BERRY[1]]);
                self.courses(x, top + 13, 1, &[LINE, STONE[4], STONE[2], LINE]);
            }
            self.courses(center - 8, 24, 16, &[LINE, SLATE[3], SLATE[1], SLATE[3], SLATE[1], LINE]);
        }
        self.courses(1, 32, 94, &[LINE, COPPER[4], COPPER[2], LINE]);
        self.depth = TRIM;
        for left in [8, 37, 66] {
            self.window(left, 40, 22, 16, false);
            self.courses(left - 1, 56, 24, &[STONE[3], STONE[1], LINE]);
        }
        for x in [3, 31, 59, 87] {
            self.rect(x, 36, 5, 53, BRICK[1]);
            self.rect(x, 36, 2, 51, BRICK[4]);
            self.courses(x - 1, 84, 7, &[LINE, SLATE[3], SLATE[2], SLATE[1], LINE]);
        }
        self.courses(2, 60, 92, &[LINE, SLATE[3], SLATE[1], STONE[3], BEAM]);
        for x in [10, 65] {
            for y in (69..86).step_by(4) {
                self.courses(x, y, 19, &[LINE, SLATE[3], SLATE[1], SLATE[0]]);
            }
        }
        self.depth = PORCH;
        self.oak_door();
        self.lantern(26, 68);
        self.lantern(54, 68);
        // A doubled line around a round wooden block over the entrance.
        for dx in -10i32..=10 {
            for dy in -10i32..=10 {
                let ink = match dx * dx + dy * dy {
                    0..=3 => BRASS,
                    4..=11 | 32..=40 | 83..=99 => LINE,
                    12..=31 => BRICK[1],
                    41..=82 => if (dx + dy).rem_euclid(5) < 2 { BRASS } else { GOLD },
                    _ => continue,
                };
                self.dot(40 + dx, 61 + dy, ink);
            }
        }
    }
}
