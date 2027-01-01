//! A newspaper's type room and the two Minneapolis craft workshops.
use std::f32::consts::FRAC_PI_2;

use super::rochester::workshop;
use super::trade_walls::{paint, prop, turned};
use super::{Kit, Paint};
use crate::mesh::housewares::Suite::{self, BenchTools, Cabinetry, Library, Pressroom, Stationery, Study};

const PAPER: Paint = [0.99, 0.82, 0.55];
const INK: Paint = [0.019, 0.043, 0.081];
const GILT: Paint = [0.92, 0.46, 0.073];
const RED: Paint = [0.62, 0.039, 0.024];
const FRAME: Paint = [0.18, 0.058, 0.025];
const PINE: Paint = [0.034, 0.225, 0.171];

fn desk(k: &mut Kit<'_>, x: f32) {
    prop(k, Pressroom, "PressTable", [x, 0., 16.], 1.);
}

fn news(k: &mut Kit<'_>, x: f32, y: f32, z: f32) {
    paint(k, |k| {
        for i in 0..4 {
            let h = y + i as f32 * 0.39;
            let shift = (i % 2) as f32 * 0.4;
            k.block([x - 7. + shift, x + 7. + shift, h, h + 0.38, z - 9., z + 9.], PAPER);
        }
        let h = y + 1.57;
        k.block([x - 5.5, x + 6., h, h + 0.08, z - 7.7, z - 5.7], INK);
        k.block([x - 5.5, x + 6., h, h + 0.08, z - 5.1, z - 4.6], RED);
        k.block([x - 5.5, x - 0.1, h, h + 0.08, z - 3.9, z + 1.7], PINE);
        for row in 0..8 {
            let a = z - 3.9 + row as f32 * 1.51;
            for l in [x - 5.5, x + 1.] {
                if l < x && row < 4 { continue; }
                let w = if row % 3 == 2 { 3.8 } else { 5. };
                k.block([l, l + w, h, h + 0.065, a, a + 0.55], INK);
            }
        }
    });
}

fn signboard(k: &mut Kit<'_>, color: Paint) {
    k.block([0., 96., 0., 31., 1., 18.], FRAME);
    k.block([1., 95., 9., 30., 18., 18.6], GILT);
    k.block([2., 94., 10., 29., 18.6, 19.], color);
    k.block([0., 96., 30.5, 32., 0., 21.], FRAME);
    k.block([0., 96., 30., 30.7, 18., 21.5], GILT);
}

pub(super) fn masthead(k: &mut Kit<'_>) {
    paint(k, |k| {
        signboard(k, INK);
        // Raised slab type, with a brass rule at each end.
        let glyphs = [
            [30, 17, 17, 30, 16, 16, 16],
            [30, 17, 17, 30, 20, 18, 17],
            [31, 16, 16, 30, 16, 16, 31],
            [15, 16, 16, 14, 1, 1, 30],
            [15, 16, 16, 14, 1, 1, 30],
        ];
        for (j, rows) in glyphs.iter().enumerate() {
            for (i, bits) in rows.iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) != 0 {
                        let x = 19. + j as f32 * 12. + col as f32 * 2.;
                        let y = 24.5 - i as f32 * 2.;
                        k.block([x, x + 2., y, y + 2., 19., 19.78], PAPER);
                    }
                }
            }
        }
        for x in [6., 81.] {
            for y in [17., 21.] {
                k.block([x, x + 9., y, y + 1., 19., 19.7], GILT);
            }
        }
    });
    for x in [8., 24., 40., 56., 72., 88.] {
        prop(k, Library, "LowMixed", [x, 0., 25.], 1.);
    }
}

pub(super) fn entry(k: &mut Kit<'_>) {
    // Keep both the spines and the handles facing the aisle.
    turned(k, Library, "LowBooks", [7., 0., 23.], FRAC_PI_2, 0.96);
    turned(k, Cabinetry, "walnutDrawers", [7.8, 0., 7.8], FRAC_PI_2, 0.96);
    prop(k, Study, "lamp", [7., 9.62, 8.], 0.9);
}

pub(super) fn partition(k: &mut Kit<'_>) {
    for (x, angle) in [(8., -FRAC_PI_2), (24., FRAC_PI_2)] {
        for (z, name) in [(8., "cardFile"), (24., "mixedBooks"), (40., "folders"), (56., "LowBooks")] {
            turned(k, Library, name, [x, 0., z], angle, 1.);
        }
    }
}

pub(super) fn newspaper(k: &mut Kit<'_>, index: usize) {
    match index {
        0 => {
            for (i, name) in ["mixedBooks", "folders", "cardFile", "books"].into_iter().enumerate() {
                prop(k, Library, name, [8. + i as f32 * 16., 0., 12.], 1.);
            }
            prop(k, Study, "clock", [24., 21.45, 13.], 1.07);
            prop(k, Library, "stack", [49., 21.45, 12.], 1.);
        }
        1 => {
            desk(k, 16.);
            prop(k, Suite::Bindery, "Gatherings", [16., 10.26, 16.], 1.);
            for x in [40., 56.] {
                prop(k, Library, "cardFile", [x, 0., 14.], 1.);
            }
            prop(k, Stationery, "lanternShelf", [48., 21.44, 13.], 0.94);
            desk(k, 80.);
            prop(k, Suite::Bindery, "Gilder", [80., 10.26, 16.], 1.);
        }
        2 => {
            prop(k, Pressroom, "press", [16., 0., 8.], 1.);
            prop(k, Pressroom, "Feed", [16., 0., 24.], 1.);
        }
        3 => {
            prop(k, Cabinetry, "walnutDrawers", [8., 0., 8.], 1.);
            prop(k, Cabinetry, "sideboard", [24., 0., 8.], 1.);
            prop(k, Stationery, "keyboard", [9., 10., 8.], 1.08);
            turned(k, Library, "dispatch", [25., 10.1, 8.], -0.3, 1.23);
        }
        4 => entry(k),
        5 => {
            desk(k, 16.);
            news(k, 10., 10.45, 16.);
            prop(k, Stationery, "quill", [24., 10.26, 11.], 1.19);
            prop(k, Stationery, "stamp", [24., 10.26, 22.], 0.89);
            desk(k, 48.);
            prop(k, Pressroom, "Colour", [41., 10.26, 18.], 1.1);
            prop(k, Stationery, "log", [55., 10.26, 18.], 1.1);
        }
        _ => {
            desk(k, 16.);
            prop(k, Pressroom, "Archives", [16., 10.26, 16.], 1.);
        }
    }
}

pub(super) fn parts_wall(k: &mut Kit<'_>) {
    for (j, name) in ["grille", "toolsTable", "grille", "toolsTable", "grille", "grille"].into_iter().enumerate() {
        prop(k, BenchTools, name, [8. + 16. * j as f32, 0., 19.], 1.);
    }
}

pub(super) fn bike_shop(k: &mut Kit<'_>, index: usize) {
    match index {
        0 => {
            prop(k, Cabinetry, "Mariner", [8., 0., 11.], 1.);
            prop(k, Study, "lantern", [24., 0., 11.], 1.);
        }
        1 => {
            paint(k, workshop::bicycle);
            desk(k, 80.);
            prop(k, Suite::Brasswork, "Drive", [80., 10.26, 16.], 1.);
            desk(k, 112.);
            prop(k, Suite::Brasswork, "Winder", [112., 10.26, 16.], 1.);
        }
        2 => truing_stand(k),
        3 => paint(k, workshop::pump),
        4 => entry(k),
        5 => {
            desk(k, 16.);
            prop(k, Suite::Engravers, "Vise", [16., 10.26, 16.], 1.);
            desk(k, 48.);
            prop(k, Suite::Engravers, "Banker", [48., 10.26, 16.], 1.);
        }
        _ => {
            desk(k, 16.);
            prop(k, Suite::Brasswork, "TrialLight", [16., 10.26, 16.], 0.94);
        }
    }
}

// A copper sunset picked out with a silver thread, as in the artist's story.
pub(super) fn panorama(k: &mut Kit<'_>) {
    paint(k, |k| {
        signboard(k, [0.62, 0.112, 0.075]);
        for i in 0..44 {
            let x = 4. + 2. * i as f32;
            let height = 14. + [4., 6., 4., 9., 7., 8., 6., 9., 5., 3., 2.][i % 11];
            k.block([x, x + 2., 11., height, 19., 19.3], INK);
            if (16..=24).contains(&i) {
                let d = (i as f32 - 20.).abs();
                k.block([x, x + 2., 18., 28. - d * 0.85, 19.3, 19.6], GILT);
            }
            let river = 12. + (i as f32 * 0.3).sin();
            k.block([x, x + 2., 11., river + 1., 19.6, 19.9], PINE);
            k.block([x, x + 2., river, river + 0.46, 19.9, 20.1], [0.72, 0.86, 0.94]);
        }
    });
    for x in [8., 24., 40., 56., 72., 88.] {
        prop(k, Library, "LowBooks", [x, 0., 25.], 1.);
    }
}

pub(super) fn art_shop(k: &mut Kit<'_>, index: usize) {
    match index {
        0 => {
            desk(k, 16.);
            prop(k, Pressroom, "Colour", [9., 10.26, 18.], 1.08);
            prop(k, Library, "folio", [23., 10.26, 19.], 1.22);
            desk(k, 48.);
            prop(k, Suite::Bindery, "Reback", [48., 10.26, 14.], 1.);
        }
        1 => {
            for x in [8., 24.] {
                prop(k, Cabinetry, "Hutch", [x, 0., 11.], 1.);
            }
        }
        2 => {
            desk(k, 16.);
            prop(k, Stationery, "quill", [9., 10.26, 10.], 1.23);
            turned(k, Library, "sheet", [11., 10.26, 21.], 0.16, 1.28);
            prop(k, Pressroom, "Colour", [24., 10.26, 18.], 1.);
        }
        3 => {
            desk(k, 16.);
            prop(k, Suite::Bindery, "Gilder", [16., 10.26, 16.], 1.);
        }
        _ => {
            for (x, name) in [(8., "sideboard"), (24., "walnutDrawers")] {
                prop(k, Cabinetry, name, [x, 0., 8.], 1.);
            }
            prop(k, Library, "book", [8., 10., 8.], 1.15);
            prop(k, Stationery, "stamp", [24., 10., 8.], 1.2);
        }
    }
}

// Set the wheel on a fork above the truing bench. The pencil just grazes
// the rim, as described by the workbench interaction at (9, 4).
fn truing_stand(k: &mut Kit<'_>) {
    desk(k, 16.);
    paint(k, |k| {
        k.block([4., 23., 10.4, 11.7, 9., 17.], INK);
        for z in [10., 15.] {
            k.block([12., 14., 11.6, 22., z, z + 1.], GILT);
        }
        let p = |i: usize, r: f32| {
            let a = std::f32::consts::TAU * i as f32 / 32.;
            [13. + r * a.cos(), 21. + r * a.sin()]
        };
        for i in 0..32 {
            workshop::tube(k, p(i, 8.7), p(i + 1, 8.7), 14.2, 0.95, INK);
            workshop::tube(k, p(i, 7.6), p(i + 1, 7.6), 14.3, 0.34, PAPER);
            if i % 2 == 0 {
                workshop::tube(k, [13., 21.], p(i, 7.6), 13.8, 0.16, PAPER);
            }
        }
        k.block([11.9, 14.1, 19.9, 22.1, 9., 17.], RED);
        k.block([26., 27., 10.3, 21.5, 12., 14.], INK);
        k.block([22.6, 29., 20.6, 21.4, 12.6, 13.4], GILT);
    });
    turned(k, BenchTools, "mallet", [12., 10.26, 23.], -0.28, 1.);
    prop(k, BenchTools, "box", [24., 10.26, 22.], 0.87);
}

pub(super) fn drying_rack(k: &mut Kit<'_>) {
    paint(k, |k| {
        for x in [1., 29.] {
            for z in [3., 25.] {
                k.block([x, x + 2., 0., 28., z, z + 2.], FRAME);
                k.block([x - 0.25, x + 2.25, 27., 28., z - 0.25, z + 2.25], GILT);
            }
        }
        for i in 0..5 {
            let y = 2. + i as f32 * 5.6;
            k.block([2.8, 29.2, y, y + 0.88, 3., 27.], INK);
            k.block([3., 29., y, y + 0.52, 27., 27.5], GILT);
            k.block([5., 27., y + 0.88, y + 1.1, 5., 28.], PAPER);
            for j in 0..9 {
                let z = 6. + j as f32 * 2.2;
                let x = 15. + (j as f32 * 0.8).sin() * 3.;
                k.block([x, x + 2., y + 1.1, y + 1.16, z, z + 2.2], [0.022, 0.27, 0.48]);
            }
            k.block([8., 25., y + 1.18, y + 1.24, 17., 18.], RED);
        }
    });
}
