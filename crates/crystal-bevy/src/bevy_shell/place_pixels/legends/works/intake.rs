//! Lode's flooded works. Keep the west escape lane and the three south
//! approaches clear. Only the pumps carry copper and the warning stripes.

use super::{
    AMBER, BLUE, CORAL, DARK, GOLD, GREEN, ICE, INK, IRON, LIGHT, MINT, Plan, RED, RUST, SLATE,
    STEEL, TEAL, WHITE,
};

impl Plan<'_> {
    pub(super) fn intake(&mut self) {
        // The crew work from one long, dry service deck. The two return
        // pumps on its west edge don't send a pipe across the walkway.
        self.lane(8, 4, 4, 14, 0xa1bfc3);
        self.lane(12, 12, 8, 2, 0x9bbabf);
        self.lane(12, 18, 8, 2, 0x9bbabf);
        self.lane(20, 20, 9, 2, 0x9bbabf);
        self.lane(4, 16, 4, 4, 0x9bbabf);
        for v in [64, 192] {
            self.rect(64, v, 64, 32, INK);
            self.turbine(64, v, AMBER);
            self.turbine(96, v, ICE);
        }
        // A flanged pump header, one flywheel and twin pressure bells.
        self.rect(320, 64, 128, 32, INK);
        for y in [67, 81] {
            self.pipe(320, y, 128, false, RUST);
        }
        for x in [321, 433] {
            self.pipe(x, 68, 110, true, RUST);
        }
        for x in [340, 406] {
            self.bevel(x, 64, 20, 32, [GOLD, RUST, DARK]);
            self.rect(x + 4, 67, 12, 23, AMBER);
            self.rect(x + 5, 67, 3, 23, GOLD);
            for y in [68, 85] {
                self.bevel(x + 1, y, 18, 7, [STEEL, SLATE, INK]);
            }
        }
        for (r, c) in [(16, INK), (15, RUST), (14, GOLD), (13, RUST), (12, INK)] {
            self.disc(383, 77, r, c);
        }
        self.fan(383, 77, 12, ICE);
        for x in [320, 416] {
            let u = if x == 320 { x + 2 } else { x + 18 };
            self.rect(x, 96, 32, 32, INK);
            self.pipe(u, 96, 32, true, RUST);
            self.pipe(x + 9, 96, 32, true, TEAL);
            self.valve(x + 15, 112);
        }
        // Recessed tank floor is visible between the uprights, even with
        // Kettlurk hidden. Don't paint over its path through the open gate.
        self.rect(352, 96, 64, 64, TEAL);
        for y in (98..160).step_by(8) {
            for x in (354..412).step_by(8) {
                self.rect(x, y, 5, 5, 0x275675);
            }
        }
        // Two lit jaws expose the monster rather than burying it behind a decal.
        for x in [352, 410] {
            self.rect(x, 96, 6, 32, INK);
            self.rect(x + 1, 97, 4, 29, TEAL);
            self.rect(x + 2, 100, 2, 22, MINT);
            self.rect(x, 123, 6, 4, AMBER);
        }
        let opened = self.cell(20, 8).0 == 7;
        if !opened {
            self.grille(320, 128, 32, 32);
            self.stripes(320, 153, 32, 6, GOLD);
            self.bevel(329, 134, 14, 13, [LIGHT, DARK, INK]);
            self.rect(332, 138, 8, 4, CORAL);
            self.rect(334, 139, 4, 2, GOLD);
        } else {
            self.rect(320, 129, 32, 2, GREEN);
            self.rect(320, 157, 32, 2, GREEN);
        }
        if self.solid(22, 8) {
            self.grille(352, 128, 32, 32);
        } else {
            self.rect(353, 130, 2, 28, ICE);
        }
        self.rect(416, 128, 32, 32, INK);
        self.pipe(418, 128, 42, true, TEAL);
        self.pipe(433, 128, 42, true, RUST);
        // Intake mouth above the water. The breach opens a single
        // walkable notch in the lower right of block 0x46.
        self.pipe(320, 163, 128, false, RUST);
        for x in [320, 384, 416] {
            self.bevel(x, 176, 32, 16, [STEEL, SLATE, DARK]);
            self.rect(x + 3, 180, 26, 12, INK);
            for u in (x + 6..x + 28).step_by(5) {
                self.rect(u, 181, 2, 11, BLUE);
            }
        }
        self.stripes(352, 160, 32, 5, GOLD);
        self.pipe(353, 174, 18, true, TEAL);
        if self.solid(23, 11) {
            self.pipe(370, 174, 18, true, TEAL);
        }
        for i in 20..30 {
            let clean = self.cell(i, 12).0 == 0x40;
            let (deep, flow, crest) = if clean {
                (0x15486d, 0x1b88a4, ICE)
            } else {
                (0x15594e, 0x23896b, 0xadf16f)
            };
            let x = i * 16;
            self.rect(x, 192, 16, 32, deep);
            self.rect(x, 199, 16, 22, flow);
            for k in 0..4 {
                let u = x + (i * 7 + k * 3) % 9;
                let y = 198 + k * 7 + (i + k) % 3;
                self.rect(u, y, 6, 1, crest);
                self.rect(u + 4, y - 1, 4, 1, crest);
            }
            self.rect(x, 222, 16, 2, INK);
        }
        self.rail(320, 224, 160);
        // Outlet pipe and its cam bank occupy the full solid partition.
        self.rect(320, 256, 160, 32, DARK);
        for (y, metal) in [(259, RUST), (273, TEAL)] {
            self.pipe(320, y, 160, false, metal);
        }
        for x in [335, 399, 463] {
            self.valve(x, 271);
        }
        self.control(16, 10, b'1');
        self.control(20, 18, b'2');
        self.control(12, 10, b'3');
    }

    fn control(&mut self, i: i32, j: i32, number: u8) {
        let done = matches!(self.cell(i, j).0, 0x44 | 0x45);
        let (x, y) = (i * 16, j * 16);
        let (lamp, body) = if done { (GREEN, TEAL) } else { (GOLD, RED) };
        self.bevel(x, y, 32, 32, [LIGHT, SLATE, DARK]);
        self.stripes(x + 2, y + 2, 28, 6, lamp);
        self.bevel(x + 3, y + 9, 12, 17, [STEEL, IRON, DARK]);
        self.rect(x + 6, y + 13, 6, 10, INK);
        self.rect(x + 5, y + if done { 20 } else { 12 }, 8, 4, lamp);
        self.bevel(x + 15, y + 9, 15, 20, [WHITE, body, INK]);
        self.label(x + 20, y + 14, number, 2, WHITE);
        self.rect(x + 3, y + 28, 10, 2, if done { MINT } else { CORAL });
        self.rect(x + 16, y + 33, 15, 3, DARK);
        self.rect(x + 17, y + 33, 13, 1, lamp);
        for v in 0..4 {
            self.rect(x + 23 - v, y + 36 + v, 2 + v * 2, 1, INK);
        }
    }

    fn rail(&mut self, x: i32, y: i32, w: i32) {
        self.rect(x, y, w, 3, DARK);
        self.rect(x, y, w, 1, WHITE);
        self.rect(x, y + 4, w, 1, IRON);
        for u in (x..x + w).step_by(16) {
            self.rect(u, y - 2, 4, 8, INK);
            self.rect(u + 1, y - 1, 2, 5, STEEL);
        }
    }
}
