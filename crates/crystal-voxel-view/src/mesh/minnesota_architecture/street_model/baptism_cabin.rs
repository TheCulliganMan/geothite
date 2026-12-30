//! Ryan and Adena's porch and carved Sawtooth frieze, in the cabin's 64 × 48 frame.

use bevy::math::Vec3;

use crate::mesh::modeled_exteriors::bridge_craft_block;
use crate::mesh::{SurfaceMeshData, append_solid_quad};

const CEDAR: [f32; 3] = [0.25, 0.086, 0.036];
const HONEY: [f32; 3] = [0.62, 0.302, 0.108];
const SPRUCE: [f32; 3] = [0.022, 0.148, 0.099];

pub(super) fn finish(
    out: &mut SurfaceMeshData,
    start: usize,
    anchor: Vec3,
    unit: Vec3,
    snow: bool,
) {
    // Keep the staggered shake courses, their per-face grain, the stone
    // chimney and the winter cap. Only the red roof stain weathers to slate.
    for (position, ink) in out.positions[start..].iter().zip(&mut out.colors[start..]) {
        let p = (Vec3::from_array(*position) - anchor) / unit;
        let [r, g, b, a] = *ink;
        if p.y > 57.2 - 0.88 * (p.x - 32.).abs() && r > g * 3.4 && b < 0.08 {
            let grey = 0.018 + r * 0.39;
            *ink = [grey * 0.78, grey * 0.94, grey, a];
        }
    }

    let first = out.positions.len();
    porch(out, snow);
    picture_window(out);
    frieze(out);
    for (position, normal) in out.positions[first..].iter_mut().zip(&mut out.normals[first..]) {
        *position = (anchor + Vec3::from_array(*position) * unit).to_array();
        *normal = (Vec3::from_array(*normal) / unit).normalize_or_zero().to_array();
    }
}

fn board(out: &mut SurfaceMeshData, bounds: [f32; 6], color: [f32; 3]) {
    bridge_craft_block(out, bounds, 0.13, color, -1., 1.);
}

fn porch(out: &mut SurfaceMeshData, snow: bool) {
    // The planter and woodpile sit behind the rails. Leave both approach
    // tiles and the full width of the existing stairs open at the center.
    for (left, right, bays) in [(2.8, 12.1, 1), (36.5, 61.2, 2)] {
        board(out, [left, right, 0.2, 1.55, -4.7, -0.38], CEDAR);
        board(out, [left, right, 1.58, 2.08, -2.6, -0.3], HONEY);
        for i in 0..=bays {
            let x = left + 0.87 + (right - left - 1.74) * i as f32 / bays as f32;
            board(out, [x - 0.82, x + 0.82, 0., 8.8, -2.57, -0.73], CEDAR);
            board(out, [x - 1., x + 1., 8.3, 9.14, -2.8, -0.49], HONEY);
        }
        for y in [3., 6.95] {
            board(out, [left, right, y, y + 0.96, -2.28, -1.02], HONEY);
        }
        if snow {
            board(out, [left, right, 7.91, 8.38, -2.36, -0.94], [0.78, 0.88, 0.97]);
        }
    }
}

fn picture_window(out: &mut SurfaceMeshData) {
    // A continuous sill below three green casements. The panes and the
    // curtains stay behind the trim so their night lighting remains live.
    for x in [36.94, 43.36, 49.78, 56.2] {
        board(out, [x - 0.54, x + 0.54, 9.3, 21.8, -11.32, -9.8], SPRUCE);
    }
    for y in [9., 17.3, 21.3] {
        board(out, [36.31, 56.83, y, y + 0.91, -11.35, -9.69], SPRUCE);
    }
    board(out, [35.78, 57.38, 8.35, 9.17, -11.56, -9.04], HONEY);
}

fn frieze(out: &mut SurfaceMeshData) {
    // Low ridges above Superior. Offset each layer toward the street,
    // leaving the round loft window as the sun above the nearer ridge.
    board(out, [10.4, 53.6, 33.6, 39.95, -4.1, -2.05], CEDAR);
    board(out, [10.9, 53.1, 34., 39.45, -2.17, -1.81], [0.91, 0.57, 0.23]);
    let mut ridge = |profile: &[[f32; 2]], depth: f32, color: [f32; 4]| {
        for segment in profile.windows(2) {
            let [x0, y0] = segment[0];
            let [x1, y1] = segment[1];
            append_solid_quad(
                out,
                [[x0, 34., depth], [x1, 34., depth], [x1, y1, depth], [x0, y0, depth]],
                Vec3::Z.to_array(),
                color,
            );
        }
    };
    ridge(
        &[
            [11., 35.5], [18., 40.4], [22., 38.7], [27., 42.4],
            [32., 39.4], [40., 41.7], [43., 39.], [46., 39.9], [53., 35.7],
        ],
        -1.62,
        [0.09, 0.32, 0.36, 1.],
    );
    ridge(
        &[
            [11., 36.1], [18., 37.6], [24., 36.1], [31., 38.3],
            [38., 35.9], [45., 38.1], [53., 35.4],
        ],
        -1.4,
        [0.014, 0.078, 0.077, 1.],
    );
    board(out, [10.28, 53.72, 33.65, 34.69, -2.7, -1.08], HONEY);
}
