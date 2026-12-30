//! The actual Mankato boat-shop walks are wood in the commissioned LCD art.
//! Their native floor happens to be lawn, flowers and path underneath.
//! Restore the timber without replacing the original flower decorations.
use super::*;
use crystal_core::northstar::mankato_boardwalk::{east_west_planks, winter_ink};
use crystal_render_api::mankato::boardwalk_block as installed_block;
use crystal_render_api::{VisualTile, VisualWorldFrame};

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
    let horizontal = east_west_planks(p[0] / 2, p[1] / 2);
    let [along, cross] = if horizontal { p } else { [p[1], p[0]] };
    let season = snow.clamp(0., 1.);
    let track = match (p[0].div_euclid(2), p[1].div_euclid(2)) {
        (26..=27, 28..=33) | (30..=31, 24..=33) | (42..=43, 22..=31) => p[0].rem_euclid(4),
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

/// The authored LCD tread remains the authority for exposed wood, but its
/// 8px ink steps are *samples*, not physical rectangular material pieces.
/// Evaluate adjoining source squares in common world coordinates so the
/// snow edge and individual course join seamlessly across retained cells.
fn tread_ink(u: i32, v: i32) -> u8 {
    let [tx, tz] = [u.div_euclid(16), v.div_euclid(16)];
    if installed_block(tx, tz).is_none() {
        return 0;
    }
    let borders = [
        installed_block(tx - 1, tz).is_none(),
        installed_block(tx + 1, tz).is_none(),
        installed_block(tx, tz - 1).is_none(),
        installed_block(tx, tz + 1).is_none(),
    ];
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
    winter_ink(u, v, edge)
}
fn tread_weight(u: i32, v: i32) -> f32 {
    match tread_ink(u, v) {
        2 => 1.,
        3 if [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .any(|(x, z)| tread_ink(u + x, v + z) == 2) =>
        {
            0.82
        }
        _ => 0.,
    }
}
fn tread_bilinear(u: f32, v: f32) -> f32 {
    let x = u.floor() as i32;
    let z = v.floor() as i32;
    let p = u - x as f32;
    let q = v - z as f32;
    let a = tread_weight(x, z) * (1. - p) + tread_weight(x + 1, z) * p;
    let b = tread_weight(x, z + 1) * (1. - p) + tread_weight(x + 1, z + 1) * p;
    a * (1. - q) + b * q
}
fn winter_wear(u: f32, v: f32) -> f32 {
    // A short continuous filter feathers each exact source wear cluster;
    // no new worn area can occur farther than two native pixels from it.
    let f = tread_bilinear(u, v) * 0.60
        + [(0.68, 0.), (-0.68, 0.), (0., 0.68), (0., -0.68)]
            .into_iter()
            .map(|(dx, dz)| tread_bilinear(u + dx, v + dz) * 0.10)
            .sum::<f32>();
    let grain = new_bark::meadow_noise(u * 0.37 + 4., v * 0.37 - 8.) * 0.16;
    let t = ((f + grain * f - 0.12) / 0.62).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn winter_paint(u: f32, v: f32, horizontal: bool, joint: bool, course: i32) -> ([f32; 4], f32) {
    let wear = winter_wear(u, v);
    let (long, across) = if horizontal { (u, v) } else { (v, u) };
    let broad = new_bark::meadow_noise(u * 0.10 + 19., v * 0.10 - 27.);
    let texture = new_bark::meadow_noise(long * 0.08, across * 1.31 + course as f32) * 0.07;
    let grit = new_bark::meadow_noise(u * 0.56, v * 0.56) * 0.025;
    let wood = if joint {
        [0.16, 0.116, 0.083]
    } else {
        [0.42 + texture, 0.31 + texture * 0.7, 0.19 + texture * 0.45]
    };
    // Compacted snow in the narrow joints is subdued blue-gray, not the
    // previous broad blue bars; powder over intact boards stays textured.
    let frost = if joint {
        [0.65, 0.75, 0.81]
    } else {
        [0.76, 0.84, 0.89]
    };
    let color = std::array::from_fn::<_, 3, _>(|i| {
        wood[i] * wear + frost[i] * (1. - wear) + (broad * 0.06 + grit) * (1. - wear)
    });
    ([color[0], color[1], color[2], 1.], wear)
}
fn winter_cell(out: &mut SurfaceMeshData, [w, e, n, s]: [f32; 4], p: [i32; 2]) {
    let u = e - w;
    let v = s - n;
    // Use the same world-oriented two plank courses and staggered end
    // joints as the clear deck. Snow changes only paint and grain domain.
    let horizontal = east_west_planks(p[0] / 2, p[1] / 2);
    let [along, cross] = if horizontal { p } else { [p[1], p[0]] };
    let mut strip = |a: f32, b: f32, l: f32, r: f32, course: i32, joint: bool| {
        if a >= b || l >= r {
            return;
        }
        let rect = if horizontal {
            [l, r, a, b]
        } else {
            [a, b, l, r]
        };
        let [x0, x1, z0, z1] = rect;
        let frac = [[x0, z0], [x0, z1], [x1, z1], [x1, z0]];
        let pts = frac.map(|[x, z]| [w + x * u, 0., n + z * v]);
        let paints = frac.map(|[x, z]| {
            winter_paint(
                p[0] as f32 * 8. + x * 8.,
                p[1] as f32 * 8. + z * 8.,
                horizontal,
                joint,
                course,
            )
        });
        let uv = if !joint && paints.iter().all(|(_, wear)| *wear > 0.78) {
            // Genuine fully worn interior keeps the original timber grain.
            // Feathered transitions and frost never inherit orange grain.
            frac.map(|[x, z]| {
                let (long, across) = if horizontal { (x, z) } else { (z, x) };
                [
                    course.rem_euclid(12) as f32 + across,
                    crate::scenery_finish::TOWN_TIMBER_BASE
                        + ((along + course.rem_euclid(3)).rem_euclid(4) as f32 + long) * 2.1,
                ]
            })
        } else {
            [crate::scenery_finish::ATLAS_PAINT_UV; 4]
        };
        append_quad_colors(out, pts, [0., 1., 0.], uv, paints.map(|(color, _)| color));
    };
    for k in 0..2 {
        let a = k as f32 * 0.5;
        let b = a + 0.5;
        let course = cross * 2 + k;
        let gap = 0.026;
        let butt = (along + course.rem_euclid(3)).rem_euclid(4) == 0;
        for l in 0..4 {
            let lo = l as f32 / 4.;
            let hi = (l + 1) as f32 / 4.;
            strip(a, a + gap, lo, hi, course, true);
            strip(b - gap, b, lo, hi, course, true);
            let start = if butt && l == 0 {
                strip(a + gap, b - gap, 0., 0.018, course, true);
                0.018
            } else {
                lo
            };
            let mid = (a + b) * 0.5;
            // Four longitudinal samples per cell, two across each course.
            // Smooth per-vertex paint softens the original pixel wear mask.
            strip(a + gap, mid, start, hi, course, false);
            strip(mid, b - gap, start, hi, course, false);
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
        assert!(position(&f, &f.tiles[0]).is_none());
        f.grid_origin = bevy::prelude::IVec2::new(65, 61);
        assert_eq!(position(&f, &f.tiles[0]), Some([65, 61]));
        f.tiles[0].priority = true;
        assert!(position(&f, &f.tiles[0]).is_none());
        f.tiles[0].priority = false;
        f.tiles[0].source.tile_index = 5;
        assert!(position(&f, &f.tiles[0]).is_none());
        f.tiles[0].source.tile_index = 3;
        f.grid_origin = bevy::prelude::IVec2::new(69, 25);
        assert!(position(&f, &f.tiles[0]).is_none());
        f.grid_origin = bevy::prelude::IVec2::new(65, 61);
        f.map_id = "MnWinona".into();
        assert!(position(&f, &f.tiles[0]).is_none());
    }
    #[test]
    fn mankato_new_west_bypass_claims_only_exact_floor_not_tree_or_boat_roof() {
        use crate::mesh::tests::{frame, source_with_tile};
        let mut f = frame(1, 1, vec![source_with_tile(1, 0, 0, 6)]);
        f.map_id = "MnMankato".into();
        f.source_map_size_core_tiles = Some(bevy::prelude::UVec2::new(48, 36));
        f.grid_origin = bevy::prelude::IVec2::new(52, 60);
        assert_eq!(position(&f, &f.tiles[0]), Some([52, 60]));
        f.tiles[0].source.metatile_id = 5;
        assert!(position(&f, &f.tiles[0]).is_none());
        f.tiles[0].source.metatile_id = 1;
        f.tiles[0].source.tile_index = 5;
        assert!(position(&f, &f.tiles[0]).is_none());
        f.tiles[0].source.tile_index = 6;
        f.grid_origin = bevy::prelude::IVec2::new(60, 56);
        assert!(position(&f, &f.tiles[0]).is_none());
        f.grid_origin = bevy::prelude::IVec2::new(52, 56);
        f.tiles[0].source.metatile_id = 4;
        f.tiles[0].source.tile_index = 5;
        assert_eq!(position(&f, &f.tiles[0]), Some([52, 56]));
    }
    #[test]
    fn mankato_exact_boardwalk_preserves_floor_and_no_flower_islands() {
        let total = (0..72)
            .flat_map(|z| (0..96).map(move |x| (x, z)))
            .filter(|&(x, z)| installed_block(x / 2, z / 2).is_some())
            .count();
        assert_eq!(total, 304);
        assert_eq!(installed_block(28, 32), Some(1));
        assert_eq!(installed_block(26, 28), Some(4));
        assert_eq!(installed_block(26, 30), Some(1));
        assert_eq!(installed_block(27, 33), Some(1));
        assert_eq!(installed_block(30, 29), None);
        assert_eq!(installed_block(36, 12), Some(1));
        for snow in [0., 1.] {
            for p in [[60, 52], [76, 60], [52, 60], [54, 66]] {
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
                    "bounded plank-face subdivisions"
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
    #[test]
    fn physical_winter_tread_is_feathered_only_around_the_existing_sparse_lane() {
        let mut raw = 0;
        let mut exposed = 0;
        let mut feather = 0;
        for u in 480..512 {
            for v in 384..480 {
                let actual = tread_ink(u, v) == 2;
                raw += usize::from(actual);
                let w = winter_wear(u as f32 + 0.5, v as f32 + 0.5);
                exposed += usize::from(w > 0.50);
                feather += usize::from(w > 0.05 && w < 0.95);
                if w > 0.05 {
                    assert!(
                        (-2..=2).any(|dx| (-2..=2).any(|dz| tread_weight(u + dx, v + dz) > 0.))
                    );
                }
            }
        }
        assert!(raw > 100 && exposed > 40 && exposed < raw * 2 && exposed < 400);
        assert!(
            feather > 80,
            "natural partially exposed frost edge, not four-color rectangles"
        );
        // Across adjacent geometry cells, world-space pigment and wear are
        // identical at the same plank edge regardless of crop. The narrow
        // joint has a distinct cool material even under complete frost.
        let (plank, _) = winter_paint(480., 466., true, false, 116);
        let (joint, _) = winter_paint(480., 466., true, true, 116);
        assert!(plank[0] > joint[0] && plank[2] > joint[2]);
    }
}
