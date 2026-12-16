//! Smaller stops along the rivers, shore roads and northern footpaths.
use super::{
    BLUE, CORAL, Canvas, GOLD, ICE, INK, LEMON, LIGHT, NIGHT, PLUM, RED, RUST, SNOW, TEAL, WAVE,
    grain,
};

impl Canvas {
    pub(super) fn branch(&mut self, area: &str) {
        match area {
            "MnStateFairgrounds" => self.midway(),
            "MnMississippiWinonaMouth" => {
                self.lake(37, 108, 1);
                // A long string of barges and the wheelhouse of the tow.
                self.rect(23, 36, 91, 6, NIGHT);
                for x in [47, 70, 93] {
                    self.rect(x, 33, 21, 5, RUST);
                    self.rect(x, 33, 21, 1, CORAL);
                    self.rect(x + 4, 39, 18, 1, GOLD);
                }
                self.rect(25, 29, 17, 9, LIGHT);
                self.rect(31, 24, 9, 5, RED);
                self.rect(22, 28, 22, 2, NIGHT);
                for x in [27, 32, 37] {
                    self.rect(x, 31, 3, 3, BLUE);
                }
                self.rect(18, 42, 44, 1, ICE);
                self.reeds(144, 55, NIGHT);
            }
            "MnMississippiLowerWoods" => {
                self.lake(35, 50, 0);
                for x in [4, 21, 109, 120, 138, 152] {
                    self.birch(x, 42, 0xde7841);
                }
                self.canoe(73, 41);
                self.reeds(16, 61, INK);
            }
            "MnMississippiConfluence" => {
                self.lake(31, 32, 1);
                self.shape(&[(0, 32), (108, 44), (104, 50), (0, 50)], TEAL);
                self.path(&[(0, 31), (105, 44), (153, 37)], ICE);
                self.shape(&[(76, 30), (158, 29), (111, 39)], INK);
                for x in (86..139).step_by(4) {
                    self.pine(x, 31, 6 + grain(x, 3, 11), INK);
                }
                for x in [58, 84, 113] {
                    self.path(&[(x, 10), (x + 5, 14), (x + 10, 10)], NIGHT);
                }
                self.reeds(146, 63, NIGHT);
            }
            "MnMississippiUpstreamWoods" => {
                self.lake(37, 122, 0);
                self.shape(&[(0, 11), (26, 9), (74, 21), (97, 40), (0, 42)], BLUE);
                for x in (0..85).step_by(5) {
                    self.pine(x, 40, 39 - x / 3 + grain(x, 1, 9), NIGHT);
                }
                self.cascade(48, 15, 42, 13);
                self.pine(147, 47, 36, INK);
            }
            "MnDevilsKettle" => {
                self.lake(36, 76, 1);
                for x in (0..160).step_by(6) {
                    self.pine(x, 24, 5 + grain(x, 26, 15), PLUM);
                }
                self.rect(0, 23, 160, 18, INK);
                for x in (0..160).step_by(12) {
                    self.rect(x, 23, 10, grain(3, x, 14) + 3, BLUE);
                    self.rect(x, 22, 11, 2, CORAL);
                }
                self.cascade(51, 22, 35, 22);
                self.cascade(84, 22, 43, 25);
                self.oval(60, 37, 19, 5, NIGHT);
                self.oval(60, 36, 13, 3, TEAL);
                self.oval(60, 35, 10, 2, NIGHT);
                for x in [6, 17, 31, 118, 143, 151] {
                    self.pine(x, 48, 19 + grain(x, 2, 21), NIGHT);
                }
            }
            "MnLayeredFen" => {
                self.lake(30, 104, 1);
                for i in 0..15 {
                    let x = grain(i, 9, 156);
                    let y = 31 + grain(7, i, 17);
                    self.oval(x, y, 12, 2, INK);
                    self.rect(x - 8, y - 2, 15, 1, CORAL);
                    self.pine(x, y, 4 + grain(9, i, 13), INK);
                }
                for x in [8, 42, 146] {
                    self.reeds(x, 56, NIGHT);
                }
                for i in 0..18 {
                    self.dot(grain(i, 5, 160), 20 + grain(i, 7, 26), LEMON);
                }
            }
            "MnRainyRiverIcefields" => {
                self.lake(40, 46, 2);
                for i in 0..42 {
                    let x = grain(12, i, 160);
                    let y = grain(i, 7, 26);
                    self.path(&[(x, y), (x + 3, y - 2)], ICE);
                }
                self.rect(0, 27, 160, 24, TEAL);
                for (x, y, w) in [
                    (0, 31, 38),
                    (94, 30, 42),
                    (51, 37, 20),
                    (127, 44, 55),
                    (9, 47, 43),
                ] {
                    self.oval(x, y + 2, w, 4, WAVE);
                    self.oval(x, y, w, 4, ICE);
                    self.shape(&[(x - w, y), (x - 4, y - w / 3), (x + w, y)], SNOW);
                    self.shape(&[(x - w, y), (x - 4, y - w / 3), (x - w / 3, y)], 0x81addb);
                }
                self.shine(124, 23, 2, LIGHT);
            }
            "MnFieldMargin" => {
                self.lake(39, 44, 0);
                self.rect(0, 30, 160, 21, GOLD);
                for x in (0..160).step_by(9) {
                    self.path(&[(x, 41), (x + 3, 28), (x + 8, 23)], RUST);
                    self.rect(x + 4, 26, 3, 6, LEMON);
                }
                self.rect(0, 37, 160, 3, INK);
                for x in (5..160).step_by(31) {
                    self.rect(x, 32, 4, 17, NIGHT);
                }
                for (x, y) in [(17, 24), (104, 16), (124, 22), (146, 11)] {
                    self.rect(x, y, 3, 36, TEAL);
                    self.oval(x, y, 9, 9, GOLD);
                    self.oval(x, y, 6, 6, CORAL);
                    self.oval(x, y, 5, 5, RUST);
                    self.oval(x - 1, y - 1, 4, 4, INK);
                }
            }
            "MnFormerShores" => {
                self.lake(36, 117, 1);
                for i in 0..6 {
                    self.oval(
                        30,
                        46,
                        112 - i * 16,
                        20 - i * 3,
                        [RUST, CORAL, GOLD, PLUM, TEAL, WAVE][i as usize],
                    );
                }
                for (x, h) in [(58, 25), (72, 21), (85, 18), (96, 15)] {
                    self.rect(x, 45 - h, 4, h, INK);
                    self.rect(x, 45 - h, 4, 1, LIGHT);
                    self.rect(x, 34, 4, 2, CORAL);
                }
                self.reeds(132, 55, NIGHT);
            }
            "MnDetroitLakesApproach" => {
                self.lake(34, 116, 0);
                self.shape(&[(0, 24), (43, 29), (100, 49), (0, 49)], TEAL);
                self.shape(&[(0, 31), (52, 32), (125, 49), (0, 49)], GOLD);
                for (x, y, h) in [(15, 32, 23), (52, 32, 15), (80, 34, 10), (102, 37, 7)] {
                    self.rect(x, y - h, 2, h, NIGHT);
                    self.rect(x - 4, y - h + 2, 10, 1, INK);
                }
                self.path(&[(15, 11), (33, 17), (52, 19), (80, 26), (102, 32)], NIGHT);
                for i in 0..4 {
                    self.town_sail(123 + i * 10, 40 + i * 2, 8 + i * 2, LIGHT);
                }
            }
            "MnElyShorePass" => {
                self.lake(36, 112, 0);
                self.shape(&[(0, 3), (48, 17), (84, 43), (144, 48), (0, 50)], 0x689ac0);
                self.shape(&[(0, 4), (48, 17), (84, 43), (30, 27), (0, 24)], SNOW);
                for x in (0..68).step_by(7) {
                    self.pine(x, 43, 42 - x / 2, INK);
                }
                self.path(&[(1, 40), (50, 36), (114, 48)], LIGHT);
                self.reeds(146, 55, TEAL);
            }
            "MnMaraisCedarApproach" => {
                self.lake(34, 48, 1);
                self.shape(&[(160, 26), (103, 36), (40, 48), (160, 50)], NIGHT);
                for x in (93..164).step_by(8) {
                    self.pine(x, 43, 14 + (x - 91) / 3 + grain(x, 9, 12), NIGHT);
                }
                self.road_cottage(91, 37, RED, CORAL);
                self.town_sail(27, 41, 19, LIGHT);
            }
            "MnPreservePineEntry" => {
                self.lake(36, 74, 0);
                self.shape(&[(30, 50), (77, 32), (89, 32), (129, 50)], RUST);
                for y in [35, 38, 42, 47] {
                    self.rect(78 - (y - 32) * 2, y, 10 + (y - 32) * 4, 1, GOLD);
                }
                self.rect(49, 16, 4, 33, INK);
                self.rect(108, 16, 4, 33, INK);
                self.rect(42, 13, 77, 6, INK);
                self.rect(42, 12, 77, 1, GOLD);
                self.shine(80, 16, 2, LIGHT);
                for x in [7, 17, 29, 43, 122, 141, 156] {
                    self.pine(x, 48, 23 + grain(x, 4, 29), NIGHT);
                }
            }
            "MnBemidjiNorthwoods" | "MnTallTaleTrail" => {
                self.lake(38, 34, 2);
                self.rect(0, 38, 160, 12, ICE);
                for x in (0..161).step_by(9) {
                    self.pine(x, 38, 12 + grain(x, 13, 15), BLUE);
                }
                if area == "MnTallTaleTrail" {
                    // A giant cut stump, with growth rings and its own sapling.
                    self.oval(97, 41, 35, 5, NIGHT);
                    self.rect(66, 24, 62, 18, RUST);
                    for x in (68..125).step_by(6) {
                        self.rect(x, 26, 2, 17, PLUM);
                    }
                    for i in 0..5 {
                        self.oval(
                            97,
                            24,
                            31 - 6 * i,
                            6 - i,
                            [SNOW, GOLD, RUST, CORAL, GOLD][i as usize],
                        );
                    }
                    self.pine(96, 24, 20, NIGHT);
                } else {
                    self.road_cottage(80, 37, PLUM, RED);
                    for x in [14, 38, 123, 147] {
                        self.birch(x, 46, SNOW);
                    }
                    for i in 0..60 {
                        self.dot(grain(i, 7, 158), grain(i, 9, 46), SNOW);
                    }
                }
            }
            _ => {
                // Paddling the Boundary Preserve past its scattered islets.
                self.lake(35, 108, 0);
                for (x, y, w) in [(34, 36, 35), (127, 40, 17), (14, 46, 38)] {
                    self.oval(x, y, w, 2, NIGHT);
                    for u in (x - w + 5..x + w - 2).step_by(6) {
                        self.pine(u, y, 7 + grain(u, y, 19), TEAL);
                    }
                }
                self.canoe(75, 41);
                self.shine(113, 37, 2, LIGHT);
            }
        }
    }

    fn birch(&mut self, x: i32, y: i32, leaves: u32) {
        self.path(&[(x - 8, 9), (x, 22), (x + 12, 11)], NIGHT);
        self.rect(x - 1, 0, 6, y, INK);
        self.rect(x, 0, 3, y, LIGHT);
        for i in 0..8 {
            self.rect(x + i % 2, i * 5, 2, 1, INK);
            self.oval(x + grain(i, x, 28) - 14, grain(x, i, 13), 7, 5, leaves);
        }
        self.oval(x, y, 10, 2, NIGHT);
    }

    fn cascade(&mut self, x: i32, top: i32, base: i32, width: i32) {
        for i in 0..width {
            let end = base + grain(i, x, 4);
            self.rect(
                x + i,
                top,
                1,
                end - top,
                [ICE, WAVE, SNOW, ICE][i as usize % 4],
            );
            self.rect(x + i, top, 1, 1, SNOW);
            self.oval(x + i, end, 3, 2, SNOW);
        }
        self.rect(x - 8, base + 4, width + 16, 1, ICE);
    }
}
