//! Brass inlays on the Inner Basin's three shell dials and outlet lever.

use bevy::math::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::modeled_dungeons::cave_hatch;
use super::{GridGeometry, TerrainMeshData};
use crate::profile::SOURCE_TILE_HEIGHT;

const BASALT: [f32; 4] = [0.08, 0.14, 0.18, 1.];
const BRASS: [f32; 4] = [0.94, 0.54, 0.13, 1.];
const PEARL: [f32; 4] = [1., 0.93, 0.72, 1.];
const TEAL: [f32; 4] = [0.06, 0.58, 0.55, 1.];

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    if frame.map_id.as_ref() != "MnInnerBasin" {
        return;
    }
    // Match the exact 16px interaction square. The east approach to the lever
    // is walkable, and the same block occurs in the fossil gallery.
    let drawing = |[x, z]: [i32; 2], block: u16, glyphs: [u16; 4]| {
        let col = usize::try_from((x * 2).checked_sub(frame.grid_origin.x)?).ok()?;
        let row = usize::try_from((z * 2).checked_sub(frame.grid_origin.y)?).ok()?;
        if col + 2 > g.width || row + 2 > g.height {
            return None;
        }
        for (i, glyph) in glyphs.into_iter().enumerate() {
            let s = &cells[(row + i / 2) * g.width + col + i % 2].source;
            if s.tileset_id.as_ref() != "cave"
                || s.metatile_id != block
                || s.tile_index != glyph
                || s.subtile_column != (x % 2) as u8 * 2 + (i % 2) as u8
                || s.subtile_row != (z % 2) as u8 * 2 + (i / 2) as u8
            {
                return None;
            }
        }
        let (west, _, north, _) = g.bounds(col, row);
        Some(Vec3::new(west + g.tile_width, 0., north + g.tile_height))
    };
    let unit = g.tile_height.min(g.tile_width) / SOURCE_TILE_HEIGHT;
    for (position, block) in [
        ([29, 12], 0x49),
        ([20, 18], 0x4a),
        ([9, 22], 0x49),
        ([22, 12], 0x4b),
    ] {
        let lever = block == 0x4b;
        let glyphs = if lever {
            [0x4c, 0x4d, 0x4e, 0x4f]
        } else {
            [0x48, 0x49, 0x4a, 0x4b]
        };
        let Some(base) = drawing(position, block, glyphs) else {
            continue;
        };
        // Only the sill changing from closed rock to stairs proves release.
        // Keep the native drawing if the sill is outside the source crop.
        let handle = if !lever {
            None
        } else if drawing([20, 10], 0x12, [0x16; 4]).is_some() {
            Some((13., 5.))
        } else if drawing([20, 10], 0x4e, [0x54, 0x55, 0x56, 0x57]).is_some() {
            Some((19., -2.))
        } else {
            continue;
        };
        let out = &mut mesh.solid;
        let start = out.positions.len();
        let mut part = |a, b, width: f32, paint| {
            cave_hatch::beam(
                out,
                base + Vec3::from_array(a) * unit,
                base + Vec3::from_array(b) * unit,
                width * unit,
                width * unit,
                paint,
            );
        };
        part([0., 0., 0.], [0., 9., 0.], 14., BASALT);
        part([0., 2., 0.], [0., 3.5, 0.], 15., TEAL);
        part([0., 8., 0.], [0., 10., 0.], 15., BRASS);
        part([0., 10., 0.], [0., 11., 0.], 12., TEAL);
        if let Some((height, z)) = handle {
            part([-4., 11., 0.], [4., 11., 0.], 4., BASALT);
            part([0., 11., 0.], [0., height, z], 2.3, BRASS);
            part([-5., height, z], [5., height, z], 3.6, PEARL);
        } else {
            // A scallop in relief. The script owns the pointer reading and
            // doesn't publish its individual low/middle/high flags as tiles.
            for i in -2..=2 {
                let (s, c) = (i as f32 * 0.52).sin_cos();
                part([s, 11., 2.], [4.8 * s, 11.6, -4.8 * c], 1.35, PEARL);
            }
            part([0., 11., 2.], [0., 13., 2.], 3.2, BRASS);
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
    fn basin_controls_stay_inside_their_square_and_follow_the_sill() {
        let g = GridGeometry {
            width: 42,
            height: 26,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let sites: [(usize, usize, u16, u16); 4] = [
            (29, 12, 0x49, 0x48),
            (20, 18, 0x4a, 0x48),
            (9, 22, 0x49, 0x48),
            (22, 12, 0x4b, 0x4c),
        ];
        let render = |map: &str, sill: u16| {
            let mut sources = vec![fixtures::source_with_tile(0, 0, 0, 0); g.width * g.height];
            for (x, z, id, first) in sites.into_iter().chain([(20, 10, sill, 0x54)]) {
                for i in 0_usize..4 {
                    let col = 2 * x + i % 2;
                    let row = 2 * z + i / 2;
                    sources[(row - 20) * g.width + col - 18] = VisualTileSource {
                        tileset_id: "cave".into(),
                        metatile_id: id,
                        subtile_column: (col % 4) as u8,
                        subtile_row: (row % 4) as u8,
                        tile_index: if id == 0x12 { 0x16 } else { first + i as u16 },
                    };
                }
            }
            let mut frame = fixtures::frame(g.width as u32, g.height as u32, sources);
            frame.map_id = map.into();
            frame.grid_origin = IVec2::new(18, 20);
            let mut mesh = TerrainMeshData::default();
            append(
                &mut mesh,
                &frame,
                &frame.tiles.iter().collect::<Vec<_>>(),
                &g,
            );
            mesh.solid
        };
        let closed = render("MnInnerBasin", 0x4e);
        let open = render("MnInnerBasin", 0x12);
        assert_eq!(closed.cutaway_ranges.len(), 4);
        assert_eq!(closed.cutaway_ranges, open.cutaway_ranges);
        for (&(x, z, _, _), range) in sites.iter().zip(&closed.cutaway_ranges) {
            let west = (x - 9) as f32 * 16.;
            let north = (z - 10) as f32 * 16.;
            for surface in [&closed, &open] {
                assert!(
                    surface.positions[range.clone()]
                        .iter()
                        .all(|p| (west..west + 16.).contains(&p[0])
                            && (north..north + 16.).contains(&p[2]))
                );
            }
        }
        let handle = closed.cutaway_ranges[3].start;
        assert_eq!(closed.positions[..handle], open.positions[..handle]);
        assert_ne!(closed.positions[handle..], open.positions[handle..]);
        assert_eq!(render("MnInnerBasin", 0).cutaway_ranges.len(), 3);
        assert!(render("MnDriftlessLampGallery", 0x4e).positions.is_empty());
    }
}
