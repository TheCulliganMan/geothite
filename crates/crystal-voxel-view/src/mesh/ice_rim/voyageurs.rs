//! Separate the low rock courses from the three stair passages in Voyageurs.
//! A single part covers one movement square. The back edge of a directional
//! wall uses only its two northern glyphs, leaving the walking surface clear.
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};
use crystal_render_api::VisualTile;

use super::{EAST, NORTH, Neighborhood, SOUTH, WEST, edges, on_floor};
use crate::mesh::{GridGeometry, SurfaceMeshData, housewares, ice_ground};
use crate::model_storage::{include_model, pieces};

struct Course {
    name: &'static str,
    yaw: f32,
}

fn fit(neighbors: &Neighborhood<'_>, variant: usize) -> Option<Course> {
    let cell = neighbors[4]?;
    let u = cell.subtile_column % 2;
    let v = cell.subtile_row % 2;
    let first = 4 - usize::from(u + 3 * v);
    let nw = neighbors[first]?;
    let flags = edges(nw)?;
    if !matches!(
        nw.metatile_id,
        0x04..=0x06 | 0x08 | 0x0a | 0x0c..=0x0e | 0x12 | 0x3e | 0x46
    ) {
        return None;
    }
    let rows = if flags == NORTH { 1 } else { 2 };
    // Commit a model only if each glyph is present and unclaimed. A cut
    // at the edge of a streamed frame keeps the independent lip instead.
    for row in 0..rows {
        for col in 0..2 {
            let s = neighbors[first + row * 3 + col]?;
            if s.metatile_id != cell.metatile_id
                || s.subtile_column != cell.subtile_column - u + col as u8
                || s.subtile_row != cell.subtile_row - v + row as u8
                || edges(s).is_none()
            {
                return None;
            }
        }
    }
    let name = if nw.metatile_id == 0x12 && nw.subtile_column == 2 && nw.subtile_row == 2 {
        "Treads"
    } else if flags == NORTH {
        ["Skirt0", "Skirt1", "Skirt2"][variant]
    } else {
        ["Shelf0", "Shelf1", "Shelf2"][variant]
    };
    let yaw = if flags & SOUTH != 0 {
        0.
    } else if flags & WEST != 0 {
        -std::f32::consts::FRAC_PI_2
    } else if flags & EAST != 0 {
        std::f32::consts::FRAC_PI_2
    } else {
        0.
    };
    Some(Course { name, yaw })
}

pub(in crate::mesh::new_bark) fn append(
    out: &mut SurfaceMeshData,
    points: [[f32; 3]; 4],
    normal: [f32; 3],
    g: &GridGeometry,
    origin: [i32; 2],
    cells: &[&VisualTile],
    neighbors: Neighborhood<'_>,
) -> bool {
    static PARTS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    let Some(cell) = neighbors[4] else {
        return false;
    };
    if !on_floor(points, normal, g) {
        return false;
    }
    let x = (points[0][0] - g.origin_x) / g.tile_width;
    let y = (points[0][2] - g.origin_z) / g.tile_height;
    let mx = (x.round() as i32 + origin[0]).div_euclid(2);
    let my = (y.round() as i32 + origin[1]).div_euclid(2);
    let variant = (mx + 2 * my + mx.div_euclid(4)).rem_euclid(3) as usize;
    let Some(course) = fit(&neighbors, variant) else {
        return false;
    };
    let Some(model) = PARTS
        .get_or_init(|| pieces::read(include_model!("models/northstar_geology/rime.glb"), 20_000))
        .as_ref()
        .and_then(|parts| parts.get(course.name))
    else {
        return false;
    };
    ice_ground::append_blended(out, points, false, g, origin, cells);
    if cell.subtile_column % 2 == 0 && cell.subtile_row % 2 == 0 {
        let at = Vec3::from_array(points[0]) + Vec3::new(g.tile_width, 0., g.tile_height);
        let yaw = Quat::from_rotation_y(course.yaw);
        housewares::place(out, model, at, housewares::unit(g), yaw, false);
    }
    true
}
