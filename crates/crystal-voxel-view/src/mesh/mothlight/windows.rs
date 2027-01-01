//! The entire painted opening must exist, including every split at a
//! metatile edge. A partial bay still has its original live picture.

use bevy::math::{Quat, Vec3};
use crystal_render_api::timber::{self, Pane};
use crystal_render_api::{VisualTile, VisualTileSource};

use super::Joinery;
use crate::mesh::housewares::{self, Suite};
use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData};

fn backdrop(pane: Pane) -> Option<Suite> {
    match pane.view.split_once("View")?.0 {
        "lake" | "ice" => Some(Suite::LakeViews),
        "isle" => Some(Suite::Eaves),
        "river" | "lift" => Some(Suite::RiverViews),
        "field" | "wood" => Some(Suite::LandViews),
        "city" | "dome" | "stage" => Some(Suite::CityViews),
        _ => None,
    }
}

fn frame(pane: Pane) -> [&'static str; 3] {
    match pane.view.split_once("View").map(|(scene, _)| scene) {
        Some("lake" | "ice" | "lift" | "river" | "isle") => ["North", "NorthWest", "NorthEast"],
        Some("wood" | "field") => ["Prairie", "PrairieWest", "PrairieEast"],
        _ => ["Heritage", "HeritageWest", "HeritageEast"],
    }
}

#[derive(Clone, Copy)]
pub(in crate::mesh) struct Opening {
    pane: Pane,
    scene: Suite,
    wood: [&'static str; 3],
}

pub(in crate::mesh) fn assemble(pane: Pane) -> Option<Opening> {
    let scene = backdrop(pane)?;
    let wood = frame(pane);
    (scene.has(pane.view) && wood.iter().all(|&node| Suite::Casements.has(node)))
        .then_some(Opening { pane, scene, wood })
}

fn matches(pane: Pane, origin: &VisualTileSource, cell: &VisualTileSource, dx: usize, dz: usize) -> bool {
    let expected = Pane { column: (dx / 2) as u8, ..pane };
    cell.tileset_id == origin.tileset_id
        && cell.metatile_id != u16::MAX
        && cell.subtile_column == (origin.subtile_column + dx as u8) % 4
        && cell.subtile_row == origin.subtile_row + dz as u8
        && timber::pane(cell.tile_index) == Some(expected)
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
    index: usize,
    underlay: Option<super::parquet::Deck>,
) -> bool {
    let start = &cells[index].source;
    let Some(pane) = timber::pane(start.tile_index) else { return false };
    let (x, z) = (index % grid.width, index / grid.width);
    let width = usize::from(pane.width) * 2;
    if pane.column != 0 || x + width > grid.width || z + 2 > grid.height {
        return false;
    }
    let area = (0..2).flat_map(|dz| (0..width).map(move |dx| (index + dz*grid.width + dx, dx, dz)));
    if area.clone().any(|(i, dx, dz)| {
        reserved[i] || claimed[i] || mesh.authored_cells[i].is_some()
            || !matches(pane, start, &cells[i].source, dx, dz)
            || cells[i].source.metatile_id != cells[index + dx / 2 * 2].source.metatile_id
    }) {
        return false;
    }
    let Some(opening) = assemble(pane) else { return false };
    for (i, _, _) in area {
        claimed[i] = true;
        mesh.authored_cells[i] = Some("northstar/casement");
    }
    let mut bay = Joinery { mesh, grid: *grid, x, z, underlay };
    install(&mut bay, opening);
    true
}

pub(super) fn install(bay: &mut Joinery<'_>, opening: Opening) {
    bay.floor(usize::from(opening.pane.width) * 2, 2);
    let unit = housewares::unit(&bay.grid);
    let at = Vec3::from_array(bay.point([f32::from(opening.pane.width), 0., 1.]));
    let out = &mut bay.mesh.solid;
    let first = out.positions.len();
    opening.place(out, at, unit, Quat::IDENTITY);
    out.cutaway_ranges.push(first..out.positions.len());
}

impl Opening {
    pub(in crate::mesh) fn place(self, out: &mut SurfaceMeshData, at: Vec3, unit: Vec3, turn: Quat) {
        let Opening { pane, scene, wood } = self;
        let step = turn * (Vec3::X * unit.x * 8.);
        let left = at - step * f32::from(pane.width - 1);
        for column in 0..pane.width {
            let origin = left + step * (2. * f32::from(column));
            Suite::Casements.attach(out, wood[0], origin, unit, turn);
            if pane.width > 1 && (column == 0 || column == pane.width - 1) {
                let curtain = if column == 0 { wood[1] } else { wood[2] };
                Suite::Casements.attach(out, curtain, origin, unit, turn);
            }
        }
        scene.view(out, pane.view, at, unit, turn);
    }
}
