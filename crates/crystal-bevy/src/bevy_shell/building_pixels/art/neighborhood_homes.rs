//! Four-square homes in Winona and Rochester. The porch details sit above
//! the shared pickets and flower boxes, clear of the live front step.

use super::{
    BEAM, BERRY, BRASS, BRICK, CEDAR, CLAY, COPPER, GOLD, IVORY, LIGHT, LINE, PINE, PLUM, PORCH,
    SLATE, SNOW, STONE, Sprite,
};

impl Sprite {
    pub(super) fn neighborhood_home(&mut self) -> bool {
        if self.is_site("MN_WINONA_NET_HOUSE") {
            self.fishers_porch();
        } else if self.is_site("MN_WINONA_QUILT_HOUSE") {
            self.quilters_tower();
        } else if self.is_site("MN_WINONA_BIRD_HOUSE") {
            self.birders_loft();
        } else if self.is_site("MN_ROCHESTER_TEA_HOUSE") {
            self.tea_bungalow();
        } else if self.is_site("MN_ROCHESTER_CAMERA_HOUSE") {
            self.photographers_attic();
        } else if self.is_site("MN_ROCHESTER_BIKE_HOUSE") {
            self.cyclists_cottage();
        } else {
            return false;
        }
        self.entry(self.double);
        true
    }

    fn fishers_porch(&mut self) {
        self.wall = CEDAR;
        self.roof = COPPER;
        self.front(23);
        self.slope(4, 23);
        self.chimney(50);
        self.dormer(16, 19);
        self.depth = PORCH;
        for x in [6, 42] {
            self.rect(x, 24, 4, 34, BEAM);
            self.rect(x + 1, 25, 2, 32, CEDAR[3]);
        }
        // Float line tied between two posts, with a loose diamond mesh.
        for dx in 0..36 {
            let x = 8 + dx;
            let y = 25 + dx * (35 - dx) / 90;
            self.courses(x, y, 1, &[BEAM, IVORY[3], BEAM]);
            for dy in 3..11 {
                if (dx + dy) % 6 == 0 || (dx - dy) % 6 == 0 {
                    self.dot(x, y + dy, SLATE[1]);
                }
            }
            if dx % 8 == 2 {
                self.courses(x - 1, y - 1, 3, &[LINE, LIGHT, BERRY[2], BEAM]);
            }
        }
    }

    fn quilters_tower(&mut self) {
        self.wall = IVORY;
        self.roof = PLUM;
        self.front(15);
        self.slope(5, 15);
        self.turret(15, 27);
        self.depth = PORCH;
        self.courses(25, 26, 31, &[LINE, CEDAR[4], CEDAR[1]]);
        // A patchwork star aired over the upstairs rail.
        self.motif(
            27,
            25,
            &[
                "ooooooooooooooooo",
                "o+++++++++++++++o",
                "o+#+++==+==+++#+o",
                "o++#++=###=++#++o",
                "o+++#+=###=+#+++o",
                "o++++#++#++#++++o",
                "o+===+##+##+===+o",
                "o+=##+#===#+##=+o",
                "o++###+=#=+###++o",
                "o+=##+#===#+##=+o",
                "o+===+##+##+===+o",
                "o++++#++#++#++++o",
                "o+++#+=###=+#+++o",
                "o++#++=###=++#++o",
                "o+#+++==+==+++#+o",
                "o...............o",
                "ooooooooooooooooo",
            ],
            [BEAM, IVORY[2], COPPER[2], BERRY[1], IVORY[4]],
        );
    }

    fn birders_loft(&mut self) {
        self.wall = STONE;
        self.roof = PINE;
        self.front(32);
        self.shakes(32);
        self.cross_gable(40, 1, 32, 18);
        self.depth = PORCH;
        // Nest box under the eaves of the gambrel roof.
        self.rect(9, 31, 3, 24, BEAM);
        self.rect(10, 32, 1, 21, CEDAR[3]);
        self.motif(
            4,
            23,
            &[
                "      o      ",
                "    oo#oo    ",
                "  oo##=..oo  ",
                "oo##++++=..oo",
                "ooo+++++==ooo",
                "  o++ooo==o  ",
                "  o++ooo==o  ",
                "  o++ooo==o  ",
                "  o+++++==o  ",
                "  o+++..==o  ",
                " ooooooooooo ",
                " o#########o ",
                "  ooooooooo  ",
            ],
            [LINE, BEAM, CEDAR[3], CLAY[2], IVORY[3]],
        );
    }

    fn tea_bungalow(&mut self) {
        self.wall = IVORY;
        self.roof = SLATE;
        self.front(32);
        self.slope(6, 32);
        self.chimney(12);
        self.shed_dormer(35, 25);
        self.depth = PORCH;
        for x in [4, 34] {
            self.rect(x, 36, 4, 23, BEAM);
            self.rect(x + 1, 37, 2, 19, IVORY[4]);
            self.courses(x - 1, 54, 6, &[BEAM, STONE[4], STONE[3], STONE[2], LINE]);
        }
        self.courses(1, 34, 40, &[LINE, SLATE[3], SLATE[1], IVORY[4], BEAM]);
        // Cup and saucer on the table by the porch window.
        self.rect(41, 51, 3, 9, BEAM);
        self.courses(36, 49, 13, &[LINE, CEDAR[4], CEDAR[2], BEAM]);
        self.motif(
            37,
            43,
            &[
                " ooooooo   ",
                " o+...+ooo ",
                " o+++++o o ",
                " o=+++=ooo ",
                "  o===o    ",
                "o+++++++o  ",
            ],
            [LINE, CEDAR[1], COPPER[3], STONE[3], LIGHT],
        );
    }

    fn photographers_attic(&mut self) {
        self.wall = BRICK;
        self.roof = SLATE;
        self.front(27);
        // A wide bank of windows tucked under one shallow gable.
        for x in 0i32..64 {
            let top = 1 + (x - 32).abs() * 2 / 3;
            self.rect(x, top, 1, 30 - top, LINE);
            if (3..61).contains(&x) {
                self.rect(x, top + 1, 1, 28 - top, BRICK[2]);
            }
            let edge = if self.snow { SNOW } else { SLATE[4] };
            self.courses(x, top, 1, &[LINE, edge, SLATE[2], SLATE[1], LINE, IVORY[3]]);
        }
        for (x, y) in [(16, 17), (27, 12), (38, 17)] {
            self.window(x, y, 10, 26 - y, false);
        }
        self.courses(2, 27, 60, &[LINE, STONE[4], STONE[2], BEAM]);
        self.depth = PORCH;
        // Three small prints clipped to a cord in the covered side porch.
        self.rect(33, 31, 25, 1, LINE);
        for (x, ink) in [(34, PINE[2]), (42, COPPER[2]), (50, BRICK[2])] {
            self.rect(x, 32, 7, 9, BEAM);
            self.rect(x + 1, 32, 5, 8, IVORY[4]);
            self.rect(x + 2, 33, 3, 5, ink);
            self.rect(x + 3, 34, 2, 2, GOLD);
            self.rect(x + 3, 30, 1, 3, BRASS);
        }
    }

    fn cyclists_cottage(&mut self) {
        self.wall = STONE;
        self.roof = CLAY;
        self.front(29);
        self.slope(7, 29);
        self.chimney(49);
        self.cross_gable(21, 0, 29, 17);
        self.depth = PORCH;
        self.courses(32, 32, 29, &[LINE, CLAY[4], CLAY[2], CLAY[1], BEAM]);
        for x in [35, 56] {
            self.courses(x, 37, 3, &[CEDAR[3], BEAM, LINE]);
        }
        // Bicycle on its wall hooks above the pickets.
        self.motif(
            35,
            40,
            &[
                "             ooo    ",
                "     oooo     o     ",
                "       .      .     ",
                "       #######.     ",
                "      # #   #  .    ",
                "  ooo#   # #  ooo   ",
                " o  #o   ##  o  .o  ",
                "o  #  o  #  o   . o ",
                "o  +#####=  o  +  o ",
                "o     o     o     o ",
                " o   o       o   o  ",
                "  ooo         ooo   ",
            ],
            [LINE, BEAM, SLATE[3], BERRY[1], LIGHT],
        );
    }
}
