//! Bread ovens, the cooling table and the community supper line.
use super::shore_bakery::{pie, preserve};
use super::trade_walls::{paint, prop, turned};
use super::{Kit, Paint};
use crate::mesh::housewares::Suite::{self, Bakery, Breadpan, Cabinetry, Cookbooks, Kitchen, Pantry, Stoneware};

const CHERRY: Paint = [0.61, 0.025, 0.048];
const BERRY: Paint = [0.088, 0.028, 0.215];
const CREAM: Paint = [0.98, 0.84, 0.56];
const BUTTER: Paint = [0.98, 0.56, 0.14];
const MAPLE: Paint = [0.53, 0.189, 0.052];
const WALNUT: Paint = [0.16, 0.044, 0.021];
const IRON: Paint = [0.031, 0.045, 0.066];
const TEAL: Paint = [0.018, 0.196, 0.189];

fn oven(k: &mut Kit<'_>) {
    paint(k, |k| {
        k.block([0.4, 31.6, 0.1, 29.6, 0.5, 18.], WALNUT);
        for row in 0..9 {
            let y = 1. + row as f32 * 3.15;
            for j in 0..5 {
                let x = j as f32 * 7.9 - (row % 2) as f32 * 3.95;
                let color = [[0.48, 0.082, 0.032], [0.63, 0.14, 0.051], [0.39, 0.056, 0.032]];
                k.block([x.max(0.5), (x + 7.6).min(31.5), y, y + 2.92, 18., 18.9], color[(row + j) % 3]);
                if x + 7.9 >= 31.5 { break; }
            }
        }
        k.block([0., 32., 0., 6., 17., 25.], TEAL);
        k.block([0., 32., 6., 7.5, 17., 27.], IRON);
        k.block([0.6, 31.4, 6.2, 6.8, 27., 27.3], BUTTER);
        k.block([0., 32., 28., 30., 0., 21.], WALNUT);
        k.block([0., 32., 29.7, 31., 0., 21.5], MAPLE);
        k.block([6., 26., 7.5, 14., 18.95, 19.4], IRON);
        for j in 0..16 {
            let a = std::f32::consts::PI * j as f32 / 16.;
            let b = std::f32::consts::PI * (j + 1) as f32 / 16.;
            let p = |t: f32, r: f32, z: f32| [16. + r * t.cos(), 14. + r * t.sin(), z];
            k.face([p(a, 0., 19.4), p(a, 10.2, 19.4), p(b, 10.2, 19.4), p(b, 0., 19.4)], IRON);
            let c = if j % 2 == 0 { CREAM } else { BUTTER };
            k.face([p(a, 10., 21.), p(a, 13., 21.), p(b, 13., 21.), p(b, 10., 21.)], c);
            k.face([p(a, 13., 21.), p(a, 13., 18.5), p(b, 13., 18.5), p(b, 13., 21.)], MAPLE);
        }
        for x in [3., 26.] {
            k.block([x, x + 3., 7.5, 14., 18.7, 21.], BUTTER);
            k.block([x - 0.4, x + 3.4, 13., 14., 18.6, 21.5], CREAM);
        }
    });
    prop(k, Suite::Hearth, "Coals", [16., 5.1, 18.4], 1.08);
}

fn bench(k: &mut Kit<'_>, width: f32, base: Paint) {
    paint(k, |k| {
        k.block([2., width - 2., 0.1, 2., 3., 28.], WALNUT);
        k.block([1., width - 1., 1.8, 10., 2., 29.], base);
        for n in 0..(width as usize / 16) {
            let x = 8. + 16. * n as f32;
            k.block([x - 6.6, x + 6.6, 2.6, 9.4, 29., 29.5], WALNUT);
            k.block([x - 6., x + 6., 3.2, 8.8, 29.5, 29.8], base);
            k.block([x - 1.8, x + 1.8, 6.8, 7.6, 29.8, 30.6], BUTTER);
        }
        k.block([0.5, width - 0.5, 9.8, 11.1, 1., 30.], MAPLE);
        k.block([0.2, width - 0.2, 11.1, 12., 0.6, 30.5], CREAM);
    });
}

fn cooling_table(k: &mut Kit<'_>) {
    bench(k, 64., CHERRY);
    paint(k, |k| {
        for i in 0..14 {
            let x = 4. + 4. * i as f32;
            for j in 0..7 {
                let z = 2.5 + 4. * j as f32;
                let c = [CREAM, [0.92, 0.32, 0.21], CHERRY][i % 2 + j % 2];
                k.face([[x, 12.1, z], [x, 12.1, z + 4.], [x + 4., 12.1, z + 4.], [x + 4., 12.1, z]], c);
            }
            let c = if i % 2 == 0 { CREAM } else { CHERRY };
            k.block([x, x + 4., 7.5, 12.12, 30.5, 30.85], c);
        }
        for (x, y, r, fruit) in [(12., 12.1, 7.9, BERRY), (32., 15., 9.4, CHERRY), (52., 12.1, 7.9, [0.8, 0.21, 0.022])] {
            if y > 13. {
                k.ring([x, 16.], &[(6., 12.1, TEAL), (2., 12.7, BUTTER), (2., 14., TEAL), (9., 14.6, CREAM), (9., y, CREAM), (0., y, CREAM)]);
            }
            pie(k, x, y, 16., r, fruit);
        }
    });
}

// The striped hood is on the solid rear bread station. The front edge
// stays open along the scripted read position at (16, 4).
fn bread_counter(k: &mut Kit<'_>) {
    bench(k, 64., TEAL);
    paint(k, |k| {
        k.block([1., 63., 12., 29., 1., 3.], WALNUT);
        k.block([1., 63., 17.8, 19., 3., 12.], MAPLE);
        k.block([1., 63., 18.2, 18.75, 12., 12.5], BUTTER);
        for x in [1., 61.] {
            k.block([x, x + 2., 12., 32., 2., 5.], MAPLE);
            k.block([x, x + 2., 26., 29., 5., 15.], WALNUT);
        }
        for i in 0..14 {
            let x = 0.5 + 4.5 * i as f32;
            let c = if i % 2 == 0 { CHERRY } else { CREAM };
            k.face([[x, 33., 0.], [x, 28., 16.], [x + 4.5, 28., 16.], [x + 4.5, 33., 0.]], c);
            k.block([x, x + 4.5, 25.5, 28.1, 15.3, 16.], c);
            k.block([x + 0.55, x + 3.95, 24.6, 25.5, 15.3, 16.], c);
        }
        for i in 0..9 {
            preserve(k, 8. + 6. * i as f32, 19., 8., [CHERRY, BERRY, TEAL][i % 3]);
        }
    });
    prop(k, Breadpan, "HotRolls", [16., 11.88, 20.], 1.);
    turned(k, Pantry, "bread", [38., 11.88, 19.], -0.25, 1.36);
    prop(k, Bakery, "breadRoll", [54., 11.88, 19.], 1.);
}

fn tea(k: &mut Kit<'_>) {
    prop(k, Suite::Pressroom, "PressTable", [16., 0., 16.], 0.94);
    turned(k, Stoneware, "teapot", [10., 9.65, 11.], 0.31, 1.08);
    prop(k, Stoneware, "cup", [23., 9.65, 13.], 0.94);
    prop(k, Stoneware, "cup", [8., 9.65, 22.], 0.87);
    paint(k, |k| pie(k, 20., 9.81, 22.5, 4.85, CHERRY));
}

pub(super) fn bakery(k: &mut Kit<'_>, index: usize) {
    match index {
        0 => oven(k),
        1 => {
            prop(k, Kitchen, "Crockery", [8., 0., 8.], 1.);
            prop(k, Cabinetry, "Hutch", [24., 0., 8.], 1.);
        }
        2 => prop(k, Suite::Hearth, "Chandelier", [16., 0., 8.], 1.),
        3 => cooling_table(k),
        4 => tea(k),
        5 => {
            bench(k, 32., MAPLE);
            turned(k, Cookbooks, "Cookbook", [11., 11.9, 20.], -0.29, 1.13);
            prop(k, Cookbooks, "Sifter", [23., 11.9, 9.], 1.18);
            prop(k, Stoneware, "bowl", [9., 11.9, 8.], 1.18);
        }
        6 => bread_counter(k),
        7 => {
            bench(k, 32., TEAL);
            prop(k, Bakery, "berries", [9., 11.9, 16.], 1.25);
            prop(k, Pantry, "layer", [23., 11.9, 15.], 1.13);
        }
        _ => {
            bench(k, 32., TEAL);
            prop(k, Suite::Stationery, "keyboard", [10., 11.9, 15.], 1.19);
            prop(k, Suite::Stationery, "bell", [24., 11.9, 21.], 0.93);
        }
    }
}

pub(super) fn kitchen(k: &mut Kit<'_>, index: usize) {
    match index {
        0 => {
            prop(k, Kitchen, "Icebox", [8., 0., 10.], 1.);
            prop(k, Kitchen, "Crockery", [24., 0., 10.], 1.);
        }
        1 => {
            prop(k, Suite::Galley, "Kitchen", [16., 0., 18.], 1.);
            turned(k, Stoneware, "kettle", [4.2, 13.49, 16.9], 0.31, 0.87);
        }
        2 => prop(k, Suite::Hearth, "Chandelier", [16., 0., 10.], 1.),
        3 => hotdish(k),
        4 => {
            bench(k, 32., TEAL);
            prop(k, Kitchen, "CornPot", [11., 11.89, 16.], 1.);
            prop(k, Stoneware, "bowl", [24., 11.89, 16.], 1.);
        }
        5 => {
            prop(k, Kitchen, "Washstand", [8., 0., 10.], 1.);
            prop(k, Kitchen, "Crockery", [24., 0., 10.], 1.);
            prop(k, Cookbooks, "Recipes", [48., 0., 10.], 1.);
        }
        6 => {
            bench(k, 32., TEAL);
            prop(k, Pantry, "pickles", [8., 11.9, 13.], 1.17);
            prop(k, Pantry, "fruit", [23., 11.9, 18.], 1.22);
        }
        7 => {
            bench(k, 32., TEAL);
            prop(k, Breadpan, "HotRolls", [16., 11.9, 14.], 1.11);
        }
        _ => {
            for x in [16., 48.] {
                prop(k, Suite::Pressroom, "PressTable", [x, 0., 16.], 1.);
                for dx in [-7., 7.] {
                    prop(k, Stoneware, "bowl", [x + dx, 10.26, 20.], 0.99);
                    prop(k, Stoneware, "mug", [x + dx, 10.26, 9.], 0.84);
                }
            }
        }
    }
}

fn hotdish(k: &mut Kit<'_>) {
    prop(k, Suite::Pressroom, "PressTable", [16., 0., 16.], 1.);
    paint(k, |k| {
        k.block([4., 28., 10.5, 13., 6., 20.], CHERRY);
        k.block([3.6, 28.4, 13., 13.6, 5.6, 20.4], CREAM);
        k.block([5., 27., 13.6, 13.75, 7., 19.], WALNUT);
        for row in 0..4 {
            for col in 0..7 {
                if row >= 2 && col >= 4 { continue; }
                let x = 5.4 + col as f32 * 3.1;
                let z = 7.3 + row as f32 * 3.;
                k.block([x, x + 2.7, 13.75, 14.9, z, z + 2.55], MAPLE);
                k.block([x + 0.3, x + 2.4, 14.9, 15.15, z + 0.3, z + 2.3], BUTTER);
            }
        }
        for x in [1.4, 28.] {
            k.block([x, x + 2.6, 12.4, 13.4, 10., 16.], CHERRY);
        }
    });
    turned(k, Suite::Library, "note", [15., 10.32, 24.], 0.08, 0.96);
}

pub(super) fn supper(k: &mut Kit<'_>, index: usize) {
    match index {
        0 => hotdish(k),
        1 => {
            for (x, name) in [(8., "Washstand"), (24., "Crockery"), (40., "Range"), (56., "Icebox")] {
                prop(k, Kitchen, name, [x, 0., 11.], 1.);
            }
        }
        _ => {
            bench(k, 32., CHERRY);
            prop(k, Kitchen, "CornPot", [10., 11.89, 12.], 1.);
            prop(k, Stoneware, "pitcher", [23., 11.89, 18.], 1.);
            prop(k, Stoneware, "cup", [11., 11.89, 24.], 0.85);
        }
    }
}

pub(super) fn pass(k: &mut Kit<'_>) {
    for (i, item) in ["crock", "jar", "bowl", "pitcher"].into_iter().enumerate() {
        let z = 8. + 16. * i as f32;
        turned(k, Cabinetry, "Counter", [8., 0., z], std::f32::consts::FRAC_PI_2, 1.);
        prop(k, Stoneware, item, [8., 10., z], 1.);
    }
}

pub(super) fn receipt(k: &mut Kit<'_>) {
    prop(k, Cabinetry, "walnutDrawers", [8., 0., 8.], 1.);
    prop(k, Cabinetry, "sideboard", [24., 0., 8.], 1.);
    prop(k, Suite::Library, "ledger", [8., 10., 8.], 1.07);
    prop(k, Suite::Stationery, "quill", [24., 10., 8.], 1.);
}

pub(super) fn bowls(k: &mut Kit<'_>) {
    for z in [8., 24.] {
        prop(k, Cabinetry, "Counter", [8., 0., z], 1.);
        prop(k, Stoneware, "bowl", [8., 10., z], 1.14);
    }
}

pub(super) fn flour(k: &mut Kit<'_>) {
    prop(k, Pantry, "flourBin", [8., 0., 9.], 1.);
    prop(k, Pantry, "farmPail", [8., 0., 24.], 1.1);
}

pub(super) fn shelf(k: &mut Kit<'_>) {
    for (i, item) in ["fruit", "pickles", "bread", "farmCups"].into_iter().enumerate() {
        let x = 8. + 16. * i as f32;
        prop(k, Cabinetry, "sideboard", [x, 0., 8.], 1.);
        prop(k, Pantry, item, [x, 10., 8.], 0.95);
    }
}

// The range and sink belong to the stepped-in scullery. Its back edge
// lines up with the appliances, leaving the high windows over the pantry.
pub(super) fn tile_wall(k: &mut Kit<'_>) {
    paint(k, |k| {
        k.block([0., 96., 0., 30., 0.2, 30.9], WALNUT);
        for i in 0..12 {
            let x = i as f32 * 8.;
            for j in 0..7 {
                let y = 1. + j as f32 * 4.;
                let c = if j == 5 || j == 1 { TEAL } else { CREAM };
                k.block([x + 0.1, x + 7.9, y, y + 3.83, 30.9, 31.5], c);
            }
        }
        k.block([0., 96., 29., 31., 0., 32.], MAPLE);
        k.block([0., 96., 28.4, 29., 31.5, 32.], BUTTER);
    });
}
