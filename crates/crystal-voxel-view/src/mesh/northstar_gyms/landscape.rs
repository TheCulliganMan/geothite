//! The northern courses have their own silhouettes, anchored in the room's
//! map coordinates so a cropped view never changes a tree or crystal.

use super::fixture::{BRASS, CEDAR, Fixture, WALNUT};

impl Fixture<'_> {
    fn variation(&self) -> f32 {
        let [x, z] = self.at;
        ((x * 13 + z * 7 + x * z * 3) % 11) as f32 / 10.
    }

    pub(super) fn evergreen(&mut self, height: f32) {
        let t = self.variation();
        let h = height * (0.74 + 0.48 * t);
        let center = [7.5 + t, 7.8];
        let moss = [0.033, 0.128, 0.083];
        self.block([0., 16., 0.1, 1.2, 0., 16.], moss);
        self.block([6., 10., 1.2, 6.4, 6., 10.], WALNUT);
        for (bottom, top, width, tip, color) in [
            (0.19, 0.58, 7.4, 2.5, [0.045, 0.245, 0.124]),
            (0.42, 0.79, 6.4, 1.8, [0.085, 0.353, 0.167]),
            (0.63, 1., 4.8, 0.4, [0.16, 0.514, 0.236]),
        ] {
            self.drum(
                center,
                [bottom * h, top * h],
                [width, tip],
                color.map(|v| v * (0.82 + 0.33 * t)),
            );
        }
        // The understory at each foot is the living edge of this tile's art.
        self.inlay([0., 16.], [1.25, 12.], [1.25, 16.], [0., 12., 16., 16.]);
    }

    pub(super) fn birch(&mut self, height: f32) {
        let t = self.variation();
        let h = height * (0.71 + 0.36 * t);
        self.drum([8., 7.], [0.1, h], [3.4, 2.3], [0.93, 0.91, 0.63]);
        for (lift, x) in [(0.19, 5.9), (0.35, 7.4), (0.5, 6.6)] {
            let y = h * lift;
            self.block([x, x + 2.7, y, y + 0.8, 9., 10.3], WALNUT);
        }
        let leaf = [0.49 - 0.21 * t, 0.63 - 0.14 * t, 0.1];
        self.drum([8., 7.], [h * 0.56, h * 0.9], [3., 6.9], [0.17, 0.4, 0.08]);
        self.drum([8., 7.], [h * 0.9, h + 3.], [6.9, 4.], leaf);
        self.inlay([5., 11.], [h + 3.1, 4.], [h + 3.1, 10.], [5., 2., 11., 8.]);
    }

    pub(super) fn coppice(&mut self, cuttable: bool) {
        if cuttable {
            // Preserve the bare sapling and its distinct narrow trunk. Cut
            // replaces the entire source quadrant, including these branches.
            self.block([7., 9., 0.1, 8., 6., 8.], CEDAR);
            self.drum([8., 7.], [6., 9.], [2.7, 4.8], [0.33, 0.46, 0.11]);
            self.drum([8., 7.], [9., 12.], [4.8, 2.2], [0.63, 0.72, 0.19]);
            self.inlay([6.5, 9.5], [12.1, 5.5], [12.1, 8.5], [6., 2., 10., 6.]);
        } else {
            for (at, h) in [([4., 10.], 7.), ([12., 10.], 6.), ([8., 6.], 10.)] {
                self.drum(at, [0.1, h], [4., 2.4], [0.185, 0.42, 0.11]);
            }
            self.inlay([6.4, 9.6], [10.1, 4.4], [10.1, 7.6], [5., 3., 10., 7.]);
        }
    }

    pub(super) fn log_barricade(&mut self) {
        self.block([0., 16., 0.1, 2., 0., 16.], WALNUT);
        for (x, z, h) in [(4., 4., 7.), (12., 4., 6.), (4., 12., 5.), (12., 12., 5.5)] {
            self.drum([x, z], [2., h], [4., 3.8], CEDAR);
            self.inlay(
                [x - 2.8, x + 2.8],
                [h + 0.1, z - 2.8],
                [h + 0.1, z + 2.8],
                [x - 3., z - 3., x + 3., z + 3.],
            );
        }
    }

    pub(super) fn bluff(&mut self, height: f32) {
        let h = height + self.variation() * 3.;
        self.display([0., 16.], [h, 2.], [3., 15.], WALNUT);
        self.block([0., 16., 0.1, 2.6, 0., 16.], CEDAR);
        self.block([0., 16., h - 1., h, 0., 2.], [0.69, 0.28, 0.09]);
        self.drum([10., 11.], [2.6, 7.5], [5., 3.6], CEDAR);
        self.drum([10., 11.], [7.5, 8.6], [3.9, 3.4], [0.82, 0.47, 0.17]);
    }

    pub(super) fn outcrop(&mut self, name: &str, height: f32) {
        let ice = name == "frost";
        let t = self.variation();
        let (base, band, crown) = if ice {
            (
                [0.044, 0.126, 0.335],
                [0.148, 0.495, 0.727],
                [0.52, 0.86, 0.96],
            )
        } else {
            (
                [0.237, 0.066, 0.043],
                [0.72, 0.325, 0.102],
                [0.49, 0.158, 0.081],
            )
        };
        let h = 3.6 + 3.4 * t;
        self.block([0., 16., 0.1, 2.2, 0., 16.], base);
        self.block([0., 16., 2.2, 3., 0., 16.], band);
        self.block([0., 16., 3., h, 0., 16.], crown);
        self.picture([0., 16.], [h + 0.1, 0.], [h + 0.1, 16.]);
        if name == "geode" || ice {
            let (stem, tip) = if ice {
                ([0.19, 0.51, 0.85], [0.81, 0.99, 1.])
            } else {
                ([0.01, 0.48, 0.45], [0.25, 1., 0.89])
            };
            let rise = height * (0.38 + 0.68 * t);
            for (at, r, k) in [
                ([7., 6.], 4.2, 1.),
                ([12., 9.], 3., 0.6),
                ([3., 10.], 2.6, 0.48),
            ] {
                let y = h + rise * k;
                self.drum(at, [h, y], [r, r * 0.85], stem);
                self.drum(at, [y, y + r], [r * 0.85, 0.32], tip);
            }
        } else {
            self.drum([7., 6.], [h, h + 1.], [6., 5.3], band);
            self.drum([7., 6.], [h + 1., h + 2. + t * 4.], [5.3, 3.4], crown);
        }
    }

    pub(super) fn canoe_rack(&mut self) {
        // The four native pieces form one upturned canoe. Keep their gunwales
        // continuous across both the center seam and the crest's two states.
        self.display([0., 16.], [12., 0.], [5.1, 14.], WALNUT);
        self.block([0., 16., 4., 5., 13., 15.], BRASS);
        let x = if self.at[0] % 2 == 0 { 1. } else { 12. };
        self.block([x, x + 3., 0.2, 4., 14., 15.8], CEDAR);
    }
}
