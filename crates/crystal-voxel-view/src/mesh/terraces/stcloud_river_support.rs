//! St Cloud's exact northern native reed-bank contact, not a generic bluff.
//! Keep the already fitted terrace toe, crest, and bank support; sculpt a
//! shallow sediment/grass-root face instead of the overscale ochre cliff.
use super::*;

fn block_phase(x: i32) -> Option<u16> {
    let column = x.rem_euclid(4);
    match x.div_euclid(4) {
        2..=9 | 14..=22 => Some(0x76),
        10 if column != 3 => Some(0x55),
        13 if column != 0 => Some(0x54),
        _ => None,
    }
}

pub(super) fn source(p: [i32; 2], water: &VisualTileSource, bank: &VisualTileSource) -> bool {
    let [x, y] = p;
    let Some(block) = block_phase(x) else {
        return false;
    };
    // 74 exact source glyphs after excluding the bridge and corner rocks.
    y == 33
        && water.metatile_id == block
        && bank.metatile_id == block
        && water.tile_index == 20
        && bank.tile_index == 76
        && water.subtile_row == 1
        && bank.subtile_row == 0
        && water.subtile_column == x.rem_euclid(4) as u8
        && bank.subtile_column == water.subtile_column
        && matches!(
            water.tileset_id.as_ref(),
            "johto"
                | "johto_modern"
                | "mn_outdoor_modern_stairs_glacier_rail"
                | "mn_live_water"
                | "mn_live_ice"
        )
        && matches!(
            bank.tileset_id.as_ref(),
            "johto" | "johto_modern" | "mn_outdoor_modern_stairs_glacier_rail"
        )
}

fn grain(x: f32, band: f32) -> f32 {
    (x * 2.87 + band * 1.47).sin() * 0.55
        + (x * 5.13 - band * 4.19).sin() * 0.30
        + (x * 11.67 + band * 8.21).cos() * 0.15
}

pub(super) fn append(
    out: &mut SurfaceMeshData,
    p: [[f32; 3]; 4],
    normal: [f32; 3],
    x: i32,
    unit: f32,
    snowy: bool,
) {
    let p = p.map(Vec3::from_array);
    let n = Vec3::from_array(normal);
    const COLS: usize = 6;
    const ROWS: usize = 6;
    // Actual river edge cross section: damp gravel at the lowest contact,
    // packed glacial sand and silt lenses, dark rooted earth at the upper lip.
    let fractions = [0., 0.16, 0.32, 0.53, 0.73, 0.89, 1.];
    let soil = [
        [0.065, 0.095, 0.091],
        [0.14, 0.16, 0.145],
        [0.26, 0.255, 0.212],
        [0.21, 0.205, 0.171],
        [0.265, 0.25, 0.196],
        [0.15, 0.19, 0.10],
        [0.22, 0.34, 0.145],
    ];
    let winter = [
        [0.065, 0.095, 0.091],
        [0.18, 0.195, 0.19],
        [0.26, 0.265, 0.24],
        [0.24, 0.245, 0.225],
        [0.27, 0.28, 0.25],
        [0.43, 0.48, 0.49],
        [0.76, 0.84, 0.89],
    ];
    let palette = if snowy { winter } else { soil };
    let point = |c: usize, r: usize| {
        let u = c as f32 / COLS as f32;
        // p0 is east and p3 west on this actual north shore. Share the same
        // source x at the adjacent cell's endpoints, regardless camera crop.
        let world = x as f32 + 1. - u;
        let jitter = grain(world, r as f32);
        let v = if r == 0 || r == ROWS {
            fractions[r]
        } else {
            fractions[r] + jitter * 0.035
        };
        let relief = if c == 0 || c == COLS || r == 0 || r == ROWS {
            0.
        } else {
            unit * (0.013 + jitter * 0.011)
        };
        let q = p[0].lerp(p[3], u).lerp(p[1].lerp(p[2], u), v) + n * relief;
        let gain = 1. + jitter * 0.10;
        let [rr, g, b] = palette[r].map(|c| c * gain);
        (q, [rr, g, b, 1.])
    };
    for r in 0..ROWS {
        for c in 0..COLS {
            let corners = [
                point(c, r),
                point(c, r + 1),
                point(c + 1, r + 1),
                point(c + 1, r),
            ];
            for [a, b, d] in [[0, 1, 2], [0, 2, 3]] {
                let q = [corners[a].0, corners[b].0, corners[d].0];
                let normal = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero();
                if normal.length_squared() < 0.99 {
                    continue;
                }
                append_quad_colors(
                    out,
                    [q[0], q[1], q[2], q[0]].map(|q| q.to_array()),
                    normal.to_array(),
                    [crate::scenery_finish::ATLAS_PAINT_UV; 4],
                    [corners[a].1, corners[b].1, corners[d].1, corners[a].1],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_north_river_reeds_exclude_corner_and_bridge() {
        let mut count = 0;
        for x in 0..96 {
            let Some(block) = block_phase(x) else {
                continue;
            };
            let mut w = crate::mesh::tests::source_with_tile(block, (x % 4) as u8, 1, 20);
            let b = crate::mesh::tests::source_with_tile(block, (x % 4) as u8, 0, 76);
            assert!(source([x, 33], &w, &b));
            w.tileset_id = "mn_live_ice".into();
            assert!(source([x, 33], &w, &b));
            assert!(!source([x, 34], &w, &b));
            w.tile_index = 59;
            assert!(!source([x, 33], &w, &b));
            count += 1;
        }
        assert_eq!(count, 74);
    }
    #[test]
    fn source_river_crest_and_toe_remain_exact_in_both_seasons() {
        let p = [[8., -2., 0.], [8., 6., 0.], [0., 5., 0.], [0., -2., 0.]];
        let build = |snowy| {
            let mut m = SurfaceMeshData::default();
            append(&mut m, p, [0., 0., 1.], 41, 8., snowy);
            m
        };
        let a = build(false);
        let b = build(true);
        assert_eq!(a.positions, b.positions);
        assert_eq!(a.indices, b.indices);
        assert_ne!(a.colors, b.colors);
        assert_eq!(a.quad_count(), 72);
        for q in p {
            assert!(a.positions.contains(&q));
        }
        assert!(a.positions.iter().all(|q| (0. ..=8.).contains(&q[0])
            && (-2. ..=6.).contains(&q[1])
            && (0. ..0.2).contains(&q[2])));
        assert!(a.normals.iter().all(|n| n[2] > 0.9));
    }
}
