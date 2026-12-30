//! Complete lots whose original artwork needs to be claimed before the
//! forest, pavement and generic Kanto department store passes.

use bevy::math::{Vec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::street_model::{self, Front};
use crate::mesh::new_bark::{GroundMaterial, minnesota_landscape::Foundation};
use crate::mesh::rigid_buildings::Building;
use crate::mesh::{GridGeometry, TerrainMeshData, housewares, mark_authored_rect};

mod granite_banks;
mod lowertown;

pub(in crate::mesh) struct Lot {
    town: &'static str,
    door: [i32; 2],
    front: &'static Front,
    ground: GroundMaterial,
    rect: [usize; 4],
    annex: Option<[usize; 4]>,
    door_column: usize,
}

impl Lot {
    fn footprint(&self) -> impl Iterator<Item = [usize; 4]> {
        std::iter::once(self.rect).chain(self.annex)
    }

    fn indices(&self, stride: usize) -> impl Iterator<Item = usize> {
        self.footprint().flat_map(move |[left, top, width, height]| {
            (top..top + height).flat_map(move |y| y * stride + left..y * stride + left + width)
        })
    }
}

pub(in crate::mesh) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    taken: &mut [bool],
) -> Vec<Lot> {
    let mut lots = Vec::new();
    for &tile in cells {
        let s = &tile.source;
        if s.subtile_column != 0 || s.subtile_row != 0 || !matches!(s.metatile_id, 0x1a | 0x8c) {
            continue;
        }
        let lot = match (frame.scenery_map_at(tile.column, tile.row), s.metatile_id) {
            ("MnStCloud", 0x1a) => Lot::st_cloud(frame, cells, grid, tile),
            ("MnStPaul", 0x8c) => Lot::exchange(frame, cells, grid, tile),
            _ => None,
        };
        let Some(lot) = lot else { continue };
        if lot.indices(grid.width).any(|i| taken[i]) {
            continue;
        }
        for i in lot.indices(grid.width) {
            taken[i] = true;
        }
        lots.push(lot);
    }
    lots
}

pub(in crate::mesh) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
    lots: &[Lot],
    claimed: &mut [bool],
) {
    for lot in lots {
        if lot.indices(grid.width).any(|i| claimed[i] || mesh.authored_cells[i].is_some()) {
            continue;
        }
        let [left, top, _, height] = lot.rect;
        let [col, row] = lot.door;
        let snow = crate::minnesota::frame_snow_cover(frame, lot.town, [(col * 2) as f32, (row * 2) as f32]) >= 0.5;
        let origin = frame.scenery_grid_origin_at(left as u32, top as u32);
        let (west, _, _, _) = grid.bounds(left, top);
        let (x, _, z, south) = grid.bounds(lot.door_column, top + height - 1);
        let anchor = Vec3::new(west, 0., south);
        let unit = housewares::unit(grid);
        let doorway = Vec2::new(x, z);
        let front = lot.front;
        let Some(parts) = front.parts() else { continue };
        let start = mesh.solid.positions.len();
        if !street_model::shell(&mut mesh.solid, parts, anchor, unit, snow, ["Street", "StreetSnow"]) {
            continue;
        }
        let vertices = start..mesh.solid.positions.len();
        mesh.solid.cutaway_ranges.push(vertices.clone());
        mesh.depth_coverage_solid_ranges.push(vertices.clone());
        mesh.coverage_fade_ranges.push(vertices.clone());
        mesh.rigid_buildings.push(Building { vertices, doorway });
        front.fire(mesh, anchor, unit, doorway, snow);
        for rect in lot.footprint() {
            Foundation::new(lot.town, origin.to_array(), mesh.snow_ground, lot.ground)
                .lay(mesh, grid, rect);
            mark_authored_rect(mesh, grid, rect, "northstar/street-front");
        }
        for i in lot.indices(grid.width) {
            claimed[i] = true;
        }
    }
}
