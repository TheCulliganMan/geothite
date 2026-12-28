//! Distinct rooflines for public services. Entrances stay on the actual
//! warp tile even where the centre of the roof is several bays away.
use super::{
    BEAM, BERRY, BRASS, BRICK, CEDAR, CLAY, COPPER, GOLD, ICE, IVORY, Kind, LAKE, LIGHT, LINE, LIT,
    PINE, PLUM, PORCH, Ramp, SLATE, SNOW, STONE, Sprite,
};

mod skyline;

impl Sprite {
    pub(super) fn service(&mut self) -> bool {
        if self.w < 64 || self.h < 48 {
            return false;
        }
        match self.kind {
            Kind::Clinic => self.clinic(),
            Kind::Market => self.market(),
            Kind::Arena => self.fieldhouse(),
            _ => return false,
        }
        true
    }

    // Keep a backlit heart and projecting first-aid sign on every clinic,
    // even the smaller care cabin where the sign sits next to the entrance.
    fn clinic(&mut self) {
        let (w, h) = (self.w, self.h);
        let roof = if h == 48 { 21 } else { 32 };
        let p = BERRY;
        if self.is_site("MN_BEMIDJI_POKECENTER_1F")
            || self.is_site("MN_ELY_POKECENTER_1F")
            || self.is_site("MN_GRAND_RAPIDS_POKECENTER_1F")
            || self.is_site("MN_LEECH_LAKE_CARE_CABIN")
        {
            self.wall = CEDAR;
        } else if self.is_site("MN_WINONA_POKECENTER_1F")
            || self.is_site("MN_MINNEAPOLIS_MILL_POKECENTER_1F")
            || self.is_site("MN_SPX_EAST_AID_CLINIC")
        {
            self.wall = BRICK;
        } else if self.is_site("MN_MINNEAPOLIS_POKECENTER_1F")
            || self.is_site("MN_ST_PAUL_POKECENTER_1F")
            || self.is_site("MN_ST_CLOUD_POKECENTER_1F")
            || self.is_site("MN_DETROIT_LAKES_POKECENTER_1F")
        {
            self.wall = STONE;
        }
        self.front(roof);
        let (mid, center) = self.clinic_skyline(roof);
        if self.night {
            self.fixtures.signs.push([mid, center]);
        }
        self.depth = PORCH;
        for dy in -11i32..=11 {
            let radius = [13, 13, 13, 13, 13, 12, 12, 11, 10, 9, 7, 5][dy.unsigned_abs() as usize];
            let y = center + dy;
            self.courses(mid - radius, y, radius * 2 + 1, &[LINE, LINE, p[0]]);
            if dy.abs() < 11 {
                self.rect(
                    mid - radius + 1,
                    y,
                    2 * radius - 1,
                    1,
                    if dy < 4 { SNOW } else { ICE },
                );
            }
        }
        self.motif(
            mid - 7,
            center - 6,
            &[
                "  oooo   oooo  ",
                " o====o o====o ",
                "o==++==o======o",
                "o=++==========o",
                "o=============o",
                " o===========o ",
                "  o=========o  ",
                "   o=======o   ",
                "    o=====o    ",
                "     o===o     ",
                "      o=o      ",
                "       o       ",
            ],
            [p[1] | LIT, LINE, 0xff3456 | LIT, LIGHT, SNOW | LIT],
        );
        self.entry(self.double);
        self.depth = PORCH;
        let x = if self.door < w / 2 { w - 10 } else { 9 };
        let y = if self.wall == STONE {
            // A light box slung beneath the eave leaves both windows clear.
            self.courses(2, h - 28, w - 4, &[LINE, p[3], p[2], p[1], LINE]);
            for i in (6..w - 7).step_by(6) {
                self.rect(i, h - 26, 3, 1, LIGHT | LIT);
            }
            h - 26
        } else if self.wall == CEDAR || self.wall == BRICK {
            self.planter(7, h - 2);
            self.rect(x - 2, h - 20, 5, 18, LINE);
            self.rect(x - 1, h - 17, 2, 14, CEDAR[3]);
            self.greenery(x, h - 2, 1);
            h - 17
        } else {
            self.rect(x - 1, h - 26, 3, 8, LINE);
            h - 15
        };
        self.rect(x - 5, y - 5, 11, 11, LINE);
        self.rect(x - 4, y - 4, 9, 9, SNOW);
        self.rect(x - 3, y - 1, 7, 3, p[2] | LIT);
        self.rect(x - 1, y - 3, 3, 7, p[2] | LIT);
    }

    fn alpine(&mut self, roof: i32) {
        let mid = self.w / 2;
        self.slope(6, roof);
        self.chimney(mid + 14);
        self.cross_gable(mid, 0, roof - 1, (mid - 6).min(32));
        for x in [6, self.w - 7] {
            self.lantern(x, roof);
        }
    }

    // Red enamel above a continuous band of clerestory glass.
    fn clinic_dome(&mut self, roof: i32) {
        let w = self.w;
        let p = BERRY;
        let lip = if self.snow { SNOW } else { p[4] };
        for row in 0..roof {
            let inset = match row {
                0 => 12,
                1 => 8,
                2 => 6,
                3 => 5,
                4..=5 => 4,
                6..=8 => 3,
                _ => 2,
            };
            let end = w - inset;
            let shade = match row {
                0 => LINE,
                1..=2 => lip,
                3..=6 if self.snow && row < roof-13 => if row<5 {SNOW}else{ICE},
                3..=6 => p[3],
                n if n > roof - 6 => p[1],
                _ => p[2],
            };
            self.rect(inset, row, end - inset, 1, LINE);
            self.rect(inset + 1, row, end - inset - 2, 1, shade);
            if row < 3 {
                let turn = [0, 4, 2][row as usize];
                self.rect(inset, row, turn, 1, LINE);
                self.rect(end - turn, row, turn, 1, LINE);
            }
            if row >= 3 {
                self.rect(inset + 1, row, 2, 1, lip);
                self.rect(end - 4, row, 3, 1, p[1]);
                self.dot(end - 2, row, p[0]);
            }
        }
        let band = roof - 12;
        for x in 4..w - 4 {
            let dx = x.min(w - x - 1);
            let top = band + (10 - dx).max(0) / 2;
            let light = if self.night { GOLD | LIT } else { 0x7ce6f4 };
            let glass = match dx % 8 {
                0 => LINE,
                1 => ICE,
                3 | 4 => light,
                _ => COPPER[2],
            };
            self.courses(
                x,
                top,
                1,
                &[p[0], LINE, SLATE[1], glass, glass, COPPER[1], LINE, p[3]],
            );
        }
        self.courses(1, roof - 3, w - 2, &[LINE, SNOW, ICE, p[1], p[0], LINE]);
        if self.snow {
            self.courses(7, 3, w - 14, &[SNOW, SNOW, ICE]);
        }
        // A continuous ECG trace follows the crown around the skylight.
        if self.h >= 64 {
            self.rect(9, 3, 16, 1, LIGHT);
            self.rect(7, 4, 5, 1, lip);
            self.rect(27, 3, 3, 1, LIGHT);
            for x in 6..w - 6 {
                let d = x.min(w - 1 - x);
                let (y, height) = match d {
                    10 | 14 => (11, 4),
                    11 => (9, 3),
                    12 => (10, 8),
                    13 => (15, 4),
                    15 => (12, 2),
                    _ => (13, 1),
                };
                self.rect(x, y + 1, 1, height, p[1]);
                self.rect(x, y, 1, height, LIGHT | LIT);
            }
        }
    }

    // The trading hall has two folded metal slopes separated by a lit
    // transom. Leave room for the department store's upper floors below.
    fn trading_hall(&mut self) {
        let w = self.w;
        let mid = w / 2;
        let p = LAKE;
        for (tier, y, rise) in [(7, 2, 10), (1, 20, 10)] {
            for v in 0..rise {
                let inset = tier + (rise - v) * 3 / 4;
                let width = w - 2 * inset;
                self.rect(inset, y + v, width, 1, LINE);
                for x in inset + 1..w - inset - 1 {
                    let d = (x - mid).abs();
                    let rib = (d + 2 - v * d / (w * 2)).rem_euclid(9);
                    let ink = match (v, rib) {
                        (0, _) => LINE,
                        (1 | 2, _) if self.snow => SNOW,
                        (1, _) | (_, 1) => p[4],
                        (_, 0) => p[1],
                        (2..=5, _) => p[3],
                        _ => p[2],
                    };
                    self.dot(x, y + v, ink);
                }
            }
            self.courses(tier, y + rise, w - 2 * tier, &[LINE, LIGHT, BRASS, p[0]]);
        }
        self.rect(9, 16, w - 18, 5, p[0]);
        for x in (11..w - 12).step_by(7) {
            self.rect(x, 16, 5, 4, COPPER[2]);
            self.rect(x, 17, 3, 3, if self.night { GOLD | LIT } else { ICE });
        }
    }

    fn market(&mut self) {
        let (w, h) = (self.w, self.h);
        let p = LAKE;
        let department = self.is_site("MN_MINNEAPOLIS_DEPARTMENT_STORE_1F");
        let split = department
            || self.is_site("MN_MINNEAPOLIS_SOUTH_MARKET")
            || self.is_site("MN_ST_PAUL_MART")
            || self.is_site("MN_DULUTH_MART")
            || self.is_site("MN_BEMIDJI_MART");
        let pinstripe = self.is_site("MN_MINNEAPOLIS_MART")
            || self.is_site("MN_ST_CLOUD_MART")
            || self.is_site("MN_WINONA_MART");
        if split {
            self.wall = BRICK;
        }
        if pinstripe || department {
            self.wall = STONE;
        }
        self.front(31);
        let (mid, sign_y) = self.market_skyline();
        let fascia = h - 34;
        self.courses(
            2,
            fascia,
            w - 4,
            &[LINE, p[1], p[2], p[1], p[1], p[0], p[0], LINE],
        );
        for x in (5..w - 6).step_by(5) {
            self.rect(x, fascia + 3, 2, 2, LIGHT | LIT);
        }
        // Fluted stone end piers rise the full height of the big store.
        if h >= 96 {
            for x in [5, w - 11] {
                self.rect(x - 1, 33, 8, h - 67, LINE);
                for (i, ink) in [p[1], p[3], p[2], p[1], GOLD, p[1]].into_iter().enumerate() {
                    self.rect(x + i as i32, 33, 1, h - 67, ink);
                }
            }
        }
        if department && h >= 128 {
            self.store_pilasters();
            self.storefront_sign();
        }
        self.entry(self.double);
        self.depth = PORCH;
        // A bowed entrance canopy fits between the two canvas shades.
        for x in 1..w - 1 {
            let d = (x - self.door).abs();
            if split && d <= 12 {
                let top = h - 32 + d * d / 29;
                self.rect(x, top, 1, h - 18 - top, LINE);
                self.courses(x, top, 1, &[LINE, LIGHT, BRASS, p[1], p[3], p[2], p[1]]);
                self.courses(x, h - 22, 1, &[p[0], GOLD, BRASS]);
                continue;
            }
            let fold = x % 6;
            let blue = if pinstripe { fold != 0 } else { x / 6 % 2 == 0 };
            let trim = if blue {
                p
            } else {
                [LINE, BRASS, IVORY[3], LIGHT, SNOW]
            };
            let drop = [0, 2, 3, 3, 2, 0][fold as usize];
            let y = h - 28;
            self.courses(
                x,
                y,
                1,
                &[LINE, trim[4], trim[3], trim[3], trim[2], trim[2], trim[1]],
            );
            self.rect(x, y + 7, 1, drop, trim[2]);
            self.dot(x, y + 7 + drop, LINE);
            if fold == 5 {
                self.dot(x, y + 8, GOLD);
            }
        }
        if pinstripe {
            self.planter(7, h - 2);
        }
        for x in (6..w - 15).step_by(14) {
            if (x + 6 - self.door).abs() > 18 {
                if split && (x - 6) % 28 == 14 {
                    self.planter(x + 6, h - 2);
                } else {
                    self.basket(x, h - 11);
                }
            }
        }
        self.medal(mid, sign_y);
    }

    // Group the six windows into three bays with bronze fins. The shelf at
    // the bottom of each pier catches the light above the display windows.
    fn store_pilasters(&mut self) {
        let p = self.roof;
        let bottom = self.h - 35;
        let bay = (self.w - 16) / 6;
        for c in [8 + bay * 2, 8 + bay * 4] {
            for dx in -5i32..=5 {
                let top = 28 + dx.abs() * 2;
                let shade =
                    [p[2], p[1], GOLD, p[1], STONE[2], STONE[1]][dx.unsigned_abs() as usize];
                self.rect(c + dx, top, 1, bottom - top, shade);
                self.courses(c + dx, top, 1, &[LINE, LIGHT, BRASS, BEAM]);
                self.courses(
                    c + dx,
                    bottom - 9 + dx.abs(),
                    1,
                    &[LINE, GOLD, BRASS, p[1], p[0]],
                );
            }
            for y in (46..bottom - 18).step_by(44) {
                self.rect(c - 1, y, 3, 11, p[0]);
                self.rect(c, y + 1, 1, 7, GOLD | LIT);
            }
        }
        for x in [10, self.w - 54] {
            self.courses(x, 77, 44, &[LINE, STONE[4], STONE[2], STONE[1], BEAM]);
            for i in (x + 1..x + 43).step_by(4) {
                self.rect(i, 79, 2, 2, BRASS);
            }
        }
    }

    // A two-story hanging sign points down at the department store entrance.
    fn storefront_sign(&mut self) {
        let x = self.door;
        let bottom = self.h - 42;
        if self.night {
            for dy in [21, 33, 45, 57] {
                self.fixtures.signs.push([x, bottom - dy]);
            }
        }
        for dx in -11i32..=11 {
            let y = bottom - dx.abs();
            self.rect(x + dx, y - 57, 1, 58, LINE);
            if dx.abs() < 11 {
                self.rect(x + dx, bottom - 67, 1, 67 - dx.abs(), LAKE[1]);
                self.dot(x + dx, y - 2, GOLD);
                self.dot(x + dx, y - 5, LIGHT | LIT);
            }
        }
        self.rect(x - 8, bottom - 65, 17, 48, LAKE[0]);
        self.courses(x - 13, bottom - 70, 27, &[LINE, LIGHT, GOLD, BRASS, LINE]);
        let letters = [
            [17, 27, 21, 17, 17],
            [14, 17, 31, 17, 17],
            [30, 17, 30, 20, 18],
            [31, 4, 4, 4, 4],
        ];
        for (i, row) in letters.into_iter().flatten().enumerate() {
            for bit in 0..5 {
                if row & (16 >> bit) != 0 {
                    let y = bottom - 64 + i as i32 * 2 + i as i32 / 5 * 2;
                    self.rect(x - 5 + bit * 2, y, 2, 2, GOLD | LIT);
                }
            }
        }
    }

    fn basket(&mut self, x: i32, y: i32) {
        let fruit = [BERRY, CLAY, PINE, PLUM][(self.seed % 4 + x as usize / 14) % 4];
        self.rect(x, y, 13, 9, LINE);
        self.courses(
            x + 1,
            y + 1,
            11,
            &[
                CEDAR[4], CEDAR[2], CEDAR[1], CEDAR[3], CEDAR[2], BEAM, CEDAR[2],
            ],
        );
        for dx in [2, 9] {
            self.rect(x + dx, y + 1, 2, 7, CEDAR[1]);
            self.dot(x + dx, y + 2, GOLD);
        }
        for (dx, dy) in [(3, -4), (7, -4), (1, -1), (5, -1), (9, -1)] {
            self.rect(x + dx - 1, y + dy - 1, 5, 4, LINE);
            self.rect(x + dx, y + dy - 1, 3, 3, fruit[2]);
            self.dot(x + dx, y + dy - 1, fruit[4]);
            self.dot(x + dx + 2, y + dy - 2, PINE[3]);
        }
    }

    fn gym_front(&mut self, rise: i32, roof: Ramp, wall: Ramp) {
        self.roof = roof;
        self.wall = wall;
        self.front(rise);
    }

    // All league buildings share a cup and a lighted entrance marquee.
    fn fieldhouse(&mut self) {
        let (w, h) = (self.w, self.h);
        let mid = w / 2;
        let rise = if self.double { 44 } else { 34 };
        if self.double {
            self.gym_front(rise, PLUM, IVORY);
            self.slope(10, rise);
            self.cross_gable(mid, 0, rise, 35);
            for x in [14, w - 15] {
                self.turret(x, rise);
            }
            for x in [33, w - 34] {
                self.pennant(x, rise);
            }
        } else if self.is_site("MN_MANKATO_GYM") {
            self.gym_front(rise, CLAY, BRICK);
            self.terraces(rise);
            for x in [9, w - 10] {
                self.pilaster(x, 12, h - 4);
                self.lantern(x, 26);
            }
        } else if self.is_site("MN_MINNEAPOLIS_GYM") {
            self.gym_front(rise, SLATE, BRICK);
            self.powerhouse();
        } else if self.is_site("MN_ST_PAUL_GYM") {
            self.gym_front(rise, COPPER, IVORY);
            self.portico();
        } else if self.is_site("MN_BRAINERD_GYM") {
            self.gym_front(rise, LAKE, CEDAR);
            self.slope(9, rise);
            self.cross_gable(mid, 0, rise, 28);
            for x in [14, w - 15] {
                self.wheel(x, 25);
            }
        } else if self.is_site("MN_BEMIDJI_GYM") {
            self.gym_front(rise, PINE, CEDAR);
            for x in [18, w - 19] {
                self.spruce(x, 33);
            }
            self.slope(7, rise);
            self.cross_gable(mid, 0, rise, 36);
            for x in [9, w - 10] {
                self.spruce(x, h - 5);
            }
        } else if self.is_site("MN_DULUTH_GYM") {
            self.gym_front(rise, COPPER, STONE);
            self.slope(11, rise);
            for x in [17, mid, w - 18] {
                self.crystal(x, if x == mid { 0 } else { 5 });
            }
            self.drift(2, rise, w - 4);
        } else if self.is_site("MN_ST_CLOUD_GYM") {
            self.gym_front(rise, LAKE, STONE);
            self.barrel(rise);
            for x in [14, w - 15] {
                self.rotor(x);
            }
        } else {
            let p = if self.is_site("MN_ROCHESTER_GYM") {
                BERRY
            } else if self.is_site("MN_SPX_WESTSIDE_ARENA") {
                PINE
            } else {
                self.roof
            };
            self.gym_front(rise, p, STONE);
            self.barrel(rise);
            for x in [11, w - 12] {
                self.pennant(x, rise);
            }
        }
        // Winged cup on the keystone. Shorten the feathers on narrow halls.
        self.depth = PORCH;
        for side in [-1, 1] {
            for i in 0..3 {
                let y = rise - 19 + 5 * i;
                let len = (mid - 26).min(14) - 3 * i;
                let left = if side < 0 { mid - 7 - len } else { mid + 7 };
                self.courses(left, y, len, &[LINE, LIGHT, GOLD, BRASS, LINE]);
            }
        }
        self.medal(mid, rise - 14);
        self.entry(self.double);
        self.depth = PORCH;
        let half = if self.double { 20 } else { 13 };
        let roof = self.roof;
        let band = if self.double { GOLD } else { roof[4] };
        self.courses(
            self.door - half,
            h - 26,
            2 * half,
            &[LINE, band, roof[2], roof[1], LINE],
        );
        for x in (self.door - half + 2..self.door + half - 1).step_by(4) {
            self.dot(x, h - 24, LIGHT | LIT);
        }
    }

    // Each steel rib follows the arch of the fieldhouse.
    fn barrel(&mut self, rise: i32) {
        let w = self.w;
        let mid = w / 2;
        let p = self.roof;
        let band = p[4];
        let ribs = [7, 9, 6, 8][self.seed % 4];
        for x in 3..w - 3 {
            let dx = x - mid;
            let n = dx * dx * 96 / (mid - 2).pow(2);
            let y = 1 + (rise - 9) * (100 - ((100 - n) * 100).isqrt()) / 100;
            let span = rise - y;
            let col = (dx.abs() * ribs + mid / 2) % mid * 10 / mid;
            for v in 0..span {
                let arc = v * 30 / span;
                let shade = match (arc, col) {
                    (0, _) | (25, _) => LINE,
                    (1..=3, _) if self.snow => SNOW,
                    (1 | 24, _) => band,
                    (5, _) => p[4],
                    (7, _) => p[1],
                    (2..=7, _) => p[3],
                    (_, 0 | 1) => p[1],
                    (_, 2) => p[3],
                    (8..=12 | 26.., _) => p[2],
                    (13 | 23, _) => LINE,
                    (_, 3..=4) => COPPER[2],
                    _ if self.night => BRASS | LIT,
                    (14..=16, _) => SLATE[1],
                    _ => COPPER[3],
                };
                self.dot(x, y + v, shade);
            }
        }
        self.courses(2, rise - 2, w - 4, &[LINE, GOLD, BRASS, p[1], LINE]);
    }

    // Recessed glass between broad sandstone or enamel ledges.
    fn terraces(&mut self, rise: i32) {
        let p = self.roof;
        for level in 0..3 {
            let x = 2 + (2 - level) * self.w / 8;
            let y = 2 + level * 10;
            let w = self.w - 2 * x;
            self.rect(x + 1, y, w - 2, 13, LINE);
            self.rect(x + 2, y + 2, w - 4, 10, p[2]);
            self.courses(x, y, w, &[LINE, p[4], p[3], p[1], p[0]]);
            for i in (x + 4..x + w - 6).step_by(6) {
                self.rect(i, y + 5, 5, 6, p[0]);
                self.rect(i + 1, y + 6, 3, 4, COPPER[2]);
                self.rect(
                    i + 1,
                    y + 7,
                    2,
                    3,
                    if self.night { GOLD | LIT } else { ICE },
                );
            }
            if self.snow {
                self.drift(x + 1, y + 1, w - 2);
            }
        }
        self.courses(1, rise - 1, self.w - 2, &[LINE, LIGHT, BRASS, p[1], LINE]);
    }

    fn pilaster(&mut self, x: i32, top: i32, end: i32) {
        let m = self.wall;
        for (i, ink) in [LINE, m[2], m[4], m[3], m[1], m[3], m[2], m[1], LINE]
            .into_iter()
            .enumerate()
        {
            self.rect(x - 4 + i as i32, top, 1, end - top, ink);
        }
        for y in [top, top + 6, end - 4] {
            self.courses(x - 6, y, 13, &[LINE, LIGHT, GOLD, BEAM, LINE]);
        }
    }

    fn portico(&mut self) {
        let w = self.w;
        self.rect(3, 28, w - 6, 9, IVORY[2]);
        for x in [8, 23, w - 24, w - 9] {
            self.pilaster(x, 27, self.h - 6);
        }
        for x in 1..w - 1 {
            let y = 1 + (x - w / 2).abs() / 3;
            self.rect(x, y, 1, 29 - y, COPPER[1]);
            self.courses(
                x,
                y,
                1,
                &[
                    LINE, COPPER[4], COPPER[3], COPPER[2], LINE, LIGHT, GOLD, BEAM,
                ],
            );
            if x % 4 == 2 {
                self.rect(x, y + 9, 1, 20 - y, COPPER[2]);
            }
        }
        self.courses(1, 28, w - 2, &[LINE, LIGHT, IVORY[3], BRASS, BEAM]);
        self.courses(2, 33, w - 4, &[IVORY[4], IVORY[3], IVORY[2], BEAM]);
        for x in (3..w - 4).step_by(5) {
            self.rect(x, 31, 2, 2, LIGHT);
        }
        for x in [16, w - 17] {
            self.lantern(x, 32);
        }
    }

    // Spark gap between copper coils on the mill's two brick stacks.
    fn powerhouse(&mut self) {
        let w = self.w;
        self.terraces(34);
        for x in [13, w - 14] {
            self.pilaster(x, 12, self.h - 5);
            for y in [7, 12, 17, 22, 27] {
                self.courses(x - 8, y, 17, &[LINE, CLAY[4], BRASS, CLAY[1], LINE]);
                self.rect(x - 5, y + 1, 3, 2, LIGHT);
            }
            self.rect(x - 3, 0, 7, 8, LINE);
            self.rect(x - 2, 1, 5, 5, LAKE[3] | LIT);
            self.rect(x - 1, 2, 3, 3, SNOW | LIT);
        }
        self.rect(16, 1, w - 32, 9, LINE);
        self.rect(16, 2, w - 32, 7, LAKE[1]);
        for x in 16..w - 16 {
            let y = [3, 3, 4, 5, 6, 7, 7, 6, 5, 4, 3, 2, 3, 4, 5, 4][x as usize % 16];
            self.rect(x, y - 1, 1, 4, LAKE[3] | LIT);
            self.rect(x, y, 1, 2, SNOW | LIT);
        }
    }

    fn wheel(&mut self, c: i32, y: i32) {
        for u in -13i32..=13 {
            for v in -13i32..=13 {
                let radius = u * u + v * v;
                let spoke = u.abs().min(v.abs()).min((u.abs() - v.abs()).abs());
                let ink = match radius {
                    0..=5 => GOLD | LIT,
                    6..=13 | 91..=110 | 159..=180 => LINE,
                    111..=158 if spoke <= 1 => CEDAR[4],
                    111..=158 if v < 0 => CEDAR[3],
                    111..=158 => CEDAR[1],
                    14..=90 if spoke == 0 => CEDAR[3],
                    14..=90 if spoke == 1 => BEAM,
                    _ => continue,
                };
                self.dot(c + u, y + v, ink);
            }
        }
    }

    fn crystal(&mut self, c: i32, top: i32) {
        for dx in -15i32..=15 {
            let y = top + dx.abs() * 4 / 3;
            let notch = y + 5 + dx.abs() / 3;
            self.rect(c + dx, y, 1, 34 - y, if dx < 0 { LAKE[3] } else { LAKE[1] });
            self.courses(c + dx, y, 1, &[LINE, SNOW, SNOW, ICE]);
            self.rect(
                c + dx,
                y + 4,
                1,
                notch - y - 4,
                if dx < 0 { ICE } else { COPPER[2] },
            );
            if dx % 5 == 0 {
                self.rect(c + dx, notch, 1, 34 - notch, LAKE[2]);
            }
        }
        self.rect(c, top + 1, 1, 33 - top, SNOW);
        if top > 0 {
            for (x, y) in [(c - 6, 26), (c + 3, 17)] {
                self.rect(x - 2, y, 5, 1, ICE | LIT);
                self.rect(x, y - 3, 1, 7, SNOW | LIT);
                self.rect(x - 1, y - 1, 3, 3, SNOW | LIT);
            }
        }
    }

    fn rotor(&mut self, x: i32) {
        self.rect(x - 2, 13, 5, 23, LINE);
        self.rect(x - 1, 13, 2, 21, ICE);
        // Quarter turns of the same swept blade.
        for (u, v) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            for j in 1..=13 {
                let r: i32 = if (5..=11).contains(&j) { 3 } else { 2 };
                for i in -r..=r {
                    let k = i + j / 4;
                    let ink = if i.abs() == r || j == 13 {
                        LINE
                    } else if j >= 10 {
                        BERRY[2]
                    } else if i <= 0 {
                        SNOW
                    } else {
                        ICE
                    };
                    self.dot(x + j * u - k * v, 13 + j * v + k * u, ink);
                }
            }
        }
        self.rect(x - 3, 10, 7, 7, LINE);
        self.rect(x - 2, 11, 5, 5, BRASS);
        self.rect(x - 2, 11, 3, 3, LIGHT);
    }

    fn pennant(&mut self, x: i32, rise: i32) {
        let p = self.roof;
        let top = if self.double { 2 } else { 7 };
        let len = rise - top + 5;
        self.rect(x - 7, top, 15, len, LINE);
        for side in [-1, 1] {
            self.rect(x + 6 * side, top, 1, len, STONE[3]);
        }
        self.courses(x - 8, top - 2, 17, &[LINE, LIGHT, BRASS, LINE]);
        for dx in -5i32..=5 {
            let cut = if self.seed.is_multiple_of(2) {
                5 - dx.abs()
            } else {
                dx.abs()
            };
            let height = len - cut;
            self.rect(x + dx, top + 2, 1, height, LINE);
            self.rect(
                x + dx,
                top + 2,
                1,
                height - 1,
                p[if dx < 0 { 2 } else { 1 }],
            );
            self.dot(x + dx, top + height - 1, GOLD);
        }
        // Pine, bolt, star and double chevron, woven in gold thread.
        let symbol = if self.double {
            2
        } else if self.is_site("MN_ROCHESTER_GYM") {
            3
        } else {
            self.seed % 4
        };
        let motif = match symbol {
            0 => [8, 28, 62, 28, 62, 127, 8, 8],
            1 => [15, 30, 60, 127, 62, 12, 24, 16],
            2 => [8, 8, 28, 127, 62, 20, 34, 65],
            _ => [65, 99, 54, 28, 65, 34, 20, 8],
        };
        for (i, row) in motif.into_iter().enumerate() {
            for bit in 0..7 {
                if row & (64 >> bit) != 0 {
                    self.rect(
                        x - 3 + bit,
                        top + 5 + i as i32 * 2,
                        1,
                        2,
                        if i < 4 { LIGHT | LIT } else { GOLD | LIT },
                    );
                }
            }
        }
    }
}
