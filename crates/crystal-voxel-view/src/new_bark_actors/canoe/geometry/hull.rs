//! A wood-and-canvas solo canoe. Both ends turn up from the keel into a
//! narrow brass stem. The decks, ribs and rails share the same stations.

use bevy::prelude::Vec3;

use super::{
    ASH, BRASS, CEDAR, CREAM, HALF_BEAM, HALF_LENGTH, INK, OXBLOOD, Paint, RUBY, WALNUT, quad, triangle,
};
use crate::bicycle::{self, PaddleStroke};
use crate::mesh::SurfaceMeshData;

const STATIONS: i32 = 24;
const RAIL: usize = 12;
const INWALE: usize = 13;
const LINING: usize = 16;
const HALF_SECTION: [Paint; 21] = [
    OXBLOOD, OXBLOOD, OXBLOOD, [0.51, 0.016, 0.019, 1.],
    RUBY, RUBY, RUBY, CREAM, RUBY, BRASS,
    WALNUT, CEDAR, ASH, CEDAR, WALNUT, CEDAR,
    [0.65, 0.314, 0.109, 1.], CEDAR, [0.56, 0.242, 0.072, 1.],
    CEDAR, [0.36, 0.138, 0.047, 1.],
];

type Section = [Vec3; HALF_SECTION.len() + 1];

fn section(t: f32, side: f32) -> Section {
    let beam = side * (HALF_BEAM - 0.252 * t * t - 0.084 * t.powi(4));
    let rise = 0.035 * t * t + 0.138 * t.powi(8);
    let z = t * HALF_LENGTH;
    let end = t.powi(5);
    let p = |width, height, sweep| Vec3::new(beam * width, height, z + end * sweep);
    let floor = PaddleStroke::FLOOR_HEIGHT + 0.26 * rise;
    [
        p(0., -0.10 + 0.39 * rise, -0.178),
        p(0.43, -0.084 + 0.42 * rise, -0.124),
        p(0.69, -0.048 + 0.49 * rise, -0.066),
        p(0.83, 0.008 + 0.58 * rise, -0.013),
        p(0.923, 0.076 + 0.68 * rise, 0.021),
        p(0.976, 0.153 + 0.79 * rise, 0.042),
        p(0.997, 0.216 + 0.91 * rise, 0.044),
        p(1., 0.229 + 0.95 * rise, 0.041),
        p(1., 0.245 + 0.96 * rise, 0.036),
        p(0.998, 0.266 + rise, 0.027),
        p(1.012, 0.272 + rise, 0.024),
        p(1.022, 0.295 + rise, 0.008),
        p(1., 0.305 + rise, 0.),
        p(0.89, 0.305 + rise, 0.),
        p(0.878, 0.295 + rise, 0.),
        p(0.88, 0.265 + rise, 0.),
        p(0.914, 0.257 + rise, 0.),
        p(0.899, 0.193 + 0.86 * rise, 0.),
        p(0.85, 0.122 + 0.65 * rise, 0.),
        p(0.748, 0.07 + 0.46 * rise, -0.053),
        p(0.631, floor, -0.114),
        p(0., floor, -0.114),
    ]
}

/// Keep the finish continuous along each strake, with sharp edges where
/// the brass trim and wooden gunwales meet the canvas.
fn sweep(mesh: &mut SurfaceMeshData, side: f32) {
    let stations: Vec<_> = (-STATIONS..=STATIONS)
        .map(|i| section(i as f32 / STATIONS as f32, side))
        .collect();
    for (j, paint) in HALF_SECTION.into_iter().enumerate() {
        let start = mesh.positions.len() as u32;
        for (i, here) in stations.iter().enumerate() {
            let before = &stations[i.saturating_sub(1)];
            let after = &stations[(i + 1).min(stations.len() - 1)];
            for k in [j, j + 1] {
                let round = (j < 7 && k > 0 && k < 7) || (j >= LINING && (17..21).contains(&k));
                let across = if round { here[k + 1] - here[k - 1] } else { here[j + 1] - here[j] };
                let n = across.cross(after[k] - before[k]).normalize() * side;
                mesh.positions.push(here[k].to_array());
                mesh.normals.push(n.to_array());
                mesh.colors.push(paint);
                mesh.uvs.push([0., 0.]);
            }
            if i > 0 {
                let a = start + 2 * (i as u32 - 1);
                let mut faces = [a, a + 1, a + 3, a, a + 3, a + 2];
                if side < 0. {
                    faces.reverse();
                }
                mesh.indices.extend(faces);
            }
        }
    }
}

fn deck(mesh: &mut SurfaceMeshData, end: f32) {
    let left = section(end, -end);
    let right = section(end, end);
    triangle(mesh, [left[0], right[1], left[1]], BRASS);
    for j in 1..RAIL {
        quad(mesh, [left[j], right[j], right[j + 1], left[j + 1]], BRASS);
    }
    // A dark inset and a narrow rim of honey-coloured wood, flush with
    // the inside edges of the gunwales right to the tip of the boat.
    let edge = |i| section(end * i as f32 / STATIONS as f32, end)[INWALE];
    let first = 15;
    let point = |v: Vec3, u| Vec3::new(v.x * u, v.y, v.z);
    for i in first..STATIONS {
        let (a, b) = (edge(i), edge(i + 1));
        for (u, v, color) in [(-1., -0.84, CEDAR), (-0.84, 0.84, INK), (0.84, 1., CEDAR)] {
            quad(mesh, [point(a, u), point(b, u), point(b, v), point(a, v)], color);
        }
    }
    let corner = edge(first);
    let a = point(corner, -1.);
    let drop = Vec3::Y * 0.031;
    quad(mesh, [a, corner, corner - drop, a - drop], CEDAR);
    bicycle::tube(mesh, a, corner, 0.009, ASH);
    if end > 0. {
        star(mesh, Vec3::Y, |x, z| {
            let mut v = section(0.754 + 0.094 * z, 1.)[INWALE];
            v.x = 0.084 * x;
            v.y += 0.003;
            v
        });
    }
}

/// Faceted compass points in cream and gold, projected onto the surface
/// they decorate so the star reads from both overhead and the shore.
fn star(mesh: &mut SurfaceMeshData, normal: Vec3, at: impl Fn(f32, f32) -> Vec3) {
    let ring = [
        (0., 1.), (0.21, 0.21), (1., 0.), (0.21, -0.21),
        (0., -1.), (-0.21, -0.21), (-1., 0.), (-0.21, 0.21),
    ];
    let center = at(0., 0.);
    for (i, &(x, y)) in ring.iter().enumerate() {
        let (u, v) = ring[(i + 1) % ring.len()];
        let mut corners = [center, at(x, y), at(u, v)];
        if (corners[1] - center).cross(corners[2] - center).dot(normal) < 0. {
            corners.swap(1, 2);
        }
        triangle(mesh, corners, if i % 2 == 0 { CREAM } else { BRASS });
    }
}

fn ribs(mesh: &mut SurfaceMeshData, side: f32) {
    for i in -5..=5 {
        let t = i as f32 * 0.117;
        let edge = |offset: f32| {
            let mut rib = section(t + offset, side);
            for (j, point) in rib.iter_mut().enumerate().skip(LINING) {
                if j <= 19 {
                    point.x -= side * 0.005;
                }
                if j >= 18 {
                    point.y += 0.005;
                }
            }
            rib
        };
        let (a, b) = (edge(-0.013 * side), edge(0.013 * side));
        for j in LINING..HALF_SECTION.len() {
            quad(mesh, [a[j], a[j + 1], b[j + 1], b[j]], ASH);
        }
    }
}

fn seat(mesh: &mut SurfaceMeshData) {
    let y = PaddleStroke::BENCH_HEIGHT;
    // The seat is dropped below the gunwale. Only the stern thwart
    // crosses the open interior, clear of the rider's boots and paddle.
    for (z, w, depth, top) in [(0., 0.32, 0.098, y), (-0.51, 0.271, 0.032, 0.283)] {
        let x = Vec3::X * w;
        let f = Vec3::new(0., top, z + depth);
        let b = Vec3::new(0., top, z - depth);
        let drop = Vec3::Y * 0.032;
        quad(mesh, [b - x, f - x, f + x, b + x], ASH);
        quad(mesh, [f - x, f - x - drop, f + x - drop, f + x], CEDAR);
        quad(mesh, [b + x, b + x - drop, b - x - drop, b - x], CEDAR);
        for side in [-1., 1.] {
            let p = Vec3::new(side * (w - 0.035), top, z);
            bicycle::tube(mesh, p, p + Vec3::Y * 0.005, 0.011, BRASS);
        }
    }
    for i in -7..=7 {
        let c = Vec3::new(i as f32 * 0.031, y + 0.002, 0.);
        let (x, z) = (Vec3::X * 0.0125, Vec3::Z * 0.072);
        quad(mesh, [c - x - z, c - x + z, c + x + z, c + x - z], CEDAR);
    }
    for i in -2..=2 {
        let c = Vec3::new(0., y + 0.003, i as f32 * 0.03);
        let (x, z) = (Vec3::X * 0.234, Vec3::Z * 0.007);
        quad(mesh, [c - x - z, c - x + z, c + x + z, c + x - z], ASH);
    }
}

pub(crate) fn hull() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    for side in [-1., 1.] {
        sweep(&mut mesh, side);
        deck(&mut mesh, side);
        ribs(&mut mesh, side);
        star(&mut mesh, Vec3::X * side, |u, v| {
            let s = section(0.66 + u * 0.065, side);
            s[4].lerp(s[6], 0.51 + 0.4 * v) + Vec3::X * side * 0.009
        });
    }
    seat(&mut mesh);
    mesh
}
