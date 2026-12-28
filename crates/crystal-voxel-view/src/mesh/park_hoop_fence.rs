//! Open hoop rails on the native park's low gold masonry posts.
use super::*;
use crate::park::HoopFenceKind;

pub(super) fn append(mesh: &mut SurfaceMeshData, b: [f32; 4], unit: f32, kind: HoopFenceKind) {
    let [w, e, n, s] = b;
    // Opposite drawings put the rail in front of / behind its low post row.
    let z = n
        + (s - n)
            * if kind == HoopFenceKind::Light {
                0.34
            } else {
                0.70
            };
    let cx = (w + e) * 0.5;
    let radius = (e - w) * 0.34;
    let shoulder = unit * 0.54;
    let crown = unit * 1.10;
    for x in [cx - radius, cx + radius] {
        post(mesh, x, z, unit);
    }
    let mut points = vec![[cx - radius, unit * 0.27, z]];
    for i in 0..=16 {
        let a = std::f32::consts::PI * (1.0 - i as f32 / 16.0);
        points.push([
            cx + radius * a.cos(),
            shoulder + (crown - shoulder) * a.sin(),
            z,
        ]);
    }
    points.push([cx + radius, unit * 0.27, z]);
    tube_path(mesh, &points, unit * 0.055, [0.64, 0.67, 0.64, 1.]);
}

pub(super) fn native_rose_hoop(
    map: &str,
    coordinates: [i32; 2],
    source: &crystal_render_api::VisualTileSource,
) -> bool {
    map == "MnR04C00R00"
        && matches!(coordinates, [72 | 74, 52])
        && source.metatile_id == 0x11
        && crate::park::hoop_fence_local(source) == Some((HoopFenceKind::Light, 0, 0))
}

/// Native Minneapolis Sculpture Garden detail, restricted to the actual
/// paired Light hoops in R04's (18,13) source block. Same open silhouette,
/// narrower smooth metal and genuinely chamfered warm limestone supports.
pub(super) fn append_native_rose_hoop(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    u: f32,
    winter: bool,
) {
    let [w, e, n, s] = b;
    let z = n + (s - n) * 0.34;
    let cx = (w + e) * 0.5;
    let radius = (e - w) * 0.34;
    for x in [cx - radius, cx + radius] {
        carved_post(mesh, x, z, u, winter);
        // The forged metal enters a small cast socket, rather than ending
        // as a pipe visibly stuck onto a painted square.
        collar(mesh, x, z, u, winter);
    }
    let mut path = vec![Vec3::new(cx - radius, u * 0.28, z)];
    for i in 0..=20 {
        let a = std::f32::consts::PI * (1. - i as f32 / 20.);
        path.push(Vec3::new(
            cx + radius * a.cos(),
            u * (0.54 + 0.56 * a.sin()),
            z,
        ));
    }
    path.push(Vec3::new(cx + radius, u * 0.28, z));
    wrought_arch(mesh, &path, u * 0.046, winter);
}
fn carved_post(mesh: &mut SurfaceMeshData, x: f32, z: f32, u: f32, winter: bool) {
    // A small continuous stone profile: bevel foot, inset shaft, rounded
    // cap. Fits entirely inside former +/- .19/.13 masonry bounds.
    let specs = [
        (0.00, 0.19, 0.13, 0.035, 0.77),
        (0.045, 0.19, 0.13, 0.035, 0.92),
        (0.075, 0.155, 0.109, 0.032, 1.02),
        (0.285, 0.151, 0.105, 0.029, 0.90),
        (0.315, 0.185, 0.125, 0.033, 0.98),
        (0.355, 0.178, 0.12, 0.033, 1.13),
        (0.38, 0.147, 0.099, 0.031, 1.20),
    ];
    let ring = |[h, a, b, c, _]: [f32; 5]| {
        [
            [-a, -b + c],
            [-a + c, -b],
            [a - c, -b],
            [a, -b + c],
            [a, b - c],
            [a - c, b],
            [-a + c, b],
            [-a, b - c],
        ]
        .map(|[dx, dz]| [x + dx * u, h * u, z + dz * u])
    };
    let build = |s: (f32, f32, f32, f32, f32)| ring([s.0, s.1, s.2, s.3, s.4]);
    let tint = |gain: f32, side: f32, top: bool| {
        let base = if winter && top {
            [0.74, 0.83, 0.85]
        } else if winter {
            [0.48, 0.49, 0.45]
        } else {
            [0.57, 0.43, 0.24]
        };
        [
            base[0] * gain * side,
            base[1] * gain * side,
            base[2] * gain * side,
            1.,
        ]
    };
    for pair in specs.windows(2) {
        let lo = build(pair[0]);
        let hi = build(pair[1]);
        for i in 0..8 {
            let j = (i + 1) % 8;
            let p = [lo[i], hi[i], hi[j], lo[j]];
            let n = (Vec3::from_array(p[1]) - Vec3::from_array(p[0]))
                .cross(Vec3::from_array(p[3]) - Vec3::from_array(p[0]))
                .normalize();
            let side = 0.83 + 0.17 * n.dot(Vec3::new(-0.45, 0.70, 0.55).normalize()).max(0.);
            let top = winter && pair[1].0 >= 0.355;
            append_quad_colors(
                mesh,
                p,
                n.to_array(),
                [[0.; 2]; 4],
                [
                    tint(pair[0].4, side, top),
                    tint(pair[1].4, side, top),
                    tint(pair[1].4, side, top),
                    tint(pair[0].4, side, top),
                ],
            );
        }
    }
    let cap = build(specs[6]);
    for i in 0..8 {
        let j = (i + 1) % 8;
        let base = mesh.positions.len() as u32;
        mesh.positions.extend([[x, u * 0.38, z], cap[j], cap[i]]);
        mesh.normals.extend([[0., 1., 0.]; 3]);
        mesh.colors.extend([tint(1.13, 1., true); 3]);
        mesh.uvs.extend([[0.; 2]; 3]);
        mesh.indices.extend([base, base + 1, base + 2]);
    }
}
fn collar(mesh: &mut SurfaceMeshData, x: f32, z: f32, u: f32, winter: bool) {
    // Small cast bronze socket attaches the actual iron arch to the
    // limestone cap, with a bevel instead of a floating color stripe.
    let steps = [
        (0.365, 0.083),
        (0.385, 0.083),
        (0.415, 0.063),
        (0.425, 0.055),
    ];
    for pair in steps.windows(2) {
        for i in 0..10 {
            let pos = |(h, r): (f32, f32), i: usize| {
                let a = i as f32 * std::f32::consts::TAU / 10.;
                [x + a.cos() * r * u, h * u, z + a.sin() * r * u]
            };
            let p = [
                pos(pair[0], i),
                pos(pair[1], i),
                pos(pair[1], i + 1),
                pos(pair[0], i + 1),
            ];
            let n = (Vec3::from_array(p[1]) - Vec3::from_array(p[0]))
                .cross(Vec3::from_array(p[3]) - Vec3::from_array(p[0]))
                .normalize();
            let g = 0.77 + 0.25 * n.dot(Vec3::new(-0.4, 0.8, 0.4).normalize()).max(0.);
            let c = if winter {
                [0.50 * g, 0.48 * g, 0.40 * g, 1.]
            } else {
                [0.44 * g, 0.30 * g, 0.14 * g, 1.]
            };
            append_quad_colors(mesh, p, n.to_array(), [[0.; 2]; 4], [c; 4]);
        }
    }
}
fn wrought_arch(mesh: &mut SurfaceMeshData, path: &[Vec3], radius: f32, winter: bool) {
    const N: usize = 10;
    let start = mesh.positions.len() as u32;
    for (i, &p) in path.iter().enumerate() {
        let before = path[i.saturating_sub(1)];
        let after = path[(i + 1).min(path.len() - 1)];
        let radial = (after - before).normalize().cross(Vec3::Z).normalize();
        for j in 0..N {
            let a = j as f32 * std::f32::consts::TAU / N as f32;
            let normal = Vec3::Z * a.cos() + radial * a.sin();
            mesh.positions.push((p + normal * radius).to_array());
            mesh.normals.push(normal.to_array());
            mesh.uvs.push([0.; 2]);
            let shine = 0.76 + 0.24 * normal.dot(Vec3::new(-0.40, 0.65, 0.64).normalize()).max(0.);
            let base = if winter {
                [0.65, 0.70, 0.71]
            } else {
                [0.50, 0.56, 0.53]
            };
            mesh.colors
                .push([base[0] * shine, base[1] * shine, base[2] * shine, 1.]);
        }
    }
    for i in 0..path.len() - 1 {
        for j in 0..N {
            let a = start + (i * N + j) as u32;
            let b = start + (i * N + (j + 1) % N) as u32;
            mesh.indices
                .extend([a, b, b + N as u32, a, b + N as u32, a + N as u32]);
        }
    }
}

/// Side rails share the horizontal kit's scale and material, rotated around Y.
pub(in crate::mesh) fn append_side(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    unit: f32,
    east: bool,
    turn: Option<super::super::park_side_fence::source::Turn>,
) {
    let [w, e, n, s] = b;
    let plane = if east { e - unit * 0.5 } else { w + unit * 0.5 };
    let mut local = SurfaceMeshData::default();
    for i in 0..2 {
        let a = n + (s - n) * i as f32 / 2.;
        let b = n + (s - n) * (i + 1) as f32 / 2.;
        append(&mut local, [a, b, 0., unit * 2.], unit, HoopFenceKind::Dark);
    }
    let offset = mesh.positions.len() as u32;
    mesh.positions.extend(
        local
            .positions
            .into_iter()
            .map(|p| [plane - (p[2] - unit * 1.4), p[1], p[0]]),
    );
    mesh.normals
        .extend(local.normals.into_iter().map(|p| [-p[2], p[1], p[0]]));
    mesh.uvs.extend(local.uvs);
    mesh.colors.extend(local.colors);
    mesh.indices
        .extend(local.indices.into_iter().map(|i| i + offset));
    if let Some(turn) = turn {
        let x = if east { w + unit * 0.5 } else { e - unit * 0.5 };
        let z = match turn {
            super::super::park_side_fence::source::Turn::North => n + unit * 0.68,
            super::super::park_side_fence::source::Turn::South => s - unit * 0.60,
        };
        post(mesh, x, z, unit);
    }
}

fn post(mesh: &mut SurfaceMeshData, x: f32, z: f32, u: f32) {
    let w = x - u * 0.19;
    let e = x + u * 0.19;
    let n = z - u * 0.13;
    let s = z + u * 0.13;
    let h = u * 0.38;
    for (p, normal, color) in [
        (
            [[w, h, n], [w, h, s], [e, h, s], [e, h, n]],
            [0., 1., 0.],
            [0.57, 0.43, 0.19, 1.],
        ),
        (
            [[w, 0., s], [e, 0., s], [e, h, s], [w, h, s]],
            [0., 0., 1.],
            [0.44, 0.31, 0.12, 1.],
        ),
        (
            [[e, 0., n], [w, 0., n], [w, h, n], [e, h, n]],
            [0., 0., -1.],
            [0.40, 0.29, 0.14, 1.],
        ),
        (
            [[w, 0., n], [w, 0., s], [w, h, s], [w, h, n]],
            [-1., 0., 0.],
            [0.46, 0.33, 0.15, 1.],
        ),
        (
            [[e, 0., s], [e, 0., n], [e, h, n], [e, h, s]],
            [1., 0., 0.],
            [0.52, 0.39, 0.18, 1.],
        ),
    ] {
        append_quad_colors(mesh, p, normal, [[0.; 2]; 4], [color; 4]);
    }
}

fn tube_path(mesh: &mut SurfaceMeshData, points: &[[f32; 3]], r: f32, color: [f32; 4]) {
    // Shared rings at bends prevent the gaps left by independently fitted rods.
    let rings: Vec<_> = points
        .iter()
        .enumerate()
        .map(|(i, &point)| {
            let before = Vec3::from_array(points[i.saturating_sub(1)]);
            let after = Vec3::from_array(points[(i + 1).min(points.len() - 1)]);
            let radial = (after - before).normalize().cross(Vec3::Z).normalize();
            let center = Vec3::from_array(point);
            std::array::from_fn::<_, 8, _>(|j| {
                let a = j as f32 * std::f32::consts::TAU / 8.;
                (center + (Vec3::Z * a.cos() + radial * a.sin()) * r).to_array()
            })
        })
        .collect();
    for pair in rings.windows(2) {
        for i in 0..8 {
            let j = (i + 1) % 8;
            let p = [pair[0][i], pair[0][j], pair[1][j], pair[1][i]];
            let normal = (Vec3::from_array(p[1]) - Vec3::from_array(p[0]))
                .cross(Vec3::from_array(p[3]) - Vec3::from_array(p[0]))
                .normalize()
                .to_array();
            append_quad_colors(mesh, p, normal, [[0.; 2]; 4], [color; 4]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn park_fences_have_open_centers_and_floor_rooted_posts() {
        for kind in [HoopFenceKind::Light, HoopFenceKind::Dark] {
            let mut m = SurfaceMeshData::default();
            append(&mut m, [20., 36., -12., 4.], 8., kind);
            assert!(m.positions.len() > 500);
            assert!(m.positions.iter().all(|p| p.iter().all(|v| v.is_finite())
                && p[1] >= 0.
                && p[0] >= 20.
                && p[0] <= 36.
                && p[2] >= -12.
                && p[2] <= 4.));
            assert!(m.positions.iter().any(|p| p[1] == 0.));
            // The center opening is unfilled, rather than a dense canopy cube.
            assert!(
                !m.positions
                    .iter()
                    .any(|p| (p[0] - 28.).abs() < 2. && p[1] > 3. && p[1] < 6.)
            );
            for t in m.indices.chunks_exact(3) {
                let a = Vec3::from_array(m.positions[t[0] as usize]);
                let b = Vec3::from_array(m.positions[t[1] as usize]);
                let c = Vec3::from_array(m.positions[t[2] as usize]);
                assert!((b - a).cross(c - a).length() > 0.0001);
            }
        }
    }
    #[test]
    fn native_garden_hoop_stays_on_its_two_actual_blocked_source_drawings() {
        let source = crystal_render_api::VisualTileSource {
            tileset_id: "park".into(),
            metatile_id: 0x11,
            subtile_column: 0,
            subtile_row: 0,
            tile_index: 0x25,
        };
        assert!(native_rose_hoop("MnR04C00R00", [72, 52], &source));
        assert!(native_rose_hoop("MnR04C00R00", [74, 52], &source));
        assert!(!native_rose_hoop("NationalPark", [72, 52], &source));
        assert!(!native_rose_hoop("MnR04C00R00", [72, 54], &source));
        let mut bad = source.clone();
        bad.tile_index = 0x23;
        assert!(!native_rose_hoop("MnR04C00R00", [72, 52], &bad));
        let mut old = SurfaceMeshData::default();
        append(&mut old, [0., 16., 0., 16.], 8., HoopFenceKind::Light);
        for winter in [false, true] {
            let mut m = SurfaceMeshData::default();
            append_native_rose_hoop(&mut m, [0., 16., 0., 16.], 8., winter);
            assert!(m.positions.len() > 500 && m.indices.len() / 3 < 800);
            assert!(m.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 16.
                && p[2] >= 0.
                && p[2] <= 16.
                && p[1] >= 0.
                && p[1] <= 8. * 1.155));
            assert!(m.positions.iter().any(|p| p[1] == 0.));
            assert!(
                !m.positions
                    .iter()
                    .any(|p| (p[0] - 8.).abs() < 2. && p[1] > 3. && p[1] < 6.)
            );
            for &[i, j, k] in m.indices.as_chunks::<3>().0 {
                let [a, b, c] = [i, j, k].map(|i| Vec3::from_array(m.positions[i as usize]));
                let normal = (b - a).cross(c - a).normalize();
                assert!(normal.dot(Vec3::from_array(m.normals[i as usize])) > 0.55);
            }
        }
    }
}
