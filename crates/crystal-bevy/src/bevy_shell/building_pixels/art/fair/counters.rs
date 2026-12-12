//! Each tray uses the badge and colours of its own stall. The top row of
//! goods starts precisely at the far edge of the walkable vendor square.
use super::{
    APPLE, BALL, BEAM, BLOOM, BOTTLE, BRASS, BREAD, Badge, CORN, CUP, GOLD, HEART, JAR, KIT, LEAF,
    LEMON, LIGHT, LIME, LINE, LIT, RIBBON, Ramp, SUN, Sprite, THREAD,
};

impl Sprite {
    pub(super) fn counter_display(&mut self, left: i32, symbol: Badge, color: Ramp) {
        self.courses(left, 21, 16, &[BEAM, BRASS, LINE]);
        let shape = match symbol {
            APPLE => [
                "   o # ", " oo#oo ", "o+####o", "o+###=o", "o###==o", " o===o ", "  o o  ",
            ],
            BOTTLE => [
                "  ooo  ", "  o+o  ", " o+#=o ", " o+##o ", " o...o ", " o+==o ", " ooooo ",
            ],
            LEMON => [
                "       ", "   ooo ", " oo++#o", "o+###=o", "o##==o ", " oooo  ", "       ",
            ],
            CORN => [
                "   oo  ", "  o+#o ", "  o#=o ", " o+#=o ", " o#==o ", " o==o  ", "  oo   ",
            ],
            BREAD => [
                "       ", "    oo ", "  oo+#o", " o+#.=o", "o+#.==o", "o#==oo ", " ooo   ",
            ],
            CUP => [
                "ooooooo", "o #+# o", "oo+#=oo", "  o=o  ", "   #   ", "  o=o  ", " ooooo ",
            ],
            BALL => [
                "  ooo  ", " o+##o ", "o+###=o", "ooo+ooo", "o+++++o", " o+++o ", "  ooo  ",
            ],
            RIBBON => [
                "  ooo  ", " o+##o ", " o#+=o ", " o#==o ", "  ooo  ", " o#o=o ", " o   o ",
            ],
            KIT => [
                "  ooo  ", " o   o ", "ooooooo", "o++###o", "o..+..o", "o##===o", "ooooooo",
            ],
            LEAF => [
                "     oo", " oo o#o", "o+#o==o", " o##oo ", "  o=o  ", " o===o ", "  ooo  ",
            ],
            THREAD => [
                " ooooo ", " o+++o ", "  o=o  ", " o##=oo", " o#==oo", " o+++o ", " ooooo ",
            ],
            BLOOM => [
                "  ooo  ", "oo###oo", "o##+##o", "oo###oo", "  ooo  ", "  o=o  ", "  ooo  ",
            ],
            JAR => [
                " ooooo ", " o+++o ", "  ooo  ", " o+##o ", " o+..o ", " o#==o ", " ooooo ",
            ],
            HEART => [
                "       ", " oo oo ", "o+#o##o", "o####=o", " o#==o ", "  o=o  ", "   o   ",
            ],
            _ => return,
        };
        for offset in [0, 8] {
            let x = left + offset;
            let mut palette = color;
            if matches!(symbol, APPLE | LEMON | THREAD | RIBBON | BLOOM) && (x / 8) % 4 == 2 {
                palette = SUN;
            }
            self.motif(x, 16, &shape, palette);
            match symbol {
                APPLE | LEMON => {
                    self.rect(x + 4, 16, 2, 1, LIME[2]);
                    self.dot(x + 5, 16, LIME[3]);
                }
                CORN | BLOOM | LEAF => {
                    for (i, y) in [(0, 19), (1, 20), (2, 21), (4, 21), (5, 20), (6, 19)] {
                        self.dot(x + i, y, LIME[2]);
                        self.dot(x + i, y + 1, LIME[1]);
                    }
                    self.courses(x + 2, 22, 3, &[BRASS, BEAM]);
                }
                BOTTLE | JAR => self.rect(x + 2, 17, 3, 1, LIGHT | LIT),
                _ => {}
            }
        }
        self.dot(left + 15, 22, GOLD | LIT);
    }
}
