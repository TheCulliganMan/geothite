//! Both ends of the Itasca marker event. The carved cedar holds the
//! inscription, and the gauge at the water carries the two readings.
use std::sync::OnceLock;

use bevy::prelude::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::mesh::{GridGeometry, SurfaceMeshData};
use crate::minnesota::frame_snow_cover;
use crate::model_storage::{include_model, pieces};
use crate::scenery_finish::ATLAS_PAINT_UV;

pub(super) fn append(
    out: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    i: usize,
) {
    let (x, z) = (i % grid.width, i / grid.width);
    let tile = cells[i];
    if x + 1 >= grid.width
        || z + 1 >= grid.height
        || frame.source_map_at(tile.column, tile.row) != "MnLakeItasca"
        || frame.source_grid_origin_at(tile.column, tile.row) + IVec2::new(x as i32, z as i32)
            != IVec2::new(44, 42)
    {
        return;
    }
    for (j, block, col, row, glyph) in [
        (i, 0x58, 0, 2, 0xe0),
        (i + 1, 0x35, 1, 2, 0x14),
        (i + grid.width, 0x58, 0, 3, 0xe1),
        (i + grid.width + 1, 0x35, 1, 3, 0x14),
    ] {
        let s = &cells[j].source;
        if s.tileset_id.as_ref() != "johto"
            || (s.metatile_id, s.subtile_column, s.subtile_row, s.tile_index)
                != (block, col, row, glyph)
        {
            return;
        }
    }

    // Set the witness paint toward the path. The post stays inside its
    // blocked source square and the lower shoe reaches the waterline.
    let (west, _, north, _) = grid.bounds(x, z);
    let foot = Vec3::new(west + grid.tile_width * 0.54, 0., north + grid.tile_height);
    let unit = grid.tile_width.min(grid.tile_height) / 8.;
    let snow = frame_snow_cover(frame, "MnLakeItasca", [45., 43.]) >= 0.5;
    let _ = place(
        out,
        ["Staff", "StaffSnow"],
        foot,
        unit * Vec3::new(0.87, 1., 0.87),
        Quat::from_rotation_y(-0.55),
        snow,
    );
}

/// Stand the marker on its complete sign plot and return the world-space
/// opening for the original inscription, from left to right and bottom to top.
pub(in crate::mesh) fn marker(
    out: &mut SurfaceMeshData,
    grid: &GridGeometry,
    west: f32,
    south: f32,
    snow: bool,
) -> Option<[f32; 5]> {
    let foot = Vec3::new(west, 0., south);
    let scale = Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height) / 8.;
    place(out, ["Headwaters", "HeadwatersSnow"], foot, scale, Quat::IDENTITY, snow)?;
    Some([
        west + 3. * scale.x,
        west + 13. * scale.x,
        10. * scale.y,
        13. * scale.y,
        south - 0.91 * scale.z,
    ])
}

fn place(
    out: &mut SurfaceMeshData,
    [body, cap]: [&str; 2],
    anchor: Vec3,
    scale: Vec3,
    turn: Quat,
    snow: bool,
) -> Option<()> {
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    let parts = KIT
        .get_or_init(|| {
            pieces::read(include_model!("models/northstar_furnishings/itasca.glb"), 22_000)
        })
        .as_ref()?;
    let ice = if snow { Some(parts.get(cap)?) } else { None };
    for piece in std::iter::once(parts.get(body)?).chain(ice) {
        piece.append(out, anchor, scale, turn, |_, _, base, _| (base, ATLAS_PAINT_UV));
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::{GridGeometry, IVec2, SurfaceMeshData, append};
    use crate::mesh::tests::{frame, source_with_tile};
    use crate::profile::{CellShape, shape_for_source};
    use crate::scenery_finish::ATLAS_PAINT_UV;

    #[test]
    fn itasca_gauge_is_one_upright_inside_its_read_target() {
        let grid = GridGeometry {
            width: 2,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut scene = frame(
            2,
            2,
            vec![
                source_with_tile(0x58, 0, 2, 0xe0),
                source_with_tile(0x35, 1, 2, 0x14),
                source_with_tile(0x58, 0, 3, 0xe1),
                source_with_tile(0x35, 1, 3, 0x14),
            ],
        );
        scene.grid_origin = IVec2::new(44, 42);
        let build = |scene: &crystal_render_api::VisualWorldFrame| {
            let cells = scene.tiles.iter().collect::<Vec<_>>();
            let mut out = SurfaceMeshData::default();
            append(&mut out, scene, &cells, &grid, 0);
            out
        };
        assert!(build(&scene).positions.is_empty());
        scene.map_id = "MnLakeItasca".into();
        assert_eq!(
            shape_for_source(&scene.tiles[0].source),
            CellShape::ShoreBand
        );
        assert_eq!(shape_for_source(&scene.tiles[1].source), CellShape::Water);
        let gauge = build(&scene);
        assert!(gauge.positions.iter().any(|p| p[1] < -0.5));
        assert!(gauge.positions.iter().any(|p| p[1] > 18.));
        assert!(
            gauge
                .positions
                .iter()
                .all(|&[x, _, z]| { (0.0..16.).contains(&x) && (0.0..16.).contains(&z) })
        );
        assert!(gauge.uvs.iter().all(|&uv| uv == ATLAS_PAINT_UV));
        scene.grid_origin.x -= 4;
        assert!(build(&scene).positions.is_empty());
    }
}
