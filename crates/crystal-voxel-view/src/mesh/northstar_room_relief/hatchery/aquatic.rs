//! Decorative native freshwater fish silhouettes, aquarium substrate and
//! true alpha-blended glazing. These are scenery meshes, never world actors
//! or encounter entries. The exact two hatchery equipment lots contain them.
use super::*;
use crate::mesh::SurfaceMeshData;
use crate::scenery_surfaces::{ScenerySurface, SceneryTexture};

fn mix(a: Paint, b: Paint, t: f32) -> Paint {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
pub(super) fn ellipsoid(m: &mut Model, c: [f32; 3], r: [f32; 3], paint: Paint, facets: usize) {
    for i in 0..5 {
        // Rounded, capped latitudes avoid degenerate pole triangles.
        let a =
            (-std::f32::consts::FRAC_PI_2 + 0.025) + (std::f32::consts::PI - 0.05) * i as f32 / 5.;
        let b = (-std::f32::consts::FRAC_PI_2 + 0.025)
            + (std::f32::consts::PI - 0.05) * (i + 1) as f32 / 5.;
        for j in 0..facets {
            let t = std::f32::consts::TAU * j as f32 / facets as f32;
            let u = std::f32::consts::TAU * (j + 1) as f32 / facets as f32;
            let p = |a: f32, t: f32| {
                [
                    c[0] + r[0] * a.cos() * t.cos(),
                    c[1] + r[1] * a.sin(),
                    c[2] + r[2] * a.cos() * t.sin(),
                ]
            };
            m.face([p(a, t), p(b, t), p(b, u), p(a, u)], paint);
        }
    }
}

#[derive(Clone, Copy)]
enum Fish {
    Pikeling,
    Jiglet,
    Keypout,
    Rillbow,
}
fn palette(f: Fish) -> (Paint, Paint, Paint) {
    match f {
        Fish::Pikeling => ([0.24, 0.56, 0.14], [0.55, 0.82, 0.30], [0.13, 0.30, 0.15]),
        Fish::Jiglet => ([0.16, 0.33, 0.49], [0.92, 0.62, 0.21], [0.12, 0.23, 0.38]),
        Fish::Keypout => ([0.10, 0.28, 0.30], [0.39, 0.65, 0.49], [0.06, 0.17, 0.19]),
        Fish::Rillbow => ([0.19, 0.46, 0.57], [0.73, 0.82, 0.70], [0.65, 0.31, 0.29]),
    }
}
fn fin(m: &mut Model, p: [[f32; 3]; 4], col: Paint) {
    m.face(p, col);
    let mut q = p;
    q.reverse();
    m.face(q, col);
}
/// Simplified native shapes inspired by the installed pike/lure/burbot/trout
/// sculpts: spear nose, rounded jig body, trailing barbel and striped trout.
/// Real closed side profiles, forked caudal planes and small dorsal fins.
fn fish(m: &mut Model, f: Fish, c: [f32; 3], len: f32, heading: f32) {
    let (base, light, tail) = palette(f);
    let (width, height) = match f {
        Fish::Pikeling => (0.095, 0.12),
        Fish::Jiglet => (0.18, 0.18),
        Fish::Keypout => (0.11, 0.11),
        Fish::Rillbow => (0.13, 0.15),
    };
    let p = |x: f32, y: f32, z: f32| {
        [
            c[0] + x * heading.cos() - z * heading.sin(),
            c[1] + y,
            c[2] + x * heading.sin() + z * heading.cos(),
        ]
    };
    let stations = match f {
        Fish::Pikeling => [
            (-0.48, 0.14, 0.18),
            (-0.32, 0.60, 0.65),
            (-0.05, 1., 1.),
            (0.22, 0.88, 0.86),
            (0.43, 0.42, 0.40),
            (0.57, 0.055, 0.08),
        ],
        Fish::Jiglet => [
            (-0.48, 0.15, 0.18),
            (-0.32, 0.68, 0.78),
            (-0.05, 1., 1.),
            (0.22, 0.92, 0.92),
            (0.43, 0.44, 0.55),
            (0.51, 0.06, 0.07),
        ],
        Fish::Keypout => [
            (-0.48, 0.15, 0.20),
            (-0.32, 0.50, 0.52),
            (-0.05, 0.85, 0.85),
            (0.22, 1., 1.),
            (0.43, 0.58, 0.57),
            (0.51, 0.06, 0.08),
        ],
        Fish::Rillbow => [
            (-0.48, 0.15, 0.20),
            (-0.32, 0.66, 0.72),
            (-0.05, 1., 1.),
            (0.22, 0.91, 0.86),
            (0.43, 0.42, 0.50),
            (0.53, 0.06, 0.08),
        ],
    };
    let point = |(x, w, h): (f32, f32, f32), t: f32| {
        p(
            x * len,
            t.cos() * height * len * h,
            t.sin() * width * len * w,
        )
    };
    for (i, pair) in stations.windows(2).enumerate() {
        let a = pair[0];
        let b = pair[1];
        for j in 0..12 {
            let t = j as f32 * std::f32::consts::TAU / 12.;
            let u = (j + 1) as f32 * std::f32::consts::TAU / 12.;
            let side = ((t + u) * 0.5).cos();
            let col = if matches!(f, Fish::Rillbow) && side.abs() < 0.25 && i > 0 && i < 4 {
                tail
            } else if matches!(f, Fish::Jiglet) && ((i + j) % 5 == 0) {
                light
            } else {
                mix(base, light, ((1. - side) * 0.37).clamp(0., 1.))
            };
            m.face([point(a, t), point(a, u), point(b, u), point(b, t)], col);
        }
    }
    // Forked or rounded tail, dorsal profile, paired pectoral fins.
    let fork = if matches!(f, Fish::Keypout) {
        0.17
    } else {
        0.26
    };
    fin(
        m,
        [
            p(-0.44 * len, 0., 0.),
            p(-0.67 * len, fork * len, 0.04 * len),
            p(-0.59 * len, 0., 0.05 * len),
            p(-0.67 * len, -fork * len, 0.04 * len),
        ],
        tail,
    );
    let dorsal_x = if matches!(f, Fish::Pikeling) {
        -0.29
    } else {
        -0.06
    };
    fin(
        m,
        [
            p((dorsal_x - 0.14) * len, height * len * 0.65, 0.),
            p(dorsal_x * len, height * len * 1.55, 0.04 * len),
            p((dorsal_x + 0.17) * len, height * len * 0.78, 0.),
            p((dorsal_x - 0.12) * len, height * len * 0.70, 0.03),
        ],
        tail,
    );
    for side in [-1., 1.] {
        fin(
            m,
            [
                p(0.18 * len, -0.04 * len, side * width * len * 0.85),
                p(-0.08 * len, -0.10 * len, side * width * len * 1.7),
                p(-0.13 * len, -0.06 * len, side * width * len),
                p(0.11 * len, -0.03 * len, side * width * len * 0.82),
            ],
            light,
        );
        let eye = p(0.35 * len, 0.035 * len, side * width * len * 0.47);
        ellipsoid(m, eye, [0.40, 0.40, 0.40], [0.025, 0.045, 0.050], 8);
        let shine = [eye[0], eye[1] + 0.20, eye[2]];
        ellipsoid(m, shine, [0.12, 0.13, 0.12], [0.79, 0.91, 0.85], 6);
    }
    if matches!(f, Fish::Keypout) {
        // Small characteristic chin barbel.
        let a = p(0.44 * len, -0.08 * len, 0.);
        let b = p(0.38 * len, -0.23 * len, 0.);
        m.face(
            [a, [a[0] + 0.14, a[1], a[2]], b, [b[0] - 0.12, b[1], b[2]]],
            light,
        );
    }
}
fn transparent(m: &Model, mesh: &mut SurfaceMeshData, p: [[f32; 3]; 4], color: [f32; 4]) {
    let v = p.map(|x| m.point(x));
    let [a, b, c, _] = v.map(Vec3::from_array);
    let Some(n) = (b - a).cross(c - a).try_normalize() else {
        return;
    };
    append_quad(
        mesh,
        v,
        n.to_array(),
        [[0., 1.], [1., 1.], [1., 0.], [0., 0.]],
        color,
    );
}
fn publish(m: &mut Model, part: SurfaceMeshData) {
    if !part.indices.is_empty() {
        m.mesh.scenery.push(ScenerySurface {
            mesh: part,
            texture: SceneryTexture::glass_panel(),
        });
    }
}
pub(super) fn aquarium(m: &mut Model) {
    let (w, d) = (m.width, m.depth);
    let big = w > 70.;
    // Deep blue/green bottom visible under the water and fish.
    m.block([1.3, w - 1.3, 4.75, 5.1, 1.3, d - 1.3], [0.075, 0.24, 0.30]);
    // Natural rounded substrate and oxygen plants, all behind tank rim.
    for i in 0..(if big { 23 } else { 13 }) {
        let x = 4.0 + (i * 17 % ((w - 9.) as usize)) as f32;
        let z = 4.0 + (i * 11 % ((d - 9.) as usize)) as f32;
        let r = 0.65 + (i % 3) as f32 * 0.28;
        ellipsoid(
            m,
            [x, 5.25, z],
            [r, 0.35, r * 0.78],
            if i % 3 == 0 {
                [0.25, 0.41, 0.35]
            } else {
                [0.18, 0.32, 0.33]
            },
            7,
        );
    }
    for (x, z) in [(7., 6.), (w - 8., 6.), (w * 0.52, d - 9.)] {
        for i in 0..3 {
            let a = 2.0 * (i as f32 - 1.);
            fin(
                m,
                [
                    [x, 5.1, z],
                    [x + a, 8.5, z - 0.8],
                    [x + a * 1.3, 11.2, z - 0.2],
                    [x + 0.7, 5.2, z + 0.4],
                ],
                [0.11, 0.37, 0.27],
            );
        }
    }
    if big {
        fish(m, Fish::Pikeling, [w * 0.28, 11.5, d * 0.30], 16., 0.38);
        fish(m, Fish::Jiglet, [w * 0.56, 11.7, d * 0.52], 13., 2.90);
        fish(m, Fish::Rillbow, [w * 0.75, 11.4, d * 0.28], 13., 2.46);
        fish(m, Fish::Keypout, [w * 0.28, 9.0, d * 0.73], 13., -0.22);
        fish(m, Fish::Rillbow, [w * 0.71, 9.0, d * 0.76], 11., 0.48);
    } else {
        fish(m, Fish::Pikeling, [w * 0.30, 11.3, d * 0.36], 9.5, 0.16);
        fish(m, Fish::Keypout, [w * 0.67, 9.5, d * 0.66], 10., 2.69);
        fish(m, Fish::Jiglet, [w * 0.70, 12.0, d * 0.24], 8.0, 0.85);
    }
    // Oxygen columns consist of small real rounded translucent-looking
    // highlights, not repeated sprite bubbles pasted on top of water.
    for x in [9., w - 10.] {
        for i in 0..5 {
            let y = 6.2 + i as f32 * 1.85;
            let z = 7.5 + (i % 2) as f32;
            ellipsoid(
                m,
                [x + (i % 3) as f32 * 0.45, y, z],
                [0.25, 0.33, 0.25],
                [0.54, 0.76, 0.80],
                7,
            );
        }
    }
    // Transparent vertical sides use the existing scenery blend renderer.
    // Separate plane groups sort as real glass instead of an opaque box.
    let alpha = [0.33, 0.67, 0.73, 0.15];
    for p in [
        [
            [1.2, 5.1, 1.2],
            [w - 1.2, 5.1, 1.2],
            [w - 1.2, 17.0, 1.2],
            [1.2, 17.0, 1.2],
        ],
        [
            [w - 1.2, 5.1, d - 1.2],
            [1.2, 5.1, d - 1.2],
            [1.2, 17.0, d - 1.2],
            [w - 1.2, 17.0, d - 1.2],
        ],
        [
            [1.2, 5.1, d - 1.2],
            [1.2, 5.1, 1.2],
            [1.2, 17.0, 1.2],
            [1.2, 17.0, d - 1.2],
        ],
        [
            [w - 1.2, 5.1, 1.2],
            [w - 1.2, 5.1, d - 1.2],
            [w - 1.2, 17.0, d - 1.2],
            [w - 1.2, 17.0, 1.2],
        ],
    ] {
        let mut mesh = SurfaceMeshData::default();
        let mut p = p;
        p.reverse();
        transparent(m, &mut mesh, p, alpha);
        publish(m, mesh);
    }
    let mut water = SurfaceMeshData::default();
    transparent(
        m,
        &mut water,
        [
            [1.4, 15.95, d - 1.4],
            [w - 1.4, 15.95, d - 1.4],
            [w - 1.4, 15.95, 1.4],
            [1.4, 15.95, 1.4],
        ],
        [0.08, 0.39, 0.53, 0.24],
    );
    // Sparse continuous glints on the surface, separated from submerged fish.
    for i in 0..(if big { 12 } else { 7 }) {
        let x = 4.0 + (i * 19 % ((w - 12.) as usize)) as f32;
        let z = 4.0 + (i * 11 % ((d - 9.) as usize)) as f32;
        let len = 2.5 + (i % 3) as f32 * 0.9;
        transparent(
            m,
            &mut water,
            [
                [x, 15.99, z + 0.15],
                [x + len, 15.99, z + 0.15],
                [x + len - 0.25, 15.99, z],
                [x + 0.15, 15.99, z],
            ],
            [0.65, 0.87, 0.88, 0.18],
        );
    }
    publish(m, water);
}
pub(super) fn incubator_lid(m: &mut Model, w: f32, d: f32) {
    let mut mesh = SurfaceMeshData::default();
    transparent(
        m,
        &mut mesh,
        [
            [2.5, 21.1, d - 2.5],
            [w - 2.5, 21.1, d - 2.5],
            [w - 2.5, 21.1, 2.5],
            [2.5, 21.1, 2.5],
        ],
        [0.48, 0.67, 0.68, 0.10],
    );
    publish(m, mesh);
}
