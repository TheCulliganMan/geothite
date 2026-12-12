//! Small airshow models in source pixels. Positive X is the nose and
//! positive Z is the right wing. The basket hangs below the envelope.

use std::f32::consts::TAU;

use bevy::prelude::Vec3;

use crate::mesh::SurfaceMeshData;

type Paint = [f32; 4];

pub(super) const CORAL: Paint = [0.99, 0.037, 0.083, 1.];
pub(super) const LAGOON: Paint = [0.012, 0.68, 0.54, 1.];
pub(super) const BLUE: Paint = [0.022, 0.20, 0.89, 1.];
pub(super) const PLUM: Paint = [0.392, 0.036, 0.685, 1.];
pub(super) const GOLD: Paint = [1., 0.53, 0.016, 1.];
const IVORY: Paint = [1., 0.934, 0.748, 1.];
const BRONZE: Paint = [0.49, 0.20, 0.052, 1.];
const NIGHT: Paint = [0.021, 0.043, 0.098, 1.];
const GLASS: Paint = [0.063, 0.32, 0.535, 1.];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Aircraft {
    Balloon,
    Airship,
    Sailplane,
}

fn face(mesh: &mut SurfaceMeshData, points: [Vec3; 4], paint: Paint) {
    let [a, b, _, d] = points;
    let normal = (b - a).cross(d - a).normalize();
    let i = mesh.positions.len() as u32;
    mesh.positions.extend(points.map(|p| p.to_array()));
    mesh.normals.extend([normal.to_array(); 4]);
    mesh.colors.extend([paint; 4]);
    mesh.uvs.extend([[0.; 2]; 4]);
    mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}

fn line(mesh: &mut SurfaceMeshData, a: Vec3, b: Vec3, width: f32, paint: Paint) {
    let axis = (b - a).normalize();
    let x = axis.any_orthonormal_vector() * width;
    let y = axis.cross(x);
    for offset in [x, y] {
        face(
            mesh,
            [a - offset, b - offset, b + offset, a + offset],
            paint,
        );
    }
}

// Profiles run from tail to nose for the two rigid aircraft, and from
// skirt to crown for the balloon. The two half-axes allow a flattened
// cabin, a rounded canopy and a narrow tail boom on the same drawing.
fn loft(
    mesh: &mut SurfaceMeshData,
    stations: &[[f32; 4]],
    sides: usize,
    upright: bool,
    paint: impl Fn(usize, usize) -> Paint,
) {
    let point = |[x, y, ry, rz]: [f32; 4], i: usize| {
        let (s, c) = (TAU * (i % sides) as f32 / sides as f32).sin_cos();
        if upright {
            let seam = if i.is_multiple_of(2) { 0.956 } else { 1. };
            Vec3::new(x + ry * c * seam, y, rz * s * seam)
        } else {
            Vec3::new(x, y + c * ry, s * rz)
        }
    };
    for (row, pair) in stations.windows(2).enumerate() {
        for i in 0..sides {
            let mut panel = [
                point(pair[0], i),
                point(pair[0], i + 1),
                point(pair[1], i + 1),
                point(pair[1], i),
            ];
            if upright {
                panel.reverse();
            }
            face(mesh, panel, paint(row, i));
        }
    }
}

fn balloon(mesh: &mut SurfaceMeshData, body: Paint, trim: Paint) {
    // Pairs of panels form twelve inflated gores. The cream band carries
    // a checkerboard round the equator and a scallop at the skirt.
    loft(
        mesh,
        &[
            [0., -4.1, 1.34, 1.34],
            [0., -3.5, 1.48, 1.48],
            [0., -1.6, 3.32, 3.32],
            [0., -0.5, 4.34, 4.34],
            [0., 0.9, 5.01, 5.01],
            [0., 2.22, 5.23, 5.23],
            [0., 3.56, 5.13, 5.13],
            [0., 4.9, 4.56, 4.56],
            [0., 6.06, 3.33, 3.33],
            [0., 6.84, 1.79, 1.79],
            [0., 7.05, 0.03, 0.03],
        ],
        24,
        true,
        |row, i| match (row, i / 2 % 2) {
            (0 | 9, _) => trim,
            (2 | 5, 1) | (4, 0) => IVORY,
            (_, 0) => body,
            _ => trim,
        },
    );
    // Wicker basket, leather rim, suspension lines and a golden burner.
    loft(
        mesh,
        &[
            [0., -7.69, 0.02, 0.02],
            [0., -7.64, 1.19, 1.19],
            [0., -6.98, 1.33, 1.33],
            [0., -6.42, 1.44, 1.44],
            [0., -6.09, 1.45, 1.45],
            [0., -6.2, 0.02, 0.02],
        ],
        8,
        true,
        |row, i| {
            if row >= 3 {
                NIGHT
            } else if (i + row).is_multiple_of(2) {
                BRONZE
            } else {
                GOLD
            }
        },
    );
    for x in [-0.89, 0.89] {
        for z in [-0.89, 0.89] {
            line(
                mesh,
                Vec3::new(x, -6.2, z),
                Vec3::new(x, -3.94, z),
                0.084,
                NIGHT,
            );
        }
    }
    line(mesh, Vec3::Y * -5.1, Vec3::Y * -3.9, 0.4, GOLD);
}

fn airship(mesh: &mut SurfaceMeshData, body: Paint, trim: Paint) {
    loft(
        mesh,
        &[
            [-8.9, 0., 0.03, 0.03],
            [-7.2, 0., 1.29, 1.29],
            [-4.9, 0., 2.28, 2.28],
            [-4.3, 0., 2.5, 2.5],
            [-1.7, 0., 3.01, 3.01],
            [2.35, 0., 3.13, 3.13],
            [5.3, 0., 2.84, 2.84],
            [5.89, 0., 2.61, 2.61],
            [7.31, 0., 1.61, 1.61],
            [8.05, 0., 0.03, 0.03],
        ],
        16,
        false,
        |row, i| match (row, i) {
            (0 | 2 | 6, _) => trim,
            (_, 3 | 4 | 11 | 12) => body,
            (_, 6..=9) => NIGHT,
            _ => IVORY,
        },
    );
    for axis in [Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
        let tip = axis * 3.7 - Vec3::X * 8.8;
        let foot = Vec3::NEG_X * 4.6;
        let shoulder = tip + Vec3::X * 1.7;
        face(mesh, [foot, shoulder, tip, Vec3::NEG_X * 8.3], body);
        line(mesh, tip, shoulder, 0.16, trim);
    }
    // Observation car with five separate windows on each side.
    loft(
        mesh,
        &[
            [-1.95, -2.97, 0.1, 0.08],
            [-1.37, -3.39, 0.83, 0.94],
            [2.51, -3.39, 0.83, 0.94],
            [3.34, -3.08, 0.08, 0.08],
        ],
        8,
        false,
        |_, i| if (3..=4).contains(&i) { trim } else { body },
    );
    for z in [-0.96, 0.96] {
        for i in 0..5 {
            let p = Vec3::new(-1.22 + 0.76 * i as f32, -3.48, z);
            face(
                mesh,
                [
                    p,
                    p + Vec3::X * 0.49,
                    p + Vec3::new(0.49, 0.45, 0.),
                    p + Vec3::Y * 0.45,
                ],
                IVORY,
            );
        }
    }
}

fn sailplane(mesh: &mut SurfaceMeshData, body: Paint, trim: Paint) {
    loft(
        mesh,
        &[
            [-7.45, 0.45, 0.09, 0.09],
            [-6.9, 0.39, 0.41, 0.4],
            [-1.81, 0.13, 0.52, 0.54],
            [1.9, 0., 0.94, 0.98],
            [4.4, -0.08, 0.86, 0.84],
            [5.91, -0.08, 0.37, 0.38],
            [6.1, -0.08, 0.035, 0.035],
        ],
        10,
        false,
        |row, i| {
            if row >= 4 {
                trim
            } else if i == 2 || i == 7 {
                body
            } else {
                IVORY
            }
        },
    );
    loft(
        mesh,
        &[
            [1.11, 0.58, 0.18, 0.16],
            [2.47, 0.91, 0.76, 0.83],
            [3.61, 0.93, 0.75, 0.81],
            [4.81, 0.63, 0.13, 0.13],
        ],
        10,
        false,
        |_, i| if i == 0 { GLASS } else { NIGHT },
    );
    for side in [-1., 1.] {
        // Swept, dihedral wings with camber, paired racing bands and
        // turned-up tips. Rotate the complete airframe around its spar.
        let section = |t: f32| {
            let p = Vec3::new(
                0.48 - 1.42 * t,
                0.22 + 1.13 * t + t.powi(12) * 0.75,
                side * 8.3 * t,
            );
            let chord = Vec3::X * (1.68 - t * 1.06);
            [p - chord, p + Vec3::Y * (0.41 - t * 0.25), p + chord]
        };
        for i in 0..10 {
            let [a, b, c] = section(i as f32 * 0.1);
            let [d, e, f] = section((i + 1) as f32 * 0.1);
            let color = match i {
                6 | 8 => IVORY,
                7 | 9 => trim,
                _ => body,
            };
            face(mesh, [a, b, e, d], color);
            face(mesh, [b, c, f, e], color);
            face(mesh, [c, a, d, f], IVORY);
        }
        let end = Vec3::new(-7.13, 0.83, side * 3.1);
        face(
            mesh,
            [
                Vec3::new(-7.26, 0.61, 0.),
                Vec3::new(-4.92, 0.61, 0.),
                end + Vec3::X,
                end,
            ],
            trim,
        );
    }
    face(
        mesh,
        [
            Vec3::new(-7.27, 0.36, 0.),
            Vec3::new(-5.18, 0.32, 0.),
            Vec3::new(-6.82, 2.67, 0.),
            Vec3::new(-7.73, 2.67, 0.),
        ],
        body,
    );
}

impl Aircraft {
    pub(super) fn model(self, colors: [Paint; 2]) -> SurfaceMeshData {
        let mut mesh = SurfaceMeshData::default();
        let [body, trim] = colors;
        match self {
            Self::Balloon => balloon(&mut mesh, body, trim),
            Self::Airship => airship(&mut mesh, body, trim),
            Self::Sailplane => sailplane(&mut mesh, body, trim),
        }
        mesh
    }
}

// A diffuse contact with the plaza, fading out completely at its rim.
pub(super) fn shadow() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    let ring = |i: usize| {
        let (s, c) = (TAU * i as f32 / 24.).sin_cos();
        Vec3::new(c, 0., s)
    };
    for i in 0..24 {
        let a = ring(i);
        let b = ring(i + 1);
        face(
            &mut mesh,
            [a * 0.03, b * 0.03, b, a],
            [0.013, 0.026, 0.067, 0.19],
        );
        let end = mesh.colors.len();
        mesh.colors[end - 2][3] = 0.;
        mesh.colors[end - 1][3] = 0.;
    }
    mesh
}
