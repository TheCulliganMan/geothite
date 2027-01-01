use super::{COPPER, CREAM, HONEY, Home, Household, INK, OAK, Room, WALNUT, WHEAT};

impl Room {
    pub(super) fn interior(&mut self, home: &Home) {
        let w = self.width;
        let (wood, seam) = match home.household {
            Household::Clerk => (0xdb9260, 0xb96e50),
            Household::Patient => (0xe6a47e, 0xc97b64),
            Household::Bike => (0xba6b47, 0x8f453c),
            Household::Camera => (0xc77b5b, 0xa85b4c),
            Household::Tea => (0xd88750, 0xab5b40),
        };
        self.fill(0, 0, w, 128, wood);
        for row in 0..14 {
            let y = 16 + row * 8;
            self.fill(0, y, w, 1, seam);
            self.tint(0, y + 1, w, 1, WHEAT, 4);
            for x in (0..w).step_by(30) {
                let joint = (x + row * 13) % w;
                self.fill(joint, y, 1, 8, seam);
                let grain = (joint + 9 + row * 7) % (w - 14);
                self.tint(grain, y + 4, 8, 1, seam, 7);
                self.tint(grain + 5, y + 5, 8, 1, WHEAT, 3);
                if (row + x / 30) % 3 == 0 {
                    self.fill(grain + 4, y + 4, 2, 1, seam);
                }
            }
        }
        self.weave(home.carpet, home.household);
        self.tint(0, 16, w, 6, INK, 3);
        self.tint(0, 22, w, 2, INK, 2);
        for x in [0, w - 10] {
            self.tint(x, 16, 10, 112, INK, 3);
        }
        // Spilled light is painted on the surfaces below the furnishings.
        for (x, len) in match home.household {
            Household::Clerk | Household::Patient => [(39, 31), (91, 29)],
            Household::Tea => [(35, 43), (79, 12)],
            Household::Bike => [(72, 35), (109, 6)],
            Household::Camera => [(41, 20), (74, 20)],
        } {
            for j in 0..83 {
                let a = x + j / 3;
                if j == 13 || j == 14 {
                    continue;
                }
                let alpha = (if home.household == Household::Tea {
                    6
                } else {
                    4
                }) - (j / 21) as u16;
                self.tint(a, 17 + j, len / 2, 1, CREAM, alpha);
                self.tint(a + len / 2 + 2, 17 + j, len / 2 - 2, 1, CREAM, alpha);
            }
        }
        let [dark, base, light, edge] = self.cloth;
        self.panel(0, 0, w, 18, INK, base);
        for x in (2..w - 2).step_by(6) {
            self.fill(x, 2, 2, 13, light);
            self.dot(x + 2, 6, edge);
            self.dot(x + 2, 11, edge);
        }
        for (y, color) in [
            (1, OAK),
            (2, HONEY),
            (13, dark),
            (14, WALNUT),
            (15, HONEY),
            (16, OAK),
            (17, INK),
            (124, INK),
            (125, HONEY),
            (126, OAK),
            (127, WALNUT),
        ] {
            self.fill(0, y, w, 1, color);
        }
        // Flush edge boards with paired brass pins. Keep both exit cells
        // open so the threshold is readable even at the edge of the camera.
        self.tint(0, 119, w, 5, INK, 3);
        self.fill(0, 121, w, 3, WALNUT);
        self.fill(0, 122, w, 1, HONEY);
        for x in (7..w - 8).step_by(16) {
            self.fill(x, 122, 2, 4, OAK);
            self.dot(x, 124, WHEAT);
        }
        for x in [0, w - 6] {
            self.panel(x, 0, 6, 128, INK, OAK);
            self.fill(x + 1, 1, 1, 126, HONEY);
            self.fill(x + 4, 1, 1, 126, WALNUT);
            for y in [1, 14, 45, 76, 107, 121] {
                self.panel(x, y, 6, 6, INK, COPPER);
                self.fill(x + 1, y + 1, 4, 1, WHEAT);
                self.fill(x + 2, y + 3, 2, 1, WALNUT);
            }
        }
        if let Some(exit) = home.rows[7].find('E') {
            let x = 16 * exit as i32;
            self.panel(x, 111, 32, 17, INK, dark);
            self.panel(x + 2, 113, 28, 15, edge, base);
            for i in 0..4 {
                self.fill(x + 3 + i * 7, 114, 3, 12, light);
            }
            for cx in [x + 9, x + 22] {
                for i in 0..5 {
                    for side in [-1, 1] {
                        self.fill(cx + side * i, 121 - i, 1, 3, dark);
                        self.fill(cx + side * i, 120 - i, 1, 2, CREAM);
                    }
                }
            }
        }
    }

    fn weave(&mut self, [x, y, w, h]: [i32; 4], kind: Household) {
        let [dark, base, light, edge] = self.cloth;
        let (cx, cy) = (x + w / 2, y + h / 2);
        self.tint(x + 1, y + 2, w, h, INK, 4);
        for row in (y + 1..y + h - 1).step_by(3) {
            for a in [x - 3, x + w] {
                self.fill(a, row, 3, 2, edge);
                self.fill(a, row + 1, 3, 1, OAK);
            }
        }
        self.panel(x, y, w, h, dark, light);
        self.panel(x + 2, y + 2, w - 4, h - 4, edge, dark);
        self.panel(x + 5, y + 5, w - 10, h - 10, light, base);
        for i in 0..w - 10 {
            for j in 0..h - 10 {
                let dx = (i + 5 - w / 2).abs();
                let dy = (j + 5 - h / 2).abs();
                let dist = match kind {
                    Household::Clerk => (dx % 16 - 8).abs() + (dy % 16 - 8).abs(),
                    Household::Patient => ((dx * dx + dy * dy).isqrt() + 1) % 12,
                    Household::Camera => dx.max(dy) % 10,
                    Household::Bike => (dx + dy / 2) % 14,
                    Household::Tea => ((dx * dx + (dy * 2).pow(2)).isqrt() + 3) % 14,
                };
                if dist == 5 || dist == 6 {
                    self.tint(
                        i + x + 5,
                        j + y + 5,
                        1,
                        1,
                        light,
                        if dist == 5 { 7 } else { 4 },
                    );
                }
            }
        }
        for i in (x + 7..x + w - 6).step_by(6) {
            for j in [y + 4, y + h - 5] {
                self.dot(i, j, edge);
            }
        }
        for a in [x + 6, x + w - 7] {
            for b in [y + 6, y + h - 7] {
                self.disk(a, b, 3, dark);
                self.fill(a - 2, b, 5, 1, edge);
                self.fill(a, b - 2, 1, 5, edge);
                self.dot(a, b, light);
            }
        }
        // Each centre motif belongs to its occupant.
        for d in -13_i32..=13 {
            let r = 13 - d.abs();
            self.fill(cx - r, cy + d, r * 2 + 1, 1, dark);
            self.dot(cx - r, cy + d, edge);
            self.dot(cx + r, cy + d, edge);
        }
        match kind {
            Household::Clerk => {
                for s in [-1, 1] {
                    self.disk(cx + 3 * s, cy - 2, 3, edge);
                }
                for i in 0..6 {
                    self.fill(cx - 5 + i, cy + i, 11 - 2 * i, 1, edge);
                }
            }
            Household::Patient => {
                for (i, j) in [(-5, -2), (-2, -5), (2, -5), (5, -2)] {
                    self.disk(cx + i, cy + j, 1, edge);
                }
                self.disk(cx, cy + 2, 3, edge);
                self.fill(cx - 4, cy + 3, 9, 2, edge);
            }
            Household::Bike => {
                for r in [7, 5, 1] {
                    self.disk(cx, cy, r, if r == 5 { dark } else { edge });
                }
                for (a, b) in [(6, 0), (4, 4), (0, 6), (-4, 4)] {
                    self.line(cx - a, cy - b, cx + a, cy + b, edge);
                }
            }
            Household::Camera => {
                for (r, c) in [(7, edge), (6, base), (4, dark), (2, light)] {
                    self.disk(cx, cy, r, c);
                }
                self.disk(cx - 2, cy - 2, 1, CREAM);
            }
            Household::Tea => {
                for (a, b) in [(0, -4), (4, -1), (-4, -1), (3, 3), (-3, 3)] {
                    self.disk(cx + a, cy + b, 2, edge);
                }
                self.disk(cx, cy, 2, light);
            }
        }
    }
}
