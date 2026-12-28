//! The actual Mankato boat-shop walks are wood in the commissioned LCD art.
//! Their native floor happens to be lawn, flowers and path underneath.
//! Restore the timber without replacing the original flower decorations.
use super::*;
use crystal_render_api::{VisualTile, VisualWorldFrame};

// Exact native 2603 MnMankato's 48x36 movement-square layout, as covered
// by the 2D mankato::Surface::Planks painter. The two western cells at
// (28..29,32..33) are solid trees, never part of this walkway.
fn installed_block(x: i32, z: i32) -> Option<u16> {
    Some(match (x, z) {
        (36..=39, 12..=13) | (32..=33 | 38..=39, 30..=31) => 4,
        (30..=31, 24..=31) | (42..=43, 22..=31) => 1,
        (34..=37 | 40..=41, 30..=31) => 2,
        (30..=31, 32..=33) => 0xfe,
        _ => return None,
    })
}
fn expected_glyph(block: u16, i: usize) -> u16 {
    match block {
        1 => 6,
        2 => 5,
        4 => [5, 5, 5, 5, 5, 3, 5, 3, 3, 5, 3, 5, 5, 5, 5, 5][i],
        0xfe => [5, 6, 6, 6, 5, 6, 6, 6, 5, 5, 6, 6, 5, 5, 6, 6][i],
        _ => 0xffff,
    }
}

/// Exact floor provenance. A flower on the authored walk retains its
/// animated decoration; only the lawn beneath it becomes timber. A
/// flower outside the walk retains its original lawn underlay as well.
pub(super) fn position(frame: &VisualWorldFrame, t: &VisualTile) -> Option<[i32; 2]> {
    let s = &t.source;
    if frame.source_map_at(t.column, t.row) != "MnMankato"
        || t.priority
        || s.tileset_id.as_ref() != "johto"
    {
        return None;
    }
    let size = frame.source_region_at(t.column, t.row).map_or_else(
        || frame.source_map_size_core_tiles.map(|v| v * 2),
        |r| Some(r.size),
    );
    if size != Some(bevy::prelude::UVec2::new(96, 72)) {
        return None;
    }
    let p = frame.source_grid_origin_at(t.column, t.row)
        + bevy::prelude::IVec2::new(t.column as i32, t.row as i32);
    let x = p.x.rem_euclid(4) as usize;
    let z = p.y.rem_euclid(4) as usize;
    if [s.subtile_column, s.subtile_row] != [x as u8, z as u8] {
        return None;
    }
    let block = installed_block(p.x.div_euclid(2), p.y.div_euclid(2))?;
    (s.metatile_id == block && s.tile_index == expected_glyph(block, z * 4 + x))
        .then_some(p.to_array())
}

fn cell(out: &mut SurfaceMeshData, b: [f32; 4], p: [i32; 2], snow: f32) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    if snow >= 0.5 {
        winter_cell(out, b, p);
        return;
    }
    // Preserve original board orientation: west/east walks have transverse
    // planks, the bottom promenade and north landing turn ninety degrees.
    let horizontal = p[1] < 60 && (p[0] < 64 || p[0] >= 84);
    let [along, cross] = if horizontal { p } else { [p[1], p[0]] };
    let season = snow.clamp(0., 1.);
    let track = match (p[0].div_euclid(2), p[1].div_euclid(2)) {
        (30..=31, 24..=33) | (42..=43, 22..=31) => p[0].rem_euclid(4),
        _ => p[1].rem_euclid(4),
    };
    let cover = season * (if matches!(track, 1 | 2) { 0.60 } else { 0.89 });
    let paint = |base: [f32; 3], shade: f32| -> [f32; 4] {
        let ice = [0.75, 0.83, 0.88];
        let c = std::array::from_fn::<_, 3, _>(|i| base[i] * shade * (1. - cover) + ice[i] * cover);
        [c[0], c[1], c[2], 1.]
    };
    let strip =
        |out: &mut SurfaceMeshData, a: f32, d: f32, l: f32, r: f32, c: [f32; 4], course: i32| {
            let rect = if horizontal {
                [w + u * l, w + u * r, n + v * a, n + v * d]
            } else {
                [w + u * a, w + u * d, n + v * l, n + v * r]
            };
            let [a, b, lo, hi] = rect;
            if a >= b || lo >= hi {
                return;
            }
            let pts = [[a, 0., lo], [a, 0., hi], [b, 0., hi], [b, 0., lo]];
            let uv = pts.map(|q| {
                let long = if horizontal {
                    (q[0] - w) / u
                } else {
                    (q[2] - n) / v
                };
                let across = if horizontal {
                    (q[2] - n) / v
                } else {
                    (q[0] - w) / u
                };
                [
                    course.rem_euclid(12) as f32 + across,
                    crate::scenery_finish::TOWN_TIMBER_BASE
                        + ((along + course.rem_euclid(3)).rem_euclid(4) as f32 + long) * 2.1,
                ]
            });
            append_quad_colors(out, pts, [0., 1., 0.], uv, [c; 4]);
        };
    for k in 0..2 {
        let a = k as f32 * 0.5;
        let d = a + 0.5;
        let course = cross * 2 + k;
        let shade = 0.91 + (course.wrapping_mul(17).rem_euclid(13) as f32) * 0.014;
        let oak = paint([0.53, 0.35, 0.20], shade);
        let joint = paint([0.23, 0.15, 0.10], 1.);
        let gap = 0.026;
        strip(out, a, a + gap, 0., 1., joint, course);
        let butt = (along + course.rem_euclid(3)).rem_euclid(4) == 0;
        if butt {
            strip(out, a + gap, d - gap, 0., 0.018, joint, course);
            strip(out, a + gap, d - gap, 0.018, 1., oak, course);
        } else {
            strip(out, a + gap, d - gap, 0., 1., oak, course);
        }
        strip(out, d - gap, d, 0., 1., joint, course);
    }
}

/// Match the actual native 2D winter tread, retaining a solid elevation-zero
/// timber deck. Run-length merge identical adjacent source pixels so fresh
/// powder is continuous, not a disconnected overlay or extra walking plane.
fn winter_cell(out: &mut SurfaceMeshData, [w, e, n, s]: [f32; 4], p: [i32; 2]) {
    let [tx, tz] = p.map(|v| v.div_euclid(2));
    let borders = [
        installed_block(tx - 1, tz).is_none(),
        installed_block(tx + 1, tz).is_none(),
        installed_block(tx, tz - 1).is_none(),
        installed_block(tx, tz + 1).is_none(),
    ];
    let pixel = |x: i32, z: i32| {
        let u = p[0] * 8 + x;
        let v = p[1] * 8 + z;
        let edge = [
            u.rem_euclid(16),
            15 - u.rem_euclid(16),
            v.rem_euclid(16),
            15 - v.rem_euclid(16),
        ]
        .into_iter()
        .zip(borders)
        .filter_map(|(d, b)| b.then_some(d))
        .min()
        .unwrap_or(16);
        crystal_core::northstar::mankato_boardwalk::winter_ink(u, v, edge)
    };
    // Native powder, compressed seams, warm exposed cedar, dark wet joints.
    // Leave exposed wood grain only in the authentic worn strip; snowfall
    // must not inherit the orange timber grain material.
    let paint = [
        [0.86, 0.92, 0.95, 1.],
        [0.57, 0.68, 0.76, 1.],
        [0.39, 0.29, 0.21, 1.],
        [0.14, 0.16, 0.18, 1.],
    ];
    let coord = |x: i32, z: i32| [w + (e - w) * x as f32 / 8., 0., n + (s - n) * z as f32 / 8.];
    for z in 0..8 {
        let mut x = 0;
        while x < 8 {
            let ink = pixel(x, z);
            let mut end = x + 1;
            while end < 8 && pixel(end, z) == ink {
                end += 1;
            }
            let corners = [
                coord(x, z),
                coord(x, z + 1),
                coord(end, z + 1),
                coord(end, z),
            ];
            let uv = if ink == 2 {
                let horizontal = p[1] < 60 && (p[0] < 64 || p[0] >= 84);
                let [along, cross] = if horizontal { p } else { [p[1], p[0]] };
                corners.map(|q| {
                    let (long, across) = if horizontal {
                        ((q[0] - w) / (e - w), (q[2] - n) / (s - n))
                    } else {
                        ((q[2] - n) / (s - n), (q[0] - w) / (e - w))
                    };
                    let course = cross * 2 + (across * 2.).floor().min(1.) as i32;
                    [
                        course.rem_euclid(12) as f32 + across,
                        crate::scenery_finish::TOWN_TIMBER_BASE
                            + ((along + course.rem_euclid(3)).rem_euclid(4) as f32 + long) * 2.1,
                    ]
                })
            } else {
                [crate::scenery_finish::ATLAS_PAINT_UV; 4]
            };
            append_quad_colors(out, corners, [0., 1., 0.], uv, [paint[ink as usize]; 4]);
            x = end;
        }
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    t: &VisualTile,
    g: &GridGeometry,
    index: usize,
    shape: CellShape,
) -> bool {
    if mesh.authored_cells[index].is_some()
        || !matches!(
            shape,
            CellShape::Flat
                | CellShape::PlaneAt { height: 0. }
                | CellShape::Cutout {
                    solid: SolidKind::Flower,
                    ..
                }
        )
    {
        return false;
    }
    let Some(p) = position(frame, t) else {
        return false;
    };
    let snow = crate::minnesota::frame_snow_cover(
        frame,
        "MnMankato",
        [p[0] as f32 + 0.5, p[1] as f32 + 0.5],
    );
    cell(
        &mut mesh.solid,
        g.bounds(index % g.width, index / g.width).into(),
        p,
        snow,
    );
    mesh.authored_cells[index] = Some("northstar/mankato-pond-boardwalk");
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mankato_boardwalk_claims_only_the_exact_source_flower_phase() {
        use crate::mesh::tests::{frame, source_with_tile};
        let mut f = frame(1, 1, vec![source_with_tile(4, 1, 1, 3)]);
        f.map_id = "MnMankato".into();
        f.grid_origin = bevy::prelude::IVec2::new(73, 25);
        f.source_map_size_core_tiles = Some(bevy::prelude::UVec2::new(48, 36));
        assert_eq!(position(&f, &f.tiles[0]), Some([73, 25]));
        f.tiles[0].priority = true;
        assert!(position(&f, &f.tiles[0]).is_none());
        f.tiles[0].priority = false;
        f.tiles[0].source.tile_index = 5;
        assert!(position(&f, &f.tiles[0]).is_none());
        f.tiles[0].source.tile_index = 3;
        f.grid_origin = bevy::prelude::IVec2::new(69, 25);
        assert!(position(&f, &f.tiles[0]).is_none());
        f.grid_origin = bevy::prelude::IVec2::new(73, 25);
        f.map_id = "MnWinona".into();
        assert!(position(&f, &f.tiles[0]).is_none());
    }
    #[test]
    fn mankato_exact_boardwalk_preserves_floor_and_no_flower_islands() {
        let total = (0..72)
            .flat_map(|z| (0..96).map(move |x| (x, z)))
            .filter(|&(x, z)| installed_block(x / 2, z / 2).is_some())
            .count();
        assert_eq!(total, 272);
        assert_eq!(installed_block(28, 32), None);
        assert_eq!(installed_block(36, 12), Some(4));
        for snow in [0., 1.] {
            for p in [[60, 52], [76, 60]] {
                let mut mesh = SurfaceMeshData::default();
                cell(&mut mesh, [0., 8., 0., 8.], p, snow);
                assert!(mesh.positions.iter().all(|q| q[1] == 0.
                    && (0. ..=8.).contains(&q[0])
                    && (0. ..=8.).contains(&q[2])));
                let area: f32 = mesh
                    .indices
                    .chunks_exact(3)
                    .map(|t| {
                        let [a, b, c] = [t[0], t[1], t[2]]
                            .map(|i| Vec3::from_array(mesh.positions[i as usize]));
                        (b - a).cross(c - a).length() * 0.5
                    })
                    .sum();
                assert!((area - 64.).abs() < 0.001);
                assert!(mesh.uvs.iter().all(|uv| {
                    crate::scenery_finish::town_timber_coordinates(*uv).is_some()
                        || (snow >= 0.5 && *uv == crate::scenery_finish::ATLAS_PAINT_UV)
                }));
            }
        }
    }
    #[test]
    fn actual_west_walk_has_powder_and_only_intermittent_native_tread() {
        let mut powder = 0usize;
        let mut wood = 0usize;
        for row in 48..60 {
            for col in 60..64 {
                let mut mesh = SurfaceMeshData::default();
                winter_cell(&mut mesh, [0., 8., 0., 8.], [col, row]);
                assert!(mesh.positions.iter().all(|q| q[1] == 0.));
                assert!(
                    mesh.positions.len() / 4 <= 64,
                    "run merging cannot add source pixels"
                );
                powder += mesh
                    .uvs
                    .iter()
                    .filter(|&&uv| uv == crate::scenery_finish::ATLAS_PAINT_UV)
                    .count();
                wood += mesh
                    .uvs
                    .iter()
                    .filter(|&&uv| crate::scenery_finish::town_timber_coordinates(uv).is_some())
                    .count();
            }
        }
        assert!(powder > wood && wood > 0);
        // After the real wear lane ends (v447) the same wood is entirely buried.
        let mut covered = SurfaceMeshData::default();
        winter_cell(&mut covered, [0., 8., 0., 8.], [61, 58]);
        assert!(
            covered
                .uvs
                .iter()
                .all(|&uv| uv == crate::scenery_finish::ATLAS_PAINT_UV)
        );
    }
}
