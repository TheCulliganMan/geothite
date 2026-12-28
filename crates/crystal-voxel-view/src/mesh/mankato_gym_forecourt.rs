//! Native open compacted Gym and Market forecourts. Not the adjoining stone
//! courses, nor green lawns: every admitted glyph is original Johto path.
//! In clear weather the existing generic path is retained verbatim.
use super::*;

pub(super) fn receipt([x, y]: [i32; 2], block: u16, glyph: u16, phase: [u8; 2]) -> bool {
    let gym = (24..36).contains(&x) && (28..32).contains(&y) && block == 1;
    // Market's east inset has one plain path block and a small notice. Its
    // northwest wall quadrant is physically occupied; the other three are
    // genuine level $06 path. Do not claim its sign or any hypothetical grass.
    let market = (40..44).contains(&y)
        && ((72..76).contains(&x) && block == 1
            || (76..80).contains(&x) && block == 0x45 && (x >= 78 || y >= 42));
    (gym || market) && glyph == 6 && phase == [x.rem_euclid(4) as u8, y.rem_euclid(4) as u8]
}

pub(super) fn source(map: &str, p: [i32; 2], t: &VisualTile) -> bool {
    let s = &t.source;
    map == "MnMankato"
        && !t.priority
        && s.tileset_id.as_ref() == "johto"
        && receipt(
            p,
            s.metatile_id,
            s.tile_index,
            [s.subtile_column, s.subtile_row],
        )
}

// Cold compacted snow in the frequently walked inset. Allow irregular pale
// powder at the adjacent stone edges and avoid a tan rectangle even in sun.
fn powder([x, z]: [f32; 2]) -> [f32; 3] {
    let wide = new_bark::meadow_noise(x * 0.37 + 18., z * 0.41 - 6.) + 0.5;
    let grain = new_bark::meadow_noise(x * 3.2 - 13., z * 3.7 + 8.) + 0.5;
    let edge = if x >= 72. {
        let rect = (z - 40.).min(44. - z).min(x - 72.).min(80. - x);
        // A little powder accumulates around the actual blocked sign edge.
        let notice = (76. - x).max(x - 78.).max(z - 42.).max(40. - z);
        rect.min(notice)
    } else {
        (z - 28.).min(32. - z).min(x - 24.).min(36. - x)
    }
    .max(0.);
    let lip = (1. - edge / (0.45 + wide * 0.48)).clamp(0., 1.);
    let t = (wide * 0.54 + grain * 0.18 + lip * 0.28).clamp(0., 1.);
    [0.68 + 0.16 * t, 0.77 + 0.13 * t, 0.80 + 0.12 * t]
}

pub(super) fn color(p: [f32; 2], dry: [f32; 4], snow: f32) -> [f32; 4] {
    let cold = powder(p);
    let f = snow.clamp(0., 1.);
    [
        dry[0] + (cold[0] - dry[0]) * f,
        dry[1] + (cold[1] - dry[1]) * f,
        dry[2] + (cold[2] - dry[2]) * f,
        dry[3],
    ]
}

pub(super) fn append(
    out: &mut SurfaceMeshData,
    [w, e, n, s]: [f32; 4],
    shade: impl Fn([f32; 3]) -> [f32; 4],
) {
    let pos = |x, z| [w + (e - w) * x as f32 / 4., 0., n + (s - n) * z as f32 / 4.];
    for z in 0..4 {
        for x in 0..4 {
            let q = [pos(x, z), pos(x, z + 1), pos(x + 1, z + 1), pos(x + 1, z)];
            append_quad_colors(
                out,
                q,
                [0., 1., 0.],
                [crate::scenery_finish::ATLAS_PAINT_UV; 4],
                q.map(&shade),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn admitted_exact_48_forecourt_glyphs_and_no_neighbour() {
        let mut count = 0;
        for y in 0..72 {
            for x in 0..96 {
                let p: [i32; 2] = [x, y];
                let phase = p.map(|v| v.rem_euclid(4) as u8);
                if x < 72 && receipt(p, 1, 6, phase) {
                    count += 1;
                    assert!(!receipt(p, 2, 5, phase));
                    assert!(!receipt(p, 1, 6, [phase[0] ^ 1, phase[1]]));
                }
            }
        }
        assert_eq!(count, 48);
        assert!(!receipt([23, 30], 1, 6, [3, 2]));
        assert!(!receipt([28, 27], 1, 6, [0, 3]));
        assert!(!receipt([28, 32], 2, 5, [0, 0]));
    }
    #[test]
    fn exact_market_open_path_forecourt_keeps_notice_wall_out() {
        let mut count = 0;
        for y in 36i32..48 {
            for x in 68i32..84 {
                let p = [x, y];
                let phase = p.map(|v| v.rem_euclid(4) as u8);
                for block in [1, 0x45] {
                    if receipt(p, block, 6, phase) {
                        count += 1;
                        assert!(!receipt(p, block, 78, phase));
                    }
                }
            }
        }
        assert_eq!(count, 28);
        for y in 40i32..42 {
            for x in 76i32..78 {
                let p = [x, y];
                assert!(!receipt(p, 0x45, 6, p.map(|v| v.rem_euclid(4) as u8)));
            }
        }
        let dry = [0.68, 0.52, 0.31, 1.];
        let mut low = f32::MAX;
        let mut high = f32::MIN;
        for y in 160..=176 {
            for x in 288..=320 {
                let p = [x as f32 / 4., y as f32 / 4.];
                assert_eq!(color(p, dry, 0.), dry);
                let snow = color(p, dry, 1.);
                assert!(snow[2] > snow[0] && snow[1] > snow[0]);
                low = low.min(snow[0]);
                high = high.max(snow[0]);
            }
        }
        assert!(high - low > 0.04);
    }
    #[test]
    fn settled_snow_is_cool_granular_and_original_dry_unchanged() {
        let dry = [0.68, 0.52, 0.31, 1.];
        let mut light = f32::MIN;
        let mut dark = f32::MAX;
        for z in 112..=128 {
            for x in 96..=144 {
                let p = [x as f32 / 4., z as f32 / 4.];
                assert_eq!(color(p, dry, 0.), dry);
                let snow = color(p, dry, 1.);
                assert!(snow[2] > snow[0] && snow[1] > snow[0]);
                light = light.max(snow[0]);
                dark = dark.min(snow[0]);
            }
        }
        assert!(light - dark > 0.04);
    }
    #[test]
    fn surface_keeps_exact_walkable_datum_and_four_quarters_per_axis() {
        let mut mesh = SurfaceMeshData::default();
        append(&mut mesh, [2., 10., -3., 5.], |p| {
            color(
                [24. + p[0] / 8., 28. + p[2] / 8.],
                [0.68, 0.52, 0.31, 1.],
                1.,
            )
        });
        assert_eq!(mesh.positions.len(), 64);
        assert_eq!(mesh.indices.len(), 96);
        assert!(
            mesh.positions
                .iter()
                .all(|p| p[1] == 0. && (2. ..=10.).contains(&p[0]) && (-3. ..=5.).contains(&p[2]))
        );
        let mut area = 0.;
        for p in mesh.positions.chunks_exact(4) {
            area += (p[2][0] - p[0][0]) * (p[2][2] - p[0][2]);
        }
        assert_eq!(area, 64.);
    }
}
