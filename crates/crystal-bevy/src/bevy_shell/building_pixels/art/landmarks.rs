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

    // Split Rock's buff-brick octagonal tower and Grand Marais's painted
    // harbor light have different profiles, but both grow out of the map's
    // own ground. Never paint a sky or a second waterline behind a tower.
    fn beacon(&mut self) {
        let c = self.w / 2;
        let h = self.h;
        let split = self.seed == 0;
        self.roof = if split { SLATE } else { BERRY };
        let tower = if split {
            [0x493c42, 0x8f775f, 0xb69a75, 0xd8bd89, 0xf4dda4]
        } else {
            STONE
        };
        self.depth = super::WALL;
        // A modest stepped base reaches the actual door, not a fake floor
        // or a painted horizon. The brick tower has six visible edges.
        for y in 44..h - 6 {
            let r = if split {
                17 + (y - 44) / 30
            } else {
                14 + (y - 44) / 35
            };
            for dx in -r..=r {
                let facet = dx * 20 / r;
                let p = if !split && (72..88).contains(&y) {
                    BERRY
                } else {
                    tower
                };
                let shade = match facet {
                    -20 | 20 => 0,
                    -19..=-13 => 2,
                    -12..=-9 => 3,
                    -8..=7 => 4,
                    8..=12 => 3,
                    _ => 1,
                };
                let course = split && y % 6 == 0 && (dx + y / 6).rem_euclid(11) < 7;
                let mortar = split && (dx + (y / 6 % 2) * 5).rem_euclid(10) == 0 && y % 6 < 2;
                self.dot(
                    c + dx,
                    y,
                    p[if shade == 4 && (course || mortar) {
                        3
                    } else {
                        shade
                    }],
                );
            }
        }
        self.depth = super::TRIM;
        for y in [59, 96] {
            self.window(c - 4, y, 9, 13, false);
            self.courses(c - 5, y + 13, 11, &[tower[4], tower[1]]);
        }
        for dx in -23i32..=23 {
            let x = c + dx;
            let top = h - 12 + dx.abs() / 9;
            self.courses(
                x,
                top,
                1,
                &[LINE, STONE[4], STONE[2], STONE[1], STONE[1], LINE],
            );
        }
        // Low attached keeper entrance. Keep it behind the authentic warp,
        // and stop the masonry at the footprint rather than the adjacent path.
        let door = self.door;
        self.rect(door - 13, h - 29, 27, 27, LINE);
        self.rect(door - 12, h - 28, 25, 25, tower[3]);
        if split {
            for y in (h - 26..h - 4).step_by(5) {
                self.courses(door - 11, y, 23, &[tower[2], tower[4]]);
            }
        }
        let cap = self.roof;
        for dx in -15i32..=15 {
            let y = h - 40 + dx.abs() / 2;
            self.rect(door + dx, y, 1, h - 28 - y, LINE);
            self.rect(
                door + dx,
                y + 1,
                1,
                h - 30 - y,
                if dx < 0 { cap[3] } else { cap[1] },
            );
        }
        self.courses(door - 15, h - 30, 31, &[LINE, cap[4], cap[2], cap[1], LINE]);
        if split {
            // Split Rock has a small side service wing with matching brick.
            self.rect(c + 15, h - 36, 16, 32, LINE);
            self.rect(c + 16, h - 35, 14, 30, tower[3]);
            self.window(c + 17, h - 25, 10, 10, false);
            for dx in 0..=16 {
                let y = h - 45 + (8i32 - dx).abs() / 2;
                self.rect(c + 14 + dx, y, 1, h - 37 - y, cap[2]);
                self.dot(c + 14 + dx, y, LINE);
            }
            self.courses(c + 14, h - 37, 17, &[LINE, cap[4], cap[1], LINE]);
        }
        // Gallery is drawn in front of the cylinder, with open rail gaps
        // exposing the authentic backdrop. The lens is lit only at night.
        self.depth = super::EAVE;
        self.finial(c, 3);
        for j in 0..11 {
            let r = [3, 5, 8, 11, 13, 15, 17, 18, 19, 20, 20][j as usize];
            self.rect(c - r, 12 + j, 2 * r + 1, 1, LINE);
            self.rect(c - r + 1, 12 + j, r - 1, 1, cap[3]);
            self.rect(c, 12 + j, r, 1, cap[2]);
            self.dot(c - r / 2, 12 + j, cap[4]);
        }
        self.courses(c - 21, 23, 43, &[LINE, cap[3], cap[1], LINE]);
        self.rect(c - 16, 27, 33, 18, LINE);
        for (x, w, tint) in [
            (c - 14, 8, 0x70a9ba),
            (c - 4, 9, 0xa6d6d6),
            (c + 7, 7, 0x4f8097),
        ] {
            let glass = if self.night { GOLD | LIT } else { tint };
            self.rect(x, 28, w, 12, glass);
            self.courses(x, 29, w, &[if self.night { LIGHT | LIT } else { ICE }]);
        }
        let lantern = if self.night { LIGHT | LIT } else { IVORY[4] };
        self.rect(c - 3, 32, 7, 7, BRASS);
        self.rect(c - 2, 33, 5, 5, lantern);
        self.courses(c - 24, 44, 49, &[LINE, STONE[4], SLATE[2], LINE]);
        for dx in (-23..=23).step_by(5) {
            self.rect(c + dx, 39, 1, 6, LINE);
        }
        self.courses(c - 23, 38, 47, &[LINE, SLATE[4]]);
        self.courses(c - 20, 48, 41, &[LINE, tower[3], tower[1], LINE]);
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
