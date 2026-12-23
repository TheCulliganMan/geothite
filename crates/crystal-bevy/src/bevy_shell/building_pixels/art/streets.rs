//! Residential, working waterfront, Main Street and fairground elevations.
use super::{BEAM, BRASS, CEDAR, GOLD, IVORY, Kind, LIGHT, LINE, LIT, STONE, Sprite};

impl Sprite {
    pub(super) fn neighborhood(&mut self) {
        use Kind::*;
        let (w, h) = (self.w, self.h);
        let eave = match h {
            ..=32 => 13,
            48 => 21,
            _ => 30,
        };
        if self.kind == Pavilion {
            self.pavilion();
            return;
        }
        if self.kind == Glasshouse && h > 32 {
            self.conservatory();
            return;
        }
        // The dairy's white enamel siding and blue tin distinguish it from
        // its red livestock-barn neighbour without changing either entrance.
        if self.kind == Barn && self.is_site("MN_FAIR_DAIRY") {
            self.roof = super::LAKE;
            self.wall = [LINE, 0x667c91, 0xaabec8, 0xecf3db, 0xfff9e7];
        }
        self.front(eave);
        let c = if self.door < 0 { w / 2 } else { self.door };
        let end = if c < w / 2 { w - 14 } else { 13 };
        match self.kind {
            House | Lodge | Inn => self.cottage(c, end, eave),
            _ if h <= 32 => self.kiosk(c, end, eave),
            Hall | Books => {
                if !self.downtown(eave) {
                    self.main_street(eave);
                }
            }
            Fair => self.fair_hall(eave),
            Barn => self.hayloft(eave),
            Shop | Bakery => self.trades(c, end, eave),
            Harbor => self.harbor(c, end, eave),
            _ => {}
        }
        if (w, h, self.door) == (32, 32, 24) && self.is_site("MN_SPX_STREET_GARDEN_HOUSE") {
            self.garden_entry();
        } else {
            self.entry(self.double);
        }
        if w >= 64 {
            match self.kind {
                Lodge if h > 32 => self.woodpile(if c < w / 2 { w - 18 } else { 1 }),
                Harbor => self.skiff(end),
                _ => {}
            }
        }
    }

    // A full cottage arch and stoop would clip through the lane. Fit a
    // narrow enamel door with a divided transom on the right-hand square.
    fn garden_entry(&mut self) {
        let pine = super::PINE;
        self.depth = super::TRIM;
        self.rect(15, 14, 16, 15, LINE);
        self.courses(16, 15, 14, &[IVORY[4], IVORY[2]]);
        for (x, shade) in [(16, 4), (28, 2)] {
            self.rect(x, 17, 2, 11, IVORY[shade]);
        }
        self.rect(19, 17, 8, 11, pine[2]);
        for x in [19, 23] {
            self.courses(x, 18, 4, &[GOLD | LIT, LIGHT | LIT, pine[0]]);
            self.courses(x + 1, 22, 3, &[pine[0], pine[1], pine[1], pine[1], pine[3]]);
        }
        self.rect(22, 18, 1, 2, pine[0]);
        self.dot(26, 23, GOLD | LIT);
        self.dot(26, 24, BEAM);
        self.door = 23;
        self.stoop(5);
        self.depth = super::EAVE;
    }

    fn main_street(&mut self, y: i32) {
        let w = self.w;
        let roof = self.roof;
        let books = self.kind == Kind::Books;
        if self.is_site("MN_DULUTH_X_OREWAREHOUSE_1F")
            || self.is_site("MN_DULUTH_X_CARGOOFFICE")
        {
            self.factory(y);
            return;
        }
        let c = w / 2;
        // A recessed slate mansard, a stepped central parapet, paired
        // pilasters and a row of small brackets beneath the cornice.
        self.slope(6, y - 5);
        for x in (15..w - 10).step_by(26) {
            if (x - c).abs() > 27 {
                self.dormer(x, y - 10);
            }
        }
        for (i, x) in [2, w - 11].into_iter().enumerate() {
            self.rect(x, 9, 9, self.h - 12, LINE);
            self.rect(x + 1, 9, 7, self.h - 13, STONE[2]);
            self.rect(x + 1, 9, 3, self.h - 13, STONE[3]);
            self.rect(x + 3, 9, 2, self.h - 13, self.wall[1]);
            for j in (12..self.h - 5).step_by(10) {
                self.courses(x, j, 9, &[STONE[1], STONE[4], STONE[2]]);
            }
            self.courses(x - 2, 7, 13, &[LINE, LIGHT, STONE[2], BEAM, LINE]);
            self.rect(x + 1, 4, 7, 3, LINE);
            self.rect(x + 2, 5, 5, 2, if i == 0 { STONE[4] } else { STONE[3] });
        }
        for d in -23i32..=23 {
            let x = c + d;
            let start = match d.abs() {
                0..=9 => 1,
                10..=14 => 4,
                15..=19 => 8,
                _ => 13,
            };
            self.rect(x, start, 1, y - start, LINE);
            if d.abs() < 23 {
                self.rect(
                    x,
                    start + 1,
                    1,
                    y - start - 2,
                    self.wall[if d < 0 { 3 } else { 2 }],
                );
                self.courses(x, start + 1, 1, &[STONE[4], STONE[2], BEAM]);
                if d % 5 == 0 {
                    self.rect(x, start + 5, 1, y - start - 6, self.wall[1]);
                }
            }
        }
        for x in (3..w - 4).step_by(5) {
            self.courses(x, y, 3, &[BEAM, STONE[2], STONE[1], BEAM]);
        }
        self.courses(
            0,
            y - 6,
            w,
            &[LINE, STONE[4], STONE[2], BEAM, roof[1], BRASS, LINE],
        );
        if books {
            self.reading_room(c, y - 4);
        } else if !self.studio_sign(c, y) {
            for dx in [-9i32, -3, 3, 9] {
                let shift = dx.unsigned_abs() as i32 / 3;
                self.window(c + dx - 2, 8 + shift, 5, 12 - shift, false);
            }
        }
        if self.snow {
            self.drift(2, y - 7, w - 4);
        }
    }

    fn hayloft(&mut self, y: i32) {
        let w = self.w;
        let c = if w > 96 { w / 2 } else { self.door + 6 };
        let half = if self.h == 48 { 23 } else { 29 };
        let p = self.roof;
        self.slope(6, y);
        for d in -half..=half {
            let m: i32 = i32::abs(d);
            let top = if m <= 16 {
                1 + m / 2
            } else {
                9 + (m - 16) * 5 / 4
            };
            let x = c + d;
            self.rect(
                x,
                top,
                1,
                y + 2 - top,
                self.wall[if d % 4 == 0 { 1 } else { 2 }],
            );
            self.courses(
                x,
                top,
                1,
                &[LINE, p[if d < 0 { 4 } else { 3 }], p[2], p[1], LINE, LIGHT],
            );
            if m < 20 {
                self.dot(x, y - m / 2, IVORY[4]);
            }
        }
        self.courses(
            c - half + 1,
            y - 2,
            half * 2 - 1,
            &[LINE, LIGHT, IVORY[3], BEAM, LINE],
        );
        // Painted star quilt on the loft door.
        if self.h == 48 {
            self.window(c - 5, 9, 11, 9, false);
            return;
        }
        self.rect(c - 10, 8, 21, 20, LINE);
        self.rect(c - 9, 9, 19, 18, IVORY[4]);
        self.rect(c - 8, 10, 17, 16, self.wall[1]);
        for d in -7i32..=7 {
            let r = (7 - d.abs() * 2).max(0);
            self.rect(c + d, 17 - r, 1, r * 2 + 1, GOLD);
            self.dot(c + d, 17 + d, IVORY[4]);
            self.dot(c + d, 17 - d, IVORY[4]);
        }
        self.rect(c - 1, 16, 3, 3, p[1]);
        if w > 96 {
            self.barn_wings(y);
        }
        if self.is_site("MN_FAIR_DAIRY") {
            self.dairy_sign(c);
        } else if self.is_site("MN_FAIR_BARN") {
            self.livestock_sign(c);
        }
    }

    fn woodpile(&mut self, x: i32) {
        for j in 0..3 {
            for i in 0..3 - j {
                let cx = x + 3 + j * 2 + i * 5;
                let y = self.h - 4 - j * 4;
                self.rect(cx - 2, y - 1, 6, 4, LINE);
                self.rect(cx - 1, y - 2, 4, 6, LINE);
                self.rect(cx - 1, y - 1, 4, 4, CEDAR[2]);
                self.courses(cx - 1, y - 1, 3, &[CEDAR[4], CEDAR[3], CEDAR[3]]);
                self.dot(cx, y, CEDAR[1]);
            }
        }
        if self.snow {
            self.drift(x + 4, self.h - 15, 7);
        }
    }

    fn skiff(&mut self, c: i32) {
        let y = self.h - 7;
        for d in -12i32..=12 {
            let end = (d.abs() - 7).max(0);
            self.rect(c + d, y - end / 2, 1, 7 - end, LINE);
            self.courses(
                c + d,
                y - end / 2,
                1,
                &[LINE, LIGHT, super::BERRY[2], super::BERRY[1], LINE],
            );
        }
        self.rect(c - 6, y + 2, 12, 1, super::BERRY[3]);
        self.rect(c + 8, y - 7, 2, 7, BEAM);
        for i in 0..11 {
            self.rect(c - 8 + i, y + 3 - i / 2, 2, 2, LINE);
            self.dot(c - 8 + i, y + 3 - i / 2, CEDAR[4]);
        }
        self.courses(c - 10, y + 2, 5, &[BEAM, CEDAR[3], CEDAR[2], BEAM]);
    }

    fn conservatory(&mut self) {
        let (w, h) = (self.w, self.h);
        let p = self.roof;
        let nursery = self.is_site("MN_MINNEAPOLIS_GARDEN_SHOP");
        let profile = |x: i32| {
            let edge = x.min(w - 1 - x);
            if nursery {
                3 + (20 - edge).max(0)
            } else {
                2 + ((x % 32 - 16).pow(2) / 16)
            }
        };
        let pane = if self.night {
            [0x185365, 0x308480, 0xa7ffcb | LIT]
        } else {
            [0x22607c, 0x4bc0bb, 0xbdffd6]
        };
        for x in 1..w - 1 {
            let edge = x.min(w - 1 - x);
            let top = profile(x);
            self.rect(x, top, 1, h - top - 1, LINE);
            if edge < 2 {
                continue;
            }
            self.rect(x, top + 1, 1, h - top - 6, pane[0]);
            self.rect(x, top + 3, 1, 24 - top, pane[1]);
            let line = 4 + (20 - x).rem_euclid(20);
            if line >= top + 2 {
                self.rect(x, line, 1, 2, pane[2]);
            }
            self.dot(x, top + 1, LIGHT);
        }
        for x in (5..w - 3).step_by(7) {
            self.greenery(x, h - 4, 3 + (x * 5 % 4));
        }
        // Little hanging terracotta baskets, with the stems behind the ribs.
        for x in (12..w - 6).step_by(24) {
            let y = 29 + (x / 24 % 2) * 3;
            self.rect(x, 26, 1, y - 21, LINE);
            self.greenery(x, y + 6, 1);
            self.courses(x - 3, y + 5, 7, &[LINE, super::CLAY[3], super::CLAY[1]]);
            self.courses(x - 2, y + 8, 5, &[super::CLAY[2], LINE]);
        }
        for x in (3..w - 2).step_by(12) {
            let top = profile(x) + 2;
            self.rect(x - 1, top, 3, h - top - 3, LINE);
            self.rect(x, top, 1, h - top - 4, p[3]);
        }
        self.courses(1, 24, w - 2, &[LINE, p[4], p[2], LINE]);
        self.courses(1, h - 6, w - 2, &[LINE, p[3], p[1], p[1], LINE]);
        if nursery {
            self.courses(18, 1, w - 36, &[LINE, BRASS, GOLD, LINE]);
            for i in 0..5 {
                let x = 10 + i * 8;
                let y = 20 - i % 2 * 3;
                self.rect(x, y, 1, 24 - y, p[0]);
                self.motif(
                    x - 3,
                    y - 3,
                    &[
                        "  ###  ", " #+=+# ", "##===##", "#=.=.=#", "##===##", " #+=+# ", "  ###  ",
                    ],
                    [
                        LINE,
                        BEAM,
                        GOLD,
                        if i % 2 == 0 {
                            super::BERRY[2]
                        } else {
                            super::PLUM[2]
                        },
                        LIGHT,
                    ],
                );
            }
        } else {
            for x in (16..w).step_by(32) {
                self.courses(x - 4, 1, 9, &[LINE, IVORY[4], BEAM]);
                self.lantern(x, 26);
            }
        }
        self.cross_gable(self.door, 5, h - 26, 22);
        if nursery || self.is_site("MN_MANKATO_PRAIRIE_LAB") {
            self.rect(self.door - 8, 19, 17, 15, LINE);
            self.sprout_sign(self.door, 20);
        }
        self.oak_door();
        for dx in [-15, 15] {
            self.planter(self.door + dx, h - 1);
        }
    }
}
