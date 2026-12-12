//! Minnesota landmarks. Roof and gallery details are anchored to the same
//! full elevation on both sides of the Split Rock map connection.
use super::{
    BEAM, BERRY, BRASS, CEDAR, COPPER, GOLD, ICE, IVORY, Kind, LAKE, LIGHT, LINE, LIT, PINE, Ramp,
    SLATE, SNOW, STONE, Sprite,
};

#[path = "civic.rs"]
mod civic;
mod depots;

impl Sprite {
    pub(super) fn landmark(&mut self) -> bool {
        match self.kind {
            Kind::Civic => self.civic(),
            Kind::Station => self.depot(),
            Kind::Beacon => self.split_rock(),
            Kind::Mothlight => self.mothlight(),
            _ => return false,
        }
        self.entry(self.double);
        true
    }

    // Folded standing seams on the long roofs. Shortening successive courses
    // at both ends leaves the angled hips visible behind the central tower.
    fn hip_roof(&mut self, top: i32, edge: i32, p: Ramp) {
        for y in top..edge {
            let d = y - top;
            let left = (edge - y) / 2;
            let right = self.w - left;
            self.rect(left, y, right - left, 1, LINE);
            for x in left + 1..right - 1 {
                let rib = (x + (x - self.w / 2) * d / self.w).rem_euclid(10);
                let shade = match rib {
                    _ if d == 0 => 0,
                    _ if d < 3 || x == left + 1 => 4,
                    _ if x > right - 5 || y > edge - 3 => 1,
                    0 => 1,
                    1 => 4,
                    _ if d % 6 == 0 => 2,
                    _ if d % 6 == 1 || x < self.w / 2 => 3,
                    _ => 2,
                };
                self.dot(x, y, p[shade]);
            }
        }
        self.courses(0, edge, self.w, &[LINE, p[4], p[2], p[1], LINE]);
        if self.snow {
            self.courses(1, edge, self.w - 2, &[SNOW, ICE]);
        }
    }

    fn finial(&mut self, x: i32, y: i32) {
        self.rect(x - 1, y, 3, 10, LINE);
        self.rect(x, y + 1, 1, 8, GOLD);
        self.rect(x - 3, y + 3, 7, 4, LINE);
        self.rect(x - 2, y + 4, 5, 2, BRASS);
        self.rect(x - 1, y + 3, 3, 3, GOLD);
        self.dot(x - 1, y + 3, LIGHT);
    }

    fn column(&mut self, x: i32, y: i32, bottom: i32) {
        let p = STONE;
        for (i, c) in [LINE, p[2], p[4], p[3], p[2], p[3], p[1], LINE]
            .into_iter()
            .enumerate()
        {
            self.rect(x - 4 + i as i32, y, 1, bottom - y, c);
        }
        self.courses(x - 5, y, 10, &[LINE, p[4], p[3], p[1], BEAM]);
        self.courses(x - 5, bottom - 5, 10, &[BEAM, p[3], p[1], p[4], LINE]);
        for dx in [-4, 2] {
            self.rect(x + dx, y + 2, 2, 2, BRASS);
            self.dot(x + dx, y + 2, LIGHT);
        }
    }

    fn split_rock(&mut self) {
        let c = self.w / 2;
        let h = self.h;
        // Both joined halves use seed zero. Grand Marais has blue daymarks.
        let bands = if self.seed == 0 { BERRY } else { LAKE };
        self.roof = bands;
        self.depth = 0;
        // Continue the lake's eight-pixel wave pattern behind the exposed
        // gallery. Keep the same phase through the north/south connection.
        let waterline = if self.seed == 0 { 96 } else { h - 64 };
        let (water, foam) = if self.night {
            (0x181852 | super::AMBIENT, 0x7b73c6 | super::AMBIENT)
        } else {
            (0x0821ff, 0xffffff)
        };
        for y in 0..waterline {
            self.rect(0, y, self.w, 1, water);
            let offset = match y % 8 {
                0 => 7,
                1 => 5,
                4 => 3,
                6 => 2,
                _ => continue,
            };
            for x in (offset..self.w).step_by(8) {
                self.dot(x, y, foam);
            }
        }
        self.depth = super::WALL;
        // Basalt outcrop, broken edge and patches of moss at the waterline.
        for x in 0..self.w {
            let dx = (x - c).abs();
            let top = h - 52 + dx * dx / 55 + ((x / 5) * 7) % 9;
            self.rect(x, top, 1, h - top - 2, LINE);
            for y in top + 1..h - 3 {
                let t = y - top;
                let facet = (x + t / 6).rem_euclid(8);
                let ink = match (t, facet) {
                    (1, _) => PINE[3],
                    (2..=4, _) => PINE[1],
                    (_, 0) => SLATE[0],
                    (_, 1..=3) => SLATE[3],
                    (_, 4..=5) => SLATE[2],
                    _ => SLATE[1],
                };
                self.dot(x, y, ink);
            }
        }
        self.depth = super::TRIM;
        // Whitewashed cylinder. A one-pixel curve at each stripe edge
        // and a soft shadow on the east face wrap the bands around the tower.
        for y in 45..h - 4 {
            let r = 14 + (y - 45) / 11;
            for dx in -r..=r {
                let t = dx * 20 / r;
                let row = y + t * t / 90;
                let stripe = matches!(row, 65..=80 | 102..=117);
                let p = if stripe { bands } else { STONE };
                let face = match t {
                    -20 | 20 => LINE,
                    -19..=-17 | 11..=19 if stripe => p[1],
                    -16..=-13 | 6..=10 if stripe => p[2],
                    -12..=-9 if stripe => p[4],
                    _ if stripe => p[3],
                    -19..=-17 | 11..=13 => p[2],
                    -16..=-13 | 6..=10 => p[3],
                    -12..=5 => p[4],
                    _ => p[1],
                };
                let brick = (dx + ((row / 5) % 2) * 6).rem_euclid(12);
                let ink = if matches!(row, 65 | 81 | 102 | 118) && t.abs() < 20 {
                    p[1]
                } else if (row % 5 == 0 || brick == 0)
                    && (dx * 2 + row / 5).rem_euclid(13) < 4
                    && face == p[4]
                {
                    p[3]
                } else {
                    face
                };
                self.dot(c + dx, y, ink);
            }
        }
        for (x, y) in [(c - 4, 56), (c + 5, 79), (c - 6, 108), (c + 8, 126)] {
            self.window(x - 3, y, 7, 10, false);
            self.courses(x - 4, y - 2, 9, &[LINE, STONE[3]]);
        }
        self.courses(
            c - 24,
            h - 7,
            49,
            &[LINE, STONE[3], STONE[2], STONE[1], STONE[1], LINE],
        );
        // Curved service walk, mooring posts, and the keeper's porch.
        self.depth = super::EAVE;
        for dx in -23i32..=23 {
            let row = 95 - dx * dx / 180;
            let x = c + dx;
            self.courses(x, row, 1, &[LINE, SLATE[3], SLATE[1], LINE]);
            self.courses(x, row - 6, 1, &[LINE, IVORY[4]]);
            if dx % 4 == 0 || dx.abs() == 23 {
                self.rect(x, row - 5, 1, 5, LINE);
            }
        }
        for dx in [-21, 21] {
            self.rect(c + dx - 2, h - 18, 5, 15, LINE);
            self.rect(c + dx - 1, h - 17, 3, 13, CEDAR[2]);
            self.courses(c + dx - 3, h - 19, 7, &[LINE, LIGHT, BRASS, BEAM]);
            self.courses(c + dx - 2, h - 14, 5, &[IVORY[4], IVORY[2]]);
        }
        if self.seed == 0 {
            self.keeper_wing(c + 16, h);
        }
        let entry = self.door;
        for d in -15i32..=15 {
            let ledge = h - 30 + d.abs() / 3;
            self.courses(
                entry + d,
                ledge,
                1,
                &[LINE, bands[4], bands[2], bands[1], LINE],
            );
        }
        if self.seed == 0 {
            self.motif(
                c + 1,
                2,
                &[
                    "ooooooo       ",
                    "o+++++#oooooo ",
                    "o#######===.oo",
                    "o======..ooo  ",
                    "ooooooooo     ",
                ],
                BERRY,
            );
        }
        self.finial(c, 1);
        let cap = if self.seed == 0 { COPPER } else { BERRY };
        for j in 0..10 {
            let r = [4, 7, 11, 14, 16, 18, 19, 20, 21, 21][j as usize];
            self.rect(c - r, 10 + j, 2 * r + 1, 1, LINE);
            self.rect(c - r + 1, 10 + j, r - 1, 1, cap[3]);
            self.rect(c, 10 + j, r, 1, cap[1]);
            self.rect(c - r / 2, 10 + j, 2, 1, cap[4]);
            for rib in [-2, -1, 0, 1, 2] {
                self.dot(c + rib * r / 3, 10 + j, cap[0]);
                self.dot(
                    c + rib * r / 3 + 1,
                    10 + j,
                    cap[if rib > 0 { 2 } else { 4 }],
                );
            }
        }
        self.courses(c - 22, 20, 45, &[LINE, cap[3], cap[1], LINE]);
        // Fresnel prisms around the light, behind the iron gallery.
        self.rect(c - 17, 24, 35, 19, LINE);
        for dx in -14i32..=14 {
            let x = c + dx;
            let d = dx.abs();
            if d == 8 {
                continue;
            }
            self.rect(x, 24, 1, 15, if d < 8 { BRASS | LIT } else { COPPER[2] });
            if d <= 7 {
                self.rect(x, 25 + d / 3, 1, 12 - 2 * (d / 3), GOLD | LIT);
                self.rect(x, 26 + d / 2, 1, 10 - d, LIGHT | LIT);
                if d < 3 {
                    self.rect(x, 28, 1, 5, SNOW | LIT);
                }
            } else {
                self.rect(x, 25, 1, 9, COPPER[3]);
                self.rect(x, 26 + d % 5, 1, 2, ICE);
            }
        }
        for side in [-1, 1] {
            for dx in 18..=30 {
                let d = (dx - 18) / 4;
                self.rect(c + side * dx, 29 - d, 1, 3 + 2 * d, GOLD | LIT);
                self.rect(c + side * dx, 30 - d, 1, 1 + 2 * d, LIGHT | LIT);
            }
        }
        for dx in (-24..=24).step_by(4) {
            self.rect(c + dx, 36, 2, 10, LINE);
            self.rect(c + dx, 37, 1, 7, SLATE[3]);
        }
        self.courses(c - 25, 36, 51, &[LINE, GOLD, LINE]);
        self.courses(c - 25, 45, 51, &[LINE, STONE[4], SLATE[2], SLATE[1], LINE]);
        for dx in -23i32..=23 {
            self.rect(c + dx, 50, 1, (23 - dx.abs()).min(4), SLATE[0]);
        }
        if self.seed == 0 {
            for x in [c - 14, c - 10, c + 10, c + 14] {
                self.courses(x - 1, 24, 3, &[BRASS, LINE]);
                self.courses(x - 1, 34, 3, &[LINE, BRASS]);
            }
            for x in [c - 20, c + 20] {
                self.courses(x - 1, 34, 3, &[LINE, GOLD | LIT, BRASS, LINE]);
                self.courses(x - 2, 50, 5, &[LINE, STONE[2], SLATE[1], LINE]);
            }
            for (x, y) in [(3, 13), (50, 59)] {
                self.motif(
                    x,
                    y,
                    &[
                        "  +++   +++  ",
                        " ooo++ ++ooo ",
                        "    o+++o    ",
                        "     o+o     ",
                        "      o      ",
                    ],
                    [SLATE[0], SLATE[2], STONE[3], STONE[4], SNOW],
                );
            }
        }
    }

    // Split Rock's connected roof and door have to line up even when just
    // one side is loaded. All distances refer to the full 160-pixel tower.
    fn keeper_wing(&mut self, c: i32, h: i32) {
        self.depth = super::PORCH;
        // Riveted struts support the curved balcony. The railing carries
        // the same white and red life ring as the harbor launches.
        for dx in [-17, 17] {
            for j in 0..7 {
                let x = self.w / 2 + dx + dx.signum() * (6 - j);
                self.courses(x, 97 + j, 1, &[LINE, STONE[3], SLATE[2], LINE]);
            }
        }
        self.motif(
            self.w / 2 - 5,
            87,
            &[
                "   ooooo   ",
                "  o##+++o  ",
                " o###++++o ",
                "o++oo o###o",
                "o+o     o#o",
                "o+o     o#o",
                "o#o     o+o",
                "o###o oo++o",
                " o++++###o ",
                "  o+++##o  ",
                "   ooooo   ",
            ],
            [LINE, BEAM, BERRY[3], BERRY[2], SNOW],
        );
        self.rect(c - 12, h - 34, 25, 31, LINE);
        self.rect(c - 11, h - 33, 23, 26, STONE[3]);
        for row in (h - 32..h - 7).step_by(4) {
            self.courses(c - 11, row, 23, &[STONE[2], STONE[4]]);
        }
        self.rect(c + 6, h - 45, 5, 15, LINE);
        self.rect(c + 7, h - 44, 3, 13, STONE[2]);
        self.courses(c + 5, h - 46, 7, &[LINE, STONE[4], STONE[1], LINE]);
        for dx in -15i32..=15 {
            let top = h - 45 + dx.abs() * 2 / 3;
            let x = c + dx;
            self.rect(x, top, 1, h - 27 - top, LINE);
            self.rect(
                x,
                top + 1,
                1,
                h - 29 - top,
                if dx < 0 { BERRY[2] } else { BERRY[1] },
            );
            self.courses(x, top, 1, &[LINE, IVORY[4], BEAM]);
        }
        self.courses(c - 14, h - 32, 29, &[LINE, BERRY[4], BERRY[1], LINE]);
        self.window(c - 6, h - 25, 13, 14, false);
        self.courses(c - 8, h - 10, 17, &[LINE, STONE[4], STONE[1]]);
        self.greenery(c + 9, h - 2, 2);
        self.greenery(5, h - 2, 2);
        self.depth = super::EAVE;
    }

    fn lodge_peak(&mut self, c: i32, y: i32, r: i32) {
        for dx in -r..=r {
            let x = c + dx;
            let d = dx.abs();
            self.rect(x, y + d, 1, r - d + 3, LINE);
            let p = if dx < 0 { CEDAR[2] } else { CEDAR[1] };
            self.rect(
                x,
                y + d + 4,
                1,
                r - d - 2,
                if d % 7 == 0 { BEAM } else { p },
            );
            self.courses(
                x,
                y + d,
                1,
                &[LINE, SLATE[4], SLATE[2], SLATE[1], BEAM, LINE, CEDAR[4]],
            );
        }
        self.courses(
            c - r - 1,
            y + r + 3,
            2 * r + 3,
            &[LINE, CEDAR[3], BEAM, LINE],
        );
        self.finial(c, y - 7);
    }

    // Octagonal reading rooms at the ends of the lodge. Low, wide flares
    // in the shingles lead into a double tier of windows on the three faces.
    fn reading_turret(&mut self, c: i32) {
        self.depth = super::PORCH;
        self.rect(c - 18, 31, 37, 57, LINE);
        for dx in -17i32..=17 {
            let face = match dx {
                -17..=-10 => CEDAR[3],
                -9 | 9 => LINE,
                -8..=8 => CEDAR[2],
                _ => CEDAR[1],
            };
            self.rect(c + dx, 31, 1, 54, face);
        }
        for row in [39, 64] {
            self.window(c - 6, row, 13, 17, false);
            for dx in [-16, 11] {
                self.window(c + dx, row + 1, 6, 15, false);
            }
            self.courses(
                c - 19,
                row + 17,
                39,
                &[LINE, CEDAR[4], CEDAR[2], BEAM, LINE],
            );
            for dx in [-13, -6, 0, 6, 13] {
                self.courses(c + dx - 1, row + 20, 3, &[BEAM, BRASS, LINE]);
            }
        }
        for j in 0..=25 {
            let r = 1 + (j * j + 5 * j) / 36;
            for dx in -r..=r {
                let k = dx * 8 / r;
                let ink = match k {
                    -8 | 8 => LINE,
                    -7 | -3 => SLATE[4],
                    -4 | 0 | 4 => SLATE[0],
                    _ if j % 5 == 0 => SLATE[1],
                    -6..=-1 => SLATE[3],
                    1..=3 => SLATE[2],
                    _ => SLATE[1],
                };
                self.dot(c + dx, 7 + j, ink);
            }
        }
        self.finial(c, 0);
        self.courses(
            c - 22,
            32,
            45,
            &[LINE, SLATE[4], SLATE[2], GOLD, BEAM, LINE],
        );
        self.depth = super::EAVE;
    }

    fn lodge_porch(&mut self, c: i32) {
        let y = self.h - 32;
        self.depth = super::PORCH;
        for side in [-1, 1] {
            let x = c + side * 28;
            for (i, k) in [0, 4, 2, 3, 1, 0].into_iter().enumerate() {
                self.rect(x - 3 + i as i32, y, 1, 29, CEDAR[k]);
            }
            self.courses(x - 4, y + 4, 8, &[LINE, GOLD, CEDAR[2], BEAM]);
            self.courses(
                x - 4,
                y + 24,
                8,
                &[BEAM, STONE[3], STONE[2], STONE[1], LINE],
            );
            for j in 0..10 {
                self.courses(
                    x - side * (j + 3),
                    y + 13 - j,
                    1,
                    &[BEAM, CEDAR[3], CEDAR[1], LINE],
                );
            }
            self.lantern(x - side * 7, y + 13);
        }
        for dx in -36i32..=36 {
            let top = y - 9 + dx.abs() / 4;
            let x = c + dx;
            self.rect(x, top, 1, y + 5 - top, LINE);
            self.rect(
                x,
                top + 1,
                1,
                y + 1 - top,
                SLATE[if dx % 6 == 0 { 1 } else { 2 }],
            );
            self.courses(x, top, 1, &[LINE, SLATE[4], SLATE[3]]);
        }
        self.courses(c - 37, y + 2, 75, &[LINE, CEDAR[4], BEAM, LINE]);
        self.depth = super::EAVE;
    }

    fn mothlight(&mut self) {
        let (w, h, c) = (self.w, self.h, self.door);
        self.front(51);
        for x in [46, w - 56] {
            self.rect(x, 9, 12, 26, LINE);
            self.rect(x + 1, 10, 10, 25, STONE[2]);
            for y in (13..35).step_by(4) {
                self.courses(x + 1, y, 10, &[STONE[1], STONE[3]]);
                self.rect(x + 3 + (y / 4) % 2 * 4, y + 1, 1, 3, STONE[1]);
            }
            self.courses(x - 2, 8, 16, &[LINE, STONE[4], STONE[2], BEAM, LINE]);
        }
        self.hip_roof(21, 51, SLATE);
        for x in [76, w - 68] {
            self.lodge_peak(x, 27, 21);
            self.window(x - 5, 38, 11, 11, false);
        }
        for x in [25, w - 26] {
            self.reading_turret(x);
        }
        // The central log truss projects over a deep, illuminated veranda.
        self.rect(c - 33, 46, 67, 56, LINE);
        self.rect(c - 32, 46, 65, 55, CEDAR[1]);
        for y in (50..100).step_by(5) {
            self.courses(c - 31, y, 63, &[BEAM, CEDAR[3], CEDAR[2]]);
        }
        self.lodge_peak(c, 9, 43);
        // Projecting, gilded bargeboards frame the crescent and luna moth.
        for side in [-1, 1] {
            for d in 6..42 {
                let x = c + side * d;
                self.courses(x, 14 + d, 1, &[LINE, GOLD, CEDAR[2], BEAM]);
                if d % 5 == 0 {
                    self.courses(x, 18 + d, 1, &[BRASS, GOLD]);
                }
            }
        }
        // A crescent of stained glass above the wings.
        for dy in -5i32..=5 {
            for dx in -5i32..=5 {
                if dx * dx + dy * dy <= 25 {
                    let light = (dx - 2) * (dx - 2) + (dy + 1) * (dy + 1) > 16;
                    self.dot(c + dx, 26 + dy, if light { LIGHT | LIT } else { SLATE[0] });
                }
            }
        }
        for dx in [-27, -14, 0, 14, 27] {
            self.rect(c + dx - 2, 59, 5, 40, BEAM);
            self.rect(c + dx - 1, 59, 2, 40, CEDAR[4]);
        }
        for dx in [-21, -7, 7, 21] {
            self.window(c + dx - 4, 63, 9, 20, false);
        }
        for dx in [-27, 27] {
            self.lantern(c + dx, 67);
        }
        self.courses(c - 35, 87, 71, &[LINE, GOLD, BEAM]);
        for dx in (-33..=33).step_by(3) {
            self.rect(c + dx, 90, 2, 7, BEAM);
            self.rect(c + dx, 90, 1, 6, CEDAR[3]);
        }
        self.courses(
            1,
            h - 32,
            w - 2,
            &[LINE, SLATE[3], SLATE[2], SLATE[1], LINE, BEAM],
        );
        // Festival lanterns hang in low arcs from the gables.
        for (a, b) in [(45, c - 34), (c + 34, w - 45)] {
            for x in a..=b {
                let t = (x - a) * 80 / (b - a);
                let y = 53 + (t % 40) * (40 - t % 40) / 65;
                self.dot(x, y, LINE);
                if (x - a) % 10 == 4 {
                    let color = if (x - a) % 20 == 4 { GOLD } else { 0xff8270 };
                    self.rect(x - 2, y + 1, 5, 7, LINE);
                    self.rect(x - 1, y + 2, 3, 5, color | LIT);
                    self.rect(x, y + 3, 1, 3, LIGHT | LIT);
                }
            }
        }
        self.lodge_porch(c);
        for x in [10, w - 11] {
            self.spruce(x, h - 1);
            self.greenery(x, h - 1, 2);
        }
        for x in [c - 35, c + 35] {
            self.greenery(x, h - 3, 4);
            self.lantern(x, h - 29);
        }
        self.luna_moth(c, 43);
    }

    fn luna_moth(&mut self, c: i32, y: i32) {
        // Forewings, eyespots and long crescent tails mirror at the body.
        let wing = [
            "               ######",
            "            ###ggggg#",
            "  #       ##ggg@@gg#",
            "   #    ##gg@@@ggg#",
            "    # ##gg@@ggggg#",
            "     #gg@@gg###gg#",
            "   ##gg@ggg#o@o#g#",
            " ##gggggggg#ooo#g#",
            "#ggggggggggg###g#",
            " @@gggg####gggg#",
            "  #ggg#gggg####",
            "  #gggggoogg#",
            "   #gg##oogg#",
            "    ##  #ggg#",
            "         #gg#",
            "          #gg#",
            "           #gg#",
            "             #g#",
            "               #",
        ];
        for (row, line) in wing.iter().enumerate() {
            for (col, mark) in line.bytes().enumerate() {
                let ink = match mark {
                    b'#' => LINE,
                    b'g' => GOLD | LIT,
                    b'@' => LIGHT | LIT,
                    b'o' => 0xfa7962 | LIT,
                    _ => continue,
                };
                for dir in [-1, 1] {
                    self.dot(c + dir * col as i32, y + row as i32 - 8, ink);
                }
            }
        }
        self.rect(c - 1, y - 3, 3, 10, LINE);
        self.rect(c, y - 3, 1, 8, LIGHT | LIT);
    }
}
