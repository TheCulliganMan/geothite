//! Actual Moorhead $00 civic green, matching the LCD Red River prairie
//! painter's selected town blocks. Real paths, distant prairie, tree backing,
//! flower beds and building footprints retain their existing treatment.
use super::*;

pub(super) fn source(map: &str, p: [i32; 2], tile: &VisualTile) -> bool {
    let source = &tile.source;
    map == "MnMoorhead"
        && !tile.priority
        && source.tileset_id.as_ref() == "johto_modern"
        && source.metatile_id == 0
        && source.tile_index == 0
        && [source.subtile_column, source.subtile_row] == p.map(|v| v.rem_euclid(4) as u8)
        && matches!(
            (p[0].div_euclid(4), p[1].div_euclid(4)),
            (7..=13, 7..=10) | (10..=14, 1..=5) | (6..=12, 12) | (6 | 12, 13..=15)
        )
}

pub(super) fn color(p: [f32; 2], snow: f32) -> [f32; 4] {
    // Distinctive muted Red River meadow green; source pigments are taken
    // from place_pixels::moorhead's actual Green swatches. Noise is gradual,
    // not a tiled stencil, giving honest turf contact under physical light.
    let [x, z] = p;
    let broad = new_bark::meadow_noise(x * 0.37 + 17., z * 0.37 - 4.) + 0.5;
    let fine = new_bark::meadow_noise(x * 2.2 - 13., z * 2.2 + 9.) + 0.5;
    let t = (broad * 0.76 + fine * 0.24).clamp(0., 1.);
    let linear = |a: [u8; 3]| a.map(|v| (f32::from(v) / 255.).powf(2.2));
    let lo = linear([135, 151, 79]);
    let hi = linear([189, 204, 119]);
    let dry = std::array::from_fn::<_, 3, _>(|i| lo[i] + (hi[i] - lo[i]) * t);
    let winter = [0.68 + 0.18 * t, 0.77 + 0.14 * t, 0.81 + 0.15 * t];
    let snow = snow.clamp(0., 1.);
    let c = std::array::from_fn::<_, 3, _>(|i| dry[i] * (1. - snow) + winter[i] * snow);
    [c[0], c[1], c[2], 1.]
}

pub(super) fn append_floor(
    out: &mut SurfaceMeshData,
    [w, e, n, s]: [f32; 4],
    y: f32,
    shade: impl Fn([f32; 3]) -> [f32; 4],
) {
    // Four subdivisions per source axis, at the original walking
    // datum. The true physical mown blades are added separately; their roots
    // share this same pigment and source-space noise.
    let pos = |x: i32, z: i32| [w + (e - w) * x as f32 / 4., y, n + (s - n) * z as f32 / 4.];
    for z in 0..4 {
        for x in 0..4 {
            let q = [pos(x, z), pos(x, z + 1), pos(x + 1, z + 1), pos(x + 1, z)];
            append_quad_colors(out, q, [0., 1., 0.], [[0.; 2]; 4], q.map(&shade));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_green_role_cannot_admit_street_or_prop() {
        let mut tile =
            crate::mesh::tests::frame(1, 1, vec![crate::mesh::tests::source_with_tile(0, 1, 1, 0)])
                .tiles[0]
                .clone();
        tile.source.tileset_id = "johto_modern".into();
        assert!(source("MnMoorhead", [41, 21], &tile));
        assert!(source("MnMoorhead", [29, 29], &tile));
        assert!(!source("MnMoorhead", [41, 25], &tile));
        assert!(!source("MnRochester", [41, 21], &tile));
        tile.source.metatile_id = 6;
        tile.source.tile_index = 47;
        assert!(!source("MnMoorhead", [41, 21], &tile));
    }
    #[test]
    fn turf_matches_muted_native_green_and_preserves_snow_floor() {
        let build = |snow| {
            let mut mesh = SurfaceMeshData::default();
            append_floor(&mut mesh, [0., 8., 0., 8.], 0., |p| {
                color([28. + p[0] / 8., 28. + p[2] / 8.], snow)
            });
            mesh
        };
        let clear = build(0.);
        let snow = build(1.);
        assert_eq!(clear.positions, snow.positions);
        assert_eq!(clear.indices, snow.indices);
        assert_eq!(clear.quad_count(), 16);
        assert!(
            clear
                .colors
                .iter()
                .all(|c| c[1] > c[0] && c[0] > c[2] && c[1] - c[0] > 0.04)
        );
        assert!(snow.colors.iter().all(|c| c[..3].iter().all(|v| *v > 0.65)));
        assert!(
            clear
                .positions
                .iter()
                .all(|q| q[1] == 0. && (0. ..=8.).contains(&q[0]) && (0. ..=8.).contains(&q[2]))
        );
    }
}
