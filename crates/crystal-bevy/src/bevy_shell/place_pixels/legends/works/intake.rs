//! Lode's flooded works. Keep the west escape lane and the three south
//! approaches clear. Only the pumps carry copper and the warning stripes.

use super::{
    AMBER, BLUE, CORAL, DARK, GOLD, GREEN, ICE, INK, IRON, LIGHT, MINT, Plan, RED, RUST, SLATE,
    STEEL, TEAL, WHITE,
};

impl Plan<'_> {
    pub(super) fn intake(&mut self) {
        // The crew's dry deck joins both return pumps and the controls.
        let running = self.cell(16, 10).0 != 0x44;
        let opened = self.cell(20, 8).0 == 7;
        self.lane(8, 4, 4, 16, 0xa1bfc3);
        self.lane(12, 12, 8, 2, 0x9bbabf);
        self.lane(12, 18, 8, 2, 0x9bbabf);
        self.lane(20, 20, 9, 2, 0x9bbabf);
        self.lane(4, 16, 4, 4, 0x9bbabf);
        for y in (68..278).step_by(16) {
            self.rect(133, y, 2, 10, LIGHT);
            self.rect(185, y, 2, 10, LIGHT);
        }
        self.conduit(44, 76, 132, true, ICE);
        for v in [64, 192] {
            self.bay(59, v - 5, 74, 42, GOLD);
            self.conduit(44, v + 12, 20, false, ICE);
            self.rect(64, v, 64, 32, INK);
            self.turbine(64, v, AMBER);
            self.meter(96, v, v == 64 && running);
            self.drain(72, v + 40, 48);
        }
        self.drain(140, 297, 40);
        self.drain(244, 298, 52);
        self.drain(388, 302, 60);
        self.bay(191, 153, 98, 45, LIGHT);
        self.bay(314, 287, 44, 44, LIGHT);
        // Each feed runs from a wall coupling to the matching cylinder.
        for (x, coat) in [(346, AMBER), (412, ICE)] {
            self.conduit(x, 32, 32, true, coat);
            self.bevel(x - 5, 17, 17, 15, [STEEL, IRON, INK]);
            self.rect(x, 21, 7, 8, coat);
        }
        self.conduit(448, 87, 32, false, AMBER);
        self.drain(361, 42, 46);
        self.rect(320, 64, 128, 32, INK);
        for y in [67, 81] {
            self.pipe(320, y, 128, false, RUST);
        }
        // End both risers at the valves. Nothing spans the open west gate.
        for x in [321, 433] {
            self.pipe(x, 68, 28, true, RUST);
        }
        for x in [340, 406] {
            self.bevel(x, 64, 20, 32, [GOLD, RUST, DARK]);
            self.rect(x + 3, 70, 14, 18, INK);
            let fluid = if x == 340 { AMBER } else { ICE };
            self.rect(x + 4, if running { 76 } else { 82 }, 12, 10, fluid);
            self.rect(x + 5, 70, 2, 18, WHITE);
            for y in [68, 85] {
                self.bevel(x + 1, y, 18, 7, [STEEL, SLATE, INK]);
            }
        }
        for (r, c) in [(16, INK), (15, RUST), (14, GOLD), (13, RUST), (12, INK)] {
            self.disc(383, 77, r, c);
        }
        self.gauge(383, 77, running);
        for x in [326, 430] {
            self.bevel(x, 69, 12, 21, [STEEL, DARK, INK]);
            for k in 0..4 {
                self.rect(x + 3, 72 + 4 * k, 6, 2, if running { CORAL } else { MINT });
            }
        }
        for x in [320, 416] {
            let u = if x == 320 { x + 2 } else { x + 18 };
            self.rect(x, 96, 32, 32, INK);
            self.pipe(u, 96, 32, true, RUST);
            self.pipe(x + 9, 96, 32, true, TEAL);
            self.valve(x + 15, 112);
        }
        self.tank(opened);
        self.outlet();
        self.control(16, 10, b'1');
        self.control(20, 18, b'2');
        self.control(12, 10, b'3');
    }

    // Recessed tank floor is visible between the uprights, even with
    // Kettlurk hidden. Leave a clear path through the open gate.
    fn tank(&mut self, opened: bool) {
        self.rect(352, 96, 64, 64, 0x194867);
        for v in 0..64_i32 {
            let inset = ((v - 31).abs() - 19).max(0);
            let edge = if opened && v >= 32 { 0 } else { inset };
            self.rect(352 + edge, 96 + v, 64 - edge - inset, 1, TEAL);
            if !opened || v < 32 {
                self.rect(352 + edge, 96 + v, 3, 1, IRON);
                self.rect(355 + edge, 96 + v, 1, 1, ICE);
            }
            self.rect(411 - inset, 96 + v, 2, 1, ICE);
            self.rect(413 - inset, 96 + v, 3, 1, IRON);
        }
        for (x, y, w) in [
            (370, 99, 25),
            (361, 106, 7),
            (395, 112, 9),
            (389, 134, 14),
            (398, 137, 9),
            (380, 151, 12),
        ] {
            self.rect(x, y, w, 1, ICE);
            self.rect(x + 3, y + 2, w / 2, 1, MINT);
        }
        // Two lit jaws expose the monster rather than burying it behind a decal.
        for x in [352, 410] {
            self.rect(x, 96, 6, 32, INK);
            self.rect(x + 1, 97, 4, 29, TEAL);
            self.rect(x + 2, 100, 2, 22, if opened { SLATE } else { MINT });
            self.rect(x, 123, 6, 4, AMBER);
        }
        for (x, side) in [(343, 1), (423, -1)] {
            let reach = if opened { 6 } else { 18 };
            for u in 0..reach {
                let px = x + u * side;
                self.rect(px, 108, 1, 9, INK);
                self.rect(px, 109, 1, 6, RUST);
                self.rect(px, 110, 1, 2, AMBER);
            }
            self.bevel(x + reach * side - 3, 103, 7, 19, [GOLD, RUST, INK]);
        }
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
    }

    fn outlet(&mut self) {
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
        self.drain(340, 239, 48);
        self.drain(412, 239, 48);
        // Outlet pipe and its cam bank occupy the full solid partition.
        self.rect(320, 256, 160, 32, DARK);
        for (y, metal) in [(259, RUST), (273, TEAL)] {
            self.pipe(320, y, 160, false, metal);
        }
        for x in [335, 463] {
            self.valve(x, 271);
        }
        self.meter(384, 256, self.cell(20, 18).0 != 0x44);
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
