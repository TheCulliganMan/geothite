use super::{
    BLUE, CREAM, DARK, GOLD, IRON, MAPLE, OAK, RED, Studio, Suite, TAU, TEAL, WALNUT, WHITE, WINE,
};

impl Studio<'_> {
    pub(super) fn clock(&mut self) {
        // The dial sits above a recessed case with two weights and a bob.
        self.block([0., 16., -23.], [18., 32., 12.], WALNUT);
        self.block([0., 10., -16.8], [13., 16., 0.6], IRON);
        self.block([0., 2., -22.], [22., 4., 16.], OAK);
        for x in [-8., 8.] {
            self.block([x, 11., -16.], [1.4, 15., 1.5], MAPLE);
            self.block([x, 5., -16.], [1.8, 1., 1.9], GOLD);
            self.block([x / 2., 14., -16.], [0.3, 9., 0.3], GOLD);
            self.block([x / 2., 11., -16.], [1., 4., 1.], MAPLE);
        }
        self.block([0., 13., -15.6], [0.5, 11., 0.5], GOLD);
        self.block([0., 8., -15.5], [3.2, 3.2, 1.], GOLD);
        self.rim([0., 8., -15.], 2., 0.68, MAPLE);
        for (width, y, color) in [
            (20., 18., OAK),
            (19., 19., GOLD),
            (20., 32., OAK),
            (21., 33., MAPLE),
            (15., 34., WALNUT),
        ] {
            self.block([0., y, -22.], [width, 1., 15.], color);
        }
        for i in -6i32..=6 {
            let half = (6.42_f32.powi(2) - (i * i) as f32).sqrt();
            self.block([0., 25.5 + i as f32, -16.], [2. * half, 1., 1.8], CREAM);
        }
        self.rim([0., 25.5, -15.1], 6.35, 0.76, GOLD);
        for i in 0..12 {
            let a = i as f32 * TAU / 12.;
            let at = |r: f32| [a.sin() * r, 25.5 + a.cos() * r, -14.9];
            self.rod(at(5.7), at(if i % 3 == 0 { 4.2 } else { 5. }), 0.53, IRON);
        }
        for tip in [[3.6, 28., -14.5], [-2.3, 27., -14.5]] {
            self.rod([0., 25.5, -14.5], tip, 0.64, DARK);
        }
        self.block([0., 25.5, -14.], [1., 1., 0.8], RED);
        self.desk(0., 8., 28., 19., TEAL);
        self.prop(Suite::Study, "clock", [-7., 10., 6.], 0.73, 0.16);
        self.prop(Suite::BenchTools, "gear", [6., 10., 10.], 0.56, -0.4);
        self.prop(Suite::Library, "paper", [8., 10., 3.], 0.48, -0.17);
        self.stool(0., 22., 12., TEAL);
    }

    pub(super) fn piano(&mut self, w: f32) {
        self.block([0., 10., -8.5], [w, 20., 9.], DARK);
        self.block([0., 14.8, -3.8], [w - 3., 8.3, 1.], WALNUT);
        for (y, h) in [(1.4, 1.4), (10., 0.57), (18.6, 0.42), (20.4, 0.78)] {
            self.block([0., y, -8.], [w + 0.75, h, 10.6], OAK);
        }
        for x in [1. - w / 2., w / 2. - 1.] {
            self.block([x, 5., 2.], [1.4, 10., 1.45], DARK);
            self.block([x, 1.1, 0.], [1.9, 1., 6.7], WALNUT);
            self.block([x, 10., 0.], [1.5, 2.2, 6.6], WALNUT);
        }
        self.block([0., 9., 0.], [w, 1.6, 6.], IRON);
        self.block([0., 8.6, 3.], [w, 0.29, 0.2], GOLD);
        let keys = if w > 30. { 28 } else { 21 };
        let pitch = (w - 4.) / keys as f32;
        for i in 0..keys {
            let x = 2. - w / 2. + (i as f32 + 0.5) * pitch;
            self.block([x, 10.1, 0.], [pitch * 0.92, 0.65, 5.88], WHITE);
            if !matches!(i % 7, 2 | 6) {
                self.block(
                    [x + pitch / 2., 10.78, -1.1],
                    [pitch * 0.58, 0.71, 3.7],
                    IRON,
                );
            }
        }
        for x in [-1.2, 0., 1.2] {
            self.block([x, 0.8, -2.3], [0.7, 0.7, 3.8], GOLD);
        }
        self.block([0., 11.8, -2.], [13., 0.58, 2.5], GOLD);
        for x in [-2.8, 2.8] {
            self.block([x, 15., -2.45], [5.45, 6., 0.42], CREAM);
            for i in 0..4 {
                let y = 16.6 - i as f32;
                self.block([x, y, -2.2], [4.5, 0.13, 0.2], WALNUT);
                self.block([x + (i % 3) as f32 - 1., y, -2.14], [0.72, 0.53, 0.2], IRON);
            }
        }
        self.prop(Suite::Study, "lamp", [4. - w / 2., 20.8, -8.], 0.55, -0.2);
        self.stool(0., 10., 0.55 * w, WINE);
        if w > 30. {
            self.prop(Suite::Florist, "potleaf", [-26., 0., -6.], 0.7, 0.);
            self.prop(Suite::Library, "mixedBooks", [25., 0., -6.], 0.75, 0.);
        }
    }

    pub(super) fn bicycle(&mut self) {
        self.desk(-23., -4., 14., 21., BLUE);
        self.prop(Suite::BenchTools, "gear", [-23., 10., -6.], 0.64, 0.);
        self.prop(Suite::BenchTools, "mallet", [-23., 10., 2.], 0.6, 0.);
        for x in [-4., 19.] {
            self.rim([x, 7., 1.], 6.4, 1.1, IRON);
            self.rim([x, 7., 1.2], 5.64, 0.3, CREAM);
            for i in 0..10 {
                let a = i as f32 * TAU / 10.;
                self.rod(
                    [x, 7., 1.],
                    [x + 5.7 * a.sin(), 7. + 5.7 * a.cos(), 1.],
                    0.19,
                    MAPLE,
                );
            }
            self.block([x, 7., 1.], [1.2, 1.2, 2.3], GOLD);
            self.block([x, 0.45, 1.], [6., 0.9, 5.], WALNUT);
        }
        for (a, b) in [
            ([-4., 7.], [6., 6.]),
            ([-4., 7.], [3., 14.]),
            ([3., 14.], [6., 6.]),
            ([3., 14.], [14., 14.]),
            ([6., 6.], [14., 14.]),
            ([13., 17.], [19., 7.]),
        ] {
            self.rod([a[0], a[1], 2.], [b[0], b[1], 2.], 0.95, RED);
        }
        self.block([3., 15., 2.], [5., 1.4, 3.], IRON);
        self.block([13., 17., 2.], [1., 1., 8.], CREAM);
        self.rim([6., 6., 3.], 1.8, 0.55, GOLD);
        self.prop(Suite::Cabinetry, "travelChest", [23., 0., -8.], 0.76, 0.);
    }

    pub(super) fn railway(&mut self) {
        self.desk(0., -1., 58., 23., BLUE);
        self.block([0., 10.1, -2.], [55., 0.2, 20.], TEAL);
        for x in -13..=13 {
            self.block([2. * x as f32, 10.35, 4.], [1., 0.35, 5.], WALNUT);
        }
        for z in [2.5, 5.5] {
            self.block([0., 10.65, z], [54., 0.38, 0.39], IRON);
        }
        self.prop(Suite::Fairday, "train", [0., 10.85, 4.], 1.12, 0.);
        self.prop(Suite::FieldKit, "house", [-17., 10.3, -6.], 0.85, 0.25);
        for x in [13., 19., 23.] {
            self.prop(Suite::Florist, "pine", [x, 10.3, -6.], 0.52, 0.);
        }
        self.stool(-3., 12., 13., WINE);
    }
}
