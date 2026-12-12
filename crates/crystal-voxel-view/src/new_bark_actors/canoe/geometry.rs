//! Sweep paired half-sections from stern to bow. Each strake has its own
//! outward face, so the painted hull and the cedar lining remain hollow.
use bevy::prelude::Vec3;

use crate::bicycle::{self, PaddleStroke};
use crate::mesh::SurfaceMeshData;

type Paint = [f32; 4];

const RUBY: Paint = [0.73, 0.034, 0.028, 1.];
const OXBLOOD: Paint = [0.31, 0.014, 0.019, 1.];
const ASH: Paint = [0.87, 0.53, 0.206, 1.];
const CEDAR: Paint = [0.47, 0.18, 0.054, 1.];
const WALNUT: Paint = [0.17, 0.052, 0.023, 1.];
const CREAM: Paint = [1.0, 0.85, 0.49, 1.];

fn quad(mesh: &mut SurfaceMeshData, [a, b, c, d]: [Vec3; 4], paint: Paint) {
    let normal = (c - a).cross(d - b).normalize();
    let base = mesh.positions.len() as u32;
    for vertex in [a, b, c, d] {
        mesh.positions.push(vertex.to_array());
        mesh.normals.push(normal.to_array());
        mesh.uvs.push([0., 0.]);
        mesh.colors.push(paint);
    }
    mesh.indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn section(z: f32, side: f32) -> [Vec3; 11] {
    let t = z / 1.06;
    let w = side * (0.36 - 0.345 * t * t);
    let rise = 0.145 * t.powi(4);
    let p = |width, y| Vec3::new(w * width, y, z);
    [
        p(0., -0.105 + rise),
        p(0.73, -0.041 + rise),
        p(0.94, 0.078 + rise),
        p(0.99, 0.205 + rise),
        p(1., 0.234 + rise),
        p(1., 0.266 + rise),
        p(1., 0.30 + rise),
        p(0.87, 0.30 + rise),
        p(0.87, 0.245 + rise),
        p(0.69, 0.060 + rise),
        p(0., 0.060 + rise),
    ]
}

pub(super) fn hull() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    let colors = [
        OXBLOOD, OXBLOOD, RUBY, CREAM, RUBY, WALNUT, ASH, WALNUT, CEDAR, WALNUT,
    ];
    for side in [-1., 1.] {
        let mut previous = section(-1.06, side);
        for i in 1..=24 {
            let current = section((i as f32 - 12.) * (1.06 / 12.), side);
            for (j, paint) in colors.into_iter().enumerate() {
                let mut corners = [previous[j], previous[j + 1], current[j + 1], current[j]];
                if side < 0. {
                    corners.reverse();
                }
                quad(&mut mesh, corners, paint);
            }
            previous = current;
        }
    }
    // Bright end decks slope up to the stems. A short ash thwart braces
    // the stern, leaving the footwell open in front of the paddler.
    for end in [-1., 1.] {
        for i in 8..12 {
            let z = end * i as f32 * (1.06 / 12.);
            let next = z + end * (1.06 / 12.);
            let edge = |z, side| section(z, side)[7];
            quad(
                &mut mesh,
                [
                    edge(z, -end),
                    edge(next, -end),
                    edge(next, end),
                    edge(z, end),
                ],
                RUBY,
            );
        }
        bicycle::tube(
            &mut mesh,
            Vec3::new(0., 0.024, end * 1.06),
            Vec3::new(0., 0.448, end * 1.06),
            0.018,
            OXBLOOD,
        );
        bicycle::tube(
            &mut mesh,
            Vec3::new(-0.19, 0.321, end * 0.74),
            Vec3::new(0.19, 0.321, end * 0.74),
            0.018,
            ASH,
        );
    }
    // The North Star marks the bow from above. Follow the rise of the deck.
    let inlay = |x: f32, z: f32| {
        let z = 0.836 + z;
        Vec3::new(x, section(z, 1.)[7].y + 0.003, z)
    };
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let mut facet = [
                inlay(0., 0.),
                inlay(0., z * 0.096),
                inlay(x * 0.022, z * 0.022),
                inlay(x * 0.079, 0.),
            ];
            if x != z {
                facet.swap(1, 3);
            }
            quad(&mut mesh, facet, CREAM);
        }
    }
    for i in -4..=4 {
        let z = i as f32 * 0.15;
        let rib = section(z, 1.);
        let x = rib[9].x;
        bicycle::tube(
            &mut mesh,
            Vec3::new(-x, 0.063, z),
            Vec3::new(x, 0.063, z),
            0.011,
            CEDAR,
        );
        for sign in [-1., 1.] {
            let [.., top, bottom, _] = section(z, sign);
            bicycle::tube(&mut mesh, bottom, top, 0.011, ASH);
        }
    }
    let y = PaddleStroke::BENCH_HEIGHT;
    for (z, half_width, depth) in [(0., 0.312, 0.092), (-0.52, 0.25, 0.036)] {
        let x = Vec3::X * half_width;
        let f = Vec3::new(0., y, z + depth);
        let b = Vec3::new(0., y, z - depth);
        let drop = Vec3::Y * 0.037;
        quad(&mut mesh, [b - x, f - x, f + x, b + x], ASH);
        quad(&mut mesh, [f - x, f - x - drop, f + x - drop, f + x], CEDAR);
        quad(&mut mesh, [b + x, b + x - drop, b - x - drop, b - x], CEDAR);
    }
    mesh
}

pub(super) fn paddle() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    bicycle::tube(
        &mut mesh,
        Vec3::NEG_X * 0.056,
        Vec3::X * 0.056,
        0.021,
        WALNUT,
    );
    bicycle::tube(&mut mesh, Vec3::ZERO, Vec3::NEG_Y * 0.69, 0.015, ASH);
    // Carve the blade down to a thin edge, with a red band near the tip.
    let rings = [
        (0.62, 0.015),
        (0.71, 0.058),
        (0.845, 0.082),
        (0.88, 0.082),
        (0.93, 0.071),
        (0.96, 0.03),
    ];
    for (span, paint) in rings.windows(2).zip([CEDAR, ASH, RUBY, ASH, CEDAR]) {
        for face in [-1., 1.] {
            for side in [-1., 1.] {
                let point = |(depth, width): (f32, f32), edge: bool| {
                    if edge {
                        Vec3::new(width * side, -depth, 0.)
                    } else {
                        Vec3::new(0., -depth, face * 0.016)
                    }
                };
                let mut corners = [
                    point(span[0], false),
                    point(span[1], false),
                    point(span[1], true),
                    point(span[0], true),
                ];
                if side != face {
                    corners.reverse();
                }
                quad(&mut mesh, corners, paint);
            }
        }
    }
    mesh
}

pub(super) fn wake() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    for side in [-1., 1.] {
        for (x, z, run, width) in [
            (0.24, 0.75, 0.83, 0.035),
            (0.39, 0.04, 0.82, 0.024),
            (0.39, -0.5, 0.82, 0.018),
            (0.12, -0.9, 0.64, 0.042),
        ] {
            let p = |t: f32, offset| Vec3::new(side * (x + 0.22 * t + offset), 0., z - run * t);
            quad(
                &mut mesh,
                [
                    p(0., 0.),
                    p(0.34, side * width),
                    p(1., 0.),
                    p(0.34, -side * width),
                ],
                [0.65, 0.96, 0.99, 0.70],
            );
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec3;

    #[test]
    fn canoe_meshes_have_finite_outward_faces_and_a_waterline() {
        let hull = super::hull();
        assert!(hull.positions.iter().any(|p| p[1] < 0.));
        assert!(hull.positions.iter().any(|p| p[1] > 0.4));
        let wake = super::wake();
        assert!(wake.normals.iter().all(|n| n[1] > 0.99));
        for mesh in [hull, wake, super::paddle()] {
            for triangle in mesh.indices.chunks_exact(3) {
                let point = |i: usize| Vec3::from_array(mesh.positions[triangle[i] as usize]);
                let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
                let cross = (point(1) - point(0)).cross(point(2) - point(0));
                assert!(cross.dot(normal) > 0., "degenerate or inverted canoe face");
            }
        }
    }
}
