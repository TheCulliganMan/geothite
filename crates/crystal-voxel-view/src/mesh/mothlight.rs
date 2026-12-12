//! Minnesota interiors. Lift the native drawings onto their own furniture.
//! All measurements are in 8px glyphs, independent of the camera and scale.

use bevy::prelude::Vec3;
use crystal_render_api::timber::Fixture;
use crystal_render_api::{VisualTile, VisualTileSource};

use super::{GridGeometry, TerrainMeshData, append_quad, append_solid_quad, modeled_interiors};

mod cabin;
mod lodge;
pub(super) mod lodge_exterior;
mod rooms;
#[cfg(test)]
mod tests;
mod woodwork;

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
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    if !map.starts_with("Mn") {
        return;
    }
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
        let part = match cell.tileset_id.as_ref() {
            "mn_mothlight" if map == "MnMothlightLodge" => lodge::hall(cell),
            "mn_mothlight_loft" if map == "MnMothlightLoft" => lodge::loft(cell),
            n if n.starts_with("mn_home_") && n.ends_with("_timber") => cabin::part(cell),
            _ => rooms::part(cell),
        };
        let Some(part) = part else { continue };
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
            x,
            z,
        };
        match part {
            Part::Dining => bench.dining(
                cell.metatile_id == 0x42,
                cells[index + 4].source.metatile_id == 0x6a,
            ),
            Part::Bed => bench.bed(),
            Part::Mural(course) => bench.mural(course, cell.metatile_id),
            Part::Shelf => bench.shelf(),
            Part::Window => bench.window(),
            Part::Cabin(fixture) => bench.cabin(fixture),
            Part::Room(piece) => {
                bench.furnish(piece);
                bench.finish(map, cell, piece);
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Part {
    Dining,
    Bed,
    Mural(u16),
    Shelf,
    Window,
    Cabin(Fixture),
    Room(rooms::Piece),
}

impl Part {
    fn size(self) -> (usize, usize) {
        match self {
            Self::Dining => (8, 8),
            Self::Bed => (4, 8),
            Self::Mural(_)
            | Self::Window
            | Self::Cabin(Fixture::Sofa | Fixture::Kitchen | Fixture::Bar) => (4, 4),
            Self::Shelf | Self::Cabin(_) => (4, 2),
            Self::Room(_) => (2, 2),
        }
    }
    fn matches(self, cell: &VisualTileSource, first: u16, x: usize, z: usize) -> bool {
        let id = cell.metatile_id;
        match self {
            Self::Cabin(fixture) => cabin::matches(fixture, cell, x, z),
            Self::Dining => match (x / 4, z / 4) {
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
