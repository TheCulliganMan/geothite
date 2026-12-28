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

    fn cap(&mut self, eave: f32,snow:bool) {
        // Both slopes share a ridge. The brass edge wraps both gable ends.
        self.block([0., eave - 0.024, 0.], [1., eave, 1.], BRASS);
        for (a, b, c, d) in [(0., eave, 0.5, 1.), (0.5, 1., 1., eave)] {
            self.face([[0., b, a], [0., d, c], [1., d, c], [1., b, a]], ENAMEL);
        }
        if snow {
            // The actual copper notice roof catches a thin snow sheet.
            // Inset from brass drips and copper ridge; preserve the original
            // fitted plot and exact maximum height, inscription untouched.
            let h=|z:f32| (eave+(1.-eave)*(1.-(2.*z-1.).abs())+0.014).min(1.);
            for (a,b) in [(0.035,0.479),(0.521,0.965)] {
                self.face([[0.02,h(a),a],[0.02,h(b),b],[0.98,h(b),b],[0.98,h(a),a]],[0.90,0.96,0.99]);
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
    board.cap(eave,snow);
}
