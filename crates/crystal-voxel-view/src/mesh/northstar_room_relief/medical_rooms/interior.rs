//! Cleanroom walls, window bays and the low cutaway at the entrance.

use super::{
    AMBER, CYAN, GLASS, GOLD, GREEN, Kit, MOBILITY, NAVY, PEARL, PULSE, STEEL, TEAL, WHITE,
    append_quad,
};

const INK: [f32; 3] = [0.022, 0.066, 0.108];

pub(super) fn rear(k: &mut Kit<'_>, pulse: bool, width: usize) {
    let x = k.plot.x;
    let trim = if pulse { TEAL } else { GREEN };
    let light = if pulse { CYAN } else { GOLD };
    if k.plot.z == 0 {
        k.block([0., 16., 0., 37., 0., 16.], NAVY);
        k.block([0., 16., 37., 38., 0., 16.], STEEL);
        return;
    }
    k.block([0., 16., 0., 35., 0., 12.], WHITE);
    k.block([0., 16., 0., 2., 12., 16.], NAVY);
    k.block([0., 16., 2., 8., 12., 15.1], trim);
    k.block([0., 16., 8., 9., 12., 15.8], STEEL);
    k.block([0., 16., 35., 37., 0., 16.], trim);
    k.block([0., 16., 37., 38., 0., 16.], STEEL);
    k.block([0., 16., 35., 35.6, 15.96, 16.], light);

    let (first, last) = if pulse { (6, 10) } else { (7, 12) };
    if (first..=last).contains(&x) {
        // Carry the entire native company sign above the tallest machine.
        k.block([0., 16., 9., 35., 12., 13.], trim);
        k.block([0., 16., 21.5, 35., 13., 15.7], INK);
        for y in [21.7, 34.3] {
            k.block([0., 16., y, y + 0.48, 15.7, 16.], light);
        }
        if k.plot.row >= 2 {
            let (u0, _, v0, _) = k.grid.uv(k.plot.column, k.plot.row - 2);
            let (_, u1, _, v1) = k.grid.uv(k.plot.column + 1, k.plot.row - 1);
            let pts = [
                [0., 22.5, 15.85],
                [16., 22.5, 15.85],
                [16., 34., 15.85],
                [0., 34., 15.85],
            ]
            .map(|v| k.point(v));
            append_quad(
                &mut k.mesh.textured,
                pts,
                [0., 0., 1.],
                [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
                [1.; 4],
            );
        }
        k.block([0.3, 15.7, 10., 20.9, 13., 13.5], PEARL);
        for i in 0..4 {
            let y = 12. + 2. * i as f32;
            k.block([2., 14., y, y + 0.5, 13.5, 13.8], STEEL);
        }
    } else if (1..first - 1).contains(&x) || (last + 2..width - 1).contains(&x) {
        // A continuous skyline seen through the clerestory, with staggered
        // rooflines and separate mullions in front of the distant buildings.
        k.block([0., 16., 9., 35., 12., 12.5], INK);
        let sky = if pulse {
            [0.14, 0.52, 0.70]
        } else {
            [0.26, 0.55, 0.47]
        };
        k.block([0., 16., 10., 33., 12.5, 12.6], sky);
        k.block(
            [0., 16., 10., 26., 12.6, 12.7],
            if pulse { CYAN } else { [0.75, 0.79, 0.48] },
        );
        let heights = [16., 23., 19., 21., 15., 18., 25., 17., 22., 14.];
        for i in 0..2 {
            let a = 8. * i as f32;
            let h = heights[(2 * x + i) % heights.len()];
            k.block(
                [a, a + 8., 10., h, 12.7, 12.98],
                if i == 0 { GLASS } else { NAVY },
            );
            k.block([a + 1., a + 6.5, h, h + 0.86, 12.7, 12.91], STEEL);
            for r in 0..3 {
                for col in [1., 4.6] {
                    let y = h - 2.2 - r as f32 * 2.6;
                    if y > 10. {
                        k.block([a + col, a + col + 1.6, y, y + 0.92, 12.98, 13.08], light);
                    }
                }
            }
        }
        for a in [0., 15.35] {
            k.block([a, a + 0.65, 9., 34., 13.1, 15.5], NAVY);
        }
        k.block([0., 16., 27., 27.8, 13.1, 15.5], NAVY);
        k.block([0., 16., 9., 10., 12., 15.95], PEARL);
        k.block([0., 16., 33., 34.5, 12.5, 15.8], STEEL);
    } else {
        k.block([0., 16., 9., 35., 12., 14.5], WHITE);
        k.block([4., 12., 9., 35., 14.5, 15.2], trim);
        k.block([5.5, 10.5, 14., 31., 15.2, 15.5], NAVY);
        k.block([6.6, 9.4, 15., 30., 15.5, 15.9], light);
    }
}

pub(super) fn side(k: &mut Kit<'_>, map: &str, west: bool) {
    let (panel, trim, light) = match map {
        MOBILITY => ([0.98, 0.79, 0.59], [0.65, 0.06, 0.095], GOLD),
        PULSE => (WHITE, TEAL, CYAN),
        _ => ([0.68, 0.77, 0.71], GREEN, AMBER),
    };
    let z = k.plot.z;
    // The inside face of a side panel looks across the room. Nothing
    // projects past the solid wall, including the handles and luminaires.
    let mut slab = |a: f32, b: f32, lo: f32, hi: f32, d: f32, e: f32, color| {
        let (l, r) = if west { (d, e) } else { (16. - e, 16. - d) };
        k.block([l, r, lo, hi, a, b], color);
    };
    let h = if z < 10 { 27. } else { 21. };
    slab(0., 16., 0., 1.7, 0., 16., NAVY);
    slab(0., 16., 1.7, h - 1., 0., 12., panel);
    slab(0., 16., h - 1., h, 0., 15.8, trim);
    slab(0., 16., 1.7, 7.8, 12., 14., trim);
    slab(0., 16., 7.8, 8.4, 12., 15.3, STEEL);
    slab(0., 16., h - 2.6, h - 1., 12., 15.1, NAVY);
    slab(0., 16., h - 2., h - 1.42, 15.1, 15.4, light);
    slab(0., 0.55, 8.4, h - 2.6, 12., 13.3, STEEL);
    if z % 3 == 0 {
        slab(3., 13., 10., h - 4., 12., 13.4, NAVY);
        slab(3.7, 12.3, 10.8, h - 4.8, 13.4, 13.6, trim);
        let y = (h + 6.) * 0.5;
        if map == MOBILITY {
            slab(5., 11., y - 0.8, y + 0.8, 13.6, 14., PEARL);
            slab(7.2, 8.8, y - 3., y + 3., 13.6, 14., PEARL);
        } else {
            for i in 0..3 {
                let a = 5. + 2.3 * i as f32;
                slab(a, a + 1.25, y - 2., y + i as f32 * 1.3, 13.6, 14., light);
            }
        }
    } else if z == 5 || z == 7 {
        slab(2., 14., 10., 23., 12., 13., NAVY);
        slab(3., 13., 11., 22., 13., 13.6, GLASS);
        for y in [12., 16., 20.] {
            slab(3., 13., y, y + 0.5, 13.6, 14., STEEL);
        }
    }
}

pub(super) fn sill(k: &mut Kit<'_>, pulse: bool) {
    let trim = if pulse { TEAL } else { GREEN };
    k.block([0., 16., 0., 1.4, 0., 16.], NAVY);
    k.block([0., 16., 1.4, 2.4, 0., 16.], trim);
    k.block([0.05, 15.95, 2.4, 2.7, 0.2, 15.8], WHITE);
    for z in [1., 13.7] {
        k.block([0., 16., 2.7, 2.83, z, z + 1.2], trim);
    }
    if k.plot.z == 12 && k.plot.x % 3 == 0 {
        for i in 0..5 {
            let a = 3. + i as f32 * 2.2;
            k.block([a, a + 1., 2.7, 2.81, 5.2, 10.8], STEEL);
        }
    }
}
