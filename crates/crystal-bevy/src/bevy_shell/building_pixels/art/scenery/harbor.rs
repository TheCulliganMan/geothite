//! Duluth's riveted canal span and the long ore carrier over the
//! Maritime Co-op's street windows.

use super::super::{
    BERRY, BRASS, CLAY, COPPER, GOLD, ICE, IVORY, LIGHT, LINE, LIT, PORCH, SLATE, SNOW, Sprite,
};

impl Sprite {
    pub(super) fn counterweight(&mut self) {
        // The two real stone abutments are offset by one block. Align the
        // winding houses with their foundations instead of the Surf channel.
        self.rect(4, 6, 24, 25, SLATE[1]);
        self.brace((6, 26), (24, 6), SLATE);
        self.brace((24, 26), (6, 6), SLATE);
        for x in [2, 24] {
            self.rect(x, 3, 6, 29, LINE);
            self.rect(x + 1, 4, 4, 24, SLATE[2]);
            self.rect(x + 1, 4, 1, 24, ICE);
            for y in [8, 15, 22] {
                self.courses(x, y, 6, &[SLATE[4], SLATE[1], LINE]);
                self.dot(x + 2, y + 1, BRASS);
            }
        }
        self.courses(1, 2, 30, &[LINE, SNOW, SLATE[3], SLATE[1], LINE]);
        self.courses(0, 27, 32, &[LINE, SLATE[4], SLATE[2], SLATE[1], LINE]);
        for x in [12, 18] {
            self.rect(x, 6, 2, 8, LINE);
            self.rect(x, 7, 1, 7, BRASS);
            self.courses(x - 2, 1, 6, &[LINE, GOLD, BRASS, LINE]);
        }
        self.rect(10, 13, 12, 9, LINE);
        self.courses(11, 14, 10, &[LIGHT, CLAY[3], CLAY[2], CLAY[1], CLAY[2], CLAY[1], CLAY[1]]);
        self.rect(14, 14, 3, 7, SLATE[0]);
        self.dot(15, 15, GOLD | LIT);
    }

    pub(super) fn lift(&mut self) {
        // The two centre courses form the complete walkable deck.
        self.rect(0, 0, 128, 64, SLATE[1]);
        self.rect(0, 16, 128, 32, SLATE[3]);
        for x in (0..128).step_by(16) {
            self.rect(x, 16, 1, 32, SLATE[2]);
            self.rect(x + 1, 16, 1, 32, SLATE[4]);
            self.rect(x + 4, 31, 8, 2, IVORY[3]);
            for y in [19, 44] {
                self.dot(x + 3, y, SLATE[1]);
                self.dot(x + 13, y, SLATE[1]);
            }
        }
        self.courses(0, 16, 128, &[SLATE[1], SLATE[2]]);
        self.courses(0, 46, 128, &[SLATE[4], SLATE[2]]);
        // Twin lattice trusses, suspension rods and riveted steel shoes.
        for y in [0, 48] {
            self.rect(0, y, 128, 16, 0x245878);
            for x in (16..112).step_by(16) {
                self.rect(x, y + 1, 1, 14, LINE);
                self.rect(x + 1, y + 1, 1, 14, ICE);
                self.brace((x, y + 12), (x + 8, y + 3), SLATE);
                self.brace((x + 8, y + 3), (x + 16, y + 12), SLATE);
                self.dot(x + 8, y + 4, GOLD | LIT);
            }
            self.courses(0, y, 128, &[LINE, SNOW, SLATE[3], SLATE[1]]);
            self.courses(0, y + 12, 128, &[LINE, SLATE[4], SLATE[2], LINE]);
            for x in [0, 110] {
                self.rect(x, y, 18, 16, LINE);
                self.rect(x + 1, y + 1, 16, 14, SLATE[2]);
                self.rect(x + 4, y + 1, 10, 14, LINE);
                for j in 0..12 {
                    self.dot(x + 4 + j * 3 / 4, y + j + 2, ICE);
                    self.dot(x + 13 - j * 3 / 4, y + j + 2, SLATE[3]);
                }
                self.courses(x, y, 18, &[LINE, LIGHT, SLATE[3], LINE]);
                self.courses(x, y + 12, 18, &[LINE, BRASS, SLATE[1], LINE]);
                self.lantern(x + 9, y + 3);
            }
        }
        // Enclosed operator's cab slung from the centre of the truss.
        self.rect(55, 0, 18, 16, LINE);
        self.rect(56, 1, 16, 14, COPPER[2]);
        for x in [57, 62, 67] {
            self.rect(x, 3, 4, 7, LINE);
            self.rect(x + 1, 4, 2, 5, if self.night { GOLD | LIT } else { ICE });
        }
        self.courses(54, 0, 20, &[LINE, IVORY[4], LINE]);
        self.courses(56, 11, 16, &[LINE, BERRY[3], BERRY[1], LINE]);
    }

    pub(in super::super) fn freighter(&mut self) {
        self.depth = PORCH;
        // Enamel frieze, recessed blue sky and a low rocky horizon.
        self.rect(12, 111, 168, 49, LINE);
        self.rect(14, 113, 164, 45, BRASS);
        self.rect(15, 114, 162, 43, COPPER[1]);
        self.rect(16, 115, 160, 24, COPPER[3]);
        for x in 16_i32..176 {
            let hill = (x % 37 - 19).abs() / 4 + (x % 23 - 12).abs() / 3;
            self.rect(x, 138 - hill, 1, hill, SLATE[2]);
        }
        for x in (18..165).step_by(14) {
            self.rect(x, 152 + x % 3, 8, 1, ICE);
            self.dot(x + 9, 152 + x % 3, COPPER[3]);
        }
        for x in [43, 53] {
            self.rect(x, 117, 7, 15, LINE);
            self.courses(x + 1, 119, 5, &[CLAY[3], CLAY[2], IVORY[4], CLAY[2], CLAY[1]]);
        }
        for (x, y, w) in [(34, 127, 29), (29, 132, 38), (136, 125, 20), (132, 131, 26)] {
            self.rect(x, y, w, 7, LINE);
            self.rect(x + 1, y + 1, w - 2, 5, IVORY[4]);
            for u in (x + 2..x + w - 2).step_by(4) {
                self.rect(u, y + 2, 2, 3, if self.night { GOLD | LIT } else { SLATE[1] });
            }
        }
        self.rect(146, 116, 1, 10, LINE);
        self.rect(147, 117, 8, 3, BERRY[2]);
        self.brace((65, 135), (118, 120), SLATE);
        self.girder((65, 135), (78, 118), LINE);
        self.girder((78, 118), (118, 120), LINE);
        for x in (70..128).step_by(10) {
            self.courses(x, 135, 9, &[LINE, CLAY[3], CLAY[1]]);
        }
        for (i, ink) in [LINE, LIGHT, LINE, BERRY[3], BERRY[2], BERRY[2], BERRY[2], BERRY[1], LINE, SLATE[2], LINE].into_iter().enumerate() {
            let j = i as i32;
            self.rect(24 + j / 2, 138 + j, 144 - j * 3 / 2, 1, ink);
        }
        for x in (32..153).step_by(8) {
            self.rect(x, 142, 2, 2, LINE);
        }
        self.courses(12, 157, 168, &[GOLD, BRASS, LINE]);
    }
}
