//! Painted wooden boats. Model units are source pixels, with the
//! waterline at y=0, bow toward positive X and the mast at x=1.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use crate::mesh::SurfaceMeshData;

type Paint = [f32; 4];

const IVORY: Paint = [1., 0.91, 0.67, 1.];
const INK: Paint = [0.019, 0.047, 0.099, 1.];
const HONEY: Paint = [0.95, 0.44, 0.033, 1.];
const CEDAR: Paint = [0.39, 0.143, 0.041, 1.];
const CHERRY: Paint = [0.89, 0.034, 0.049, 1.];
const LAGOON: Paint = [0.009, 0.51, 0.47, 1.];
const BLUE: Paint = [0.029, 0.255, 0.91, 1.];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hull {
    Canoe,
    Skiff,
    Sunfish,
    Cutter,
    Catboat,
    Sloop,
}

fn panel(mesh: &mut SurfaceMeshData, points: [Vec3; 4], color: Paint) {
    let [a, b, _, d] = points;
    let normal = (b - a).cross(d - a).normalize();
    let i = mesh.positions.len() as u32;
    mesh.positions.extend(points.map(|p| p.to_array()));
    mesh.normals.extend([normal.to_array(); 4]);
    mesh.colors.extend([color; 4]);
    mesh.uvs.extend([[0.; 2]; 4]);
    mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}

impl Hull {
    pub(super) const ALL: [Self; 6] = [
        Self::Canoe,
        Self::Skiff,
        Self::Catboat,
        Self::Sloop,
        Self::Cutter,
        Self::Sunfish,
    ];

    pub(super) fn model(self) -> SurfaceMeshData {
        let mut mesh = SurfaceMeshData::default();
        let (paint, trim, beam, mast, rake) = match self {
            Self::Canoe => return crate::new_bark_actors::canoe::moored(),
            Self::Skiff => return crate::mesh::freshwater::skiff(),
            Self::Sunfish => (HONEY, CHERRY, 2.3, 11.8, 0.55),
            Self::Cutter => (CHERRY, BLUE, 2.7, 13.8, 0.19),
            Self::Catboat => (LAGOON, HONEY, 3.1, 11.2, 0.43),
            Self::Sloop => (BLUE, LAGOON, 2.4, 14.2, 0.08),
        };
        // Transverse sections with a rising bow, softly rounded sides,
        // a dark keel below the waves and a contrasting sheer stripe.
        let station = |i: usize, side: f32| {
            let t = i as f32 / 5. - 1.;
            let z = side * (beam * (1. - t * t) + 0.09 + 0.33 * (1. - t));
            let x = 7.4 * t;
            let y = 1.94 + 0.81 * t.powi(4) + 0.23 * t;
            [
                Vec3::new(x * 0.67, -1.45, z * 0.35),
                Vec3::new(x * 0.9, 0.26, z * 0.84),
                Vec3::new(x * 0.98, y - 0.41, z * 0.98),
                Vec3::new(x, y, z),
            ]
        };
        for i in 0..10 {
            for side in [1., -1.] {
                let a = station(i, side);
                let b = station(i + 1, side);
                for (j, color) in [INK, paint, IVORY].into_iter().enumerate() {
                    let mut panel_points = [a[j], b[j], b[j + 1], a[j + 1]];
                    if side < 0. {
                        panel_points.reverse();
                    }
                    panel(&mut mesh, panel_points, color);
                }
            }
            let deck = |n, side| station(n, side)[3];
            panel(
                &mut mesh,
                [deck(i, 1.), deck(i + 1, 1.), deck(i + 1, -1.), deck(i, -1.)],
                if i == 2 || i == 7 { HONEY } else { CEDAR },
            );
        }
        for i in [0, 10] {
            let (a, b) = (station(i, 1.), station(i, -1.));
            for j in 0..3 {
                panel(&mut mesh, [a[j], b[j], b[j + 1], a[j + 1]], paint);
            }
        }
        let spar = |angle: f32, y| Vec3::new(1. + angle.cos() * 0.24, y, angle.sin() * 0.24);
        for i in 0..6 {
            let a = i as f32 * PI / 3.;
            let b = a + PI / 3.;
            panel(
                &mut mesh,
                [spar(a, 1.), spar(a, mast), spar(b, mast), spar(b, 1.)],
                INK,
            );
        }
        // The mainsail tapers and bellies out between its seams. The
        // catboat carries a single wide sail and no forward jib.
        for (span, top) in [(-7.6, mast - 1.65), (5.55, mast - 3.1)] {
            let jib = span > 0.;
            if jib && self == Self::Catboat {
                continue;
            }
            let point = |i: usize, j: usize| {
                let u = i as f32 / 6.;
                let v = j as f32 / 5.;
                let width = 1. - (1. - if jib { 0.065 } else { rake }) * v;
                Vec3::new(
                    1. + span * (u * width + 0.045),
                    3.13 + (top - 3.13) * v + u * 0.37,
                    (0.34 * u + 1.37 * (u * PI).sin()) * width,
                )
            };
            for i in 0..6 {
                for j in 0..5 {
                    let color = if jib {
                        if j == 1 { IVORY } else { trim }
                    } else if self == Self::Catboat || self == Self::Cutter {
                        if (i / 2 + j) % 2 == 0 { paint } else { IVORY }
                    } else {
                        [paint, IVORY, trim, IVORY, paint][j]
                    };
                    panel(
                        &mut mesh,
                        [
                            point(i, j),
                            point(i + 1, j),
                            point(i + 1, j + 1),
                            point(i, j + 1),
                        ],
                        color,
                    );
                }
            }
        }
        let fly = |u: f32, edge: f32| {
            Vec3::new(
                1. - 4.6 * u,
                mast - 0.62 + edge * (0.71 - 0.65 * u),
                0.45 * (u * 5.).sin(),
            )
        };
        for i in 0..5 {
            let a = i as f32 / 5.;
            let b = a + 0.2;
            panel(
                &mut mesh,
                [fly(a, 1.), fly(b, 1.), fly(b, -1.), fly(a, -1.)],
                trim,
            );
        }
        mesh
    }
}

// Broken arcs leave the water and its actual reflection visible through
// the wake. The wake remains level even when the hull heels.
pub(super) fn wake() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    for side in [-1., 1.] {
        for (size, start, end) in [(1.0, 0.17, 2.88), (1.27, 0.65, 1.8), (1.18, 2.35, 3.05)] {
            let edge = |i: usize, offset: f32| {
                let u = i as f32 / 12.;
                let a = start + (end - start) * u;
                let r = size + offset * (0.013 + 0.086 * (u * PI).sin());
                Vec3::new(8.4 * r * a.cos(), 0.135, side * 4. * r * a.sin())
            };
            for i in 0..12 {
                panel(
                    &mut mesh,
                    [edge(i, 0.), edge(i + 1, 0.), edge(i + 1, 1.), edge(i, 1.)],
                    [0.48, 0.91, 0.95, 1.],
                );
            }
        }
    }
    mesh
}
