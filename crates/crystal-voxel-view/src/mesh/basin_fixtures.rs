//! Brass handwheels and a mechanical outlet lever in the Inner Basin.

use bevy::math::{Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::cave_formations::{Kit, Mount};
use super::{GridGeometry, TerrainMeshData, cave_relics};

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
    let drawing = |position, block, glyphs| cave_relics::drawing(frame, cells, g, position, block, glyphs);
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
        let name = if !lever {
            "BasinDial"
        } else if drawing([20, 10], 0x12, [0x16; 4]).is_some() {
            "Released"
        } else if drawing([20, 10], 0x4e, [0x54, 0x55, 0x56, 0x57]).is_some() {
            "Latched"
        } else {
            continue;
        };
        Mount {
            root: base,
            scale: Vec3::new(g.tile_width, g.tile_height, g.tile_height),
            turn: Quat::IDENTITY,
            light: Vec3::new(0.28, 0.96, 0.81),
        }.place(&mut mesh.solid, Kit::Outcrop, name);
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
