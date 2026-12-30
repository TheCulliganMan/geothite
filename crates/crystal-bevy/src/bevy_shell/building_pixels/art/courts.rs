//! Minneapolis side courts. Each entrance opens from a real side lane.

use super::{
    BEAM, BERRY, BRICK, CEDAR, CLAY, COPPER, EAVE, GOLD, IVORY, LAKE, LIGHT, LINE, LIT,
    PINE, PLUM, PORCH, SLATE, STONE, Sprite, TRIM,
};

impl Sprite {
    fn pottery_front(&mut self) {
        self.wall = BRICK;
        self.roof = LAKE;
        self.front(9);
        self.depth = EAVE;
        // Oxide brick chimney, capped at the west corner of the low roof.
        self.rect(5, 1, 10, 10, LINE);
        self.rect(6, 2, 8, 7, BRICK[2]);
        self.courses(4, 0, 12, &[LINE, STONE[4], BEAM]);
        self.rect(6, 5, 8, 1, BRICK[1]);
        for x in 1..63 {
            let y = 6 + (4 - x.min(63 - x)).max(0);
            self.rect(x, y, 1, 13 - y, LINE);
            self.rect(x, y + 1, 1, 11 - y, LAKE[if x % 5 == 0 { 1 } else { 2 }]);
        }
        self.courses(1, 11, 62, &[LINE, COPPER[3], IVORY[3], LINE]);
        self.depth = TRIM;
        for x in [5, 37, 49] {
            self.window(x, 16, 10, 10, false);
            self.courses(x - 1, 26, 12, &[IVORY[3], BEAM]);
        }
        self.depth = PORCH;
        self.motif(15, 1, &[
            "    oooooooooo    ",
            "    o........o    ",
            " oooo=######=oooo ",
            "oo  o==####==o  oo",
            "o   o#=++++=#o   o",
            "o   o#==++==#o   o",
            "oo  o#======#o  oo",
            " oooo########oooo ",
            "    o=######=o    ",
            "     oooooooo     ",
            "    o========o    ",
            "    oooooooooo    ",
        ], [LINE, LAKE[1], LAKE[3], GOLD, LIGHT | LIT]);
        self.oak_door();
        for x in [13, 35] {
            self.lantern(x, 16);
        }
        for (x, glaze) in [(41, LAKE), (53, BERRY)] {
            self.courses(x, 20, 3, &[LINE, IVORY[3]]);
            self.rect(x - 2, 22, 7, 4, LINE);
            self.rect(x - 1, 22, 5, 3, glaze[2]);
            self.dot(x, 22, IVORY[3]);
        }
    }

    pub(super) fn court_front(&mut self) -> bool {
        if self.is_site("MN_MINNEAPOLIS_POTTERY") {
            self.pottery_front();
            return true;
        }
        let lost = self.is_site("MN_MINNEAPOLIS_FOUND_DESK");
        let soup = self.is_site("MN_MINNEAPOLIS_SUPPER_HOUSE");
        let piano = self.is_site("MN_MINNEAPOLIS_PIANO_FLAT");
        let hats = self.is_site("MN_MINNEAPOLIS_HAT_SHOP");
        let (wall, roof, bays): (_, _, &[i32]) = if lost {
            (STONE, COPPER, &[16, 37, 77])
        } else if soup {
            (BRICK, CLAY, &[16, 37, 77])
        } else if piano {
            (IVORY, SLATE, &[51, 74, 97, 120, 143])
        } else if hats {
            (IVORY, PLUM, &[14, 34, 54, 72, 112])
        } else {
            return false;
        };
        self.wall = wall;
        self.roof = roof;
        self.front(18);
        let w = self.w;
        self.depth = EAVE;
        if lost || piano {
            self.rect(1, 6, w - 2, 15, LINE);
            self.rect(2, 7, w - 4, 12, roof[2]);
            self.courses(1, 5, w - 2, &[LINE, roof[4], roof[3], roof[1]]);
            for x in (5..w - 5).step_by(8) {
                self.rect(x, 9, 5, 9, roof[1]);
                self.rect(x + 1, 10, 3, 7, roof[2]);
                self.dot(x + 1, 10, roof[4]);
            }
        } else {
            for x in 0..w {
                let y = 3 + (10 - x.min(w - x - 1)).max(0);
                self.rect(x, y, 1, 22 - y, LINE);
                for j in 1..21 - y {
                    let seam = (x + 3 * (j / 4)) % 6;
                    let ink = match (seam, j % 4) {
                        (0, _) | (_, 0) => roof[1],
                        (_, 1) => roof[3],
                        _ => roof[2],
                    };
                    self.dot(x, y + j, ink);
                }
            }
            self.courses(8, 3, w - 16, &[LINE, roof[4], roof[2], roof[1]]);
        }
        self.courses(1, 19, w - 2, &[LINE, IVORY[4], roof[2], LINE]);
        self.depth = TRIM;
        for &x in bays {
            self.window(x - 7, 25, 14, 10, false);
            self.courses(x - 8, 35, 16, &[LINE, wall[4], BEAM]);
            self.window(x - 7, 42, 14, 15, false);
            self.courses(x - 8, 56, 16, &[LINE, STONE[4], STONE[2], BEAM]);
        }
        let door = self.door;
        self.depth = PORCH;
        if lost {
            // The return counter's umbrella, right down to its crook.
            self.motif(door - 9, 11, &[
                "        oo        ",
                "       o##o       ",
                "     oooooooo     ",
                "   oo+#o++o##oo   ",
                "  o+#oo#++#oo##o  ",
                " o+#=o+#++##o==#o ",
                "o+#==o+++###o===#o",
                "ooo==ooo##ooo==ooo",
                "   oo  o##o  oo   ",
                "       o##o       ",
                "       o##o       ",
                "       o##o  oo   ",
                "       o##ooo##o  ",
                "        o#####o   ",
                "         ooooo    ",
            ], [LINE, LAKE[1], LAKE[3], GOLD, LIGHT | LIT]);
            for x in [9, 16, 34, 41, 70, 77] {
                let scarf = if x % 2 == 0 { BERRY } else { LAKE };
                self.rect(x, 50, 6, 6, LINE);
                self.rect(x + 1, 51, 4, 4, scarf[2]);
                self.rect(x + 1, 50, 4, 1, scarf[4]);
                self.dot(x + 2, 53, GOLD);
            }
        } else if soup {
            for x in (3..w - 6).step_by(5) {
                let shade = if x % 2 == 1 { IVORY } else { BERRY };
                self.courses(x, 36, 5, &[LINE, shade[4], shade[3], shade[2], shade[1], LINE]);
                self.courses(x + 1, 40, 3, &[shade[2], shade[1], LINE]);
            }
            self.motif(door - 10, 11, &[
                "    +   +    +     ",
                "   +   +    +      ",
                "    +   +    +     ",
                "     +   +    +    ",
                "   ooooooooooooo   ",
                "  o+++++++++++++o  ",
                " o###=========###o ",
                "o++==============+o",
                "oo+++++++++++++++oo",
                " o+++#######+++++o ",
                "  o++########+++o  ",
                "   o#+###..###oo   ",
                "    o########o     ",
                "     o++++++o      ",
                "    oooooooooo     ",
            ], [LINE, CLAY[1], BERRY[2], IVORY[2], LIGHT | LIT]);
            self.planter(17, 60);
            self.planter(78, 60);
        } else if piano {
            let length = w - 12;
            self.rect(6, 34, length, 8, LINE);
            for (i, x) in (7..w - 8).step_by(4).enumerate() {
                self.courses(x, 35, 3, &[IVORY[3], IVORY[4], IVORY[4], IVORY[4], IVORY[4], STONE[2]]);
                if !matches!(i % 7, 2 | 6) {
                    self.rect(x + 2, 35, 2, 3, LINE);
                }
            }
            self.motif(door - 9, 13, &[
                "    oooooooooo   ",
                "   o#+++++++++o  ",
                "   o#++#####++o  ",
                "   o#+ooooo#+o   ",
                "   o#+o   o#+o   ",
                "   o#+o   o#+o   ",
                "   o#+o   o#+o   ",
                "   o#+o  oo#+o   ",
                "  oo#+o o##++o   ",
                " o##++o o###o    ",
                " o###o   ooo     ",
                "  ooo            ",
            ], [LINE, PINE[1], PINE[2], GOLD, LIGHT | LIT]);
            for x in [53, 99, 143] {
                self.planter(x, 60);
            }
        } else {
            self.motif(door - 11, 11, &[
                "       oooooooo       ",
                "      o++++++++o      ",
                "     o##+++++++#o     ",
                "     o##########o     ",
                "     o##########o     ",
                "     o..........o     ",
                "     o====##====o     ",
                " ooooo====++====ooooo ",
                "o++###############+++o",
                "o####################o",
                " ooo##############ooo ",
                "    oooooooooooooo    ",
            ], [LINE, PLUM[1], BERRY[3], GOLD, LIGHT | LIT]);
            for (i, &x) in bays.iter().enumerate() {
                let felt = [LAKE, BERRY, PLUM, PINE, CEDAR][i];
                self.rect(x - 3, 49, 6, 5, LINE);
                self.rect(x - 2, 49, 4, 4, felt[3]);
                self.rect(x - 5, 53, 10, 2, felt[2]);
                self.rect(x - 2, 52, 4, 1, GOLD);
            }
        }
        self.oak_door();
        self.lantern(door - 11, 39);
        self.lantern(door + 11, 39);
        true
    }
}
