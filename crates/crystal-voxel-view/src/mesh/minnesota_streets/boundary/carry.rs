//! A cedar canoe on its winter trestles and the canvas kit under the rack.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::{BARK, BIRCH, CEDAR, GRANITE, IVORY, LAKE, Model, OXIDE, Paint, shade};

const LEATHER: Paint = [0.144, 0.045, 0.015];
const CANVAS: Paint = [0.29, 0.236, 0.082];
const BRASS: Paint = [0.895, 0.49, 0.128];
const WOOL: Paint = [0.057, 0.167, 0.131];

impl Model<'_> {
    pub(super) fn canvas_pack(&mut self) {
        self.mass(
            &[
                [-0.06, 0., 0., 0.61, 0.33],
                [0.02, 0.24, 0., 0.78, 0.42],
                [0., 0.84, -0.04, 0.68, 0.42],
                [-0.02, 1., -0.09, 0.58, 0.32],
            ],
            CANVAS,
        );
        self.mass(
            &[
                [0., 0.64, 0.03, 0.72, 0.43],
                [0., 0.89, 0., 0.75, 0.46],
                [0., 1.04, -0.02, 0.64, 0.36],
            ],
            shade(CANVAS, 1.28),
        );
        // A blanket rolled across the flap. Continue each leather strap
        // around the whole roll and down to its little brass buckle.
        for i in 0..12 {
            let edge = |k: i32| {
                let (s, c) = (TAU * k as f32 / 12.).sin_cos();
                Vec3::new(0., 0.18 * c, 0.2 * s)
            };
            let (a, b) = (edge(i), edge(i + 1));
            let end = |x: f32| Vec3::new(x, 1.18, -0.04);
            for (x, y, color) in [
                (-0.76, -0.36, WOOL),
                (-0.36, -0.26, LEATHER),
                (-0.26, 0.26, WOOL),
                (0.26, 0.36, LEATHER),
                (0.36, 0.76, WOOL),
            ] {
                self.face([end(x) + a, end(x) + b, end(y) + b, end(y) + a], color);
            }
            for x in [-0.76, 0.76] {
                let center = end(x);
                for (l, h, color) in [
                    (0., 0.31, shade(WOOL, 0.6)),
                    (0.31, 0.66, WOOL),
                    (0.66, 1., shade(WOOL, 1.55)),
                ] {
                    let (u, v) = if x < 0. { (b, a) } else { (a, b) };
                    self.face([u * h, v * h, v * l, u * l].map(|p| center + p), color);
                }
            }
        }
        for x in [-0.31, 0.31] {
            self.stave([x, 1.25, 0.13], [x, 0.89, 0.414], [0.043; 2], LEATHER);
            self.stave([x, 0.9, 0.41], [x, 0.23, 0.393], [0.042; 2], LEATHER);
            self.stave(
                [x - 0.08, 0.55, 0.42],
                [x + 0.08, 0.55, 0.42],
                [0.056; 2],
                BRASS,
            );
        }
    }

    /// Thin blade with a raised spine and a cedar tip. Keep the blade
    /// perpendicular to the canoe so its face shows from the bank.
    pub(super) fn paddle(&mut self, grip: Vec3, tip: Vec3, width: f32) {
        let across = Vec3::Z.cross((tip - grip).normalize());
        let section = |t: f32, breadth: f32| {
            let p = grip.lerp(tip, t);
            let rib = across * width * breadth;
            let spine = Vec3::Z * width * 0.19;
            [p - rib, p - spine, p + rib, p + spine]
        };
        self.stave(
            grip.to_array(),
            grip.lerp(tip, 0.7).to_array(),
            [0.055; 2],
            BIRCH,
        );
        self.stave(
            (grip - across * 0.13).to_array(),
            (grip + across * 0.13).to_array(),
            [0.075; 2],
            CEDAR,
        );
        let mut lo = section(0.68, 0.23);
        for (t, w, color) in [
            (0.77, 0.86, CEDAR),
            (0.90, 1., BIRCH),
            (0.93, 0.99, LAKE),
            (0.96, 0.93, IVORY),
            (0.99, 0.71, CEDAR),
            (1., 0.37, CEDAR),
        ] {
            let hi = section(t, w);
            for j in 0..4 {
                let k = (j + 1) % 4;
                self.face([lo[j], lo[k], hi[k], hi[j]], color);
            }
            lo = hi;
        }
        self.face(lo, CEDAR);
    }

    pub(super) fn portage_stand(&mut self) {
        // Start at the join, one walking square east of the first plot center.
        self.origin.x += 2. * self.scale.x;
        for x in [-1.86, 1.86] {
            for z in [-1., 1.] {
                self.stave([x, 0., z], [x, 1.81, z * 0.49], [0.14, 0.11], BARK);
            }
            self.stave([x, 1.61, -0.98], [x, 1.61, 0.98], [0.13; 2], CEDAR);
            self.stone([x * 1.56, 0., -0.64], [0.62, 0.45, 0.71], GRANITE);
        }

        // The gunwales rise at the ends of a canoe. Stored upside down,
        // both stems hang below the inverted center section on the stands.
        for side in [-1., 1.] {
            let section = |t: f32| {
                let w = (0.997 - t * t) * 0.91 + 0.035;
                let z = side * w;
                let y = 1.88 - t.powi(4) * 0.84;
                let x = t * 3.67;
                [
                    Vec3::new(x, y, z * 0.95),
                    Vec3::new(x, y + 0.11, z),
                    Vec3::new(x * 0.996, y + 0.19, z),
                    Vec3::new(x * 0.986, y + 0.67, z * 0.92),
                    Vec3::new(x * 0.959, y + 0.91, z * 0.61),
                    Vec3::new(x * 0.937, y + 1., 0.),
                ]
            };
            let mut low = section(-1.);
            for k in -15..=16 {
                let high = section(k as f32 / 16.);
                for (i, paint) in [CEDAR, IVORY, OXIDE, shade(OXIDE, 0.9), OXIDE]
                    .into_iter()
                    .enumerate()
                {
                    let tint = if matches!(k, -8 | 9) {
                        LEATHER
                    } else if self.snow && i >= 4 {
                        [0.845, 0.922, 0.98]
                    } else {
                        paint
                    };
                    let mut face = [low[i], high[i], high[i + 1], low[i + 1]];
                    if side < 0. {
                        face.reverse();
                    }
                    self.face(face, tint);
                }
                low = high;
            }
        }
        self.paddle(
            Vec3::new(-2.87, 1.21, 0.88),
            Vec3::new(2.79, 1.29, 0.88),
            0.26,
        );
        self.canvas_pack();
    }
}
