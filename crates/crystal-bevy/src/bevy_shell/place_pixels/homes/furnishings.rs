use super::{
    COPPER, CREAM, HONEY, ICE, INK, LEAF, LIME, OAK, PINE, PINK, RED, ROSE, Room, SKY, STEEL, SUN,
    WALNUT, WHEAT, WHITE,
};

impl Room {
    pub(super) fn window(&mut self, x: i32, w: i32, sunrise: bool) {
        let [dark, base, light, _] = self.cloth;
        self.panel(x, 0, w, 18, INK, COPPER);
        self.panel(
            x + 2,
            1,
            w - 4,
            15,
            WALNUT,
            if sunrise { PINK } else { SKY },
        );
        for y in 6..13 {
            self.fill(x + 3, y, w - 6, 1, if sunrise { WHEAT } else { ICE });
        }
        if sunrise {
            self.disk(x + w / 2 - 6, 8, 4, WHITE);
        }
        self.fill(x + 6, 5, 7, 1, WHITE);
        self.fill(x + 8, 4, 3, 1, WHITE);
        for i in 3..w - 3 {
            let h = (i * 17 + i * i) % 5;
            self.fill(
                x + i,
                11 - h / 2,
                1,
                4 + h / 2,
                if sunrise { 0xb36467 } else { LEAF },
            );
            if i % 11 < 6 {
                self.fill(
                    x + i,
                    13 - h,
                    1,
                    2 + h,
                    if sunrise { 0x724267 } else { PINE },
                );
            }
        }
        for i in (x + w / 2..x + w - 4).step_by(16) {
            self.fill(i, 2, 2, 13, OAK);
            self.fill(i, 2, 1, 13, WHEAT);
        }
        self.fill(x + 3, 7, w - 6, 1, WALNUT);
        self.fill(x + 3, 6, w - 6, 1, WHITE);
        self.fill(x + 1, 16, w - 2, 1, WHEAT);
        for (a, s) in [(x, 1), (x + w - 1, -1)] {
            for j in 0..16_i32 {
                let len = 4 + (j - 10).abs() / 2;
                for i in 0..len {
                    let c = match i {
                        0 => INK,
                        1 | 3 => light,
                        _ if i == len - 1 => dark,
                        _ => base,
                    };
                    self.dot(a + s * i, j + 1, if j == 10 { SUN } else { c });
                }
            }
        }
        self.fill(x, 0, w, 1, WALNUT);
        self.fill(x + 1, 1, w - 2, 1, HONEY);
    }

    pub(super) fn cabinet(&mut self, x: i32, y: i32, w: i32, h: i32, books: bool) {
        let [dark, base, light, _] = self.cloth;
        let right = (self.width - x - 2).min(w);
        self.tint(x + 2, y + 4, right, h, INK, 5);
        self.panel(x, y, w, h, INK, OAK);
        self.panel(x + 1, y + 2, w - 2, h - 4, WALNUT, dark);
        for b in (x + 2..x + w - 4).step_by(14) {
            let len = (x + w - 2 - b).min(14);
            if len < 6 {
                continue;
            }
            self.panel(b, y + 3, len, h - 6, dark, base);
            self.fill(b + 1, y + 4, len - 2, 1, light);
            self.fill(b + len / 2 - 2, y + h - 7, 4, 2, INK);
            self.fill(b + len / 2 - 2, y + h - 7, 3, 1, SUN);
        }
        if books {
            for j in (y + 3..y + h - 8).step_by(10) {
                self.fill(x + 2, j, w - 4, 8, INK);
                for (idx, a) in (x + 3..x + w - 4).step_by(3).enumerate() {
                    let (c, trim) = [
                        (ROSE, PINK),
                        (LEAF, LIME),
                        (COPPER, WHEAT),
                        (STEEL, SKY),
                        (OAK, HONEY),
                        (PINE, ICE),
                    ][(idx + j as usize) % 6];
                    let len = 5 + (a + j * 7) % 3;
                    self.fill(a, j + 8 - len, 2, len, c);
                    self.fill(a, j + 8 - len, 1, len, trim);
                    self.fill(a, j + 6, 2, 1, CREAM);
                }
                self.fill(x + 1, j + 8, w - 2, 1, HONEY);
                self.fill(x + 1, j + 9, w - 2, 1, WALNUT);
            }
        }
        self.panel(x, y, w, 4, INK, COPPER);
        self.fill(x + 1, y + 1, w - 2, 1, WHEAT);
        self.fill(x + 1, y + h - 2, w - 2, 1, COPPER);
    }

    pub(super) fn table(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.tint(x + 1, y + 6, w + 1, h - 3, INK, 5);
        for leg in [x + 1, x + w - 6] {
            self.panel(leg, y + h - 10, 5, 10, INK, OAK);
            self.fill(leg + 1, y + h - 5, 2, 3, COPPER);
            self.dot(leg + 2, y + h - 6, WHEAT);
        }
        self.panel(x + 2, y + h - 12, w - 4, 9, INK, WALNUT);
        self.panel(x, y, w, h - 6, INK, OAK);
        self.panel(x + 1, y + 1, w - 2, h - 10, HONEY, COPPER);
        for k in (y + 4..y + h - 10).step_by(5) {
            self.fill(x + 2, k, w - 4, 1, OAK);
        }
        self.fill(x + 1, y + h - 10, w - 2, 1, WHEAT);
        self.fill(x + 2, y + h - 8, w - 4, 1, WALNUT);
        for a in [x + 2, x + w - 4] {
            self.fill(a, y + h - 8, 2, 1, SUN);
        }
    }

    pub(super) fn plant(&mut self, x: i32, y: i32, flower: u32) {
        self.panel(x - 4, y - 6, 9, 7, INK, OAK);
        self.fill(x - 3, y - 4, 4, 4, COPPER);
        self.panel(x - 5, y - 7, 11, 4, INK, HONEY);
        for (a, b) in [(-4, -8), (4, -9), (-1, -13), (-3, -11), (2, -11), (0, -8)] {
            self.disk(x + a, y + b, 2, PINE);
            self.disk(x + a - 1, y + b - 1, 1, LEAF);
            self.fill(x + a - 1, y + b - 2, 2, 1, LIME);
        }
        for (a, b) in [(-4, -12), (3, -13), (0, -10)] {
            self.disk(x + a, y + b, 1, flower);
            self.dot(x + a, y + b, SUN);
        }
    }

    pub(super) fn lamp(&mut self, x: i32, y: i32) {
        for i in 0..10 {
            self.tint(x - 4 - i, y - 13 + i, 9 + i * 2, 1, WHEAT, 7 - i as u16 / 2);
        }
        self.panel(x - 4, y - 3, 9, 4, INK, COPPER);
        self.panel(x - 1, y - 12, 3, 11, WALNUT, SUN);
        for i in 0..8 {
            let r = 3 + i / 2;
            self.fill(x - r, y - 16 + i, 2 * r + 1, 1, INK);
            if i > 0 && i < 7 {
                self.fill(
                    x - r + 1,
                    y - 16 + i,
                    2 * r - 1,
                    1,
                    if i < 5 { SUN } else { CREAM },
                );
                self.fill(x - 2, y - 16 + i, 2, 1, WHITE);
            }
        }
    }

    pub(super) fn clock(&mut self, x: i32) {
        for (r, c) in [(7, INK), (6, HONEY), (5, WALNUT), (4, CREAM)] {
            self.disk(x, 8, r, c);
        }
        self.line(x - 2, 6, x, 8, INK);
        self.line(x, 8, x + 3, 8, INK);
        self.dot(x, 8, RED);
        for (a, b) in [(4, 0), (-4, 0), (0, 4), (0, -4)] {
            self.dot(x + a, 8 + b, OAK);
        }
    }

    pub(super) fn bed(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let [dark, base, light, edge] = self.cloth;
        self.tint(x + 1, y + 4, w, h - 1, INK, 5);
        self.panel(x, y, w, h, INK, OAK);
        self.fill(x + 1, y + 1, w - 2, 2, HONEY);
        self.panel(x + 1, y + 4, w - 2, h - 6, WALNUT, CREAM);
        self.panel(x + 2, y + 5, w - 4, 9, COPPER, WHITE);
        self.fill(x + 3, y + 11, w - 6, 2, WHEAT);
        self.panel(x + 1, y + 14, w - 2, h - 17, dark, base);
        for a in 2..w - 2 {
            for b in 15..h - 4 {
                if ((a - 2) / 4 + (b - 15) / 4) % 2 == 0 {
                    self.dot(x + a, y + b, light);
                }
                if a % 4 == 0 && b % 4 == 1 {
                    self.dot(x + a, y + b, edge);
                }
            }
        }
        self.fill(x + 2, y + 14, w - 4, 2, WHITE);
        self.fill(x + 2, y + 16, w - 4, 1, edge);
        self.panel(x, y + h - 5, w, 5, INK, COPPER);
        self.fill(x + 1, y + h - 4, w - 2, 1, HONEY);
    }
}
