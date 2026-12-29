//! Assemble each blocked plot at its own pixel scale. A tall fixture and
//! the objects resting on it share a cutaway, even across metatile joins.

use bevy::math::Vec3;

use super::{GridGeometry, Plot, TerrainMeshData, link};
use crate::mesh::SurfaceMeshData;
use crate::mesh::housewares::{self, Prop};

pub(super) fn place(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    plots: &[Plot],
    role: u8,
    rect: [usize; 4],
    height: f32,
    pieces: &[Prop],
) {
    if pieces.is_empty() {
        return;
    }
    place_with(mesh, grid, plots, role, rect, height, pieces, |_, _, _| {});
}

/// Place additional geometry, such as a recessed opening, in the same cutaway.
pub(super) fn place_with(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    plots: &[Plot],
    role: u8,
    rect: [usize; 4],
    height: f32,
    pieces: &[Prop],
    finish: impl FnOnce(&mut SurfaceMeshData, Vec3, Vec3),
) {
    let Some(group) = link::group(mesh, grid, plots, role, rect) else { return };
    if !pieces.iter().all(Prop::ready) {
        return;
    }
    let Some(left) = group.iter().map(|p| p.column).min() else { return };
    let Some(top) = group.iter().map(|p| p.row).min() else { return };
    let (x, _, z, _) = grid.bounds(left, top);
    let unit = housewares::unit(grid);
    let pivot = Vec3::new(x, 0., z)
        + unit * Vec3::new(8. * rect[2] as f32, height, 8. * rect[3] as f32);
    let out = &mut mesh.solid;
    let start = out.positions.len();
    for piece in pieces {
        piece.install(out, pivot, unit);
    }
    finish(out, pivot, unit);
    if start != out.positions.len() {
        out.cutaway_ranges.push(start..out.positions.len());
    }
}
