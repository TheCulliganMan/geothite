//! Daylight bays, produce and garden stands on the mill-city plans.

use bevy::math::{Quat, Vec3};
use crystal_render_api::timber::Pane;

use super::{
    AQUA, BLUE, CREAM, DARK, Display, GOLD, IRON, MAPLE, OAK, Studio, Suite, TAU, TEAL, WALNUT,
    WINE,
};
use crate::mesh::mothlight::windows;

impl Studio<'_> {
    pub(super) fn back_wall(&mut self, display: Display, x: usize) {
        // Rear 16px for the frame, forward 16px for the work surface.
        if display == Display::Lockers {
            self.block([0., 15., -6.], [32., 30., 16.], WALNUT);
            self.block([0., 30.5, -6.], [32., 1., 18.], MAPLE);
            for i in 0..3 {
                for j in 0..3 {
                    let x = (i - 1) as f32 * 10.4;
                    let y = 5.5 + j as f32 * 9.6;
                    self.block([x, y, 2.5], [9.9, 9., 1.1], TEAL);
                    self.block([x, y + 1.4, 3.15], [5.2, 2.5, 0.24], GOLD);
                    self.block([x, y + 1.4, 3.32], [4.5, 1.8, 0.14], CREAM);
                    self.block([x, y - 1.7, 3.45], [2.8, 0.6, 0.92], IRON);
                }
            }
            return;
        }
        let view = match (display, x) {
            (Display::Glasshouse, 14) => "woodView2x1",
            (Display::Glasshouse, _) => "woodView2x0",
            (Display::MarketWindow, 12) => "cityView2x0",
            _ => "cityView2x1",
        };
        if let Some(opening) = windows::assemble(Pane {
            view,
            width: 2,
            column: 0,
        }) {
            opening.place(
                self.out,
                self.at - Vec3::Z * self.unit * 8.,
                self.unit,
                Quat::IDENTITY,
            );
        }
        if display == Display::Glasshouse {
            let origin = self.at;
            for (dx, column) in [(-8., x), (8., x + 1)] {
                self.at = origin + self.unit * Vec3::new(dx, 0., 8.);
                self.sill(column);
            }
            self.at = origin;
            return;
        }
        self.shop_counter(
            8.,
            15.,
            if display == Display::ParcelWindow {
                BLUE
            } else {
                TEAL
            },
        );
        match (display, x) {
            (Display::ParcelWindow, _) => {
                self.prop(Suite::BenchTools, "box", [-7., 10., 8.], 1., 0.);
                self.prop(Suite::DryGoods, "storeLetters", [7., 10., 8.], 1., 0.);
            }
            (_, 12) => {
                self.prop(Suite::Pantry, "fruit", [-7., 10., 8.], 1.13, 0.);
                self.prop(Suite::Pantry, "pickles", [7., 10., 8.], 1., 0.);
            }
            _ => {
                self.prop(Suite::Florist, "sprouts", [-7., 10., 8.], 1., 0.);
                self.prop(Suite::Stoneware, "kettle", [7., 10., 8.], 1., 0.);
            }
        }
    }

    pub(super) fn sill(&mut self, x: usize) {
        let (plant, height) = match x {
            4 | 16 => ("leaf", 1.14),
            5 | 14 => ("daisy", 1.04),
            6 | 11 => ("sprouts", 1.),
            7 | 15 => ("orchidShelf", 0.86),
            8 | 13 => ("rose", 0.95),
            10 => ("pine", 0.91),
            _ => ("potrose", 0.84),
        };
        self.prop(Suite::ShopFloor, "Table", [0.; 3], 1., 0.);
        self.prop(Suite::Florist, plant, [0., 4.36, 0.], height, 0.);
    }

    pub(super) fn flower_stand(&mut self, flowers: Display) {
        let (back, front) = match flowers {
            Display::Blooms => (["potrose", "potiris"], ["daisy", "rose"]),
            Display::Ferns => (["potleaf", "pine"], ["leaf", "sprouts"]),
            Display::Roses => (["potleaf", "potrose"], ["rose", "rose"]),
            Display::Iris => (["potiris", "potdaisy"], ["orchidShelf", "daisy"]),
            Display::Seedlings => (["pine", "potleaf"], ["sprouts", "leaf"]),
            _ => (["potdaisy", "potagave"], ["sprouts", "leaf"]),
        };
        self.desk(0., -7.8, 31., 15., TEAL);
        // The slatted front row is low enough to see the second tier.
        for x in [-13., 13.] {
            self.block([x, 2., 7.6], [2., 4., 13.], WALNUT);
        }
        for i in 0..5 {
            self.block([0., 4.45, 1.8 + 3. * i as f32], [31., 0.9, 2.66], MAPLE);
        }
        for (i, x) in [-7.6, 7.6].into_iter().enumerate() {
            self.prop(Suite::Florist, back[i], [x, 10., -7.8], 0.94, 0.);
            if flowers == Display::Potting && i == 1 {
                self.prop(Suite::BenchTools, "spade", [x, 4.9, 8.], 1., 0.2);
            } else {
                self.prop(Suite::Florist, front[i], [x, 4.9, 8.], 1.1, 0.12);
            }
            self.block([x, 4.3, 15.24], [4.2, 2.8, 0.28], CREAM);
            self.block([x, 4.35, 15.43], [2.2, 0.64, 0.15], TEAL);
        }
    }

    pub(super) fn produce(&mut self) {
        self.desk(0., -7.6, 31., 15., WINE);
        self.prop(Suite::Pantry, "farmApples", [-7.5, 10., -7.6], 1.08, 0.);
        self.prop(Suite::Provisions, "storeHarvest", [7.5, 10., -7.6], 1., 0.);
        self.crate_of(-7.6, 8., Suite::Pantry, "fruit");
        self.crate_of(7.6, 8., Suite::Florist, "sprouts");
    }

    pub(super) fn grain(&mut self) {
        // The bulk mats immediately south are walkable.
        self.prop(Suite::Pantry, "flourBin", [-7.7, 0., 0.], 0.94, 0.);
        self.crate_of(7.6, 0., Suite::Florist, "wheat");
    }

    pub(super) fn cart(&mut self) {
        // Narrow pushcart parallel to the long aisle. Wheels turn about X.
        for s in [-1., 1.] {
            let edge = 7. * s;
            let point = |i: i32| {
                let a = i as f32 * TAU / 12.;
                [edge, 4.3 + 3.9 * a.cos(), -6. + 3.9 * a.sin()]
            };
            for i in 0..12 {
                self.rod(point(i), point(i + 1), 0.82, IRON);
                if i % 2 == 0 {
                    self.rod(point(i), [edge, 4.3, -6.], 0.53, GOLD);
                }
            }
            self.rod([s * 5., 4., 10.], [s * 5., 10., 15.], 1.1, WALNUT);
            self.block([s * 5., 2.25, 8.5], [1., 4.5, 1.], DARK);
        }
        self.block([0., 4.5, -1.], [12.8, 1.8, 24.], OAK);
        self.block([0., 10., 15.], [11., 1., 1.], GOLD);
        self.prop(Suite::Bakery, "breadRoll", [0., 5.4, -7.], 0.88, 0.);
        self.prop(Suite::Sundries, "sparkling", [0., 5.4, 4.], 0.9, 0.);
    }

    pub(super) fn tea_station(&mut self) {
        // Tuck the handle toward the cutaway and turn the spout into the aisle.
        self.shop_counter(0., 28., BLUE);
        self.runner(0., 0., 28., 27., AQUA);
        self.prop(Suite::Stoneware, "kettle", [0., 10.12, -6.5], 1.36, 0.12);
        self.prop(Suite::Pantry, "farmCups", [0., 10.12, 6.5], 1.19, 0.);
        for x in [-12., 12.] {
            self.block([x, 10.38, 0.], [0.5, 0.54, 26.], GOLD);
        }
    }
}
