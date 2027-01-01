//! Minnesota interiors. Lift the native drawings onto their own furniture.
//! All measurements are in 8px glyphs, independent of the camera and scale.

use bevy::prelude::Vec3;
use crystal_render_api::timber::{self, Binding, Fixture, Flooring};
use crystal_render_api::{VisualTile, VisualTileSource};

use super::{GridGeometry, TerrainMeshData, append_quad, append_solid_quad, modeled_interiors};

mod assemblies;
mod cabin;
mod furnishings;
mod lodge;
pub(super) mod lodge_exterior;
mod midway;
mod panelling;
mod parquet;
mod rooms;
mod shop;
mod supper;
#[cfg(test)]
mod tests;
pub(super) mod windows;
mod wings;
mod woodwork;

pub(super) use panelling::append as append_panelling;

type Wood = [f32; 3];
const WALNUT: Wood = [0.145, 0.044, 0.026];
const CEDAR: Wood = [0.445, 0.151, 0.053];
const HONEY: Wood = [0.78, 0.352, 0.082];
const BRASS: Wood = [0.98, 0.59, 0.107];
const CREAM: Wood = [1., 0.865, 0.578];
const INDIGO: Wood = [0.022, 0.044, 0.167];
const TEAL: Wood = [0.033, 0.295, 0.265];

struct Joinery<'a> {
    mesh: &'a mut TerrainMeshData,
    grid: GridGeometry,
    underlay: Option<parquet::Deck>,
    x: usize,
    z: usize,
}

impl Joinery<'_> {
    fn point(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        let (left, _, top, _) = self.grid.bounds(self.x, self.z);
        [
            left + x * self.grid.tile_width,
            y * self.grid.tile_height,
            top + z * self.grid.tile_height,
        ]
    }

    fn timber(&mut self, [x, y, z]: [f32; 3], [w, h, d]: [f32; 3], paint: Wood) {
        let [a, b, c] = self.point([x - w / 2., y - h / 2., z - d / 2.]);
        let [u, v, w] = self.point([x + w / 2., y + h / 2., z + d / 2.]);
        modeled_interiors::architecture_box(&mut self.mesh.solid, [a, u, b, v, c, w], paint);
    }

    fn face(&mut self, points: [[f32; 3]; 4], color: Wood) {
        let points = points.map(|p| self.point(p));
        let [a, b, c, _] = points.map(Vec3::from_array);
        let n = (b - a).cross(c - a).normalize();
        append_solid_quad(
            &mut self.mesh.solid,
            points,
            n.to_array(),
            [color[0], color[1], color[2], 1.],
        );
    }

    // Keep the source texture in its original orientation, even on a sloped panel.
    fn panel(&mut self, [x0, z0, x1, z1]: [f32; 4], points: [[f32; 3]; 4]) {
        let points = points.map(|p| self.point(p));
        let [a, b, c, _] = points.map(Vec3::from_array);
        let n = (b - a).cross(c - a).normalize();
        let uv = [[x0, z0], [x0, z1], [x1, z1], [x1, z0]].map(|[x, z]| {
            [
                (self.x as f32 + x) / self.grid.width as f32,
                (self.z as f32 + z) / self.grid.height as f32,
            ]
        });
        append_quad(&mut self.mesh.textured, points, n.to_array(), uv, [1.; 4]);
    }

    fn mat(&mut self, [w, n, e, s]: [f32; 4], height: f32, source: [f32; 4]) {
        self.panel(
            source,
            [
                [w, height, n],
                [w, height, s],
                [e, height, s],
                [e, height, n],
            ],
        );
    }

    fn floor(&mut self, width: usize, depth: usize) {
        if let Some(deck) = self.underlay {
            self.boards(width as f32, depth as f32, deck.finish, [1.; 4]);
            return;
        }
        for i in 0..depth {
            let z = i as f32;
            let w = width as f32;
            let color = if (self.z + i).is_multiple_of(2) {
                [0.333, 0.124, 0.062]
            } else {
                [0.398, 0.152, 0.067]
            };
            self.face(
                [[0., 0., z], [0., 0., z + 1.], [w, 0., z + 1.], [w, 0., z]],
                color,
            );
            self.timber([w * 0.5, 0.006, z + 0.95], [w, 0.01, 0.045], WALNUT);
        }
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    map: &str,
    origin: [i32; 2],
    room_size: Option<bevy::math::UVec2>,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    if !map.starts_with("Mn") {
        return;
    }
    let underlay = parquet::underlay(cells, origin);
    for (index, tile) in cells.iter().enumerate() {
        let cell = &tile.source;
        if !cell.subtile_column.is_multiple_of(2)
            || !cell.subtile_row.is_multiple_of(2)
            || claimed[index]
            || reserved[index]
            || mesh.authored_cells[index].is_some()
        {
            continue;
        }
        let x = index % grid.width;
        let z = index / grid.width;
        if timber::bay(cell.tile_index).is_some() {
            wings::append(mesh, cells, grid, claimed, reserved, index, map, origin[1], underlay);
            continue;
        }
        if (cell.tileset_id.starts_with("mn_home_") || cell.tileset_id.starts_with("mn_shop_"))
            && windows::append(mesh, cells, grid, claimed, reserved, index, underlay)
        {
            continue;
        }
        let part = match cell.tileset_id.as_ref() {
            "mn_home_house_duluthpotteryhouse_timber" if map == "MnDuluthPotteryHouse"
                && cell.metatile_id == 0x1f && cell.subtile_column == 0 && cell.subtile_row == 0
                && furnishings::kiln_cell(cell, 0, 0) => {
                let second = x >= 4 && cells[index - 4].source.tileset_id == cell.tileset_id
                    && cells[index - 4].source.metatile_id == cell.metatile_id;
                Some(Part::Kiln(second))
            }
            "mn_mothlight" if map == "MnMothlightLodge" => {
                lodge::hall(cell, origin[0] + x as i32, origin[1] + z as i32)
            }
            "mn_mothlight_loft" if map == "MnMothlightLoft" => {
                lodge::loft(cell, origin[0] + x as i32, origin[1] + z as i32)
            }
            n if n.starts_with("mn_home_") || n.starts_with("mn_shop_") => {
                if let Some(floor) = timber::flooring(cell.tile_index) {
                    Some(Part::Walkway(floor))
                } else if let Some(binding) = timber::binding(cell.tile_index) {
                    Some(Part::Rug(binding))
                } else if map == "MnMinneapolisCornerHome"
                    && let Some(machine) = midway::Machine::at(cell, origin, x, z)
                {
                    Some(machine)
                } else if n.ends_with("_timber")
                    || (n.starts_with("mn_shop_") && timber::section(cell.tile_index).is_some())
                {
                    cabin::part(map, cell)
                } else {
                    rooms::part(cell)
                }
            }
            _ => rooms::part(cell),
        };
        let Some(part) = part else { continue };
        if matches!(part, Part::Room(rooms::Piece::Bed))
            && rooms::bed(mesh, cells, grid, claimed, reserved, index, underlay)
        {
            continue;
        }
        let (w, d) = part.size();
        if x + w > grid.width || z + d > grid.height {
            continue;
        }
        let footprint = (0..d).flat_map(|dy| (0..w).map(move |dx| index + dy * grid.width + dx));
        if footprint.clone().any(|j| {
            let s = &cells[j].source;
            reserved[j]
                || claimed[j]
                || mesh.authored_cells[j].is_some()
                || s.tileset_id != cell.tileset_id
                || (matches!(part, Part::Room(_))
                    && crystal_render_api::timber::drawing(cell.tile_index).is_some()
                    && s.tile_index != cell.tile_index)
                || usize::from(s.subtile_column)
                    != (usize::from(cell.subtile_column) + j % grid.width - x) % 4
                || usize::from(s.subtile_row)
                    != (usize::from(cell.subtile_row) + j / grid.width - z) % 4
                || !part.matches(s, cell.metatile_id, j % grid.width - x, j / grid.width - z)
        }) {
            continue;
        }
        for j in footprint {
            claimed[j] = true;
            mesh.authored_cells[j] = Some("northstar/mothlight");
        }
        let mut bench = Joinery {
            mesh,
            grid: *grid,
            underlay,
            x,
            z,
        };
        match part {
            Part::Walkway(floor) => bench.walkway(floor),
            Part::Rug(binding) => bench.rug(binding),
            Part::Cedar => bench.floor(2, 2),
            Part::Dining(setting) => bench.dining(
                setting,
                cell.metatile_id == 0x42,
                cells[index + 4].source.metatile_id == 0x6a,
            ),
            Part::Bed => bench.bed(),
            Part::Hall(detail) => detail.install(&mut bench),
            Part::Shelf => bench.shelf(cell.metatile_id == 0x51),
            Part::Cabin(_, set) => set.install(&mut bench, d),
            Part::WestKitchen(set) => set.west_kitchen(&mut bench),
            Part::Panorama(opening) => cabin::panorama(&mut bench, opening),
            Part::Kiln(second) => bench.kiln(second),
            Part::Assembly(object) => object.place(&mut bench),
            Part::Machine(machine) => machine.place(&mut bench),
            Part::Room(piece) => {
                let row = (origin[1] + z as i32).div_euclid(2);
                let column = (origin[0] + x as i32).div_euclid(2);
                let placement = furnishings::placement(cells, grid, index, piece, [column, row], room_size);
                if !bench.sculpt(map, cell, piece, placement, row) {
                    bench.furnish(piece);
                    bench.finish(map, cell, piece);
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Part {
    Walkway(Flooring),
    Rug(Binding),
    Cedar,
    Dining(timber::mothlight::Setting),
    Bed,
    Hall(lodge::Feature),
    Shelf,
    Cabin(Fixture, cabin::Arrangement),
    WestKitchen(cabin::Arrangement),
    Panorama(windows::Opening),
    Kiln(bool),
    Assembly(assemblies::Assembly),
    Machine(midway::Machine),
    Room(rooms::Piece),
}

impl Part {
    fn size(self) -> (usize, usize) {
        match self {
            Self::Dining(_) => (8, 8),
            Self::Panorama(_) => (8, 2),
            Self::Assembly(object) => object.size(),
            Self::WestKitchen(_) => (2, 4),
            Self::Bed => (4, 8),
            Self::Hall(detail) => detail.size(),
            Self::Kiln(_)
            | Self::Cabin(Fixture::Sofa | Fixture::Kitchen | Fixture::Bar, _) => (4, 4),
            Self::Shelf | Self::Cabin(..) => (4, 2),
            Self::Cedar | Self::Room(_) | Self::Walkway(_) | Self::Rug(_) | Self::Machine(_) => (2, 2),
        }
    }
    fn matches(self, cell: &VisualTileSource, first: u16, x: usize, z: usize) -> bool {
        let id = cell.metatile_id;
        match self {
            Self::Walkway(floor) => id == first && timber::flooring(cell.tile_index) == Some(floor),
            Self::Rug(binding) => id == first && timber::binding(cell.tile_index) == Some(binding),
            Self::Cabin(fixture, _) => cabin::matches(fixture, cell, x, z),
            Self::WestKitchen(_) => cabin::matches(Fixture::Kitchen, cell, x, z),
            Self::Panorama(_) => {
                let panel = if x < 4 { Fixture::ReadingWindow } else { Fixture::Window };
                cabin::matches(panel, cell, x % 4, z)
            }
            Self::Kiln(_) => id == first && furnishings::kiln_cell(cell, x, z),
            Self::Assembly(object) => object.matches(cell, first, x, z),
            Self::Machine(machine) => id == first && machine.matches(cell),
            Self::Hall(detail) => detail.matches(first, id, x, z),
            Self::Dining(_) => match (x / 4, z / 4) {
                (0, 0) => id == first,
                (1, 0) => matches!(id, 0x64 | 0x6a),
                (0, 1) => id == 0x65,
                _ => id == 0x66,
            },
            Self::Bed if z >= 4 => id == first + 1,
            _ => id == first,
        }
    }
}
