//! Rust-colored outcrop at Silver Bay and the little banded stones along
//! Superior. Use the existing footing, including across route connections.

use bevy::math::{IVec2, Vec3};
use crystal_core::northstar::agatot;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{CellShape, Edge, GridGeometry, SurfaceMeshData, TerrainMeshData, margins};
use crate::mesh::new_bark::pebble;

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
) {
    if !frame.map_id.starts_with("MnR11C")
        && !frame.source_regions.iter().any(|r| r.map_id.starts_with("MnR11C"))
    {
        return;
    }
    for (i, t) in cells.iter().enumerate() {
        if t.priority || !matches!(t.source.metatile_id, 1 | 2) || shapes[i] == CellShape::Water {
            continue;
        }
        let cell = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        if cell.x & 1 == 0 || cell.y & 1 == 0 { continue; }
        let map = frame.scenery_map_at(t.column, t.row);
        let (x, y) = (cell.x.div_euclid(2), cell.y.div_euclid(2));
        let hidden = agatot::stone(map, x, y);
        if !hidden && !agatot::shingle(map).contains(&(x, y)) { continue; }
        let (west, _, north, _) = grid.bounds(i % grid.width, i / grid.width);
        let floor = mesh.footing_heights[i] + shapes[i].surface_height(grid.tile_height);
        let center = Vec3::new(west, floor, north);
        if hidden {
            stone(&mut mesh.solid, center, grid.tile_width);
        } else {
            for (dx, dy, size, color) in agatot::pebbles(x, y) {
                let offset = Vec3::new(dx as f32, 0., dy as f32) * (grid.tile_width / 8.);
                chip(&mut mesh.solid, center + offset, size as f32 * grid.tile_width / 16., color);
            }
        }
    }
}

fn chip(out: &mut SurfaceMeshData, center: Vec3, radius: f32, color: usize) {
    let body = [
        [0.52, 0.107, 0.041, 1.], [0.34, 0.098, 0.078, 1.],
        [0.30, 0.131, 0.041, 1.], [0.21, 0.14, 0.16, 1.],
    ][color];
    let band = if color == 3 { [0.72, 0.57, 0.52, 1.] } else { [0.93, 0.57, 0.28, 1.] };
    let ring = |scale: f32, height: f32| {
        [[1., 0.09], [0.4, 0.78], [-0.52, 0.83], [-1., 0.12], [-0.46, -0.76], [0.61, -0.68]]
            .map(|[x, z]| center + Vec3::new(x * scale, height + x * 0.09, z * scale) * radius)
    };
    let low = ring(1., -0.25);
    let middle = ring(0.89, 0.49);
    let top = ring(0.58, 0.64);
    margins::course(out, low, middle, body, body);
    margins::course(out, middle, top, band, band);
    margins::cap(out, top, body);
}

fn stone(out: &mut SurfaceMeshData, center: Vec3, unit: f32) {
    // The band follows the tilted cap, pinching to a point on the west.
    let ring = |radius: f32, y: f32| {
        [[1., 0.04], [0.46, 0.83], [-0.42, 0.95], [-1., 0.24], [-0.6, -0.73], [0.53, -0.8]]
            .map(|[x, z]| {
                center + Vec3::new(x * radius, y - z * 0.062 + x * 0.034, z * radius * 0.84) * unit
            })
    };
    let mut low = ring(0.48, -0.11);
    let mut color = [0.105, 0.039, 0.04, 1.];
    for (radius, height, next) in [
        (0.53, 0.15, [0.47, 0.11, 0.04, 1.]),
        (0.49, 0.22, [0.74, 0.26, 0.08, 1.]),
        (0.43, 0.23, [0.96, 0.75, 0.46, 1.]),
        (0.38, 0.27, [0.93, 0.67, 0.39, 1.]),
        (0.32, 0.30, [0.46, 0.095, 0.046, 1.]),
        (0.22, 0.33, [0.86, 0.36, 0.09, 1.]),
    ] {
        let high = ring(radius, height);
        margins::course(out, low, high, color, next);
        low = high;
        color = next;
    }
    margins::cap(out, low, color);
    for (x, z, size) in [(-0.58, 0.31, 0.14), (0.43, -0.46, 0.19), (0.58, 0.22, 0.10)] {
        let root = center + Vec3::new(x, 0., z) * unit;
        pebble(out, root, size * unit, z * 9., Vec3::new(0.17, 0.15, 0.18));
    }
}

// Pin the largest piece to the middle of the existing shoreline strip.
// Keep the approach, the encounter and the open water clear.
pub(super) fn point(out: &mut SurfaceMeshData, edge: &Edge, row: i32, snow: f32) {
    let (height, width) = [(0.27, 0.41), (0.81, 0.54), (1.65, 0.86), (0.46, 0.68)]
        [row.rem_euclid(4) as usize];
    let iron = Vec3::new(0.38, 0.111, 0.056);
    let ochre = Vec3::new(0.54, 0.263, 0.10).lerp(Vec3::splat(0.87), snow);
    edge.stone(out, [0.11, -0.14], [width, 0.66], height, 0.59, [iron, ochre]);
    edge.stone(out, [-0.3, 0.33], [0.31, 0.22], height * 0.46, 0.27, [iron * 0.61, iron]);
}
