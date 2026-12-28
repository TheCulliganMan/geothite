//! The two approaches to the same log gatehouse. The runner covers just
//! the floor and side carpet, with its woven arrows on the active tiles.

use super::super::super::{
    BEAM, BERRY, BRASS, CEDAR, EAVE, GOLD, IVORY, LIGHT, LINE, LIT, PINE, PORCH, SLATE, STONE,
    Sprite, TRIM, WALL, SNOW, ICE,
};

impl Sprite {
    pub(super) fn ranger_gate(&mut self, east: bool) {
        // Ground weather is authored by this actual map/time, not by
        // entrance orientation. Both gatehouses take real winter snow.
        let gable = if east { 71 } else { 24 };
        let office = 95 - gable;
        self.depth = WALL;
        self.spruce(7, 34);
        self.spruce(88, 36);
        self.rect(3, 40, 90, 82, LINE);
        for y in (40..115).step_by(5) {
            self.courses(4, y, 88, &[CEDAR[3], CEDAR[2], CEDAR[2], CEDAR[1], BEAM]);
            let knot = 10 + (y * 7) % 69;
            self.rect(knot, y + 1, 6, 1, CEDAR[1]);
            self.rect(knot + 1, y + 2, 3, 1, CEDAR[3]);
        }
        self.gate_stones(3, 114, 90, 2);

        // The office sits beyond the solid jamb. Its service counter and
        // divided lights stop short of both lanes of the open porch.
        self.depth = TRIM;
        let counter = if east { 28 } else { 67 };
        for dx in [-16, 1] {
            self.window(counter + dx, 63, 15, 23, false);
        }
        self.courses(counter - 17, 88, 35, &[LINE, IVORY[4], CEDAR[3], CEDAR[1], LINE]);
        for dx in [-14, 12] {
            self.rect(counter + dx, 93, 3, 4, BEAM);
            self.dot(counter + dx + 1, 93, GOLD);
        }
        self.depth = EAVE;
        self.slope(10, 42);
        self.chimney(office);
        self.cross_gable(gable, 0, 42, 22);
        self.headwaters_crest(gable, 29);
        self.fixtures.eave = Some(42);

        // A shallow return roof shades the ranger window. The projecting
        // log ends below the ridge are cut across the grain.
        for dx in -22i32..=22 {
            let rise = (dx.abs() - 16).max(0);
            let x = office + dx;
            self.rect(x, 47 + rise, 1, 12 - rise, LINE);
            let seam = dx.rem_euclid(5);
            let copper = match seam {
                0 => PINE[1],
                1 => PINE[3],
                _ => PINE[2],
            };
            self.rect(x, 48 + rise, 1, 9 - rise, copper);
            self.dot(x,48+rise,if self.snow{SNOW}else{PINE[4]});
            if self.snow {self.rect(x,49+rise,1,(5-rise).max(1),if seam==0{ICE}else{SNOW});}
        }
        self.courses(office-22,57,45,if self.snow{&[LINE,SNOW,ICE,LINE]}else{&[LINE,PINE[4],PINE[1],LINE]});
        for dx in [-17, -8, 0, 8, 17] {
            self.courses(gable + dx - 2, 43, 5, &[LINE, CEDAR[4], CEDAR[2], BEAM, LINE]);
            self.dot(gable + dx, 45, CEDAR[1]);
        }

        self.depth = PORCH;
        self.ranger_passage(east);
        self.gate_stones(if east { 0 } else { 85 }, 60, 11, 7);
        self.courses(1, 96, 94, &[LINE, CEDAR[4], CEDAR[2], CEDAR[1], BEAM, LINE]);
        for x in [1, 81] {
            self.gate_stones(x, 101, 14, 5);
        }
        self.ranger_canoe();
        for (x, y, layers) in [(6, 127, 3), (13, 126, 1), (79, 126, 2), (89, 127, 4)] {
            self.greenery(x, y, layers);
        }
    }

    // Round fieldstones with staggered joints, a warm upper rim and a
    // blue-grey shadow below. One course is five pixels high.
    fn gate_stones(&mut self, x: i32, y: i32, width: i32, courses: i32) {
        self.rect(x, y, width, 5 * courses + 1, LINE);
        for row in 0..courses {
            let top = y + 5 * row + 1;
            let mut left = x + 1;
            while left < x + width - 1 {
                let remaining = x + width - 1 - left;
                let span = if remaining <= 8 {
                    remaining
                } else {
                    (5 + (left + 3 * row) % 5).min(remaining - 4)
                };
                let stone = if (left + row) % 3 == 0 { SLATE } else { STONE };
                self.rect(left, top + 1, span, 2, stone[2]);
                self.rect(left + 1, top, span - 2, 1, stone[3]);
                self.rect(left + 1, top + 3, span - 2, 1, stone[1]);
                self.dot(left, top + 1, stone[4]);
                left += span + 1;
            }
        }
    }

    fn ranger_passage(&mut self, east: bool) {
        // Measure inward from the open side. The recess continues into
        // darkness immediately beyond the second walking square.
        let inward = |u| if east { 95 - u } else { u };
        for u in 0..32 {
            let x = inward(u);
            let band = match u {
                0 | 3 => BEAM,
                1 => CEDAR[4],
                2 => CEDAR[2],
                4..=13 => PINE[2],
                14..=15 => PINE[3],
                16..=28 => PINE[1],
                _ => PINE[0],
            };
            self.rect(x, 64, 1, 32, band);
            for edge in [64, 95] {
                let step = if edge == 64 { 1 } else { -1 };
                self.dot(x, edge, LINE);
                self.dot(x, edge + step, CEDAR[3]);
                self.dot(x, edge + 2 * step, PINE[0]);
                if u % 4 == 2 {
                    self.dot(x, edge + 3 * step, GOLD);
                }
            }
        }
        for y in [72, 88] {
            for dy in -4i32..=4 {
                let tip = 27 - dy.abs();
                self.dot(inward(tip + 1), y + dy, LINE);
                self.dot(inward(tip), y + dy, LIGHT | LIT);
                self.dot(inward(tip - 1), y + dy, GOLD | LIT);
            }
        }
        let jamb = if east { 48 } else { 32 };
        self.rect(jamb, 60, 16, 36, LINE);
        for u in 32..38 {
            let x = inward(u);
            self.rect(x, 65, 1, 30, PINE[0]);
            self.rect(x, 68, 1, 24, 0x14182b);
        }
        self.gate_stones(if east { 47 } else { 38 }, 60, 11, 7);
        let cap = if east { 47 } else { 0 };
        self.courses(cap, 58, 49, &[LINE, CEDAR[4], CEDAR[2], CEDAR[1], BEAM, LINE]);
        for u in [6, 41] {
            let x = inward(u);
            self.rect(x - 4, 47, 9, 13, LINE);
            self.rect(x - 3, 48, 7, 11, CEDAR[1]);
            self.rect(x - 3, 48, 2, 11, CEDAR[3]);
            self.lantern(x, 50);
        }
        // Crossed braces carry the lintel above the runner.
        for d in 0..11 {
            for u in [10 + d, 37 - d] {
                self.courses(inward(u), 54 - d / 2, 1, &[BEAM, CEDAR[4], CEDAR[2], LINE]);
            }
        }
    }

    fn ranger_canoe(&mut self) {
        for x in [30, 65] {
            self.rect(x - 2, 101, 5, 16, LINE);
            self.rect(x - 1, 102, 3, 14, BEAM);
            self.dot(x, 115, BRASS);
        }
        for dx in -27i32..=27 {
            let x = 48 + dx;
            let end = (dx.abs() - 18).max(0);
            let rim = 106 - end * end / 16;
            let keel = 114 - end * end / 8;
            self.rect(x, rim, 1, keel - rim + 1, LINE);
            if keel - rim > 2 {
                self.rect(x, rim + 1, 1, keel - rim - 1, BERRY[1]);
                self.courses(x, rim + 1, 1, &[IVORY[4], BERRY[3], BERRY[2]]);
            }
        }
        for x in [29, 64] {
            self.rect(x, 108, 3, 6, BEAM);
            self.dot(x + 1, 109, GOLD);
        }
    }
}
