//! The real Winona limestone sidewalk has a pale running bond and ochre
//! perimeter. Retain the seven exact native phase drawings, physical joints
//! and flush walking datum rather than giving it the generic clay street.
use super::*;
use bevy::prelude::IVec2;
const LABEL: &str = "northstar/winona-limestone-plaza";
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    reserved: &mut [bool],
) -> Vec<(usize, IVec2, u16)> {
    cells
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let s = &t.source;
            let p = frame.scenery_grid_origin_at(t.column, t.row)
                + IVec2::new(t.column as i32, t.row as i32);
            if t.priority
                || reserved[i]
                || !crystal_core::northstar::winona_plaza::site(
                    frame.scenery_map_at(t.column, t.row),
                    &s.tileset_id,
                    p.x,
                    p.y,
                    s.metatile_id,
                    s.subtile_column as usize,
                    s.subtile_row as usize,
                    s.tile_index,
                )
            {
                return None;
            }
            reserved[i] = true;
            Some((i, p, s.tile_index))
        })
        .collect()
}
fn pattern(g: u16, x: usize, y: usize) -> u8 {
    match g {
        124 => u8::from(y % 4 == 3 || x == if y < 4 { 7 } else { 3 }),
        86 => u8::from(y == 0 || y == 5),
        87 => u8::from(y == 2 || y == 7),
        88 => {
            if x < 2 {
                0
            } else if x == 3 && y == 4 {
                2
            } else {
                1
            }
        }
        89 => {
            if x >= 6 {
                0
            } else if x == 4 && y == 4 {
                2
            } else {
                1
            }
        }
        90 => {
            if y >= 6 {
                0
            } else if x == 3 && y == 4 {
                2
            } else {
                1
            }
        }
        125 => {
            if y < 2 {
                0
            } else if x == 3 && y == 3 {
                2
            } else {
                1
            }
        }
        _ => unreachable!(),
    }
}
fn cell(out: &mut SurfaceMeshData, b: [f32; 4], p: [i32; 2], glyph: u16, snow: bool) {
    let [w, e, n, s] = b;
    let u = (e - w) / 8.;
    let v = (s - n) / 8.;
    let cream = [0.77, 0.72, 0.55];
    let mortar = [0.58, 0.50, 0.35];
    let ochre = [0.53, 0.35, 0.17];
    let color = |i: u8, x: usize, y: usize| {
        let warm = matches!(glyph, 88..=90 | 125);
        let base = match (warm, i) {
            (_, 0) => cream,
            (false, 1) => mortar,
            (true, 1) => ochre,
            _ => [0.42, 0.28, 0.14],
        };
        let shade = 0.965
            + 0.012 * (p[0] * 17 + p[1] * 11 + x as i32 / 4 + y as i32 / 4).rem_euclid(6) as f32;
        let frost = if snow {
            if i == 1 && !warm { 0.82 } else { 0.94 }
        } else {
            0.
        };
        let ice = [0.84, 0.90, 0.94];
        let k = std::array::from_fn::<_, 3, _>(|j| base[j] * shade * (1. - frost) + ice[j] * frost);
        [k[0], k[1], k[2], 1.]
    };
    // Partition the source pixel courses into contiguous strips, so every
    // stone, seam and end course occupies only its authentic floor area.
    for y in 0..8 {
        let mut x = 0;
        while x < 8 {
            let ink = pattern(glyph, x, y);
            let mut end = x + 1;
            while end < 8 && pattern(glyph, end, y) == ink {
                end += 1;
            }
            let pts = [
                [w + x as f32 * u, 0., n + y as f32 * v],
                [w + x as f32 * u, 0., n + (y + 1) as f32 * v],
                [w + end as f32 * u, 0., n + (y + 1) as f32 * v],
                [w + end as f32 * u, 0., n + y as f32 * v],
            ];
            append_quad_colors(
                out,
                pts,
                [0., 1., 0.],
                [crate::scenery_finish::ATLAS_PAINT_UV; 4],
                [color(ink, x, y); 4],
            );
            x = end;
        }
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    g: &GridGeometry,
    sites: &[(usize, IVec2, u16)],
    claimed: &mut [bool],
) {
    for &(i, p, glyph) in sites {
        if claimed[i] || mesh.authored_cells[i].is_some() {
            continue;
        }
        let snow = crate::minnesota::frame_snow_cover(
            frame,
            "MnWinona",
            p.to_array().map(|v| v as f32 + 0.5),
        ) >= 0.5;
        cell(
            &mut mesh.solid,
            g.bounds(i % g.width, i / g.width).into(),
            p.to_array(),
            glyph,
            snow,
        );
        claimed[i] = true;
        mesh.authored_cells[i] = Some(LABEL);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_seven_native_floor_phases_have_exact_flush_geometry_and_winter_color() {
        for glyph in [86, 87, 88, 89, 90, 124, 125] {
            let build = |snow| {
                let mut m = SurfaceMeshData::default();
                cell(&mut m, [0., 8., 0., 8.], [20, 16], glyph, snow);
                m
            };
            let a = build(false);
            let b = build(true);
            assert_eq!(a.positions, b.positions);
            assert_ne!(a.colors, b.colors);
            assert!(a.positions.iter().all(|p| p[1] == 0.));
            let area: f32 = a
                .indices
                .chunks_exact(3)
                .map(|t| {
                    let p = [t[0], t[1], t[2]].map(|i| Vec3::from_array(a.positions[i as usize]));
                    (p[1] - p[0]).cross(p[2] - p[0]).length() * 0.5
                })
                .sum();
            assert_eq!(area, 64.);
        }
    }
}
