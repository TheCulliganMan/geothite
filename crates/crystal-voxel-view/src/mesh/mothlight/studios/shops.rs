//! Small shop islands. Coordinates are model pixels relative to the center
//! of an occupied plot. Leave the surrounding crosswalks completely open.

use std::f32::consts::FRAC_PI_2;

use crystal_render_api::timber::storefront::Display;

use super::{
    AQUA, BLUE, CREAM, DARK, GOLD, IRON, MAPLE, OAK, Paint, RED, Studio, Suite, TAU, TEAL, WALNUT,
    WHITE, WINE,
};

#[path = "counters.rs"]
mod counters;
#[path = "markets.rs"]
mod markets;
#[path = "trades.rs"]
mod trades;

impl Studio<'_> {
    pub(super) fn display(&mut self, display: Display, [x, y]: [usize; 2]) {
        use Display::{
            Barrow, Blooms, Boots, Breakfast, Bulk, Cakes, Canoe, Coffee, EastShelf, Ferns,
            Glasshouse, Grain, Iris, Jam, Kettle, Lemonade, Loaves, Lockers, Lunch, MarketWindow,
            Orchard, Packs, ParcelWindow, Parcels, Picnic, Post, Potting, Rolls, Roses, Scales,
            Seedlings, Shortcake, Sill, Sketchbook, Soup, Supper, Tailor, Textiles, Weaving,
            Workshop,
        };
        match display {
            Coffee | Sketchbook | Breakfast | Lunch | Supper => self.lunch_counter(display),
            Loaves | Cakes | Rolls => self.pastry_case(display),
            Roses | Iris | Seedlings | Blooms | Ferns | Potting => self.flower_stand(display),
            Sill => self.sill(x),
            Glasshouse | Lockers | MarketWindow | ParcelWindow => self.back_wall(display, x),
            Orchard => self.produce(),
            Barrow => self.cart(),
            Grain => self.grain(),
            Bulk => {
                self.prop(Suite::Pantry, "flourBin", [0., 0., -7.8], 0.96, 0.);
                self.prop(Suite::Pantry, "farmPail", [0., 0., 7.6], 1.22, -0.24);
            }
            Display::Stove => {
                self.prop(Suite::Kiln, "stove", [0.; 3], 1., -FRAC_PI_2);
                self.prop(
                    Suite::Stoneware,
                    "kettle",
                    [-0.93, 11.31, 3.78],
                    0.62,
                    FRAC_PI_2,
                );
            }
            Display::PottingShelf => {
                self.prop(Suite::Cabinetry, "sideboard", [0.; 3], 1., -FRAC_PI_2);
                if y == 4 {
                    self.prop(Suite::BenchTools, "spade", [0., 10.1, 0.], 1., -FRAC_PI_2);
                } else {
                    self.prop(Suite::Stoneware, "kettle", [0., 10.1, 0.], 1., -FRAC_PI_2);
                }
            }
            EastShelf => {
                let (kit, name) = match y {
                    3 => (Suite::Pantry, "fruit"),
                    4 => (Suite::Florist, "sprouts"),
                    5 => (Suite::Pantry, "pickles"),
                    _ => (Suite::Sundries, "tea"),
                };
                self.prop(Suite::Cabinetry, "sideboard", [0.; 3], 1., -FRAC_PI_2);
                self.prop(kit, name, [0., 10.1, 0.], 1., -FRAC_PI_2);
            }
            Workshop => {
                self.prop(
                    Suite::BenchTools,
                    "toolsTable",
                    [7.7, 0., -7.8],
                    0.96,
                    -FRAC_PI_2,
                );
                self.prop(
                    Suite::Cabinetry,
                    "travelChest",
                    [7.7, 0., 7.8],
                    0.96,
                    -FRAC_PI_2,
                );
                self.prop(Suite::ShopFloor, "Bin", [-7.7, 0., 0.], 0.96, 0.);
                self.prop(Suite::BenchTools, "gear", [-7.7, 4.19, 0.], 0.89, -0.35);
            }
            Kettle => self.tea_station(),
            Picnic => {
                self.desk(0., -7., 30., 15., TEAL);
                self.prop(Suite::Pantry, "bread", [-7., 10., -7.], 1.1, 0.27);
                self.prop(Suite::Pantry, "pie", [7., 10., -7.], 1.15, -0.17);
                self.crate_of(-7.7, 8., Suite::Bakery, "cheese");
                self.crate_of(7.7, 8., Suite::Pantry, "pickles");
            }
            Jam | Lemonade | Shortcake | Soup => self.fair_food(display),
            Post | Scales | Parcels => self.dispatch(display, x),
            Textiles | Tailor | Weaving => self.haberdashery(display),
            Packs | Canoe | Boots => self.outfitter(display),
        }
    }

    // Three joined panels and a continuous lip. The top surface is y=10.
    fn shop_counter(&mut self, z: f32, depth: f32, paint: Paint) {
        self.block([0., 0.7, z], [31.4, 1.4, depth - 2.], DARK);
        self.block([0., 5., z], [31.94, 7.8, depth - 1.4], WALNUT);
        for side in [-1., 1.] {
            let face = z + side * (depth / 2. - 0.6);
            for x in [-10., 0., 10.] {
                self.block([x, 5., face], [9.4, 6.3, 0.32], paint);
                self.block([x, 5., face + side * 0.18], [8.2, 4.8, 0.12], DARK);
                self.block([x, 5., face + side * 0.32], [7.9, 4.5, 0.21], paint);
                self.block([x, 6.1, face + side * 0.5], [2.2, 0.55, 0.43], GOLD);
            }
        }
        self.block([0., 8.8, z], [31.98, 0.62, depth - 0.5], GOLD);
        self.block([0., 9.55, z], [32., 0.9, depth], OAK);
        for i in 0..4 {
            self.block(
                [0., 9.96, z + (i as f32 - 1.5) * depth / 4.],
                [31.94, 0.08, depth / 4. - 0.11],
                MAPLE,
            );
        }
    }

    fn runner(&mut self, x: f32, z: f32, w: f32, d: f32, color: Paint) {
        self.block([x, 10.06, z], [w, 0.12, d], color);
        for side in [-1., 1.] {
            for inset in [0.7, 1.6] {
                self.block(
                    [x + side * (w / 2. - inset), 10.15, z],
                    [0.32, 0.08, d],
                    CREAM,
                );
            }
        }
    }

    fn crate_of(&mut self, x: f32, z: f32, kit: Suite, name: &str) {
        self.block([x, 1.2, z], [14.8, 2.4, 13.8], WALNUT);
        for sign in [-1., 1.] {
            for h in [1.5, 3.7] {
                self.block([x, h, z + sign * 6.9], [15., 1.84, 0.64], MAPLE);
                self.block([x + sign * 7., h, z], [0.6, 1.84, 13.4], OAK);
            }
            for end in [-1., 1.] {
                self.block([x + 6.8 * sign, 2.6, z + end * 6.37], [1., 5.2, 1.], WALNUT);
            }
        }
        self.prop(kit, name, [x, 2.4, z], 0.95, 0.);
        self.block([x, 3., z + 7.4], [4.9, 2.3, 0.16], CREAM);
        self.block([x, 3., z + 7.53], [2.7, 0.47, 0.13], WINE);
    }
}
