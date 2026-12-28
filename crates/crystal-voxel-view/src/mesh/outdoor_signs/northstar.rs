//! Cedar notice boards fitted around the original, live inscription.
//! The shallow copper roof and its drip rails stay inside the old cap.

use bevy::prelude::Vec3;

use crate::mesh::{SurfaceMeshData, append_solid_quad, modeled_interiors};

type Paint = [f32; 3];
const CEDAR: Paint = [0.43, 0.141, 0.047];
const HEARTWOOD: Paint = [0.206, 0.062, 0.023];
const BRASS: Paint = [0.94, 0.542, 0.135];
const IRON: Paint = [0.021, 0.061, 0.073];
const ENAMEL: Paint = [0.014, 0.18, 0.19];

struct Board<'a> {
    mesh: &'a mut SurfaceMeshData,
    origin: Vec3,
    scale: Vec3,
}

impl Board<'_> {
    fn point(&self, p: [f32; 3]) -> Vec3 {
        self.origin + Vec3::from_array(p) * self.scale
    }

    fn block(&mut self, low: [f32; 3], high: [f32; 3], paint: Paint) {
        let a = self.point(low);
        let b = self.point(high);
        modeled_interiors::architecture_box(self.mesh, [a.x, b.x, a.y, b.y, a.z, b.z], paint);
    }

    fn face(&mut self, points: [[f32; 3]; 4], [r, g, b]: Paint) {
        let vertices = points.map(|p| self.point(p));
        let [a, b0, c, _] = vertices;
        let normal = (b0 - a).cross(c - a).normalize();
        append_solid_quad(
            self.mesh,
            vertices.map(|p| p.to_array()),
            normal.to_array(),
            [r, g, b, 1.],
        );
    }

    fn cap(&mut self, eave: f32, snow: bool) {
        // Both slopes share a ridge. The brass edge wraps both gable ends.
        self.block([0., eave - 0.024, 0.], [1., eave, 1.], BRASS);
        for (a, b, c, d) in [(0., eave, 0.5, 1.), (0.5, 1., 1., eave)] {
            self.face([[0., b, a], [0., d, c], [1., d, c], [1., b, a]], ENAMEL);
        }
        if snow {
            // The actual copper notice roof catches a thin snow sheet.
            // Inset from brass drips and copper ridge; preserve the original
            // fitted plot and exact maximum height, inscription untouched.
            let h = |z: f32| (eave + (1. - eave) * (1. - (2. * z - 1.).abs()) + 0.014).min(1.);
            for (a, b) in [(0.035, 0.479), (0.521, 0.965)] {
                self.face(
                    [
                        [0.02, h(a), a],
                        [0.02, h(b), b],
                        [0.98, h(b), b],
                        [0.98, h(a), a],
                    ],
                    [0.90, 0.96, 0.99],
                );
            }
        }
        for (x, a, b) in [(0., 1., 0.), (1., 0., 1.)] {
            self.face(
                [[x, eave, a], [x, 1., 0.5], [x, eave, b], [x, eave, a]],
                IRON,
            );
        }
    }

    // Pressed four-point compass with bright and shaded facets.
    fn star(&mut self, y: f32, z: f32, radius: f32) {
        for i in 0..4 {
            let point = |angle: f32, r: f32| {
                let (s, c) = angle.sin_cos();
                [0.5 + c * r, y + s * r, z]
            };
            let angle = i as f32 * std::f32::consts::FRAC_PI_2;
            let center = [0.5, y, z + 0.063];
            let tip = point(angle, radius);
            for (turn, paint) in [(-1., [0.69, 0.285, 0.044]), (1., [1., 0.813, 0.319])] {
                let inner = point(angle + turn * std::f32::consts::FRAC_PI_4, radius * 0.43);
                let (a, b) = if turn > 0. {
                    (tip, inner)
                } else {
                    (inner, tip)
                };
                self.face([center, a, b, center], paint);
            }
        }
    }
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    [west, east, north, south]: [f32; 4],
    height: f32,
    [left, right, bottom, top, front]: [f32; 5],
    snow: bool,
) {
    let mut board = Board {
        mesh,
        origin: Vec3::new(west, 0., north),
        scale: Vec3::new(east - west, height, south - north),
    };
    let eave = top + 0.062;
    for x in [0.112, 0.888] {
        board.block([x - 0.056, 0., 0.25], [x + 0.056, eave, 0.62], CEDAR);
        board.block([x - 0.071, 0., 0.21], [x + 0.071, 0.087, 0.66], IRON);
        board.block([x - 0.066, 0.087, 0.22], [x + 0.066, 0.111, 0.65], BRASS);
    }
    board.block([0.038, 0.225, 0.18], [0.962, eave - 0.024, 0.68], HEARTWOOD);
    board.block(
        [0.06, 0.254, 0.68],
        [0.94, eave - 0.035, front - 0.055],
        ENAMEL,
    );
    board.block(
        [left - 0.021, bottom - 0.02, front - 0.055],
        [right + 0.021, top + 0.019, front - 0.012],
        BRASS,
    );
    board.block([0.027, 0.217, 0.15], [0.973, 0.26, front], CEDAR);
    let y = (bottom + 0.24) * 0.5;
    let radius = (bottom - 0.29) * 0.43;
    for (a, b) in [(0.105, 0.46 - radius), (0.54 + radius, 0.895)] {
        board.block(
            [a, y - 0.012, front - 0.055],
            [b, y + 0.012, front - 0.02],
            BRASS,
        );
    }
    board.star(y, front - 0.042, radius);
    board.cap(eave, snow);
}

/// Authentic early-town notice: the original plain oak board, dark framing,
/// horizontal fastening rails and weathered rectangular top. The exact live
/// inscription aperture is supplied by the original owner, unchanged.
pub(super) fn append_early_wood(
    mesh: &mut SurfaceMeshData,
    [w, e, n, s]: [f32; 4],
    height: f32,
    [left, right, bottom, top, front]: [f32; 5],
    snow: bool,
) {
    const OAK: Paint = [0.47, 0.34, 0.18];
    const OAK_LIGHT: Paint = [0.64, 0.50, 0.31];
    const SHADE: Paint = [0.24, 0.15, 0.075];
    const EDGE: Paint = [0.13, 0.10, 0.07];
    let mut board = Board {
        mesh,
        origin: Vec3::new(w, 0., n),
        scale: Vec3::new(e - w, height, s - n),
    };
    // Two dark, modest square legs run directly into the assembled sign,
    // matching the narrow sides of the authentic 16px board.
    for x in [0.12, 0.88] {
        board.block([x - 0.052, 0., 0.25], [x + 0.052, 0.89, 0.70], SHADE);
        board.block([x - 0.062, 0., 0.22], [x + 0.062, 0.075, 0.73], EDGE);
    }
    board.block([0.065, 0.19, 0.18], [0.935, 0.91, front - 0.055], OAK);
    // Native plank courses wrap the exact live letter crop. Never draw a
    // fabricated replacement inscription or obscure its UV rectangle.
    board.block([0.042, 0.17, 0.16], [0.958, 0.23, front - 0.018], SHADE);
    board.block([0.042, 0.23, 0.16], [0.958, 0.265, front - 0.01], OAK_LIGHT);
    for (y0, y1) in [(0.265, 0.43), (0.442, bottom - 0.022), (top + 0.021, 0.89)] {
        board.block([0.083, y0, 0.68], [0.917, y1, front - 0.023], OAK_LIGHT);
    }
    for side in [(0.083, left - 0.015), (right + 0.015, 0.917)] {
        board.block(
            [side.0, bottom - 0.022, 0.68],
            [side.1, top + 0.021, front - 0.012],
            OAK_LIGHT,
        );
    }
    board.block(
        [left - 0.019, bottom - 0.019, front - 0.031],
        [right + 0.019, top + 0.019, front - 0.009],
        SHADE,
    );
    for x in [0.1, 0.90] {
        for y in [0.27, 0.83] {
            board.block(
                [x - 0.015, y - 0.015, front - 0.021],
                [x + 0.015, y + 0.015, front + 0.003],
                EDGE,
            );
        }
    }
    // Flat weather cap with a very slight exposed bevel, not a teal gable.
    // Clear and winter have the same complete physical envelope. Only the
    // upper sheet receives pale frost, the inscription remains unobstructed.
    board.block([0.018, 0.89, 0.06], [0.982, 0.94, 0.92], SHADE);
    board.block(
        [0.035, 0.94, 0.085],
        [0.965, 0.968, 0.895],
        if snow { [0.89, 0.94, 0.96] } else { OAK_LIGHT },
    );
}
