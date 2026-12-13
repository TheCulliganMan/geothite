//! The drapery, shelf and appliance fittings share the north wall's
//! visibility range and use coordinates relative to its inside face.

use super::{HONEY, LINEN, OAK, SurfaceMeshData, WALNUT, architecture_box as block};
use crate::mesh::append_solid_quad;
use bevy::prelude::Vec3;

const TEAL: [f32; 3] = [0.017, 0.186, 0.198];
const BRASS: [f32; 3] = [0.916, 0.527, 0.126];
const STEEL: [f32; 3] = [0.101, 0.128, 0.156];

// A little relief print in the loft. The three coaches pass the setting
// sun above the river, with the near shore cut from a darker layer.
pub(super) fn river_print(out: &mut SurfaceMeshData, left: f32) {
    let ink = [0.014, 0.049, 0.081];
    let gold = [1., 0.79, 0.32];
    let vermilion = [0.78, 0.092, 0.039];
    let mut band = |[x, end]: [f32; 2],
                    [y, low]: [f32; 2],
                    [h, high]: [f32; 2],
                    depth,
                    [r, g, b]: [f32; 3]| {
        let p = |u: f32, v: f32| [left + u, 13.5 + v, depth];
        append_solid_quad(
            out,
            [p(x, y), p(end, low), p(end, high), p(x, h)],
            [0., 0., 1.],
            [r, g, b, 1.],
        );
    };
    band([0., 30.], [4.; 2], [15.; 2], 0.27, [0.96, 0.32, 0.13]);
    band([0., 30.], [0.; 2], [4.; 2], 0.27, TEAL);
    for (y, h, radius) in [(7., 8., 2.), (8., 13., 3.3), (13., 14., 2.)] {
        band([21. - radius, 21. + radius], [y; 2], [h; 2], 0.32, gold);
    }
    for (y, x, w) in [(1., 20., 2.), (2., 21., 3.), (3., 20., 4.)] {
        band([x, x + w], [y; 2], [y + 0.45; 2], 0.32, BRASS);
    }
    for (x, h, k) in [(0., 12., 8.), (10., 8., 6.), (20., 6., 11.)] {
        band([x, x + 10.], [4.; 2], [h, k], 0.38, [0.18, 0.31, 0.34]);
    }
    for x in [6., 14., 22.] {
        band([x, x + 1.], [1.8; 2], [6.; 2], 0.43, ink);
        band([x - 4., x], [5., 2.], [5.8, 2.8], 0.44, ink);
        band([x + 1., x + 5.], [2., 5.], [2.8, 5.8], 0.44, ink);
    }
    band([0., 30.], [5.5; 2], [6.5; 2], 0.51, ink);
    for x in [5., 11.5, 18.] {
        band([x, x + 6.], [6.5; 2], [9.; 2], 0.57, vermilion);
        band([x, x + 6.], [9.; 2], [9.6; 2], 0.57, ink);
        for window in [x + 0.6, x + 2.4, x + 4.2] {
            band([window, window + 1.2], [7.6; 2], [8.7; 2], 0.63, LINEN);
        }
    }
    for (x, h) in [(2.5, 13.5), (5., 8.), (26., 9.), (28., 12.)] {
        band([x - 1.9, x], [0.; 2], [2., h], 0.71, ink);
        band([x, x + 1.9], [0.; 2], [h, 2.], 0.71, ink);
    }
}

pub(super) fn curtains(out: &mut SurfaceMeshData, left: f32, right: f32) {
    block(
        out,
        [left - 0.79, right + 0.79, 29.17, 29.94, 0.78, 2.48],
        WALNUT,
    );
    for (x, dir) in [(left, 1.), (right, -1.)] {
        block(out, [x - 0.79, x + 0.79, 28.94, 30.24, 1.3, 2.75], BRASS);
        // Pleats gather at the tie and fan back over the windowsill.
        let fold = |i: usize, y: f32, span: f32| {
            Vec3::new(
                x + dir * (i as f32 * 0.25 * span - 0.43),
                y,
                if i.is_multiple_of(2) {
                    1.88
                } else {
                    1.88 + 0.18 * span
                },
            )
        };
        for (a, b, h, k) in [(2.94, 1.75, 12.96, 18.27), (1.75, 4.86, 18.27, 29.33)] {
            for i in 0..4 {
                let mut q = [
                    fold(i, h, a),
                    fold(i + 1, h, a),
                    fold(i + 1, k, b),
                    fold(i, k, b),
                ];
                if dir < 0. {
                    q.reverse();
                }
                let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize();
                let [r, g, b] = if i == 3 { [0.054, 0.37, 0.347] } else { TEAL };
                append_solid_quad(out, q.map(|p| p.to_array()), n.to_array(), [r, g, b, 1.]);
            }
        }
        let tie = x + dir * 0.45;
        block(
            out,
            [tie - 1.09, tie + 1.09, 17.71, 18.75, 1.31, 2.71],
            BRASS,
        );
    }
}

pub(super) fn kitchen(out: &mut SurfaceMeshData, id: u16) {
    match id {
        0x07 => {
            // Tiled backsplash, open crock shelf and two hanging cups.
            block(out, [0.75, 31.94, 6.18, 8.07, 0.08, 8.12], OAK);
            for x in [1., 6., 11., 16., 21., 26.] {
                block(out, [x, x + 4.85, 8., 13.31, -0.74, 0.41], LINEN);
                block(out, [x, x + 4.85, 11.18, 12.2, 0.28, 0.62], TEAL);
            }
            block(out, [0.82, 31.31, 18.6, 19.91, -0.81, 4.98], WALNUT);
            block(out, [0.82, 31.31, 19.68, 20.12, 4.8, 5.21], HONEY);
            for x in [2., 27.] {
                block(out, [x, x + 2., 15.22, 18.72, -0.74, 1.9], OAK);
                block(out, [x, x + 2., 17.58, 18.67, 1.9, 3.75], OAK);
            }
            for (x, h, paint) in [
                (3., 5., TEAL),
                (8., 3.7, LINEN),
                (13., 4.35, [0.54, 0.056, 0.013]),
            ] {
                block(out, [x, x + 3.34, 19.91, 19.91 + h, 0.65, 4.05], paint);
                block(
                    out,
                    [x - 0.11, x + 3.45, 19.91 + h, 20.61 + h, 0.54, 4.16],
                    HONEY,
                );
                block(out, [x + 0.63, x + 2.71, 21.11, 22.56, 4., 4.14], WALNUT);
            }
            for x in [8., 14.] {
                block(out, [x, x + 0.64, 16.51, 18.7, 2.3, 2.95], BRASS);
                block(out, [x - 1.17, x + 1.83, 13.86, 16.86, 1.27, 4.27], TEAL);
                block(out, [x - 1.29, x + 1.95, 13.8, 14.24, 1.22, 4.32], LINEN);
                block(out, [x + 1.45, x + 2.81, 14.46, 16.31, 2.5, 3.3], BRASS);
            }
            // Fitted rails and tap over the existing stove and sink art.
            block(out, [0.56, 15.7, 6.01, 6.86, 15.9, 16.77], STEEL);
            block(out, [21.11, 22.24, 8., 12.46, 8.32, 9.56], STEEL);
            block(out, [21.12, 22.25, 12.34, 13.16, 8.35, 12.63], BRASS);
            block(out, [21.16, 22.21, 11.44, 12.53, 11.7, 12.67], STEEL);
            for x in [18., 25.] {
                block(out, [x, x + 1.34, 8., 9.45, 8.47, 9.7], BRASS);
            }
        }
        0x0f => {
            for y in [2., 14.] {
                block(out, [34.17, 35.19, y + 1., y + 6., 15.83, 16.78], LINEN);
            }
            // The enamel door carries a magnet and a folded note.
            block(out, [40.36, 45.1, 7.63, 13.41, 15.97, 16.19], LINEN);
            block(out, [42.08, 43.49, 12.23, 13.64, 16.15, 16.7], TEAL);
            for y in [9., 10.6] {
                block(out, [41.17, 44.11, y, y + 0.34, 16.19, 16.32], OAK);
            }
        }
        0x11 => {
            block(out, [64.11, 95.89, 6.98, 7.86, 15.88, 16.88], HONEY);
            block(out, [64.11, 95.89, 23.8, 24.71, 7.61, 16.77], OAK);
            for x in [67., 83.] {
                block(out, [x, x + 9.96, 5.18, 5.79, 15.87, 16.76], BRASS);
            }
        }
        _ => {}
    }
}
