//! St. Paul counters. Each 32px section joins the next at both ends.
//! The front half of the bar is reserved for the stool and foot rail.

use super::{
    BLUE, CREAM, DARK, Display, GOLD, IRON, MAPLE, OAK, Paint, RED, Studio, Suite, TAU, TEAL,
    WALNUT, WHITE, WINE,
};

const PLUM: Paint = [0.324, 0.093, 0.298];
const HONEY: Paint = [0.89, 0.37, 0.076];

impl Studio<'_> {
    pub(super) fn lunch_counter(&mut self, service: Display) {
        use Display::{Breakfast, Coffee, Lunch, Sketchbook};
        let cafe = matches!(service, Coffee | Sketchbook | Breakfast);
        let enamel = if cafe { PLUM } else { TEAL };
        self.shop_counter(-6.5, 18., enamel);
        for x in [-13., 13.] {
            self.rod([x, 2., 1.], [x, 3.5, 4.], 0.73, WALNUT);
        }
        self.block([0., 3.5, 4.], [32., 0.69, 0.69], GOLD);
        // A turned seat on four splayed legs. Keep the stool on the
        // southern shelf square and clear of the customer's approach.
        for dx in [-1., 1.] {
            for dz in [-1., 1.] {
                self.rod(
                    [-6. + dx * 4., 0., 10. + dz * 4.],
                    [-6. + dx * 2.6, 6., 10. + dz * 2.6],
                    0.92,
                    WALNUT,
                );
            }
        }
        for (y, r, paint) in [
            (5.6, 5.1, OAK),
            (6.3, 5., GOLD),
            (7., 4.86, enamel),
            (7.5, 4.35, enamel),
        ] {
            for i in -4..=4 {
                let z = i as f32;
                let width = 2. * (r * r - z * z).sqrt();
                self.block([-6., y, 10. + z], [width, 0.75, 1.], paint);
            }
        }
        self.runner(-6., -6.5, 15., 17.6, if cafe { BLUE } else { WINE });
        match service {
            Sketchbook => {
                self.prop(Suite::Library, "book", [-6., 10.13, -5.7], 1., 0.14);
                self.prop(Suite::Stoneware, "brushes", [7.6, 10., -10.], 0.83, -0.24);
                self.prop(Suite::Stoneware, "paint", [7., 10., -2.4], 0.69, 0.24);
            }
            Coffee => {
                self.prop(Suite::Stoneware, "cup", [-6., 10.13, -5.], 1., -0.25);
                self.prop(Suite::Stoneware, "teapot", [7., 10., -9.], 1.08, 0.18);
            }
            Breakfast => {
                self.prop(Suite::Pantry, "waffle", [-6., 10.13, -6.], 1., 0.14);
                self.prop(Suite::Stoneware, "mug", [6., 10., -4.5], 1., -0.2);
                self.prop(Suite::Florist, "daisy", [11., 10., -11.5], 0.8, 0.);
            }
            Lunch => {
                self.prop(Suite::Stoneware, "bowl", [-6., 10.13, -5.], 1., 0.);
                self.prop(Suite::Bakery, "breadRoll", [8., 10., -8.], 0.95, 0.);
            }
            _ => {
                self.prop(Suite::Bakery, "cheese", [-6., 10.13, -5.], 0.93, 0.);
                self.prop(Suite::Sundries, "soda", [8., 10., -8.], 1., 0.);
            }
        }
    }

    pub(super) fn pastry_case(&mut self, selection: Display) {
        self.shop_counter(0., 30., WINE);
        // Dark cooling trays, a raised back tier, gilt rail and label tabs.
        self.block([0., 10.2, 7.], [30., 0.4, 13.], IRON);
        self.block([0., 10.48, 7.], [29., 0.16, 12.], CREAM);
        self.block([0., 11.65, -7.1], [31.6, 3.3, 14.], WALNUT);
        self.block([0., 13.5, -7.1], [31.8, 0.4, 14.], HONEY);
        self.block([0., 13.8, -7.1], [30., 0.2, 13.], CREAM);
        for x in [-14.8, 14.8] {
            self.block([x, 12., 14.], [0.58, 4., 0.58], GOLD);
        }
        self.block([0., 14., 14.], [32., 0.46, 0.46], GOLD);
        for x in [-8., 8.] {
            self.block([x, 11.7, 14.1], [5.6, 2.45, 0.32], WHITE);
            self.block([x, 11.7, 14.3], [3.2, 0.45, 0.2], WINE);
        }
        match selection {
            Display::Rolls => {
                self.prop(Suite::Bakery, "breadRoll", [-7., 13.9, -7.], 1., 0.08);
                self.prop(Suite::Pantry, "bread", [7., 13.9, -7.], 1., -0.09);
                for x in [-10.5, -3.5, 3.5, 10.5] {
                    for z in [4., 10.] {
                        self.bun(x, z);
                    }
                }
            }
            Display::Loaves => {
                self.prop(Suite::Provisions, "storeBread", [-7., 13.9, -7.], 1., 0.);
                self.prop(Suite::Florist, "wheat", [8., 13.9, -7.], 1.13, 0.);
                self.prop(Suite::Pantry, "bread", [-7., 10.56, 7.], 1., 0.08);
                self.prop(Suite::Bakery, "toast", [7., 10.56, 7.], 1., -0.1);
            }
            _ => {
                self.prop(Suite::Pantry, "layer", [-7., 13.9, -7.], 1., 0.25);
                self.prop(
                    Suite::Provisions,
                    "storePreserves",
                    [7., 13.9, -7.],
                    0.9,
                    0.,
                );
                self.prop(Suite::Pantry, "pie", [-7., 10.56, 7.], 1., 0.);
                self.prop(Suite::Bakery, "berries", [7., 10.56, 7.], 1., -0.12);
            }
        }
    }

    fn bun(&mut self, x: f32, z: f32) {
        self.block([x, 11.22, z], [5.3, 1.32, 4.6], OAK);
        self.block([x, 12.06, z], [4.77, 0.7, 4.27], HONEY);
        let icing = |i: i32| {
            let a = i as f32 * TAU / 8.;
            let r = 0.18 + 0.133 * i as f32;
            [x + a.cos() * r, 12.47, z + a.sin() * r]
        };
        for i in 0..13 {
            self.rod(icing(i), icing(i + 1), 0.32, CREAM);
        }
    }

    pub(super) fn fair_food(&mut self, selection: Display) {
        if selection == Display::Soup {
            self.shop_counter(0., 29., TEAL);
            self.block([-7., 10.9, -5.], [13., 1.8, 13.], IRON);
            self.block([-7., 11.8, -5.], [11.2, 0.4, 11.2], GOLD);
            self.prop(Suite::Stoneware, "crock", [-7., 12., -5.], 1.18, 0.);
            self.prop(Suite::Bakery, "breadRoll", [-7., 10., 7.], 0.88, 0.);
            self.prop(Suite::Stoneware, "bowl", [7., 10., 5.], 1., 0.);
            self.prop(Suite::Pantry, "farmCups", [7., 10., -7.], 1., 0.);
            return;
        }
        self.shop_counter(0., 28., RED);
        // Red and cream ticking turns over the front edge of the stand.
        for i in -4..4 {
            let ink = if i % 2 == 0 { WINE } else { CREAM };
            let x = i as f32 * 4. + 2.;
            self.block([x, 10.12, 0.], [3.99, 0.24, 28.], ink);
            self.block([x, 8.8, 14.1], [3.99, 2.8, 0.24], ink);
        }
        match selection {
            Display::Jam => {
                for x in [-7., 7.] {
                    self.prop(Suite::Provisions, "storePreserves", [x, 10.24, -7.], 1., 0.);
                    self.prop(Suite::Bakery, "berries", [x, 10.24, 6.], 0.96, 0.);
                }
            }
            Display::Lemonade => {
                self.prop(Suite::Stoneware, "pitcher", [-7., 10.24, -6.], 1.42, 0.);
                self.prop(Suite::Pantry, "fruit", [8., 10.24, -5.5], 1.15, 0.);
                self.prop(Suite::Pantry, "farmCups", [0., 10.24, 7.], 1.12, 0.);
            }
            _ => {
                self.prop(Suite::Pantry, "layer", [0., 10.24, -6.], 1.22, 0.16);
                self.prop(Suite::Pantry, "pie", [-7.2, 10.24, 7.], 1., 0.12);
                self.prop(Suite::Bakery, "breadRoll", [7.2, 10.24, 7.], 0.95, 0.);
            }
        }
    }
}
