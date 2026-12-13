//! The observer's water gauge at Lake Itasca. The two enamel glyphs stay
//! on the stone bank. The east half of the same read target is open water.

use bevy::prelude::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::super::{GridGeometry, SurfaceMeshData, modeled_interiors};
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

    let first = out.positions.len();
    let mut part = |bounds, color| modeled_interiors::architecture_box(out, bounds, color);
    let iron = [0.048, 0.067, 0.072];
    // Wet ferrule, cedar backing, weather cap and rolled enamel rim.
    part([-0.28, 0.28, -0.42, 0.28, -0.17, 0.17], iron);
    part([-0.26, 0.26, 0.27, 2.46, -0.15, 0.15], [0.32, 0.139, 0.057]);
    part([-0.31, 0.31, 2.45, 2.54, -0.19, 0.23], [0.44, 0.236, 0.108]);
    part([-0.32, 0.32, 0.32, 2.43, 0.14, 0.21], iron);
    part([-0.27, 0.27, 0.38, 2.37, 0.2, 0.24], [0.87, 0.84, 0.69]);
    for h in [0.52, 2.23] {
        part([-0.05, 0.05, h - 0.05, h + 0.05, 0.23, 0.28], iron);
    }
    for tick in 0..7 {
        let y = 0.74 + tick as f32 * 0.20;
        let end = if tick % 2 == 0 { 0.08 } else { -0.09 };
        part([-0.27, end, y, y + 0.07, 0.235, 0.26], iron);
    }

    // Face the path southwest of the gauge, within the original read tile.
    let (west, _, north, _) = grid.bounds(x, z);
    let foot = Vec3::new(west + grid.tile_width * 0.83, 0., north + grid.tile_height);
    let yaw = Quat::from_rotation_y(-0.55);
    let unit = grid.tile_width.min(grid.tile_height);
    for p in &mut out.positions[first..] {
        *p = (foot + yaw * Vec3::from_array(*p) * unit).to_array();
    }
    for n in &mut out.normals[first..] {
        *n = (yaw * Vec3::from_array(*n)).to_array();
    }
    out.uvs[first..].fill(ATLAS_PAINT_UV);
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
