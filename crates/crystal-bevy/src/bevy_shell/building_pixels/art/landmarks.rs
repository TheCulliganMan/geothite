//! Minnesota landmarks. Roof and gallery details are anchored to the same
//! full elevation on both sides of the Split Rock map connection.
use super::{
    BEAM, BERRY, BRASS, CEDAR, GOLD, ICE, IVORY, Kind, LIGHT, LINE, LIT, Ramp, SLATE, SNOW, STONE,
    Sprite,
};

#[path = "civic.rs"]
mod civic;
mod depots;

impl Sprite {
    pub(super) fn landmark(&mut self) -> bool {
        match self.kind {
            Kind::Civic => self.civic(),
            Kind::Station => self.depot(),
            Kind::Beacon => {
                self.beacon();
                if self.snow {
                    // The curved cap sheds snow onto the lip above the lantern.
                    let c = self.w / 2;
                    self.courses(c - 20, 23, 41, &[SNOW, ICE]);
                    self.rect(c - 22, 39, 45, 1, SNOW);
                }
            }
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
                // The hip is an exposed metal or slate roof, not a glazed
                // facade. Accumulation forms broad irregular runs from the
                // ridge and leaves the actual standing seams and lower
                // skirt visible. Leave every outline and depth unchanged.
                let ink = if self.snow && d > 0 {
                    let span = edge - top;
                    let profile = [63, 71, 65, 54, 60, 74, 69, 57, 64, 75, 67, 59];
                    let band = (x + (self.seed % 17) as i32) / 11;
                    let f = (x + (self.seed % 17) as i32) % 11;
                    let line = span * (profile[band as usize % 12] * (11 - f)
                        + profile[(band as usize + 1) % 12] * f) / 1100;
                    if d < line - 2 {
                        if rib == 0 && d % 9 < 3 { 0xc4dce8 }
                        else if rib == 1 || (x + d * 7).rem_euclid(23) == 0 { 0xd9ecf4 }
                        else { SNOW }
                    } else if d <= line {
                        if rib == 0 { p[shade] } else { ICE }
                    } else { p[shade] }
                } else { p[shade] };
                self.dot(x, y, ink);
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

    // Split Rock's buff-brick octagonal tower and Grand Marais's painted
    // harbor light have different profiles, but both grow out of the map's
    // own ground. Never paint a sky or a second waterline behind a tower.
    fn beacon(&mut self) {
        let c = self.w / 2;
        let split = self.seed == 0;
        self.roof = BERRY;
        let tower = if split {
            [0x493c42, 0x876659, 0xba8e6d, 0xe4b98a, 0xffe0af]
        } else {
            [0x342d47, 0x756c84, 0xb5acb2, 0xe9d9bd, 0xfff5d4]
        };
        self.depth = super::WALL;
        for y in 44..self.h - 32 {
            let r = if split {
                14 + (y - 44) / 31
            } else {
                13 + (y - 44) / 16
            };
            let daymark = !split && (76..95).contains(&y);
            let p = if daymark {
                [BERRY[0], 0x7c2342, 0xbd3042, BERRY[2], BERRY[3]]
            } else {
                tower
            };
            for dx in -r..=r {
                let facet = dx * 20 / r;
                let shade = match facet {
                    -20 | 20 => 0,
                    -19..=-16 | 9..=14 => 2,
                    -15..=-9 | 1..=8 => 3,
                    -8..=0 => 4,
                    _ => 1,
                };
                // Short, staggered joints suggest brick without gridding the shaft.
                let brick = (dx + 5 * (y / 4 % 2)).rem_euclid(11);
                let joint = split && (brick < 5 && y % 4 == 0 || brick == 0 && y % 4 == 1);
                let shadow = y < 55 || daymark && y == 94 || joint;
                let shade = if shadow && shade > 1 { shade - 1 } else { shade };
                self.dot(c + dx, y, p[shade]);
            }
        }
        self.depth = super::TRIM;
        if split {
            // The stair windows climb around the octagon. The intermediate
            // landing shows on the two oblique faces between the front bays.
            for (y, radius) in [(76, 16), (111, 16)] {
                self.courses(c - radius, y, 2 * radius + 1, &[STONE[4], STONE[3], tower[1]]);
            }
            for (x, y, w) in [(c, 62, 9), (c - 12, 83, 5), (c + 12, 83, 5), (c, 99, 9)] {
                self.split_rock_window(x, y, w);
            }
        } else {
            for y in [60, 100] {
                self.courses(c - 5, y - 3, 11, &[tower[2], tower[4], tower[1]]);
                self.window(c - 4, y, 9, 11, false);
                self.courses(c - 6, y + 11, 13, &[tower[4], tower[2], tower[1]]);
            }
        }
        self.beacon_foundation(tower, split);
        self.beacon_gallery(tower, split);
    }

    fn split_rock_window(&mut self, center: i32, y: i32, width: i32) {
        let radius = width / 2;
        self.window(center - radius, y, width, 11, false);
        // Dark fanlight and pale voussoirs above the recessed sash.
        for dx in -radius..=radius {
            let rise = (radius - dx.abs() + 1).min(4);
            self.rect(center + dx, y - rise, 1, rise, SLATE[0]);
            self.dot(center + dx, y - rise, STONE[4]);
            if dx.abs() == 2 && rise > 2 {
                self.dot(center + dx, y - 2, STONE[3]);
            }
        }
        self.rect(center, y - 3, 1, 3, STONE[3]);
        for side in [-1, 1] {
            let trim = if side < 0 { STONE[4] } else { STONE[2] };
            self.rect(center + side * (radius + 1), y, 1, 11, trim);
        }
        self.courses(center - radius - 2, y + 11, width + 4, &[STONE[4], STONE[2], BEAM]);
    }

    fn beacon_foundation(&mut self, tower: Ramp, split: bool) {
        let top = self.h - 32;
        let door = self.door;
        // Two solid movement rows. A broad granite footing and coping carry
        // the entrance and service bay all the way to the edges of the plot.
        self.depth = super::WALL;
        self.rect(0, top, self.w, 32, LINE);
        for row in 0..3 {
            let y = top + 4 + row * 7;
            for x in 1..self.w - 1 {
                let joint = (x + 7 * (row % 2)) % 15;
                let shade = if joint == 0 || x >= self.w - 4 {
                    1
                } else if joint == 1 || x < 3 {
                    3
                } else {
                    2
                };
                self.rect(x, y, 1, 7, STONE[1]);
                self.rect(x, y, 1, 6, STONE[shade]);
            }
        }
        self.courses(0, top, self.w, &[LINE, STONE[4], STONE[2], LINE]);
        self.courses(1, self.h - 7, self.w - 2, &[LINE, STONE[3], STONE[2], STONE[1]]);
        if split {
            // The walk behind the oil store is only one square wide at
            // the turn. Keep the gable on the foundation and put the
            // chimney against the shaft, out of the east lane.
            self.rect(39, top + 8, 24, 17, LINE);
            self.rect(40, top + 9, 22, 15, tower[3]);
            self.rect(58, top + 9, 4, 15, tower[2]);
            self.rect(41, top - 5, 6, 12, LINE);
            self.rect(42, top - 3, 3, 9, tower[2]);
            self.courses(40, top - 6, 8, &[LINE, SLATE[3], SLATE[1]]);
            self.beacon_gable(39, top + 9, 25);
            for x in [43, 53] {
                self.window(x, top + 14, 7, 9, false);
                self.rect(x + 3, top + 15, 1, 7, STONE[4]);
                self.rect(x + 1, top + 18, 5, 1, STONE[4]);
            }
        } else {
            // One inset round light on the harbor side.
            for dx in -6i32..=6 {
                let r = [6, 6, 6, 5, 4, 3, 2][dx.unsigned_abs() as usize];
                let x = 49 + dx;
                self.rect(x, top + 14 - r, 1, 2 * r + 1, LINE);
                self.rect(x, top + 15 - r, 1, 2 * r - 1, STONE[4]);
                if dx.abs() < 5 {
                    let glass = if dx < 0 { SLATE[3] } else { SLATE[1] };
                    self.rect(x, top + 16 - r, 1, 2 * r - 3, glass);
                }
            }
            self.rect(46, top + 12, 2, 2, ICE);
        }
        // The shared arched door and steps are drawn last, at the warp.
        self.depth = super::TRIM;
        self.rect(door - 14, top + 1, 28, 30, LINE);
        self.rect(door - 13, top + 2, 26, 27, tower[3]);
        self.rect(door + 10, top + 2, 3, 27, tower[2]);
        self.beacon_gable(door - 16, top, 32);
    }

    fn beacon_gable(&mut self, x: i32, edge: i32, w: i32) {
        let cap = self.roof;
        for dx in 0..w {
            let rise = 3 + dx.min(w - dx - 1) / 2;
            let y = edge - rise;
            let tile = if dx < w / 2 { cap[3] } else { cap[2] };
            self.rect(x + dx, y, 1, rise, LINE);
            self.rect(x + dx, y + 1, 1, rise - 1, tile);
            self.dot(x + dx, y + 1, if dx < w / 2 { cap[4] } else { cap[1] });
            if self.snow {
                // Snow sits on the exposed upper slope; the eave and original
                // roof silhouette still read as the local painted roof.
                let drift = [2, 3, 4, 3, 2, 4, 3, 2][(dx / 4) as usize % 8];
                let thickness = drift.min(rise - 1);
                for d in 0..thickness {
                    self.dot(x + dx, y + 1 + d, if d + 1 == thickness { ICE } else { SNOW });
                }
            }
        }
        self.courses(x, edge, w, &[LINE, cap[4], cap[2], cap[1], LINE]);
    }

    fn beacon_gallery(&mut self, tower: Ramp, split: bool) {
        let c = self.w / 2;
        let cap = if split {
            [0x141928, 0x1d2938, 0x2b394b, 0x43576b, 0x8199a5]
        } else {
            self.roof
        };
        self.depth = super::EAVE;
        self.finial(c, 3);
        if split {
            self.rect(c - 8, 5, 17, 1, BRASS);
            for j in 0..3 {
                self.rect(c - 8 + j, 3 + j / 2, 1, 5 - j, GOLD);
                self.rect(c + 6 + j, 3 + j, 1, 5 - j * 2, GOLD);
            }
        }
        for j in 0..11 {
            let r = if split {
                3 + j * 17 / 10
            } else {
                [3, 6, 9, 12, 14, 16, 17, 18, 19, 19, 20][j as usize]
            };
            self.rect(c - r, 12 + j, 2 * r + 1, 1, LINE);
            self.rect(c - r + 1, 12 + j, r - 1, 1, cap[3]);
            self.rect(c, 12 + j, r, 1, cap[2]);
            self.rect(c + r * 2 / 3, 12 + j, r / 3, 1, cap[1]);
            self.rect(c - r / 2, 12 + j, 2, 1, cap[4]);
            if self.snow {
                // Rounded, wind-swept cap with an irregular snowline. Keep
                // the red/slate lower skirt and metal eave rather than
                // replacing the lighthouse's identifying roof color.
                for dx in (-r + 1)..r {
                    let distance = dx.abs();
                    let edge = [6, 7, 8, 7, 6, 8, 7, 6][((dx + 20) / 5) as usize];
                    if j <= edge && (j < 7 || distance < r - 2) {
                        let ink = if j == edge || dx > r / 3 {
                            ICE
                        } else if (dx + j * 3).rem_euclid(11) == 0 {
                            0xdceff7
                        } else {
                            SNOW
                        };
                        self.dot(c + dx, 12 + j, ink);
                    }
                }
            }
        }
        self.courses(c - 21, 23, 43, &[LINE, cap[3], cap[1], LINE]);
        self.rect(c - 16, 27, 33, 18, LINE);
        for (x, w, tint) in [
            (c - 14, 8, 0x70a9ba),
            (c - 4, 9, 0xa6d6d6),
            (c + 7, 8, 0x4f8097),
        ] {
            let glass = if self.night { GOLD | LIT } else { tint };
            let gleam = if self.night { LIGHT | LIT } else { ICE };
            self.rect(x, 28, w, 13, glass);
            self.rect(x, 28, w, 2, if self.night { BRASS | LIT } else { SLATE[2] });
            for d in 0..5 {
                self.rect(x + 5 - d, 30 + d, 2, 1, gleam);
            }
        }
        // Keep the light centered on the beam origin at (c, 35).
        let lantern = if self.night { LIGHT | LIT } else { IVORY[4] };
        if split {
            // Short horizontal prism courses around the bull's-eye.
            for y in (30..=38).step_by(2) {
                self.rect(c - 4, y, 9, 1, if self.night { BRASS | LIT } else { SLATE[1] });
            }
            for (row, radius) in [1, 2, 3, 3, 3, 2, 1].into_iter().enumerate() {
                let y = 32 + row as i32;
                self.rect(c - radius, y, 2 * radius + 1, 1, BRASS);
                if radius > 1 {
                    self.rect(c - radius + 1, y, 2 * radius - 1, 1, lantern);
                }
            }
        } else {
            self.rect(c - 3, 32, 7, 7, BRASS);
            self.rect(c - 2, 33, 5, 5, lantern);
        }
        self.courses(c - 25,45,51,if self.snow {&[LINE,SNOW,ICE,LINE]}else{&[LINE,STONE[4],SLATE[2],LINE]});
        for dx in (-24..=24).step_by(6) {
            self.rect(c + dx, 40, 1, 5, LINE);
        }
        self.courses(c - 24,39,49,if self.snow{&[LINE,SNOW]}else{&[LINE,SLATE[3]]});
        let reach = if split { 7 } else { 11 };
        for side in [-1, 1] {
            for d in 0..reach {
                let x = c + side * (23 - d);
                self.rect(x, 49 + d, 1, 3, LINE);
                self.dot(x, 49 + d, SLATE[2]);
            }
        }
        if split {
            self.courses(c - 19, 49, 39, &[LINE, cap[2], cap[1], STONE[4], STONE[3], tower[1]]);
            for dx in [-15, -10, -4, 3, 9, 14] {
                self.courses(c + dx, 54, 2, &[STONE[4], STONE[3], tower[1]]);
            }
        } else {
            self.courses(c - 19, 49, 39, &[LINE, tower[3], tower[2], tower[1], LINE]);
        }
    }

    fn lodge_peak(&mut self, c: i32, y: i32, r: i32) {
        let [rim, shade] = if self.snow {
            [SNOW, ICE]
        } else {
            [SLATE[4], SLATE[2]]
        };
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
                &[LINE, rim, shade, SLATE[1], BEAM, LINE, CEDAR[4]],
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
        if self.snow {
            self.courses(c - 21, 33, 43, &[SNOW, ICE]);
        }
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
        if self.snow {
            self.drift(c - 34, y, 69);
        }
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
        // Projecting bargeboards frame Mothosaic under the crescent.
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
        self.mothosaic(c, 43);
    }

    fn mothosaic(&mut self, c: i32, y: i32) {
        // A stepped canopy of gilt and rose panes, seen face on.
        let wing = [
            "       ###",
            "      #@@@#",
            "      #@gg@#",
            "     #@gggg@#",
            "     #@ggggg@#",
            "     #@gggggg@###",
            "  @  #@g@@@@gg@oo@#",
            "   g#@@@@oo@@@@@oo@#",
            "####g@oo@oooo@ooooo@#",
            "@@@#g#oo@ooooo@@oooo#",
            "@@##@#@@@ooo@@gg@@oo#",
            "@@#@@#ggg@@@gggggg@@#",
            "@@##@#@@ggggg@@@ggg@#",
            "@@@@##gg@@@@@#  @@@@#",
            "###@#g#oo# #g#     ##",
            "@@@# g#oo#  #g#",
            "###  #g###  ##",
            "     ##",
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
        self.dot(c, y + 5, LINE);
        self.dot(c, y + 6, LIGHT | LIT);
    }
}
