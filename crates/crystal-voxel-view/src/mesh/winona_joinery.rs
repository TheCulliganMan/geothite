//! Wall hangings and drapery share the north wall's visibility range.

use super::{HONEY, LINEN, OAK, SurfaceMeshData, WALNUT, architecture_box as block};
use crate::mesh::{self, append_solid_quad};
use bevy::prelude::Vec3;

const TEAL: [f32; 3] = [0.017, 0.186, 0.198];
const BRASS: [f32; 3] = [0.916, 0.527, 0.126];

// The regulator supplies the rim and pendulum. Set the dial inside the
// brass bezel, with the same three o'clock reading as the kitchen sheet.
pub(super) fn dial(out: &mut SurfaceMeshData, x: f32, y: f32) {
    let ink = [0.067, 0.026, 0.036];
    for i in 0..12 {
        let (sin, cos) = (i as f32 * std::f32::consts::PI / 6.).sin_cos();
        let (u, v) = (x + 3.28 * sin, y + 3.28 * cos);
        let w = if i % 3 == 0 { 0.32 } else { 0.17 };
        block(out, [u - w, u + w, v - w, v + w, 1.38, 1.55], ink);
    }
    block(out, [x - 0.24, x + 0.24, y, y + 2.83, 1.38, 1.62], ink);
    block(out, [x, x + 2.22, y - 0.31, y + 0.31, 1.38, 1.62], ink);
    block(out, [x - 0.4, x + 0.4, y - 0.4, y + 0.4, 1.62, 1.82], BRASS);
}

// The narrow sideboard fills the original cabinet square between the
// icebox and television. The pot on the island stays clear of its lip.
pub(super) fn sideboard(out: &mut SurfaceMeshData) {
    block(out, [48.3, 63.7, 0., 8.4, 0., 14.], WALNUT);
    block(out, [48.5, 63.5, 1., 8.4, 14., 14.6], TEAL);
    block(out, [48., 64., 8.4, 9.1, 0., 15.], HONEY);
    block(out, [53., 59., 6.3, 6.9, 14.6, 15.], BRASS);
    // Cups turned upside down on a folded tea towel.
    block(out, [50., 62., 9.1, 9.38, 2., 10.], LINEN);
    for x in [51., 60.] {
        block(out, [x, x + 0.6, 9.38, 9.49, 2., 10.], TEAL);
    }
    for (x, c) in [(52.4, TEAL), (56.8, [0.61, 0.055, 0.03])] {
        block(out, [x, x + 2.8, 9.4, 12., 4., 7.], c);
        block(out, [x + 0.3, x + 2.5, 12., 12.3, 4.3, 6.7], LINEN);
        block(out, [x + 2.8, x + 3.6, 9.9, 11.5, 5., 6.], c);
    }
    // Three herb bundles on a short brass rail.
    block(out, [49., 63., 24., 24.6, 0.3, 1.2], BRASS);
    for (x, y) in [(51., 18.), (55., 16.8), (59., 18.6)] {
        block(out, [x, x + 0.5, y, 24., 0.4, 1.1], OAK);
        for (dx, dy, rgb) in [
            (-1., 0.6, [0.065, 0.25, 0.08]),
            (0.6, 1.2, [0.27, 0.48, 0.11]),
            (-0.2, 0., [0.13, 0.33, 0.08]),
        ] {
            block(out, [x + dx, x + dx + 1.2, y + dy, y + dy + 3.5, 1., 2.2 - dy * 0.4], rgb);
        }
    }
}

// Each raised panel meets the oak backing at -0.3 and stays behind the wall
// plane. Slope its edges toward the light without adding a second buried box.
pub(super) fn wainscot(out: &mut SurfaceMeshData, x: f32) {
    let outline = |inset, depth| {
        [
            [x + inset, 2. + inset, depth],
            [x + 8. - inset, 2. + inset, depth],
            [x + 8. - inset, 10. - inset, depth],
            [x + inset, 10. - inset, depth],
        ]
        .map(Vec3::from_array)
    };
    let base = outline(0.48, -0.30);
    let front = outline(1.16, -0.04);
    let oak = Vec3::from_array(OAK).lerp(Vec3::from_array(HONEY), 0.54);
    let paint = |gain: f32| (oak * gain).extend(1.).to_array();
    for i in 0..4 {
        let j = (i + 1) % 4;
        let n = (base[j] - base[i]).cross(front[i] - base[i]).normalize();
        let gain = 0.94 + n.y * 0.48 - n.x * 0.12;
        mesh::append_quad_colors(
            out,
            [base[i], base[j], front[j], front[i]].map(|p| p.to_array()),
            n.to_array(),
            [[0.; 2]; 4],
            [0.76, 0.76, 1., 1.].map(|v| paint(gain * v)),
        );
    }
    mesh::append_quad_colors(
        out,
        front.map(|p| p.to_array()),
        [0., 0., 1.],
        [[0.; 2]; 4],
        [0.82, 0.85, 0.98, 0.94].map(paint),
    );
}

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
        // Vary the pleat depth independently of the opening. The lower
        // folds relax over the sill and the upper ones bunch into the tie.
        let fold = |i: usize, [y, span, depth]: [f32; 3]| {
            let ridge = [0.05, 0.87, 0.18, 1., 0.04, 0.94, 0.31][i];
            Vec3::new(
                x + dir * (i as f32 * span / 6. - 0.43),
                y,
                1.88 + ridge * depth,
            )
        };
        let sections = [
            [12.96, 2.94, 0.65],
            [13.44, 2.92, 0.72],
            [15.94, 2.65, 0.73],
            [18.27, 1.75, 0.34],
            [20.73, 3.26, 0.68],
            [24.72, 4.38, 0.85],
            [29.33, 4.86, 0.79],
        ];
        for (band, pair) in sections.windows(2).enumerate() {
            for i in 0..6 {
                let mut q = [
                    fold(i, pair[0]),
                    fold(i + 1, pair[0]),
                    fold(i + 1, pair[1]),
                    fold(i, pair[1]),
                ];
                if dir < 0. {
                    q.reverse();
                }
                let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize();
                let dye = if band == 0 || i == 5 {
                    [0.054, 0.37, 0.347]
                } else {
                    TEAL
                };
                let colors = q.map(|p| {
                    let gain = 0.74 + 0.42 * (p.z - 1.88) - 0.11 * n.x;
                    (Vec3::from_array(dye) * gain).extend(1.).to_array()
                });
                mesh::append_quad_colors(
                    out,
                    q.map(|p| p.to_array()),
                    n.to_array(),
                    [[0.; 2]; 4],
                    colors,
                );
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

