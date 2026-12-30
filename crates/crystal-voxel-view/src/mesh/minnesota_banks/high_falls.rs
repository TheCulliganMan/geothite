//! Exposed rock in the Baptism River chute next to Ryan's cabin.

use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::mesh::{self, GridGeometry, TerrainMeshData};
use crate::minnesota;
use crate::profile::CellShape;

const MAP: &str = "MnR11C00R00";
const LIP: IVec2 = IVec2::new(36, 40);
const WIDTH: usize = 4;
const ROWS: usize = 12;

// Each cross section gives the center, half-width and exposed height in
// source cells. The upstream tooth divides the first white sheet into two
// unequal streams, disappearing under the water before the plunge pool.
const DIVIDE: [[f32; 3]; 8] = [
    [1.83, 0.17, -0.18],
    [1.76, 0.34, 0.27],
    [1.69, 0.50, 0.49],
    [1.63, 0.46, 0.42],
    [1.53, 0.41, 0.62],
    [1.56, 0.29, 0.34],
    [1.48, 0.22, 0.17],
    [1.42, 0.09, -0.35],
];
const WEST: [[f32; 3]; ROWS] = [
    [-0.19, 0.41, -0.17],
    [-0.08, 0.48, 0.48],
    [-0.12, 0.55, 0.85],
    [-0.14, 0.44, 0.70],
    [-0.21, 0.52, 1.25],
    [-0.04, 0.63, 2.35],
    [0.06, 0.57, 2.82],
    [-0.04, 0.56, 1.89],
    [-0.09, 0.47, 0.98],
    [0.03, 0.39, 0.54],
    [0.16, 0.50, 0.37],
    [0.27, 0.33, -0.24],
];
const EAST: [[f32; 3]; ROWS] = [
    [4.22, 0.35, -0.14],
    [4.14, 0.47, 0.58],
    [4.11, 0.54, 1.07],
    [4.08, 0.68, 1.24],
    [4.17, 0.56, 0.78],
    [4.12, 0.45, 1.15],
    [4.26, 0.48, 1.12],
    [4.07, 0.58, 1.85],
    [3.98, 0.66, 2.06],
    [3.92, 0.55, 0.83],
    [4.05, 0.34, 0.33],
    [4.06, 0.17, -0.22],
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
    let wet = [0.019, 0.027, 0.037, 1.];
    let basalt = [0.069, 0.076, 0.093, 1.];
    let weathered = [0.217, 0.159, 0.126, 1.];
    for (profile, column, crown) in [
        (&DIVIDE[..], 1, [0.104, 0.112, 0.122, 1.]),
        (&WEST[..], 0, weathered),
        (&EAST[..], WIDTH - 1, [0.166, 0.148, 0.157, 1.]),
    ] {
        let section = |row: usize| {
            let [center, width, height] = profile[row];
            let level = terrain.footing_heights[start + row * grid.width + column]
                + CellShape::Water.surface_height(unit);
            let point = |offset: f32, rise: f32| {
                Vec3::new(
                    west + (center + width * offset) * grid.tile_width,
                    level + rise * unit,
                    north + (row as f32 + 0.5) * unit,
                )
            };
            // The lower faces disappear into the spray. A narrow, sloping
            // fracture catches the light on top of the darker wet rock.
            [
                point(-1., -0.37),
                point(-0.60, height * 0.76),
                point(-0.24, height),
                point(0.35, height * 0.92),
                point(0.84, height * 0.37),
                point(1., -0.37),
            ]
        };
        let colors = [wet, basalt, crown, crown, basalt, wet];
        let mut a = section(0);
        for row in 1..profile.len() {
            let b = section(row);
            for j in 0..a.len() - 1 {
                let corners = [a[j], b[j], b[j + 1], a[j + 1]];
                let normal = (b[j + 1] - a[j]).cross(a[j + 1] - b[j]).normalize();
                mesh::append_quad_colors(
                    &mut terrain.solid,
                    corners.map(|p| p.to_array()),
                    normal.to_array(),
                    [[0.; 2]; 4],
                    [colors[j], colors[j], colors[j + 1], colors[j + 1]],
                );
            }
            a = b;
        }
    }
}
