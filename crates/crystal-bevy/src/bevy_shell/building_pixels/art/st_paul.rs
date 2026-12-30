//! Summit Hill houses, West Seventh shops and the Lowertown freight shed.
//! Each elevation leaves its lowest course for the shared live door.
use super::{
    BEAM, BERRY, BRASS, BRICK, CEDAR, COPPER, EAVE, GOLD, IVORY, LIGHT, LINE, LIT, PINE, PORCH,
    SLATE, STONE, Sprite, TRIM, SNOW, ICE,
};

impl Sprite {
    pub(super) fn st_paul(&mut self) -> bool {
        if self.is_site("MN_SPX_SUMMIT_MOVE_STUDY_HOUSE") {
            self.summit_house();
        } else if self.is_site("MN_SPX_STREET_GARDEN_HOUSE") {
            self.garden_cottage();
            return true;
        } else if self.is_site("MN_SPX_WEST_SEVENTH_BOOKS") {
            self.book_arcade();
        } else if self.is_site("MN_SPX_WEST_SEVENTH_BAKERY") {
            self.bread_oven();
        } else if self.is_site("MN_SPX_FREIGHT_OFFICE") {
            self.freight_shed();
        } else {
            return false;
        }
        self.entry(self.double);
        true
    }

    // Slate cone over a bowed bay, with a steep cross-gable and a deep
    // wooden porch underneath. The study occupies a four-square frontage.
    fn summit_house(&mut self) {
        self.roof = SLATE;
        self.wall = BRICK;
        self.front(30);
        self.slope(8, 30);
        self.chimney(9);
        self.cross_gable(self.door, 2, 30, 17);
        self.window(self.door - 4, 16, 9, 11, false);
        self.depth = TRIM;
        for x in [37, 55] {
            self.rect(x, 25, 5, 36, LINE);
            self.rect(x + 1, 25, 3, 34, BRICK[3]);
            self.rect(x + 1, 25, 1, 32, IVORY[3]);
        }
        self.window(42, 34, 13, 18, true);
        self.courses(37, 54, 23, &[LINE, IVORY[3], CEDAR[2], BEAM, LINE]);
        self.depth = EAVE;
        self.turret(48, 30);
        for x in [6, 34] {
            self.rect(x, 38, 3, 24, LINE);
            self.rect(x + 1, 39, 1, 19, IVORY[4]);
            self.courses(x - 1, 56, 5, &[LINE, IVORY[3], BRICK[2], BRICK[1], LINE]);
        }
        self.courses(3, 35, 36, &[LINE, SLATE[3], SLATE[2], LINE, IVORY[4], BEAM]);
        for x in (5..37).step_by(4) {
            self.courses(x, 40, 2, &[IVORY[3], BEAM]);
        }
    }

    // A two-square lot. Fit the fanlight and stoop on the eastern
    // square, leaving the western half for the shared pea fence.
    fn garden_cottage(&mut self) {
        self.roof = PINE;
        self.wall = CEDAR;
        self.front(11);
        self.depth = EAVE;
        for x in 1..31 {
            let inset = (6 - x.min(31 - x)).max(0);
            self.rect(x, 1 + inset, 1, 11 - inset, LINE);
            self.rect(x, 2 + inset, 1, 9 - inset, PINE[if x % 5 == 0 { 1 } else { 2 }]);
            self.rect(x, 2 + inset, 1, 2, if self.snow { SNOW } else { PINE[3] });
            if x % 5 == 1 {
                self.rect(x, 5 + inset, 1, 6 - inset, if self.snow { ICE } else { PINE[3] });
            }
        }
        self.courses(1, 10, 30, &[LINE, IVORY[4], CEDAR[1], LINE]);
        self.depth = TRIM;
        self.window(4, 15, 9, 9, false);
        self.rect(16, 14, 15, 15, LINE);
        for (x, shade) in [(17, 4), (28, 2)] {
            self.rect(x, 16, 2, 12, IVORY[shade]);
        }
        self.rect(19, 16, 9, 12, BERRY[2]);
        for x in [20, 24] {
            self.courses(x, 17, 3, &[GOLD | LIT, LIGHT | LIT, GOLD | LIT, BERRY[0]]);
            self.courses(x, 22, 3, &[BERRY[0], BERRY[1], BERRY[1], BERRY[1], BERRY[3]]);
        }
        self.dot(27, 22, GOLD | LIT);
        self.dot(27, 23, BEAM);
        self.stoop(5);
        self.depth = PORCH;
        self.courses(15, 12, 17, &[LINE, PINE[3], PINE[2], IVORY[3], LINE]);
        self.rect(1, 24, 14, 6, CEDAR[1]);
        for x in [2, 5, 8, 11] {
            self.rect(x, 22, 2, 8, IVORY[3]);
            self.dot(x, 21, LINE);
            self.rect(x, 22, 1, 6, if self.snow { SNOW } else { IVORY[4] });
        }
        for y in [10, 13, 16, 19, 22] {
            self.greenery(3 + (y / 3) % 3, y, 1);
        }
        if !self.snow {
            for (x, y) in [(3, 14), (5, 18), (9, 21), (12, 23)] {
                self.courses(x, y, 2, &[PINE[0], PINE[2], PINE[1]]);
                self.rect(x, y, 1, 3, 0xace560);
                self.dot(x + 1, y + 3, PINE[1]);
            }
        }
    }

    // Three rows of books in a projecting shopfront under a striped
    // awning. Keep the big open-book finial for the Capitol Archive.
    fn book_arcade(&mut self) {
        self.roof = PINE;
        self.wall = BRICK;
        self.front(25);
        self.slope(6, 25);
        self.chimney(81);
        for x in [17, 66] {
            self.dormer(x, 17);
        }
        self.cross_gable(self.door, 1, 25, 17);
        self.sunburst(self.door, 16, 6);
        self.depth = TRIM;
        self.courses(1, 25, 94, &[LINE, IVORY[4], IVORY[2], BEAM, LINE]);
        for (x, w) in [(8, 19), (54, 31)] {
            self.window(x, 33, w, 20, false);
            self.display(x + 1, 50, w - 2);
            self.courses(x - 2, 53, w + 4, &[LINE, IVORY[3], BRASS, BEAM]);
            self.rect(x - 1, 66, w + 2, 24, LINE);
            for y in [74, 81, 88] {
                self.display(x, y, w);
                self.courses(x, y, w, &[CEDAR[3], BEAM]);
            }
        }
        self.depth = PORCH;
        for x in 3..93 {
            let shade = if x / 6 % 2 == 0 { PINE } else { IVORY };
            self.rect(x, 57, 1, 10, LINE);
            self.rect(x, 58, 1, 6, shade[3]);
            self.rect(x, 64, 1, 2 + i32::from(x % 6 != 0), shade[2]);
        }
        self.courses(27, 60, 27, &[LINE, GOLD, BRASS, BEAM]);
    }

    fn bread_oven(&mut self) {
        self.roof = BERRY;
        self.wall = BRICK;
        self.front(13);
        self.slope(3, 13);
        self.chimney(57);
        // The loaf and its three slashes read even under blue night light.
        self.depth = PORCH;
        self.rect(36, 4, 18, 21, LINE);
        for i in 0i32..16 {
            let top = 3 + (i - 7).pow(2) / 12;
            self.rect(37 + i, top, 1, 13 - top, BEAM);
            self.rect(37 + i, top + 1, 1, 10 - top, BRASS);
            self.courses(37 + i, top, 1, &[LINE, GOLD | LIT, BRASS]);
            if matches!(i, 5 | 9 | 13) {
                self.rect(37 + i, top + 2, 1, 3, IVORY[4]);
                self.dot(36 + i, top + 5, IVORY[4]);
            }
        }
        self.display(37, 23, 16);
        self.courses(34, 24, 22, &[LINE, IVORY[4], BEAM]);
    }

    // A corbelled warehouse and rope hoist at the river end. The loft is
    // fenced and raised, so only the small office reads as an entrance.
    fn freight_shed(&mut self) {
        self.roof = SLATE;
        self.wall = BRICK;
        self.front(26);
        self.slope(8, 26);
        self.chimney(13);
        let c = 87;
        for x in 2..self.w - 2 {
            let rise = match (x - c).abs() {
                0..=11 => 1,
                12..=18 => 6,
                19..=26 => 11,
                _ => 18,
            };
            self.rect(x, rise, 1, 29 - rise, BRICK[2]);
            self.courses(x, rise, 1, &[LINE, STONE[4], STONE[2], BEAM]);
            if self.snow {
                // The freight shed's actual corbelled parapet catches snow
                // along its stepped crest. Its brick courses stay exposed.
                self.dot(x, rise + 1, SNOW);
                self.dot(x, rise + 2, if x % 9 < 5 { SNOW } else { ICE });
                if x % 11 < 4 { self.dot(x, rise + 3, ICE); }
            }
            if x % 6 < 2 {
                self.courses(x, rise + 4, 2, &[BRICK[3], BRICK[1], BEAM]);
            }
        }
        self.courses(1, 26, 126, &[LINE, STONE[3], BRICK[1], LINE]);
        self.depth = TRIM;
        self.rect(c - 16, 28, 33, 35, LINE);
        for x in [c - 14, c + 1] {
            self.rect(x, 30, 14, 30, CEDAR[2]);
            for i in 0..14 {
                self.rect(x + i, 31 + i * 2, 1, 2, CEDAR[4]);
                self.rect(x + i, 57 - i * 2, 1, 2, CEDAR[1]);
            }
        }
        self.depth = PORCH;
        self.courses(c - 4, 10, 9, &[LINE, CEDAR[4], CEDAR[1], CEDAR[2], LINE]);
        self.rect(c, 15, 1, 28, LINE);
        self.courses(c - 2, 40, 5, &[LINE, GOLD, BRASS, LINE]);
        for x in (c - 16..=c + 16).step_by(4) {
            self.rect(x, 53, 2, 10, LINE);
        }
        self.courses(c - 18, 52, 37, &[LINE, SLATE[3], LINE]);
        self.courses(c - 19, 61, 39, &[LINE, STONE[3], BEAM, LINE]);
        self.courses(4, 64, 119, &[LINE, COPPER[4], COPPER[2], COPPER[1], LINE]);
        for x in [10, 55, 114] {
            self.rect(x, 69, 3, 24, LINE);
            self.rect(x + 1, 69, 1, 22, SLATE[3]);
        }
        for x in [72, 87, 101] {
            let y = if x == 87 { 76 } else { 81 };
            self.rect(x - 6, y, 13, 93 - y, LINE);
            self.rect(x - 5, y + 1, 11, 91 - y, CEDAR[2]);
            self.courses(x - 5, y + 2, 11, &[CEDAR[4], BEAM]);
            self.rect(x - 3, y + 5, 5, 3, LIGHT);
        }
    }
}
