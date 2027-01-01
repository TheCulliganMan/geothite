//! Ely court fixtures stay inside their authored collision footprints.
use super::{Finish, GridGeometry, Kit, Paint, Plan, Plot, TerrainMeshData, exact_rect, kit};
use crate::scenery_finish::ATLAS_PAINT_UV;
use bevy::math::Vec3;
use std::f32::consts::TAU;

const MIDNIGHT: Paint = [0.026, 0.044, 0.117];
const IRON: Paint = [0.078, 0.085, 0.109];
const STEEL: Paint = [0.29, 0.33, 0.36];
const OCHRE: Paint = [0.61, 0.27, 0.058];
const GOLD: Paint = [0.98, 0.61, 0.145];
const LIGHT: Paint = [1., 0.89, 0.55];
const ICE: Paint = [0.54, 0.94, 1.];
const BLUE: Paint = [0.058, 0.18, 0.4];

pub(super) fn tile(k: &mut Kit<'_>, p: &Plan, role: u8) -> bool {
    let start = k.mesh.solid.positions.len();
    match (p.style.as_str(), role) {
        ("fern", b'G' | b'K') => {
            bed(k, p, false);
            if role == b'K' {
                flowers(k);
            }
        }
        ("flint", b'R') => {
            bed(k, p, true);
            ore(k);
        }
        ("flint", b'H') => grate(k),
        ("veil", b'V' | b'P') => {
            k.block([0., 16., 0., 0.3, 0., 16.], MIDNIGHT);
        }
        ("halden", b'Q') => {
            canal(k);
            k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
            return false; // The shared water surface still owns the pool.
        }
        _ => return false,
    }
    k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
    true
}

fn bed(k: &mut Kit<'_>, p: &Plan, metal: bool) {
    let (x, z) = (k.plot.x, k.plot.z);
    let (frame, soil, rim) = if metal {
        (IRON, [0.16, 0.074, 0.046], OCHRE)
    } else {
        ([0.26, 0.114, 0.041], [0.035, 0.17, 0.053], k.p.edge)
    };
    k.block([0., 16., 0., 3.1, 0., 16.], frame);
    k.block([0., 16., 3.1, 3.3, 0., 16.], soil);
    for (i, j, a, b, c, d) in [
        (x - 1, z, 0., 1.55, 0., 16.),
        (x + 1, z, 14.45, 16., 0., 16.),
        (x, z - 1, 0., 16., 0., 1.55),
        (x, z + 1, 0., 16., 14.45, 16.),
    ] {
        if !matches!(p.role(i, j), b'K' | b'G' | b'R') {
            k.block([a, b, 0., 4.8, c, d], frame);
            k.block([a, b, 4.8, 5.35, c, d], rim);
            k.block([a, b, 5.35, 5.8, c, d], if metal { STEEL } else { frame });
        }
    }
}

fn flowers(k: &mut Kit<'_>) {
    let seed = k.plot.x * 7 + k.plot.z * 13;
    let petals = [
        [0.99, 0.21, 0.22],
        LIGHT,
        [0.73, 0.34, 0.95],
        [0.98, 0.64, 0.045],
    ];
    for (i, (x, z)) in [(4.6, 4.8), (11.2, 6.), (7.9, 11.)].into_iter().enumerate() {
        let n = seed + 17 * i;
        let h = 7. + (n % 5) as f32;
        let leaf = if n % 2 == 0 {
            [0.17, 0.5, 0.06]
        } else {
            [0.046, 0.31, 0.111]
        };
        k.ring(
            [x, z],
            &[(4.3, 3.25, leaf), (3.9, 4.4, leaf), (0., 6., leaf)],
        );
        k.block([x - 0.3, x + 0.3, 4., h, z - 0.3, z + 0.3], leaf);
        for j in 0..5 {
            let t = TAU * j as f32 / 5. + n as f32;
            let col = petals[n % 4];
            k.ring(
                [x + 1.4 * t.cos(), z + 1.4 * t.sin()],
                &[(1.1, h - 0.6, col), (1.25, h, col), (0., h + 0.6, col)],
            );
        }
        k.ring([x, z], &[(1., h, GOLD), (0., h + 1.1, LIGHT)]);
    }
}

fn shrub(k: &mut Kit<'_>) {
    let n = k.plot.x / 2 + 3 * k.plot.z / 2;
    let h = 11. + (n % 4) as f32 * 2.;
    let green = [
        [0.044, 0.29, 0.096],
        [0.15, 0.4, 0.043],
        [0.035, 0.31, 0.155],
    ][n % 3];
    let lime = [green[0] + 0.126, green[1] + 0.176, green[2] + 0.026];
    for (x, z, r, y) in [
        (16., 15., 13.8, h),
        (9., 21., 7., h * 0.67),
        (23., 21., 7., h * 0.72),
        (17., 24., 6., h * 0.58),
        (12., 12., 7., h + 2.),
        (21., 14., 6., h + 1.),
    ] {
        k.ring(
            [x, z],
            &[
                (r * 0.78, 3.2, k.p.dark),
                (r, 4. + y * 0.38, green),
                (r * 0.92, 4. + y * 0.68, green),
                (r * 0.58, 4. + y * 0.91, lime),
                (0., 4. + y, lime),
            ],
        );
    }
    for j in 0..7 {
        let a = j as f32 * TAU / 7. + n as f32;
        k.ring(
            [16. + 11. * a.cos(), 15. + 11. * a.sin()],
            &[
                (1.42, 4. + h * 0.69, GOLD),
                (1.27, 4. + h * 0.8, LIGHT),
                (0., 5. + h * 0.8, GOLD),
            ],
        );
    }
}

fn grate(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 0.25, 0., 16.], [0.39, 0.041, 0.009]);
    for i in 0..8 {
        let n = k.plot.x * 11 + k.plot.z * 7 + 19 * i;
        let a = (n % 13) as f32;
        let b = ((3 * n) % 12) as f32;
        k.block(
            [a, a + 2.6, 0.25, 0.38, b, b + 3.7],
            if i % 3 == 0 {
                GOLD
            } else {
                [0.97, 0.149, 0.01]
            },
        );
    }
    for a in [1., 5., 9., 13.] {
        k.block([a, a + 1.45, 0.39, 1.27, 0., 16.], IRON);
    }
    for a in [0., 14.9] {
        k.block([0., 16., 0.4, 1.39, a, a + 1.1], STEEL);
    }
}

fn ore(k: &mut Kit<'_>) {
    let seed = 17 * k.plot.x + 11 * k.plot.z;
    if matches!(k.plot.x, 3 | 4 | 17 | 18) && k.plot.z <= 13 {
        return;
    }
    for (i, (x, z, r)) in [(5.3, 5.5, 4.2), (11.3, 6.6, 3.45), (8.3, 10.7, 4.3)]
        .into_iter()
        .enumerate()
    {
        let n = seed + i * 7;
        let x = x + (n % 5) as f32 * 0.36 - 0.72;
        let z = z + (n % 3) as f32 * 0.75 - 0.75;
        let h = 7. + (n % 7) as f32;
        let tint = [
            STEEL,
            [0.52, 0.22, 0.098],
            [0.23, 0.151, 0.131],
            [0.31, 0.268, 0.26],
        ][n % 4];
        let top = if n % 4 == 1 { GOLD } else { tint };
        k.ring(
            [x, z],
            &[
                (r * 0.75, 3.2, IRON),
                (r, h * 0.64, tint),
                (r * 0.62, h - 0.8, top),
                (0., h, top),
            ],
        );
    }
}

// A smith's working anvil on a banded oak stump in each bed of ore.
fn anvil(k: &mut Kit<'_>) {
    k.ring(
        [16., 16.],
        &[
            (12., 3.3, IRON),
            (12., 5., [0.33, 0.123, 0.048]),
            (11.2, 10., IRON),
            (11.2, 11.4, OCHRE),
            (11., 12., [0.48, 0.21, 0.06]),
            (0., 12., IRON),
        ],
    );
    let iron = [0.11, 0.137, 0.187];
    k.block([6., 26., 12., 14., 8., 24.], iron);
    k.block([8., 24., 14., 15., 9., 23.], STEEL);
    k.block([10., 22., 15., 17., 10., 22.], iron);
    k.block([11., 21., 17., 21., 11., 21.], iron);
    k.block([9., 23., 21., 22.5, 11., 21.], iron);
    k.block([6., 26., 22.5, 26., 10., 22.], iron);
    k.block([6., 26., 26., 27., 10., 22.], STEEL);
    for i in 0..4 {
        let d = i as f32;
        let (a, b) = if k.plot.x < 11 {
            (4.5 - 1.5 * d, 6. - 1.5 * d)
        } else {
            (26. + 1.5 * d, 27.5 + 1.5 * d)
        };
        k.block([a, b, 23. + d * 0.75, 27., 11. + d, 21. - d], STEEL);
    }
    for x in [8., 22.] {
        k.block([x, x + 2., 23., 25., 22., 22.6], GOLD);
    }
    tube(
        k,
        Vec3::new(11., 28., 14.),
        Vec3::new(25., 28., 21.),
        1.,
        OCHRE,
    );
    k.block([9., 14., 27., 31., 10., 19.], IRON);
    k.block([9., 14., 27., 31., 18., 20.], GOLD);
}

pub(super) fn flue(k: &mut Kit<'_>) {
    let start = k.mesh.solid.positions.len();
    k.scale[0] /= 4.;
    k.scale[2] /= 3.;
    k.block([17., 47., 17., 25., 6., 25.], IRON);
    k.block([16., 48., 25., 26.4, 5., 26.], OCHRE);
    for x in [24., 40.] {
        k.ring(
            [x, 15.],
            &[
                (7.1, 26.4, STEEL),
                (7.1, 27.5, IRON),
                (5.4, 29., IRON),
                (5.4, 37., OCHRE),
                (6.5, 37.5, GOLD),
                (6.5, 38.6, STEEL),
                (4.3, 38.6, IRON),
                (4.3, 36., IRON),
                (0., 36., IRON),
            ],
        );
        for i in 0..4 {
            let a = x - 4. + i as f32 * 2.4;
            k.block([a, a + 1.35, 29.7, 35.8, 9.55, 11.], k.p.glow);
        }
    }
    for x in [6., 54.] {
        k.block([x, x + 4., 18., 23., 9., 39.], IRON);
        for z in [11., 23., 35.] {
            k.block([x + 1., x + 3., 23., 23.65, z, z + 2.], GOLD);
        }
    }
    k.mesh.solid.uvs[start..].fill(ATLAS_PAINT_UV);
}

fn canal(k: &mut Kit<'_>) {
    let f = k.p;
    let (x, z) = (k.plot.x, k.plot.z);
    // Two low brass rails run between the lamps along the water side.
    if matches!(x,2..=7|18..=23) && matches!(z, 9 | 12) {
        let l = if matches!(x, 2 | 18) { 8. } else { 0. };
        let r = if matches!(x, 7 | 23) { 8. } else { 16. };
        k.block([l, r, 4., 5.2, 7., 9.], OCHRE);
        k.block([l, r, 5.2, 5.58, 7., 9.], GOLD);
        if matches!(x, 4 | 20) {
            k.block([14., 16., -3.2, 4., 6., 10.], f.dark);
            k.block([13.5, 16., 0., 1.5, 5.5, 10.5], GOLD);
        }
    }
    if matches!(x, 2 | 23) && matches!(z, 5 | 8 | 14) {
        for (r, y) in [(4., -2.84), (8., -2.95), (13., -3.03)] {
            for i in 0..7 {
                let point = |n: usize, d: f32| {
                    let a = (n as f32 - 3.5) * 0.18;
                    let depth = d * a.cos();
                    [
                        if x == 2 { depth } else { 16. - depth },
                        y,
                        8. + d * a.sin(),
                    ]
                };
                let mut quad = [
                    point(i, r),
                    point(i + 1, r),
                    point(i + 1, r + 0.73),
                    point(i, r + 0.73),
                ];
                if x == 23 {
                    quad.reverse();
                }
                k.face(quad, ICE);
            }
        }
    }
    if matches!(x, 1 | 24) && matches!(z, 5 | 8 | 14) {
        let west = x == 1;
        let mut part = |a, b, y, h, u, v, c| {
            let (l, r) = if west { (a, b) } else { (16. - b, 16. - a) };
            k.block([l, r, y, h, u, v], c);
        };
        part(0., 6., -3.2, 16., 0., 16., f.dark);
        part(0., 7., 16., 17., 0., 16., GOLD);
        part(0., 8., 17., 18., 0., 16., f.body);
        part(6., 8., 4., 14., 1., 15., f.edge);
        part(8., 10., 7., 13., 2., 14., f.dark);
        for i in 0..8 {
            let a = 2. + i as f32 * 1.5;
            let c = [f.glow, [0.089, 0.53, 0.8], ICE, [0.18, 0.76, 0.89]][i % 4];
            part(9., 11., 9., 11., a, a + 1.5, c);
            part(11., 12., 6., 10., a, a + 1.5, c);
            part(11.5, 12.7, -3.2, 6., a, a + 1.5, c);
            part(
                10.5,
                14. + (i % 3) as f32,
                -3.2,
                -2.3 + (i % 3) as f32 * 0.42,
                a,
                a + 1.5,
                ICE,
            );
        }
    } else if matches!(x, 2 | 7 | 18 | 23) && matches!(z, 9 | 12) {
        k.ring(
            [8., 8.],
            &[
                (5., -3.2, f.dark),
                (5., 0., f.edge),
                (4.2, 1.1, f.body),
                (3.8, 6., GOLD),
                (4.6, 7., f.dark),
                (4.6, 8., ICE),
                (3.55, 12., LIGHT),
                (4.2, 12., f.edge),
                (4.2, 12.9, f.dark),
                (0., 15.5, GOLD),
            ],
        );
        for a in [5.5, 10.] {
            k.block([a, a + 0.6, 8., 12., 4.3, 5.1], f.dark);
        }
    }
}

// Cylinder between two arbitrary points, used for the tripod, scope and
// inclined meridians of the brass armillary sphere.
fn tube(k: &mut Kit<'_>, a: Vec3, b: Vec3, radius: f32, color: Paint) {
    let n = (b - a).normalize();
    let u = n.any_orthonormal_vector();
    let v = n.cross(u);
    let point = |i: usize| {
        let angle = i as f32 * TAU / 10.;
        radius * (u * angle.cos() + v * angle.sin())
    };
    for i in 0..10 {
        let (p, q) = (point(i), point(i + 1));
        k.face([a + p, a + q, b + q, b + p].map(|p| p.to_array()), color);
        k.face([b, b + p, b + q, b].map(|p| p.to_array()), color);
        k.face([a, a + q, a + p, a].map(|p| p.to_array()), color);
    }
}

fn telescope(k: &mut Kit<'_>) {
    let sign = if k.plot.x < 13 { 1. } else { -1. };
    let hub = Vec3::new(16., 17., 16.);
    for i in 0..3 {
        let t = TAU * i as f32 / 3. - TAU / 4.;
        let foot = Vec3::new(16. + 9. * t.cos(), 3., 16. + 9. * t.sin());
        tube(k, foot, hub, 1.3, OCHRE);
        tube(k, foot, foot.lerp(hub, 0.21), 1.65, GOLD);
        tube(k, foot.lerp(hub, 0.67), hub, 1.45, MIDNIGHT);
    }
    k.ring(
        [16., 16.],
        &[
            (3.7, 15., MIDNIGHT),
            (3.7, 17., GOLD),
            (3., 18., OCHRE),
            (3., 21., GOLD),
            (0., 21., GOLD),
        ],
    );
    let along = |t| hub + Vec3::Y * 5. + Vec3::new(sign * 0.71, 0.56, 0.39) * t;
    for (a, b, r, c) in [
        (-15., -10., 1.6, GOLD),
        (-14., -13., 2.2, MIDNIGHT),
        (-10., 0., 3., OCHRE),
        (-9., -8., 3.4, GOLD),
        (-4., 10., 4., BLUE),
        (-4., -2., 4.6, GOLD),
        (7., 10., 4.45, OCHRE),
        (10., 14., 5.5, GOLD),
        (14., 14.45, 4.8, MIDNIGHT),
        (14.45, 14.7, 3.9, [0.15, 0.48, 0.85]),
    ] {
        tube(k, along(a), along(b), r, c);
    }
    let shine = along(14.7) + Vec3::new(-1.55 * sign, 1.6, 0.4);
    tube(k, shine, shine + (along(1.) - along(0.)) * 0.15, 0.95, ICE);
}

fn orrery(k: &mut Kit<'_>) {
    k.ring(
        [16., 16.],
        &[
            (8., 3., OCHRE),
            (7., 4.5, GOLD),
            (4., 6., MIDNIGHT),
            (4., 10., GOLD),
            (7., 11., OCHRE),
            (7., 12., BLUE),
            (2., 13., GOLD),
            (2., 19., GOLD),
            (0., 19., GOLD),
        ],
    );
    k.ring(
        [16., 16.],
        &[
            (0.4, 17., BLUE),
            (5.7, 19., BLUE),
            (7., 23., [0.098, 0.38, 0.83]),
            (5.7, 27., [0.24, 0.75, 0.91]),
            (0., 29.5, ICE),
        ],
    );
    for (i, (r, u, v)) in [
        (12.8, Vec3::X, Vec3::Y),
        (11.1, Vec3::X, Vec3::new(0., -0.45, 0.893)),
        (10.7, Vec3::Z, Vec3::new(0.57, 0.822, 0.)),
    ]
    .into_iter()
    .enumerate()
    {
        let at = |j: usize| {
            let t = TAU * j as f32 / 24.;
            Vec3::new(16., 23., 16.) + (u * t.cos() + v * t.sin()) * r
        };
        for j in 0..24 {
            tube(k, at(j), at(j + 1), 0.66, if i == 2 { LIGHT } else { GOLD });
        }
        let c = at([3, 10, 6][i]);
        k.ring(
            [c.x, c.z],
            &[
                (0.5, c.y - 1.8, OCHRE),
                (2.2, c.y, GOLD),
                (1.5, c.y + 1.6, LIGHT),
                (0., c.y + 2., LIGHT),
            ],
        );
    }
}

/// Anchor the arch on the last stone bay on each side. The scripted
/// center plots are never claimed, even when the exit block changes.
fn gateway(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot], f: Finish) {
    let ends = [11, 14].map(|x| exact_rect(mesh, g, plots, b'N', x, 2, 1, 1));
    let [Some(west), Some(east)] = ends else {
        return;
    };
    let first = mesh.solid.positions.len();
    let mut k = kit(mesh, g, &[west[0], east[0]], f);
    k.scale[0] /= 4.;
    for x in [5., 48.] {
        k.block([x, x + 11., 0., 38., 0., 14.], MIDNIGHT);
        k.block([x + 0.7, x + 10.3, 1., 36., 1., 14.45], STEEL);
        k.block([x + 2., x + 9., 0., 42., 10., 14.9], BLUE);
        k.block([x + 3., x + 8., 13., 24., 14.9, 15.3], MIDNIGHT);
        k.block([x + 4., x + 7., 14., 23., 15.3, 15.6], LIGHT);
        for dx in [2., 8.] {
            k.block([x + dx, x + dx + 1., 1., 39., 10., 15.45], GOLD);
        }
        for y in [0., 3., 29., 32., 38.] {
            k.block([x, x + 11., y, y + 1.65, 1., 15.85], OCHRE);
            k.block([x, x + 11., y + 1.65, y + 2.2, 1., 16.], GOLD);
        }
        k.block([x + 1., x + 10., 40.2, 42., 2., 15.], MIDNIGHT);
        k.ring(
            [x + 5.5, 8.],
            &[
                (4.6, 42., GOLD),
                (4.6, 43., BLUE),
                (3.6, 44., ICE),
                (2.8, 50., LIGHT),
                (0., 54., LIGHT),
            ],
        );
    }
    // Segmental vault with a returned soffit, fluted gold edging and a star key.
    let at = |i: usize, r: f32, z: f32| {
        let t = std::f32::consts::PI * i as f32 / 24.;
        [32. + r * t.cos(), 27. + r * t.sin(), z]
    };
    for i in 0..24 {
        for (a, b, c) in [
            (16., 17., LIGHT),
            (17., 18.4, OCHRE),
            (18.4, 23., BLUE),
            (23., 24., GOLD),
            (24., 25., STEEL),
        ] {
            k.face(
                [
                    at(i, a, 15.8),
                    at(i, b, 15.8),
                    at(i + 1, b, 15.8),
                    at(i + 1, a, 15.8),
                ],
                c,
            );
            k.face(
                [
                    at(i + 1, a, 3.),
                    at(i + 1, b, 3.),
                    at(i, b, 3.),
                    at(i, a, 3.),
                ],
                c,
            );
        }
        k.face(
            [
                at(i, 25., 3.),
                at(i + 1, 25., 3.),
                at(i + 1, 25., 15.8),
                at(i, 25., 15.8),
            ],
            STEEL,
        );
        k.face(
            [
                at(i, 16., 15.8),
                at(i + 1, 16., 15.8),
                at(i + 1, 16., 3.),
                at(i, 16., 3.),
            ],
            GOLD,
        );
        if i % 3 == 0 {
            k.face(
                [
                    at(i, 18.4, 15.95),
                    at(i, 23., 15.95),
                    at(i + 1, 23., 15.95),
                    at(i + 1, 18.4, 15.95),
                ],
                GOLD,
            );
        }
    }
    for i in 0..8 {
        let t = i as f32 * TAU / 8.;
        let pt = |r: f32, t: f32| [32. + r * t.cos(), 47. + r * t.sin(), 16.];
        k.face(
            [
                pt(3., t - 0.4),
                pt(if i % 2 == 0 { 8. } else { 5. }, t),
                pt(3., t + 0.4),
                pt(0., 0.),
            ],
            LIGHT,
        );
    }
    mesh.solid.uvs[first..].fill(ATLAS_PAINT_UV);
    let range = first..mesh.solid.positions.len();
    let (_, _, _, south) = g.bounds(west[0].column, west[0].row + 1);
    mesh.solid.cutaway_ranges.push(range.clone());
    mesh.camera_wall_solid_ranges.push((range, [0., 1., south]));
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    plots: &[Plot],
    p: &Plan,
    f: Finish,
) {
    if p.style == "champion" {
        gateway(mesh, g, plots, f);
        return;
    }
    let mut install = |role, x, z, model: fn(&mut Kit<'_>)| {
        let Some(cells) = exact_rect(mesh, g, plots, role, x, z, 2, 2) else {
            return;
        };
        let first = mesh.solid.positions.len();
        let mut k = kit(mesh, g, &cells, f);
        k.scale[0] /= 2.;
        k.scale[2] /= 2.;
        if matches!(role, b'V' | b'P') {
            k.ring(
                [16., 16.],
                &[
                    (15., 0.3, BLUE),
                    (15., 1.4, GOLD),
                    (14., 1.95, MIDNIGHT),
                    (14., 3., BLUE),
                    (12., 3., GOLD),
                    (11., 3., MIDNIGHT),
                    (0., 3., MIDNIGHT),
                ],
            );
        }
        model(&mut k);
        mesh.solid.uvs[first..].fill(ATLAS_PAINT_UV);
        mesh.solid
            .cutaway_ranges
            .push(first..mesh.solid.positions.len());
    };
    match p.style.as_str() {
        "fern" => {
            for x in [2, 4, 16, 18] {
                for z in [4, 6] {
                    install(b'G', x, z, shrub);
                }
            }
        }
        "flint" => {
            for x in [3, 17] {
                install(b'R', x, 12, anvil);
            }
        }
        "veil" => {
            for x in [4, 20] {
                install(b'V', x, 6, telescope);
                install(b'P', x, 12, orrery);
            }
        }
        _ => {}
    }
}
