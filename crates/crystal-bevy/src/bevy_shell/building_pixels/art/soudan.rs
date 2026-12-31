//! No. 8 and the Dry House share one ten-cell lot above Lake Vermilion.
use super::{
    BRASS, BRICK, CLAY, COPPER, EAVE, GOLD, ICE, LIGHT, LINE, LIT, PINE, SLATE, SNOW, Sprite,
    TRIM, WALL,
};

impl Sprite {
    fn sheave(&mut self, cx: i32) {
        for y in -14i32..=14 {
            for x in -14i32..=14 {
                let r = x * x + y * y;
                let spoke = x == 0 || y == 0 || x.abs() == y.abs();
                let tone = match r {
                    0..=3 => GOLD,
                    4..=10 | 124..=145 | 173..=199 => LINE,
                    146..=172 => if x < y { BRASS } else { CLAY[3] },
                    _ if spoke && r < 124 => SLATE[1],
                    _ => continue,
                };
                self.dot(cx + x, 17 + y, tone);
            }
        }
    }

    pub(super) fn soudan(&mut self) {
        self.roof = SLATE;
        // The open steelwork looks out over the bay. The native wall panels
        // below the building have a repeating hedge on their top halves.
        self.depth = WALL;
        let bay = if self.snow { [ICE, SNOW] } else { [COPPER[3], COPPER[4]] };
        self.rect(0, 0, self.w, 84, bay[0]);
        for i in 0..51 {
            let x = (i * 43 + i / 5 * 17) % self.w;
            self.rect(x, (i * 19) % 37, 2 + i % 8, 1, bay[1]);
        }
        for x in 0..self.w {
            let ridge = 30 + (x % 31 - 16).abs() / 3 + (x % 7 - 3).abs();
            self.rect(x, ridge, 1, 84 - ridge, if self.snow { SLATE[3] } else { PINE[1] });
            self.dot(x, ridge, if self.snow { SNOW } else { PINE[3] });
        }
        for (x, base) in [
            (6, 41), (19, 50), (31, 39), (42, 57), (56, 61), (117, 53), (130, 42),
            (145, 48), (155, 37), (8, 73), (25, 65), (33, 78), (128, 76), (148, 68),
        ] {
            self.spruce(x, base);
        }
        self.depth = EAVE;
        // Paired cage ropes, fly braces, and the inclined run back to
        // the winding house. A pale edge keeps the black steel readable.
        for x in [68, 88] {
            self.rect(x, 16, 2, 68, LINE);
            self.rect(x + 1, 16, 1, 68, SLATE[3]);
        }
        for i in [0, 5] {
            self.girder((54 + i, 8), (4 + i, 75), LINE);
            self.girder((55 + i, 8), (5 + i, 75), SLATE[2]);
        }
        for (a, b) in [
            ((30, 81), (61, 16)), ((121, 81), (93, 16)),
            ((59, 81), (59, 16)), ((97, 81), (97, 16)),
            ((43, 55), (108, 55)), ((51, 33), (104, 33)),
            ((39, 79), (95, 34)), ((115, 79), (59, 34)),
            ((43, 55), (59, 77)), ((108, 55), (97, 77)),
        ] {
            self.brace(a, b, SLATE);
        }
        for y in (35..76).step_by(4) {
            self.courses(75, y, 6, &[LINE, SLATE[3]]);
        }
        for x in [74, 81] {
            self.rect(x, 26, 1, 54, LINE);
        }
        self.sheave(63);
        self.sheave(92);
        self.courses(46, 30, 64, &[LINE, SLATE[4], SLATE[2], LINE]);
        for x in (47..110).step_by(7) {
            self.rect(x, 26, 1, 5, LINE);
        }
        self.rect(46, 26, 64, 1, LINE);
        self.north_sign(78, 53, "NO 8", CLAY);
        self.north_wall(81, BRICK, true);

        // Standing-seam roof with snow guards and lit industrial glazing.
        self.depth = EAVE;
        for y in 0..14 {
            let inset = 15 - y;
            self.rect(inset, 72 + y, 160 - 2 * inset, 1, LINE);
            self.rect(inset + 2, 72 + y, 156 - 2 * inset, 1, SLATE[2]);
            for x in (inset + 3..157 - inset).step_by(12) {
                self.dot(x, 72 + y, SLATE[4]);
                self.dot(x + 1, 72 + y, SLATE[1]);
            }
        }
        self.courses(1, 85, 158, &[LINE, SLATE[3], SLATE[1], LINE]);
        if self.snow {
            self.courses(47, 28, 62, &[SNOW, ICE]);
            self.courses(15, 71, 130, &[LINE, SNOW, ICE]);
            for (x, w) in [(3, 34), (38, 27), (70, 42), (117, 38)] {
                self.drift(x, 82, w);
            }
        }
        for x in [10, 31, 52, 109, 130] {
            self.north_pane(x, 96, 18, 20, true);
            self.rect(x, 105, 18, 1, LINE);
        }
        self.depth = TRIM;
        self.north_sign(self.door, 94, "SOUDAN", PINE);
        self.courses(self.door - 14, 102, 28, &[LINE, SLATE[4], SLATE[2], LINE]);
        for x in [self.door - 13, self.door + 12] {
            self.lantern(x, 108);
            if self.night {
                self.dot(x, 110, LIGHT | LIT);
            }
        }
    }
}
