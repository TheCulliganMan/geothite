//! Working counters at Festival Mail, the co-op, Lowertown and Riverside.

use super::{BLUE, CREAM, DARK, Display, GOLD, MAPLE, OAK, RED, Studio, Suite, TEAL, WALNUT, WINE};

impl Studio<'_> {
    pub(super) fn dispatch(&mut self, station: Display, x: usize) {
        let co_op = station == Display::Scales && x == 8;
        self.shop_counter(0., 26., if co_op { TEAL } else { BLUE });
        match station {
            Display::Post => {
                self.runner(-6., 0., 16., 25.6, WINE);
                self.prop(Suite::Library, "letters", [-6., 10.12, 4.], 1.18, -0.2);
                self.prop(Suite::Stationery, "quill", [-6., 10.12, -7.], 1., 0.);
                self.prop(Suite::Stationery, "stamp", [7., 10., 4.], 1., 0.2);
                self.prop(Suite::DryGoods, "storeLetters", [7., 10., -6.], 1., 0.);
            }
            Display::Scales => {
                self.prop(Suite::Merchants, "Balance", [0., 10., -4.], 1.61, 0.);
                if co_op {
                    self.prop(Suite::Florist, "wheat", [-9., 10., 6.], 0.86, -0.36);
                    self.prop(Suite::Stoneware, "bowl", [7., 10., 6.], 1., 0.);
                } else {
                    self.prop(Suite::Stationery, "log", [0., 10., 6.], 0.9, 0.);
                    self.prop(Suite::Stationery, "bell", [11., 10., 6.], 0.74, 0.);
                }
            }
            _ => {
                // Nine sorting slots with sealed letters in alternating cubbies.
                self.block([0., 16.5, -12.], [30., 13., 1.], DARK);
                for y in [10.4, 14.6, 18.8, 23.] {
                    self.block([0., y, -8.], [30., 0.8, 9.], MAPLE);
                }
                for x in [-14.6, -5., 5., 14.6] {
                    self.block([x, 16.6, -8.], [0.74, 13., 8.9], WALNUT);
                }
                for (x, y) in [(-10., 11.), (0., 15.2), (10., 19.4), (-10., 19.4)] {
                    self.block([x, y, -6.6], [7., 0.86, 6.6], CREAM);
                    self.block([x, y, -3.2], [1.7, 1., 0.3], RED);
                }
                self.prop(Suite::BenchTools, "box", [-7., 10., 5.], 1., 0.14);
                self.prop(Suite::Library, "dispatch", [7., 10., 5.], 1., -0.2);
            }
        }
    }

    pub(super) fn haberdashery(&mut self, station: Display) {
        self.shop_counter(0., 26., WINE);
        match station {
            Display::Textiles => {
                self.prop(Suite::Sewing, "spools", [-7., 10., 6.], 1., 0.1);
                self.prop(Suite::Sewing, "thread", [7., 10., 6.], 1., -0.27);
                for (i, dye) in [WINE, GOLD, BLUE, CREAM, TEAL, RED].into_iter().enumerate() {
                    let x = i as f32 * 4.7 - 11.75;
                    let h = if i % 2 == 0 { 10. } else { 12. };
                    self.block([x, 10. + h * 0.5, -6.], [4.3, h, 7.], dye);
                    self.block([x, 14., -6.], [4.39, 1., 7.1], CREAM);
                    self.block([x, 10. + h, -6.], [1.4, 0.62, 3.], WALNUT);
                }
            }
            Display::Weaving => {
                self.runner(0., 0., 25., 25.8, TEAL);
                self.prop(Suite::Sewing, "loom", [0., 10.12, -4.], 1.65, 0.);
                self.prop(Suite::Sewing, "mitten", [0., 10.12, 7.5], 1., 0.13);
            }
            _ => {
                self.prop(Suite::Sewing, "canvas", [-7., 10., -6.], 1., 0.);
                self.prop(Suite::Sewing, "cloth", [7., 10., -6.], 1.12, 0.);
                self.prop(Suite::Library, "sheet", [-6., 10., 5.], 1., -0.17);
                self.prop(Suite::Sewing, "spools", [7., 10., 6.], 1., 0.);
            }
        }
    }

    pub(super) fn outfitter(&mut self, station: Display) {
        match station {
            Display::Packs => {
                self.desk(0., -7.6, 31., 15., TEAL);
                self.prop(Suite::DryGoods, "storeLantern", [-7.5, 10., -7.5], 1.12, 0.);
                self.prop(Suite::DryGoods, "storePack", [7.5, 10., -7.5], 1., 0.);
                self.crate_of(-7.5, 8., Suite::Outfitter, "float");
                self.crate_of(7.5, 8., Suite::Outfitter, "reel");
            }
            Display::Canoe => {
                self.shop_counter(0., 26., TEAL);
                self.runner(0., 0., 27., 25.9, BLUE);
                // An open cedar hull on two trestles. The bow and stern
                // narrow and rise, exposing the ribs and two ash seats.
                for x in [-8., 8.] {
                    self.block([x, 11.32, 0.], [1.9, 2.4, 10.7], WALNUT);
                }
                for i in -7_i32..=7 {
                    let x = i as f32 * 2.;
                    let taper = (x / 14.).powi(2);
                    let beam = 5.2 - 4.5 * taper;
                    let keel = 12.2 + 2.4 * taper;
                    self.block([x, keel, 0.], [2., 1., 2. * beam], OAK);
                    for side in [-1., 1.] {
                        self.block([x, keel + 1.6, beam * side], [2., 3.9, 1.], RED);
                        self.block([x, keel + 3.6, beam * side], [2., 0.63, 1.07], MAPLE);
                    }
                    if i % 2 == 0 {
                        self.block([x, keel + 0.65, 0.], [0.46, 0.39, 2. * beam], MAPLE);
                    }
                    if i.abs() == 3 {
                        self.block([x, keel + 2.67, 0.], [2., 0.53, 2. * beam], CREAM);
                    }
                }
                self.prop(Suite::Outfitter, "paddle", [0., 10.12, 9.], 1., 0.);
            }
            _ => {
                self.prop(Suite::Outfitter, "oars", [-7.9, 0., -7.8], 0.97, 0.);
                self.prop(Suite::Outfitter, "nets", [7.9, 0., -7.8], 0.97, 0.);
                self.crate_of(-7.5, 8., Suite::Outfitter, "boots");
                self.crate_of(7.5, 8., Suite::DryGoods, "storeRolls");
            }
        }
    }
}
