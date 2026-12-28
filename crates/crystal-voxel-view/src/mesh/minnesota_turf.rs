//! Short lawn blades across authenticated Northstar ground, in stable map space.
//! Deliberately separate from animated tall encounter grass: these meshes have
//! no collision, visibility, animation or encounter ownership.
use super::*;

/// A bent tapered leaf reads as actual grass from above and oblique views.
/// Emit both faces with matching normals, while preserving the terrain mesh's
/// four-vertex face contract (the pointed tip is a degenerate second triangle).
fn ribbon(mesh: &mut SurfaceMeshData, points: [[f32; 3]; 4], colors: [[f32; 4]; 4]) {
    let normal = (Vec3::from_array(points[1]) - Vec3::from_array(points[0]))
        .cross(Vec3::from_array(points[2]) - Vec3::from_array(points[0]))
        .normalize_or_zero();
    append_quad_colors(mesh, points, normal.to_array(), [[0.; 2]; 4], colors);
    append_quad_colors(
        mesh,
        [points[3], points[2], points[1], points[0]],
        (-normal).to_array(),
        [[0.; 2]; 4],
        [colors[3], colors[2], colors[1], colors[0]],
    );
}

fn shade(color: [f32; 4], gains: [f32; 3]) -> [f32; 4] {
    [
        (color[0] * gains[0]).clamp(0., 1.),
        (color[1] * gains[1]).clamp(0., 1.),
        (color[2] * gains[2]).clamp(0., 1.),
        1.,
    ]
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    positions: [[f32; 3]; 4],
    g: &GridGeometry,
    [x, z]: [i32; 2],
    mown: bool,
    snow: f32,
    ground_color: impl Fn([f32; 3]) -> [f32; 4],
) {
    // The snow-covered lawn is continuous: no floating white grass or green
    // blades poking through deep snow. A transition has sparse dormant straw.
    if snow >= 0.65
        || positions
            .iter()
            .any(|p| (p[1] - positions[0][1]).abs() > 0.001)
    {
        return;
    }
    let [w, e, n, s] = face_bounds(&positions);
    let unit = g.tile_width.min(g.tile_height).min(e - w).min(s - n);
    if unit <= 0. {
        return;
    }
    let y = positions[0][1] + unit * 0.002;
    let patch = meadow_noise(x as f32 * 0.31 + 4., z as f32 * 0.32 - 12.) + 0.5;
    // Wide irregular groups vary the density but do not turn clipped lawns
    // into tall encounters or add a tuft on every source square.
    let count = if snow > 0.18 {
        usize::from(patch > 0.67 + snow * 0.25)
    } else {
        1 + usize::from(patch > 0.36) + usize::from(!mown && patch > 0.68)
    };
    for i in 0..count {
        let i = i as i32;
        let seed = lattice(x.wrapping_mul(13) + i * 31 + 5, z.wrapping_mul(17) - 43);
        let cx = (e - w) * (0.26 + lattice(x + i * 11, z + 109) * 0.48);
        let cz = (s - n) * (0.26 + lattice(x + 211, z - i * 17) * 0.48);
        let a = lattice(x + i * 31, z + 59) * std::f32::consts::TAU;
        let mut color = ground_color([w + cx, positions[0][1], n + cz]);
        if snow > 0.18 {
            let straw = [0.39, 0.27, 0.13];
            for c in 0..3 {
                color[c] = color[c] * 0.35 + straw[c] * 0.65;
            }
        }
        let root_color = shade(color, [0.72, 0.74, 0.70]);
        let leaf_color = shade(color, [1.00, 1.04, 0.89]);
        let tip_color = shade(color, [1.16, 1.20, 0.88]);
        // Construct near the cell's local origin before translation. This
        // prevents the normals from jittering between rolling camera grids.
        let first = mesh.positions.len();
        let root = Vec3::new(cx, 0., cz);
        for j in 0..3 {
            let theta = a + j as f32 * 2.094395;
            let direction = Vec3::new(theta.cos(), 0., theta.sin());
            let side = Vec3::new(-theta.sin(), 0., theta.cos());
            let variation = 0.84 + lattice(x + j * 17, z + i * 29 + 91) * 0.25;
            let height =
                unit * (if mown {
                    0.09 + seed * 0.045
                } else {
                    0.13 + seed * 0.065
                }) * variation
                    * (1. - snow * 0.65);
            let spread = unit * (0.035 + seed * 0.035) * (0.84 + j as f32 * 0.15);
            let foot = root + direction * unit * 0.017;
            let middle = foot + direction * spread * 0.55 + Vec3::Y * height * 0.63;
            let tip = foot + direction * spread * 1.65 + Vec3::Y * height * 0.91;
            let base_side = side * unit * (0.015 + seed * 0.009);
            let mid_side = base_side * 0.67;
            let lower = [
                (foot - base_side).to_array(),
                (foot + base_side).to_array(),
                (middle + mid_side).to_array(),
                (middle - mid_side).to_array(),
            ];
            ribbon(
                mesh,
                lower,
                [root_color, root_color, leaf_color, leaf_color],
            );
            ribbon(
                mesh,
                [lower[3], lower[2], tip.to_array(), lower[3]],
                [leaf_color, leaf_color, tip_color, leaf_color],
            );
        }
        for p in &mut mesh.positions[first..] {
            *p = [p[0] + w, p[1] + y, p[2] + n];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grid(origin_x: f32, origin_z: f32) -> GridGeometry {
        GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x,
            origin_z,
        }
    }
    fn patch(g: &GridGeometry, y: f32, span: f32) -> [[f32; 3]; 4] {
        let (w, _, n, _) = g.bounds(0, 0);
        [
            [w, y, n],
            [w, y, n + span],
            [w + span, y, n + span],
            [w + span, y, n],
        ]
    }
    fn green(_: [f32; 3]) -> [f32; 4] {
        [0.19, 0.35, 0.14, 1.]
    }

    #[test]
    fn northstar_lawn_is_tapered_bounded_and_map_stable() {
        let g = grid(-32., -40.);
        let moved = grid(-40., -16.);
        let footprint = patch(&g, 0., 8.);
        let other = patch(&moved, 0., 8.);
        for mown in [true, false] {
            let mut total = 0;
            let mut heights = Vec::new();
            for x in 0..28 {
                let mut a = SurfaceMeshData::default();
                let mut b = SurfaceMeshData::default();
                append(&mut a, footprint, &g, [x, 13], mown, 0., green);
                append(&mut b, other, &moved, [x, 13], mown, 0., green);
                assert!((12..=36).contains(&a.quad_count()));
                assert_eq!(a.indices, b.indices);
                assert_eq!(a.normals, b.normals);
                assert_eq!(a.colors, b.colors);
                assert_eq!(a.uvs, b.uvs);
                for (&[ax, ay, az], &[bx, by, bz]) in a.positions.iter().zip(&b.positions) {
                    assert!((ax - bx - 8.).abs() < 0.00001);
                    assert_eq!(ay, by);
                    assert!((az - bz + 24.).abs() < 0.00001);
                    assert!(ax > -32. && ax < -24. && az > -40. && az < -32.);
                    assert!(ay > 0. && ay <= if mown { 1.21 } else { 1.62 });
                    heights.push(ay);
                }
                assert!(a.normals.iter().flatten().all(|v| v.is_finite()));
                assert!(
                    a.normals
                        .iter()
                        .all(|n| (Vec3::from_array(*n).length() - 1.).abs() < 0.0001)
                );
                assert!(a.uvs.iter().all(|uv| *uv == [0., 0.]));
                assert!(a.colors.iter().all(|c| c[3] == 1.));
                assert!(a.positions.chunks_exact(4).any(|quad| quad[0] == quad[3]));
                total += a.quad_count();
            }
            assert!(total < 28 * 32);
            assert!(heights.iter().any(|h| *h > 0.6));
        }
    }

    #[test]
    fn snowy_slope_and_partial_lawn_never_emit_unowned_turf() {
        let g = grid(-32., -40.);
        let mut mesh = SurfaceMeshData::default();
        let mut sloped = patch(&g, 0., 8.);
        sloped[2][1] = 1.;
        append(&mut mesh, sloped, &g, [0, 0], false, 0., green);
        append(&mut mesh, patch(&g, 0., 8.), &g, [0, 0], false, 1., green);
        assert!(mesh.positions.is_empty());
        for x in 0..40 {
            let mut clipped = SurfaceMeshData::default();
            append(
                &mut clipped,
                patch(&g, 3., 4.),
                &g,
                [x, 3],
                false,
                0.4,
                green,
            );
            assert!(clipped.positions.iter().all(|p| p[0] > -32.
                && p[0] < -28.
                && p[2] > -40.
                && p[2] < -36.
                && p[1] > 3.
                && p[1] < 3.75));
            assert!(clipped.quad_count() <= 12);
        }
    }
}
