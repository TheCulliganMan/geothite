//! Window courses and exhibits on the two expanded research room plans.
//! Each S square uses its original block and phase, including the east edge.
use bevy::math::{Quat, Vec3};

use super::{Kit, Paint, plans};
use crate::mesh::housewares::{self, Suite};
use crate::scenery_finish::ATLAS_PAINT_UV;

const OAK: Paint = [0.42, 0.18, 0.065];
const BRASS: Paint = [0.89, 0.54, 0.17];
const CREAM: Paint = [0.96, 0.82, 0.52];
const INK: Paint = [0.05, 0.095, 0.12];
const TEAL: Paint = [0.04, 0.27, 0.29];
const SAGE: Paint = [0.23, 0.43, 0.21];
const WALNUT: Paint = [0.18, 0.074, 0.038];

pub(super) fn fixture(k: &mut Kit<'_>) -> bool {
    let p = &plans()[k.plot.plan];
    let prairie = match p.map.as_str() {
        "MnMankatoPrairieLab" => true,
        "MnRochesterFossilLab" => false,
        _ => return false,
    };
    let (x, z) = (k.plot.x, k.plot.z);
    let start = k.mesh.solid.positions.len();
    if z == 0 {
        clerestory(k, x, prairie);
    } else if x + 1 == p.width {
        east_panel(k, z, prairie);
    } else if prairie {
        if z == 1 && x >= 10 {
            sill(k, SAGE);
        } else {
            greenhouse(k, x, z);
            return true;
        }
    } else if z == 2 {
        drawers(k);
    } else if matches!(x, 2 | 3 | 8 | 9) {
        // The specimen reader and optical instruments occupy the other
        // approaches. Only the unobstructed bays get open bookshelves.
        shelves(k, x);
    } else {
        sill(k, TEAL);
    }
    k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
    true
}

fn clerestory(k: &mut Kit<'_>, x: usize, prairie: bool) {
    let trim = if prairie { SAGE } else { TEAL };
    k.block([0., 16., 0., 33., 0., 9.], trim);
    k.block([0., 16., 0., 3., 9., 15.], WALNUT);
    k.block([0., 16., 3., 10., 9., 14.], OAK);
    k.block([0., 16., 10., 11., 9., 15.8], BRASS);
    k.block([0., 16., 31., 33., 9., 16.], OAK);
    k.block([0., 16., 30., 31., 9., 15.3], BRASS);
    if !prairie && x < 2 {
        // A spiral ammonite split across the original two cabinet panels.
        k.block([0., 16., 11., 30., 9., 13.], INK);
        for step in 0..92 {
            let t = step as f32 * 0.16;
            let radius = 0.55 + 0.53 * t;
            let a = 16. + radius * t.cos() - 16. * x as f32;
            let b = 20. + radius * t.sin();
            let half = 0.4 + 0.045 * t;
            let dye = if step % 5 == 0 { BRASS } else { CREAM };
            let low = (a - half).max(0.);
            let high = (a + half).min(16.);
            if low < high {
                k.block([low, high, b - half, b + half, 13., 14.], dye);
            }
        }
        return;
    }
    let (sky, light, far, near) = if prairie {
        ([0.93, 0.43, 0.13], [1., 0.78, 0.27], [0.57, 0.54, 0.11], SAGE)
    } else {
        ([0.20, 0.56, 0.70], [0.56, 0.84, 0.86], [0.19, 0.4, 0.53], TEAL)
    };
    k.block([0., 16., 11., 30., 9., 10.], sky);
    k.block([0., 16., 11., 24., 10., 10.1], light);
    if x == 4 {
        for (y, width) in [(20., 3.), (21., 4.), (26., 3.), (27., 2.)] {
            let h = if y == 21. { 5. } else { 1. };
            k.block([8. - width, 8. + width, y, y + h, 10.1, 10.3], CREAM);
        }
    }
    for i in 0..4 {
        let a = 4. * i as f32;
        let phase = (x * 4 + i) as f32;
        let ridge = 18. + 2.3 * (phase * 0.28).sin() + (phase * 0.73).cos();
        k.block([a, a + 4., 11., ridge, 10.3, 10.55], far);
        let bank = 14. + 1.1 * (phase * 0.43).cos();
        k.block([a, a + 4., 11., bank, 10.55, 10.8], near);
        if (x + i) % 3 == 0 {
            k.block([a + 1.6, a + 2.4, bank, bank + 3., 10.6, 11.], trim);
            k.block([a + 0.65, a + 3.35, bank + 1., bank + 2.6, 11., 11.1], trim);
        }
    }
    for a in [0., 15.35] {
        k.block([a, a + 0.65, 11., 30., 10.8, 14.9], WALNUT);
    }
    k.block([0., 16., 25., 25.7, 11.2, 14.1], OAK);
    if x % 3 == 2 {
        k.block([14.3, 16., 3., 31., 14., 15.5], OAK);
        k.block([14., 16., 27., 29., 14.5, 15.9], BRASS);
    }
}

fn east_panel(k: &mut Kit<'_>, z: usize, prairie: bool) {
    let trim = if prairie { SAGE } else { TEAL };
    k.block([0., 16., 0., 1.1, 0., 16.], WALNUT);
    k.block([1., 16., 1.1, 20., 0., 16.], trim);
    k.block([0., 16., 20., 21., 0., 16.], OAK);
    k.block([0.5, 1., 6., 6.65, 0., 16.], BRASS);
    k.block([0.6, 1., 7., 19., 0., 16.], CREAM);
    k.block([0.1, 1., 1., 20., 0., 1.2], OAK);
    if z % 3 == 1 {
        k.block([0.25, 0.6, 9., 17., 4., 13.], WALNUT);
        k.block([0.1, 0.25, 10., 16., 5., 12.], trim);
        for i in 0..3 {
            let d = 6. + 2. * i as f32;
            k.block([0., 0.1, 11., 13. + i as f32, d, d + 1.], BRASS);
        }
    }
}

fn sill(k: &mut Kit<'_>, trim: Paint) {
    k.block([0., 16., 0., 2., 0., 16.], WALNUT);
    k.block([0., 16., 2., 8., 0., 15.5], trim);
    k.block([0.6, 15.4, 3., 7., 15.5, 15.8], INK);
    k.block([0., 16., 8., 9., 0., 16.], OAK);
    k.block([0., 16., 9., 9.5, 0., 16.], BRASS);
}

fn shelves(k: &mut Kit<'_>, x: usize) {
    k.block([0., 16., 0., 16., 0., 4.], WALNUT);
    for a in [0., 15.] {
        k.block([a, a + 1., 0., 16., 4., 15.], OAK);
    }
    for y in [0., 7.5, 15.] {
        k.block([0., 16., y, y + 1., 0., 15.5], OAK);
        k.block([0., 16., y + 0.6, y + 0.9, 15.5, 15.7], BRASS);
    }
    for row in 0..2 {
        let y = 1. + row as f32 * 7.5;
        for i in 0..7 {
            let a = 1.3 + 1.92 * i as f32;
            let j = (i + x + row * 3) % 5;
            let dye = [SAGE, TEAL, [0.58, 0.13, 0.08], BRASS, INK][j];
            k.block([a, a + 1.77, y, y + 4.8 + 0.3 * j as f32, 4., 14.], dye);
            k.block([a, a + 1.77, y + 3., y + 3.6, 14., 14.2], CREAM);
        }
    }
}

fn drawers(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 9., 0., 15.], WALNUT);
    for y in [1., 4.8] {
        k.block([0.55, 15.45, y, y + 3.4, 15., 15.6], OAK);
        k.block([5., 11., y + 1.6, y + 2.1, 15.6, 15.95], BRASS);
    }
    k.block([0., 16., 9., 9.5, 0., 16.], BRASS);
}

fn greenhouse(k: &mut Kit<'_>, x: usize, z: usize) {
    let start = k.mesh.solid.positions.len();
    let top = if x == 0 { 6.5 } else { 4. };
    k.block([0., 16., 0., 0.18, 0., 16.], [0.75, 0.59, 0.33]);
    k.block([0.6, 15.4, 0.18, top - 0.75, 0.65, 15.35], WALNUT);
    k.block([0.3, 15.7, top - 0.75, top, 0.35, 15.65], OAK);
    k.block([0.4, 15.6, top - 0.8, top - 0.52, 15.65, 15.8], BRASS);
    k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
    let node = match (x, z) {
        (0, 7 | 9 | 11) => "potagave",
        (0, 3 | 8 | 10) | (7, 1) => "potrose",
        (1, _) | (6, 2) => "potiris",
        (2, _) | (7, 3) => "potdaisy",
        _ => "potleaf",
    };
    let at = Vec3::from_array(k.point([8., top, 8.]));
    let unit = housewares::unit(k.grid);
    Suite::Florist.attach(&mut k.mesh.solid, node, at, unit * 0.82, Quat::IDENTITY);
}

