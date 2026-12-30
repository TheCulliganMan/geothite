//! Exposed rock in the Baptism River chute next to Ryan's cabin.

use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::Edge;
use crate::mesh::new_bark::ledge_finish;
use crate::mesh::{GridGeometry, TerrainMeshData};
use crate::minnesota;
use crate::profile::CellShape;

const MAP: &str = "MnR11C00R00";
const LIP: IVec2 = IVec2::new(36, 40);
const WIDTH: usize = 4;
const ROWS: usize = 12;

// Row along the fall, then the center across the four-cell channel,
// length along the current, reach into the water, rise and fracture.
// Leave the central sheet open. Gaps between the groups expose the
// white water against alternating banks, even from the upstream side.
const OUTCROPS: &[(usize, [f32; 5])] = &[
    (1, [0.04, 0.88, 0.68, 0.46, 0.64]),
    (1, [0.62, 0.44, 0.33, 0.24, 0.15]),
    (2, [0.22, 0.49, 0.29, 0.29, 0.86]),
    (3, [3.93, 1.03, 0.51, 0.69, 0.26]),
    (4, [3.57, 0.37, 0.29, 0.33, 0.74]),
    (5, [0.06, 0.57, 0.48, 0.67, 0.32]),
    (7, [4.02, 0.45, 0.38, 0.73, 0.59]),
    (9, [0.14, 0.73, 0.69, 0.71, 0.81]),
    (9, [0.66, 0.53, 0.31, 0.41, 0.17]),
    (10, [0.38, 0.84, 0.45, 0.36, 0.45]),
    (10, [3.92, 0.56, 0.41, 0.29, 0.38]),
];

pub(super) fn append(
    terrain: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
) {
    if frame.map_id.as_ref() != MAP
        && !frame.source_regions.iter().any(|r| r.map_id.as_ref() == MAP)
    {
        return;
    }
    let Some(start) = cells.iter().position(|tile| {
        minnesota::rapids(&tile.source)
            && frame.scenery_map_at(tile.column, tile.row) == MAP
            && frame.scenery_grid_origin_at(tile.column, tile.row)
                + IVec2::new(tile.column as i32, tile.row as i32)
                == LIP
    }) else {
        return;
    };
    let (x, z) = (start % grid.width, start / grid.width);
    if x + WIDTH > grid.width || z + ROWS > grid.height {
        return;
    }
    // A clipped neighbor, frozen cell or authored replacement must never
    // inherit the rock profile. Use the finished water support read-only.
    for row in 0..ROWS {
        for column in 0..WIDTH {
            let i = start + row * grid.width + column;
            let tile = cells[i];
            if shapes[i] != CellShape::Water
                || tile.priority
                || terrain.authored_cells[i].is_some()
                || !minnesota::rapids(&tile.source)
                || frame.scenery_map_at(tile.column, tile.row) != MAP
            {
                return;
            }
        }
    }
    let (west, _, north, _) = grid.bounds(x, z);
    let unit = grid.tile_height;
    let first = terrain.solid.positions.len();
    for &(row, [across, length, reach, rise, grain]) in OUTCROPS {
        let col = (across as usize).min(WIDTH - 1);
        let index = start + row * grid.width + col;
        let level = terrain.footing_heights[index] + CellShape::Water.surface_height(unit);
        // Follow the finished sheet at this cross section. The short
        // dimension leans into the water from whichever bank is closest.
        let fall = (terrain.footing_heights[index - grid.width]
            - terrain.footing_heights[index + grid.width])
            * 0.5;
        let side = if across < 2. { 1. } else { -1. };
        let edge = Edge {
            origin: Vec3::new(
                west + across * grid.tile_width,
                level - 0.07 * unit - 0.11 * fall.abs(),
                north + (row as f32 + 0.5) * unit,
            ),
            along: Vec3::new(0., fall, -unit) * side,
            out: Vec3::X * (grid.tile_width * side),
            up: Vec3::Y * unit,
            lip: 0.,
            rise: 0.,
            span: [-length, length],
        };
        let basalt = Vec3::new(0.070, 0.084, 0.105) * (0.82 + 0.42 * grain);
        let crown = basalt.lerp(Vec3::new(0.24, 0.211, 0.183), 0.25 + 0.51 * grain);
        edge.stone(
            &mut terrain.solid,
            [0., 0.],
            [length, reach],
            rise,
            grain,
            [basalt, crown],
        );
    }
    let chart = LIP - IVec2::new(x as i32, z as i32);
    let solid = &mut terrain.solid;
    for (point, uv) in solid.positions[first..].iter().zip(&mut solid.uvs[first..]) {
        *uv = ledge_finish::cliff_material_uv(*point, grid, chart.to_array());
    }
}
