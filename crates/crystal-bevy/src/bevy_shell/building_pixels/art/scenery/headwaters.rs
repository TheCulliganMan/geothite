//! The park entrances, west-bank marker and dry rows of the headwaters crossing.

mod ranger;

use super::super::{
    BEAM, BRASS, CEDAR, COPPER, EAVE, GOLD, ICE, IVORY, LIGHT, LINE, LIT, PINE, PORCH, SLATE, SNOW,
    STONE, Sprite,
};

impl Sprite {
    pub(in crate::bevy_shell::building_pixels::art) fn park_gate(&mut self, east: bool) {
        if (self.w, self.h) == (96, 128) {
            self.ranger_gate(east);
            return;
        }
        // Both elevations have a side entrance. Keep the front wall solid
        // and face the open porch and illuminated brackets into the lane.
        self.front(32);
        self.depth = EAVE;
        self.slope(10, 32);
        self.cross_gable(32, 0, 32, 23);
        let column = if east { 55 } else { 8 };
        for x in [column, 63 - column] {
            self.rect(x - 2, 30, 5, 31, LINE);
            self.rect(x - 1, 30, 3, 29, CEDAR[2]);
            self.rect(x - 1, 31, 1, 27, CEDAR[4]);
            self.courses(x - 3, 55, 7, &[LINE, STONE[4], STONE[2], STONE[1], LINE]);
        }
        self.depth = PORCH;
        let left = if east { 46 } else { 0 };
        for u in 0..18 {
            let top = 21 + if east { u } else { 17 - u } / 2;
            self.courses(
                left + u,
                top,
                1,
                if self.snow {&[LINE,SNOW,ICE,PINE[1],CEDAR[3],LINE]}else{&[LINE,PINE[4],PINE[2],PINE[1],CEDAR[3],LINE]},
            );
        }
        self.lantern(if east { 60 } else { 3 }, 35);
        self.headwaters_crest(32, 22);
        self.greenery(63 - column, 62, 2);
        self.courses(11, 59, 42, &[BEAM, CEDAR[3], CEDAR[1], LINE]);
    }

    fn headwaters_crest(&mut self, x: i32, y: i32) {
        for j in -11i32..=11 {
            let r = (122 - j * j).isqrt();
            self.rect(x - r, y + j, r * 2 + 1, 1, LINE);
            self.rect(x - r + 1, y + j, r * 2 - 1, 1, GOLD);
            self.rect(x - r + 2, y + j, r * 2 - 3, 1, PINE[0]);
        }
        self.motif(
            x - 7,
            y - 8,
            &[
                "       +       ",
                "    #  +       ",
                "   ###+++   #  ",
                "  #####   ###  ",
                "   ###     ##  ",
                "  #####   #### ",
                " # ### #   ##  ",
                "  ====+=+=+==  ",
                "      #++#     ",
                "        #++    ",
                "      ##++=    ",
                "    #++#==     ",
                "   #++#=       ",
                "    #++##      ",
                "     #++++#    ",
            ],
            [LINE, PINE[1], COPPER[2], PINE[4], LIGHT | LIT],
        );
    }

    pub(super) fn headwaters_post(&mut self) {
        // Carved trunk on the existing readable post. Its foot stays on
        // (19,21); only the upper cap rises into the turf behind it.
        self.courses(0, 27, 16, &[BEAM, STONE[4], STONE[2], STONE[1], LINE]);
        self.rect(2, 3, 12, 25, LINE);
        self.rect(3, 4, 10, 23, CEDAR[1]);
        self.rect(4, 4, 7, 23, CEDAR[2]);
        self.rect(4, 4, 2, 23, CEDAR[3]);
        self.courses(1, 1, 14, &[LINE, IVORY[4], CEDAR[3], BEAM, LINE]);
        self.rect(0, 7, 16, 13, LINE);
        self.rect(1, 8, 14, 11, BRASS);
        self.rect(2, 9, 12, 9, PINE[0]);
        self.motif(
            3,
            9,
            &[
                "    +     ",
                "  # +  #  ",
                " #++++### ",
                "### + ### ",
                " #==+==== ",
                "     ++   ",
                "   ++=    ",
                "  ++      ",
                "    ++    ",
            ],
            [LINE, BEAM, COPPER[3], PINE[4], GOLD | LIT],
        );
        self.courses(2, 23, 12, &[BEAM, BRASS, CEDAR[4], BEAM]);
    }

    pub(super) fn stepping_stones(&mut self) {
        let shallows = [0x3191ac, 0x49adc0, 0x65c9c7, 0x92dfcf];
        for y in 0..self.h {
            for x in 0..self.w {
                let bank = x.min(31 - x);
                let ripple = (x / 3 + y / 4 + y / 7) % 7;
                let ink = match (bank, ripple) {
                    (0..=1, _) => PINE[1],
                    (2, 1..=5) => PINE[2],
                    (_, 0) => shallows[3],
                    (3..=7, _) => shallows[2],
                    (8..=20, 1..=3) => shallows[0],
                    _ => shallows[1],
                };
                self.dot(x, y, ink);
            }
        }
        for (x, y) in [(3, 4), (26, 9), (7, 54), (23, 59), (13, 7), (18, 50)] {
            self.courses(x, y, 4, &[COPPER[1], COPPER[3], ICE]);
            self.rect(x - 1, y + 2, 2, 1, SNOW);
        }
        // Two full-width staggered ranks keep both approaches readable.
        for (x, y, r) in [
            (5, 23, 8i32),
            (20, 22, 9),
            (31, 21, 5),
            (0, 37, 6),
            (12, 39, 9),
            (27, 38, 8),
        ] {
            for dx in -r..=r {
                let bevel = (dx * dx) / r;
                let top = y - 7 + bevel / 2;
                let low = y + 4 - bevel / 2;
                self.rect(x + dx, top, 1, low - top + 5, SLATE[0]);
                self.rect(x + dx, top + 1, 1, low - top + 2, STONE[1]);
                self.rect(x + dx, top + 1, 1, low - top, STONE[2]);
                if dx.abs() < r - 1 {
                    self.rect(x + dx, top + 1, 1, low - top - 2, STONE[3]);
                    self.dot(x + dx, top + 1, STONE[4]);
                }
                if dx % 6 == 1 {
                    self.dot(x + dx, low - 3, STONE[2]);
                }
                if dx.abs() < r - 2 {
                    self.dot(x + dx, low + 5, ICE);
                }
            }
        }
    }
}
