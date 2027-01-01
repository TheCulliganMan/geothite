//! Wall sections follow the real building perimeter, including entrances.
//! Every molding, fixture and inset in a section shares its cutaway plane.

use bevy::math::{IVec2, Vec3};
use crystal_render_api::VisualWorldFrame;

use super::modeled_interiors::architecture_box;
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, housewares, northstar_room_relief};
use crate::scenery_finish::ATLAS_PAINT_UV;

pub(super) fn wall_range(mesh: &mut TerrainMeshData, first: usize, plane: [f32; 3]) {
    let range = first..mesh.solid.positions.len();
    if !range.is_empty() {
        mesh.solid.cutaway_ranges.push(range.clone());
        mesh.camera_wall_solid_ranges.push((range, plane));
    }
}

type Paint = [f32; 3];

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Clinic,
    Arena,
    Works,
    Hall,
    Lodge,
    Estate,
    CapitolLibrary,
}

struct Finish {
    style: Style,
    frame: Paint,
    panel: Paint,
    base: Paint,
    accent: Paint,
    light: Paint,
}

impl Finish {
    fn for_room(map: &str, bank: &str, inset: bool) -> Self {
        if map == "MnLeagueLobby" {
            return Self {
                style: Style::Estate,
                frame: [0.035, 0.06, 0.135],
                panel: [0.105, 0.19, 0.35],
                base: [0.048, 0.094, 0.21],
                accent: [0.82, 0.49, 0.14],
                light: [1., 0.86, 0.53],
            };
        }
        if map.starts_with("MnDuluthManor") {
            return Self {
                style: Style::Estate,
                frame: [0.146, 0.048, 0.026],
                panel: match map {
                    "MnDuluthManorHall" => [0.363, 0.054, 0.079],
                    "MnDuluthManorGallery" => [0.062, 0.186, 0.239],
                    _ => [0.18, 0.125, 0.166],
                },
                base: [0.282, 0.095, 0.037],
                accent: [0.811, 0.455, 0.119],
                light: [1., 0.73, 0.29],
            };
        }
        if crate::pokecenter::is_lobby(map) || bank.starts_with("mn_clinic_")
            || map.contains("Clinic") || map.contains("Pokecenter") || map.contains("Hospital")
        {
            Self {
                style: Style::Clinic,
                frame: [0.029, 0.148, 0.194],
                panel: [0.68, 0.86, 0.86],
                base: [0.048, 0.314, 0.397],
                accent: [0.72, 0.056, 0.08],
                light: [0.92, 1., 0.96],
            }
        } else if map.contains("Gym") || map.contains("League") || map.contains("Arena") {
            let accent = match map {
                "MnDuluthGym" => [0.14, 0.68, 0.95],
                "MnBemidjiGym" | "MnWinonaGym" => [0.18, 0.63, 0.44],
                _ => [0.89, 0.44, 0.13],
            };
            Self {
                style: Style::Arena,
                frame: [0.024, 0.057, 0.118],
                panel: [0.095, 0.185, 0.285],
                base: [0.045, 0.102, 0.177],
                accent,
                light: [0.74, 0.935, 1.],
            }
        } else if map == "MnMankatoPrairieLab" {
            Self {
                style: Style::Hall,
                frame: [0.26, 0.11, 0.037],
                panel: [0.84, 0.73, 0.45],
                base: [0.15, 0.30, 0.14],
                accent: [0.83, 0.47, 0.10],
                light: [1., 0.79, 0.33],
            }
        } else if ["Foundry", "Works", "Lab", "Depot", "Basement", "Station", "Warehouse"]
            .iter()
            .any(|s| map.contains(s))
        {
            Self {
                style: Style::Works,
                frame: [0.054, 0.092, 0.11],
                panel: [0.32, 0.435, 0.43],
                base: [0.075, 0.18, 0.19],
                accent: [0.85, 0.39, 0.09],
                light: [1., 0.88, 0.59],
            }
        } else if inset || ["Hall", "Library", "Museum", "Capitol", "School", "Office"]
            .iter()
            .any(|s| map.contains(s))
        {
            Self {
                style: if map == "MnStPaulCapitolLibrary" { Style::CapitolLibrary } else { Style::Hall },
                frame: [0.237, 0.119, 0.071],
                panel: [0.76, 0.665, 0.51],
                base: [0.245, 0.25, 0.38],
                accent: [0.775, 0.475, 0.177],
                light: [1., 0.83, 0.49],
            }
        } else {
            Self {
                style: Style::Lodge,
                frame: [0.14, 0.055, 0.03],
                panel: [0.664, 0.469, 0.289],
                base: [0.037, 0.15, 0.147],
                accent: [0.824, 0.46, 0.124],
                light: [1., 0.765, 0.386],
            }
        }
    }
}

// One walking square along the wall. Depth increases toward the floor.
// Model the ornaments inside the thickness of the wall, clear of cabinets.
struct Bay<'a> {
    surface: &'a mut SurfaceMeshData,
    at: Vec3,
    inward: Vec3,
    unit: Vec3,
    finish: &'a Finish,
}

impl Bay<'_> {
    fn block(&mut self, [x0, x1, y0, y1, z0, z1]: [f32; 6], color: Paint) {
        let across = Vec3::Y.cross(self.inward);
        let point = |x: f32, y: f32, z: f32| {
            self.at + (across * x + Vec3::Y * y + self.inward * z) * self.unit
        };
        let a: Vec3 = point(x0, y0, z0);
        let b = point(x1, y1, z1);
        let lo = a.min(b);
        let hi = a.max(b);
        architecture_box(self.surface, [lo.x, hi.x, lo.y, hi.y, lo.z, hi.z], color);
    }

    fn build(&mut self, i: i32, last: i32, side: bool) {
        let f = self.finish;
        let first = self.surface.positions.len();
        self.block([-8., 8., 0., 30., -4., -1.8], f.panel);
        self.block([-8., 8., 0., 10., -1.8, -1.25], f.frame);
        self.block([-7.4, 7.4, 1.6, 9.3, -1.25, -0.85], f.base);
        self.block([-8., 8., 0., 1.38, -1.26, 0.], f.frame);
        self.block([-8., 8., 10., 10.88, -1.8, -0.46], f.accent);
        self.block([-8., 8., 10.88, 11.4, -1.8, 0.], f.frame);
        self.block([-8., 8., 29.1, 30., -1.8, -0.36], f.accent);
        self.block([-8., 8., 30., 31.55, -4., 0.], f.frame);
        // Pilasters sit at panel joints. Keep an end stile at each corner.
        let sign = if i % 2 == 0 { -1. } else { 1. };
        let x = sign * 7.48;
        self.block([x - 0.52, x + 0.52, 11.4, 29.1, -1.8, -0.41], f.frame);
        self.block([x - 0.52, x + 0.52, 27.5, 29.1, -0.41, -0.02], f.accent);
        let inner = i > 0 && i < last;
        match f.style {
            Style::Estate if inner && matches!(i % 6, 2 | 3) => self.leaded_glass(),
            Style::Estate if i % 3 == 0 => self.sconce(),
            Style::Estate => {
                for x in [-5.8, 5.58] {
                    self.block([x, x + 0.22, 12.65, 27.6, -1.8, -1.49], f.accent);
                }
                for y in [12.65, 27.38] {
                    self.block([-5.58, 5.58, y, y + 0.22, -1.8, -1.49], f.accent);
                }
            }
            Style::CapitolLibrary => {
                // Two glazed banks over the cupboards, with short returns
                // only where the stacks end on each side of the room.
                let window = if self.inward == Vec3::Z {
                    matches!(i, 2..=5 | 8..=9)
                } else if side {
                    let start = if self.inward.x > 0. { 4 } else { 6 };
                    (start..start + 2).contains(&i)
                } else {
                    false
                };
                if window {
                    self.glass();
                } else if i % 3 == 1 {
                    self.sconce();
                }
                if self.inward == Vec3::Z && (i == 0 || i == last) {
                    let x = if i == 0 { -9.65 } else { 9.65 };
                    self.block([x - 3.35, x + 3.35, 0., 31.55, -4., 1.], f.frame);
                    self.block([x - 3.35, x + 3.35, 28., 29., 1., 1.2], f.accent);
                }
            }
            Style::Clinic if side && i == last / 2 => self.medallion(),
            Style::Clinic if inner => self.glass(),
            Style::Arena => {
                self.block([-8., 8., 24.5, 26.6, -1.8, -0.86], f.accent);
                self.block([-8., 8., 25., 25.72, -0.86, -0.69], f.light);
                for x in [-4.5, 0., 4.5] {
                    self.block([x - 1.6, x + 1.6, 13.2, 22.7, -1.8, -1.41], f.frame);
                    self.block([x - 1.25, x + 1.25, 13.7, 22.2, -1.41, -1.24], f.base);
                }
                if i % 3 == 1 {
                    self.block([-5.6, 5.6, 27.2, 28.34, -1.8, -0.54], f.light);
                }
            }
            Style::Works if i % 3 != 1 => {
                self.block([-5.5, 5.5, 16., 24., -1.8, -1.46], f.frame);
                for y in [17., 18.5, 20., 21.5, 23.] {
                    self.block([-4.8, 4.8, y, y + 0.52, -1.46, -0.84], f.base);
                }
            }
            Style::Hall | Style::Lodge if inner && matches!(i % 5, 2 | 3) => self.glass(),
            _ if i % 3 == 1 || i == 0 || i == last => self.sconce(),
            _ => {
                for x in [-4., 0., 4.] {
                    self.block([x - 0.12, x + 0.12, 11.4, 29.1, -1.8, -1.55], f.base);
                }
            }
        }
        self.surface.uvs[first..].fill(ATLAS_PAINT_UV);
    }

    fn leaded_glass(&mut self) {
        let f = self.finish;
        self.block([-6.7, 6.7, 12.9, 28., -1.8, -1.22], f.frame);
        self.block([-6., 6., 13.65, 27.2, -1.22, -1.1], [0.047, 0.187, 0.321]);
        self.block([-4.52, 4.52, 15., 25.85, -1.1, -1.], [0.162, 0.503, 0.537]);
        for x in [-4.8, -0.16, 4.48] {
            self.block([x, x + 0.32, 13.65, 27.2, -1., -0.76], f.accent);
        }
        for y in [14.7, 20.3, 25.85] {
            self.block([-6., 6., y, y + 0.31, -1., -0.75], f.accent);
        }
        for step in -3_i32..=3 {
            let w = 3.5 - step.abs() as f32;
            let y = 20. + step as f32;
            self.block([-w, w, y, y + 1., -0.75, -0.56], f.light);
            if w > 1. {
                self.block([1. - w, w - 1., y, y + 1., -0.56, -0.43], [0.6, 0.055, 0.1]);
            }
        }
        self.block([-7., 7., 12.6, 13.35, -1.8, -0.06], f.accent);
    }

    fn glass(&mut self) {
        let f = self.finish;
        self.block([-6.6, 6.6, 13.8, 27.4, -1.8, -1.15], f.frame);
        self.block([-6., 6., 14.5, 26.8, -1.15, -1.04], [0.185, 0.484, 0.618]);
        self.block([-6., 6., 19.3, 26.8, -1.04, -0.96], [0.412, 0.755, 0.852]);
        self.block([-6., 6., 24., 26.8, -0.96, -0.89], [0.722, 0.914, 0.93]);
        self.block([-6., 6., 23.4, 24., -0.96, -0.51], f.frame);
        self.block([-0.28, 0.28, 14.5, 26.8, -1.04, -0.46], f.frame);
        self.block([-6.85, 6.85, 13.4, 14.19, -1.8, -0.12], f.accent);
    }

    fn medallion(&mut self) {
        let f = self.finish;
        self.block([-6.2, 6.2, 14., 26.4, -1.8, -1.15], f.base);
        self.block([-5.5, 5.5, 14.7, 25.7, -1.15, -0.82], f.light);
        self.block([-4.5, 4.5, 18.7, 21.7, -0.82, -0.32], f.accent);
        for y in [15.7, 21.7] {
            self.block([-1.5, 1.5, y, y + 3., -0.82, -0.32], f.accent);
        }
    }

    fn sconce(&mut self) {
        let f = self.finish;
        self.block([-2.2, 2.2, 16., 24., -1.8, -1.06], f.frame);
        self.block([-1.55, 1.55, 17.2, 22.8, -1.06, -0.25], f.light);
        for y in [16.6, 22.8] {
            self.block([-1.88, 1.88, y, y + 0.6, -1.06, -0.06], f.accent);
        }
    }
}

// Room coordinates are in walking squares, independent of the visible
// sub-tile grid. A streamed edge is never a reason to add a partition.
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
    bank: &str,
) -> bool {
    let Some(size) = frame.source_map_size_core_tiles else { return false };
    let [width, height] = size.as_ivec2().to_array();
    let map = frame.map_id.as_ref();
    if northstar_room_relief::trade_walls::append(mesh, frame, grid) {
        return true;
    }
    if !map.starts_with("Mn") || width < 6 || height < 6
        || matches!(map,
            "MnNorthShorePieShop" | "MnLeagueChampion" | "MnIceCargoBasement"
            | "MnBoundaryLanding" | "MnBoundaryCrossing" | "MnBoundaryReservoir" | "MnDuluthOreDeck"
        )
    {
        return false;
    }
    let fitted_lobby = map == "MnLeagueLobby" && bank == "mn_echo_league"
        && (width, height) == (24, 18)
        && mesh.authored_cells.contains(&Some("northstar/room-relief"));
    let inset = mesh.authored_cells.contains(&Some("northstar/room-relief"))
        && northstar_room_relief::inset_walls(map, width as usize, height as usize);
    // Expanded rooms end with an illustrated border. Seat the wall on
    // the floor line inside its blank outer column or columns.
    let width = if mesh.authored_cells.contains(&Some("northstar/room-relief")) {
        match (map, width, height) {
            ("MnStCloudCampusLibrary", 22, 10) => width - 2,
            ("MnMankatoPrairieLab", 20, 12) | ("MnRochesterFossilLab", 18, 10) => width - 1,
            _ => width,
        }
    } else {
        width
    };
    let finish = Finish::for_room(map, bank, inset);
    let mut unit = housewares::unit(grid);
    if finish.style == Style::Estate {
        unit.y *= 1.22;
    }
    let origin = Vec3::new(
        grid.origin_x - frame.grid_origin.x as f32 * grid.tile_width,
        0.,
        grid.origin_z - frame.grid_origin.y as f32 * grid.tile_height,
    );
    let end = frame.grid_origin + IVec2::new(grid.width as i32, grid.height as i32);
    let margin = if inset { 2 } else { 0 };
    let span = width - 2 * margin;
    let depth = height - 2 * margin;
    let visible = |p: IVec2| {
        let start = p * 2;
        start.cmplt(end).all() && (start + IVec2::splat(2)).cmpgt(frame.grid_origin).all()
    };

    for inward in [Vec3::X, Vec3::NEG_X, Vec3::NEG_Z, Vec3::Z] {
        // Inset civic plans have a continuous stone rear and low side
        // returns. Seat the new walls immediately behind the returns.
        if inward == Vec3::Z
            && (fitted_lobby || (inset && !matches!(map, "MnStPaulCapitolLibrary" | "MnDuluthReadingHall2F"))
                || matches!(map, "MnGrandRapidsRiverLibrary" | "MnStCloudCampusLibrary"))
        {
            continue;
        }
        let side = inward.x != 0.;
        let len = if side { depth } else { span };
        let n = if inset { 31. } else { 0. };
        let x = if inward.x > 0. { n } else { width as f32 * 16. - n };
        let z = if inward.z > 0. { n } else { height as f32 * 16. - n };
        let center = origin + Vec3::new(x, 0., z) * unit;
        let plane = [inward.x, inward.z, center.dot(inward)];
        for i in 0..len {
            let along = i + margin;
            let cell = if side {
                IVec2::new(if inward.x > 0. { margin } else { width - margin - 1 }, along)
            } else {
                IVec2::new(along, if inward.z > 0. { margin } else { height - margin - 1 })
            };
            if !visible(cell) || frame.boundary_warps.iter().any(|w| {
                if side {
                    w.y == along && (w.x == cell.x || (inset && w.x == cell.x - inward.x as i32))
                } else if inward.z < 0. {
                    w.x == along && w.y >= height - margin - 2
                } else {
                    w.x == along && w.y == 0
                }
            }) {
                continue;
            }
            let u = (along * 16 + 8) as f32;
            let at = origin + if side { Vec3::new(x, 0., u) } else { Vec3::new(u, 0., z) } * unit;
            let first = mesh.solid.positions.len();
            let mut bay = Bay { surface: &mut mesh.solid, at, inward, unit, finish: &finish };
            bay.build(i, len - 1, side);
            wall_range(mesh, first, plane);
        }
    }
    true
}
