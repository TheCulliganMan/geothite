use super::{AQUA, BLUE, CREAM, DARK, GOLD, MAPLE, OAK, RED, Studio, Suite, TEAL, WALNUT, WINE};

impl Studio<'_> {
    fn patchwork(&mut self, z: f32, height: f32) {
        let colors = [TEAL, CREAM, RED, BLUE, GOLD, AQUA];
        self.block([0., height, z], [22., 0.22, 13.], WINE);
        for i in 0..10 {
            for j in 0..6 {
                let x = i as f32 * 2. - 9.;
                let shade = colors[[0, 1, 2, 4, 1, 0, 5, 1, 3, 2][(i + j * 2) % 10]];
                self.block(
                    [x, height + 0.13, z + j as f32 * 2. - 5.],
                    [2., 0.12, 2.],
                    shade,
                );
            }
            self.block(
                [i as f32 * 2. - 9., height - 1.6, z + 6.5],
                [2., 3.6, 0.28],
                colors[[0, 1, 3, 2, 4][i % 5]],
            );
        }
        self.block([0., height - 3.4, z + 6.5], [20., 0.55, 0.32], WINE);
    }

    pub(super) fn quilt(&mut self) {
        self.desk(0., -2., 30., 23., WINE);
        self.patchwork(3., 10.22);
        self.prop(Suite::Sewing, "thread", [-10., 10., -8.], 0.53, 0.);
        self.prop(Suite::Sewing, "cloth", [9., 10., -8.5], 0.68, 0.);
        self.rod([-4., 10.23, -10.], [3., 10.23, -6.], 0.57, WALNUT);
        self.rod([-2., 10.23, -6.], [3., 10.23, -10.], 0.55, GOLD);
        self.stool(5., 12.3, 9., TEAL);
    }

    pub(super) fn loom(&mut self) {
        for x in [-14., 14.] {
            self.block([x, 0.85, -2.], [2.6, 1.7, 24.], WALNUT);
            self.block([x, 11., -7.], [1.7, 22., 2.], OAK);
            self.block([x, 5.5, 5.], [1.7, 11., 2.], OAK);
            self.rod([x, 2., 7.], [x, 16., -7.], 1.28, MAPLE);
            self.block([x, 21., -7.], [2.3, 1., 2.4], GOLD);
        }
        self.block([0., 20., -7.], [30., 2., 2.], OAK);
        self.block([0., 9., 4.], [30., 2., 2.], WALNUT);
        for i in 0..36 {
            let x = i as f32 * 0.64 - 11.2;
            self.rod(
                [x, 20.9, -6.5],
                [x, 9.9, 2.],
                0.24,
                if i % 5 == 0 { AQUA } else { CREAM },
            );
        }
        self.block([0., 15., -1.], [29., 1., 1.2], MAPLE);
        self.block([0., 9., 0.], [26., 1.9, 13.], WALNUT);
        self.patchwork(0., 10.13);
        self.prop(Suite::Sewing, "thread", [0., 10.5, 1.], 0.45, -0.68);
        self.stool(0., 11.8, 15., TEAL);
        self.desk(-23., -3., 14., 20., TEAL);
        self.prop(Suite::Sewing, "cloth", [-23., 10., -4.], 0.8, 0.);
        self.desk(23., -3., 14., 20., BLUE);
        self.prop(Suite::Sewing, "thread", [22., 10., 1.], 0.6, 0.);
        self.prop(Suite::Sewing, "thread", [25., 10., -7.], 0.43, 0.);
        self.block([-23., 2., 10.], [11., 4., 6.], DARK);
        self.block([-23., 4.3, 10.], [11.5, 1., 6.5], MAPLE);
    }
}
