//! Low relief on inspection squares and the matching unmarked stones.

use bevy::math::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::modeled_dungeons::cave_hatch;
use super::{GridGeometry, TerrainMeshData};
use crate::profile::SOURCE_TILE_HEIGHT;

const STONE: [f32; 4] = [0.21, 0.21, 0.31, 1.];
const SPLIT: [f32; 4] = [0.05, 0.04, 0.09, 1.];
const LIME: [f32; 4] = [0.87, 0.72, 0.48, 1.];
const BARK: [f32; 4] = [0.48, 0.17, 0.06, 1.];

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let sites: &[(i32, i32, u16, [u16; 4])] = match frame.map_id.as_ref() {
        "MnDriftlessLampGallery" => &[(14, 8, 0x4b, [0x4c, 0x4d, 0x4e, 0x4f])],
        "MnR03Cave1F" => &[
            // The waterline event is on the upper shelf. Leave its engraved
            // lower face (the next square south) visible in the native atlas.
            (10, 18, 0x4d, [1, 5, 5, 0x15]),
            (26, 6, 0x4e, [0x54, 0x55, 0x56, 0x57]),
            (33, 25, 0x4f, [0x58, 0x59, 0x5a, 0x5b]),
        ],
        "MnR10Cave1F" => &[(17, 13, 0x4f, [0x58, 0x59, 0x5a, 0x5b])],
        "MnR12Cave1F" => &[(20, 12, 0x4e, [0x54, 0x55, 0x56, 0x57])],
        // The cache is on the neighbouring rock. Only lift the branch
        // drawing beside it, preserving the unmarked inspection square.
        "MnR13Cave1F" => &[(15, 7, 0x4f, [0x58, 0x59, 0x5a, 0x5b])],
        "MnR17Cave1F" => &[(18, 6, 0x4e, [0x54, 0x55, 0x56, 0x57])],
        "MnR20Cave1F" => &[(24, 10, 0x4e, [0x54, 0x55, 0x56, 0x57])],
        _ => return,
    };
    let unit = g.tile_height.min(g.tile_width) / SOURCE_TILE_HEIGHT;
    for &(x, z, id, art) in sites {
        let (Ok(col), Ok(row)) = (
            usize::try_from((x * 2).saturating_sub(frame.grid_origin.x)),
            usize::try_from((z * 2).saturating_sub(frame.grid_origin.y)),
        ) else {
            continue;
        };
        if col + 2 > g.width
            || row + 2 > g.height
            || !art.iter().enumerate().all(|(i, &glyph)| {
                let s = &cells[(row + i / 2) * g.width + col + i % 2].source;
                s.tileset_id.as_ref() == "cave"
                    && s.metatile_id == id
                    && s.tile_index == glyph
                    && s.subtile_column == (x % 2) as u8 * 2 + (i % 2) as u8
                    && s.subtile_row == (z % 2) as u8 * 2 + (i / 2) as u8
            })
        {
            continue;
        }
        let (west, _, north, _) = g.bounds(col, row);
        let base = Vec3::new(west + g.tile_width, 0., north + g.tile_height);
        let out = &mut mesh.solid;
        let start = out.positions.len();
        let mut carve = |a, b, width: f32, paint| {
            cave_hatch::beam(
                out,
                base + Vec3::from_array(a) * unit,
                base + Vec3::from_array(b) * unit,
                width * unit,
                width * unit,
                paint,
            )
        };
        let pillar = id == 0x4e && frame.map_id.as_ref() == "MnR03Cave1F";
        let height = if pillar || id == 0x4b { 15. } else { 9. };
        carve([0., 0., 0.], [0., height - 2., 0.], 15.5, SPLIT);
        carve([0., height - 3., 0.], [0., height, 0.], 14.5, STONE);
        if id == 0x4b {
            let chamber = |i: f32| {
                let (s, c) = (i * 0.59).sin_cos();
                let r = 0.7 + i * 0.3;
                [c * r, height + 0.3, s * r]
            };
            for i in 0..16 {
                let t = i as f32;
                carve(
                    chamber(t),
                    chamber(t + 0.88),
                    1. + 0.06 * t,
                    if i % 3 == 0 {
                        [0.71, 0.42, 0.21, 1.]
                    } else {
                        LIME
                    },
                );
            }
        } else if id == 0x4f && frame.map_id.as_ref() != "MnR03Cave1F" {
            // Unstripped driftwood caught on the lip. Only River Pocket
            // carries the distinctive pale gnaw marks.
            carve([-6., 10.2, 3.], [6., 10.2, -2.], 2.6, BARK);
            carve([-1., 10.2, 1.], [1., 10.8, 5.], 1.5, BARK);
            carve([2., 10.3, -0.2], [-1., 10.6, -5.], 1.3, BARK);
        } else if id != 0x4e || pillar {
            // Paired scrapes turn around the pillar and line up with the
            // peeled branch ends. Gunflint's identical stone stays unmarked.
            for side in [-1., 1.] {
                let x = side * 3.6;
                let bend = if pillar { 2.5 } else { 0. };
                for (offset, rise, width, color) in [(0., 0., 2.1, SPLIT), (0.45, 0.85, 0.65, LIME)]
                {
                    let middle = [x + offset, height + rise, 0.];
                    carve([x + offset, height + rise, -5.], middle, width, color);
                    carve(middle, [x + offset + bend, height + rise, 5.], width, color);
                }
            }
            if pillar {
                carve([-3.6, 16., -2.], [-2.6, 16., 2.], 1.45, BARK);
            } else if id == 0x4f {
                carve([-6.5, 10.6, 1.], [6.5, 10.6, 1.], 2.4, LIME);
                carve([-3., 10.6, 1.], [3., 10.6, 1.], 2.8, BARK);
                carve([0., 10.6, 1.], [3.5, 11., -4.], 1.9, BARK);
            }
        }
        out.cutaway_ranges.push(start..out.positions.len());
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::IVec2;
    use crystal_render_api::VisualTileSource;

    use super::*;
    use crate::mesh::tests as fixtures;

    #[test]
    fn shared_pillar_keeps_the_gunflint_cache_unmarked() {
        let g = GridGeometry {
            width: 2,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let draw = |map: &str, x, z, glyph: u16| {
            let mut frame = fixtures::frame(
                2,
                2,
                (0..4)
                    .map(|i| VisualTileSource {
                        tileset_id: "cave".into(),
                        metatile_id: 0x4e,
                        subtile_column: i % 2,
                        subtile_row: i / 2,
                        tile_index: glyph + u16::from(i),
                    })
                    .collect(),
            );
            frame.map_id = map.into();
            frame.grid_origin = IVec2::new(x, z) * 2;
            let mut mesh = TerrainMeshData::default();
            append(
                &mut mesh,
                &frame,
                &frame.tiles.iter().collect::<Vec<_>>(),
                &g,
            );
            mesh.solid
        };
        let cache = draw("MnR12Cave1F", 20, 12, 0x54);
        let seep = draw("MnR20Cave1F", 24, 10, 0x54);
        let crown = draw("MnR17Cave1F", 18, 6, 0x54);
        assert_eq!(cache.positions, seep.positions);
        assert_eq!(cache.positions, crown.positions);
        let pillar = draw("MnR03Cave1F", 26, 6, 0x54);
        assert!(!cache.indices.is_empty() && cache.indices.len() < pillar.indices.len());
        assert!(draw("MnR03Cave1F", 20, 12, 0x54).positions.is_empty());
        assert!(draw("MnR03Cave1F", 26, 6, 0x55).positions.is_empty());
    }
}
