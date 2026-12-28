//! Prairie Farm Road. A steel wind pump on a timber trestle, with a
//! field trough and bound straw bales under its tail.

use super::super::{
    BEAM, BERRY, BRASS, CEDAR, COPPER, EAVE, GOLD, ICE, IVORY, LINE, LIT, PORCH, SLATE, SNOW,
    Sprite, TRIM,
};

const SPOKES: [(i32, i32); 16] = [
    (0, -28), (11, -26), (20, -20), (26, -11),
    (28, 0), (26, 11), (20, 20), (11, 26),
    (0, 28), (-11, 26), (-20, 20), (-26, 11),
    (-28, 0), (-26, -11), (-20, -20), (-11, -26),
];

impl Sprite {
    pub(super) fn wind_pump(&mut self, morning: bool) {
        self.depth = TRIM;
        self.brace((14, 88), (36, 31), CEDAR);
        self.brace((57, 88), (36, 31), CEDAR);
        self.brace((20, 71), (51, 71), CEDAR);
        self.brace((27, 55), (45, 55), CEDAR);
        if self.snow {
            // Snow collects on static crossbars, not the moving rotor.
            self.girder((21, 69), (50, 69), SNOW);
            self.girder((28, 53), (44, 53), ICE);
        }
        self.girder((20, 71), (45, 55), LINE);
        self.girder((51, 71), (27, 55), LINE);
        self.girder((14, 88), (51, 71), SLATE[1]);
        self.girder((57, 88), (20, 71), SLATE[1]);
        self.rect(34, 31, 4, 50, LINE);
        self.rect(35, 31, 2, 50, SLATE[4]);
        // A red-and-cream tail and paired horizontal stays behind the sails.
        for y in [26, 32] {
            self.brace((39, y), (81, y - 2), SLATE);
        }
        for x in 69..93 {
            let top = 21 - (x - 69) / 3;
            let height = 2 * (27 - top);
            self.rect(x, top, 1, height, LINE);
            if x > 69 && x < 92 {
                let paint = if (80..85).contains(&x) { IVORY } else { BERRY };
                self.rect(x, top + 1, 1, height - 2, paint[2]);
                self.rect(x, top + 1, 1, height / 2, paint[3]);
                self.dot(x, top + 1, paint[4]);
            }
        }
        self.depth = PORCH;
        for (x, y) in [(57, 71), (73, 71), (65, 55)] {
            self.straw_bale(x, y);
        }
        // Rolled rim and wooden staves. Keep this water visibly contained
        // above the field rather than suggesting a crossing.
        self.rect(4, 79, 39, 12, LINE);
        self.courses(
            5, 80, 37,
            if self.snow { &[SNOW, ICE, COPPER[2], ICE, BEAM] }
            else { &[GOLD, COPPER[1], COPPER[2], ICE, BEAM] },
        );
        self.rect(8, 82, 8, 1, ICE);
        self.rect(19, 82, 3, 1, SNOW);
        for x in (6..41).step_by(5) {
            self.rect(x, 85, 4, 5, CEDAR[2]);
            self.rect(x, 85, 2, 4, CEDAR[3]);
        }
        self.courses(5, 88, 37, &[BEAM, CEDAR[2]]);
        self.rect(29, 75, 8, 3, LINE);
        self.rect(30, 76, 6, 1, SLATE[4]);
        self.rect(29, 78, 2, 4, ICE);
        self.dot(28, 81, SNOW);
        for x in [3, 47, 62, 87, 94] {
            self.greenery(x, 94, 1);
        }
        // Each sixteenth-turn repeats the same blade geometry. Keep only the
        // pixels that change between the static drawing and a moving frame,
        // including the trestle revealed behind the gaps between the sails.
        self.depth = EAVE;
        let bare = self.pixels.clone();
        self.vanes(0);
        let base = self.finish(morning, 0, bare.len());
        for phase in 1..6 {
            self.pixels.copy_from_slice(&bare);
            self.vanes(phase);
            let frame = self.finish(morning, 0, bare.len());
            self.fixtures.rotor.push(
                frame.into_iter().enumerate().filter_map(|(i, rgb)| {
                    (rgb != base[i]).then_some((i as u16, rgb))
                }).collect(),
            );
        }
        self.pixels.copy_from_slice(&bare);
        self.vanes(0);
    }

    fn vanes(&mut self, phase: i32) {
        let hub = (36, 31);
        let (sin, cos) = (phase as f32 * std::f32::consts::TAU / 96.0).sin_cos();
        let spokes = SPOKES.map(|(x, y)| {
            let (x, y) = (x as f32, y as f32);
            ((x * cos - y * sin).round() as i32, (x * sin + y * cos).round() as i32)
        });
        for (i, &(u, v)) in spokes.iter().enumerate() {
            let (x, y) = spokes[(i + 1) % spokes.len()];
            let outer = (hub.0 + u, hub.1 + v);
            let next = (hub.0 + x, hub.1 + y);
            self.girder(hub, outer, LINE);
            self.girder(outer, next, SLATE[1]);
            // Twisted sheet metal, narrow at the inner rim and broad at
            // the tip. The shade turns with the face of each vane.
            let sun = u + v < 0;
            for step in 0..=16 {
                let point = |a: i32, b: i32| {
                    let radius = 11 + step;
                    (hub.0 + a * radius / 28, hub.1 + b * radius / 28)
                };
                let leading = point(u, v);
                let trailing = point((u + 3 * x) / 4, (v + 3 * y) / 4);
                let ink = match step {
                    0 | 16 => LINE,
                    1..=3 => SLATE[2],
                    12..=14 => BERRY[2],
                    _ if sun => SNOW,
                    _ => SLATE[4],
                };
                self.girder(leading, trailing, ink);
                self.dot(leading.0, leading.1, SLATE[1]);
                self.dot(trailing.0, trailing.1, if sun { ICE } else { SLATE[3] });
            }
            self.dot(outer.0, outer.1, BRASS);
        }
        self.motif(
            30,
            25,
            &[
                "    ooooo    ", "  oo+++++oo  ", " o++#####=.o ", " o+##...#=.o ",
                "o+##.ooo.#=.o", "o+#.o+++o#=.o", "o+#.o+#+o#=.o", "o+#.o+++o#=.o",
                "o##=.ooo.==.o", " o##=...==.o ", " o=======..o ", "  oo.....oo  ", "    ooooo    ",
            ],
            [LINE, BEAM, BRASS, GOLD, IVORY[4] | LIT],
        );
    }

    pub(super) fn straw_bale(&mut self, x: i32, y: i32) {
        self.rect(x, y + 2, 19, 17, BEAM);
        self.rect(x + 2, y, 15, 20, BEAM);
        self.rect(x + 1, y + 3, 17, 14, BRASS);
        self.rect(x + 2, y + 1, 15, 11, GOLD);
        for j in [2, 5, 10, 13, 15] {
            self.rect(x + 2 + j % 4, y + j, 8, 1, IVORY[4]);
            self.rect(x + 11, y + j + 1, 6, 1, CEDAR[2]);
        }
        for dx in [4, 13] {
            self.rect(x + dx, y + 1, 2, 17, BEAM);
            self.rect(x + dx, y + 2, 1, 13, CEDAR[3]);
        }
        if self.snow {
            // Keep the bindings and straw visible below the powder cap.
            self.rect(x + 2, y, 15, 2, SNOW);
            self.rect(x + 1, y + 2, 17, 2, ICE);
            for dx in 2..17 {
                self.dot(x + dx, y + 2 + (dx % 4 == 0) as i32, SNOW);
            }
        }
    }
}
