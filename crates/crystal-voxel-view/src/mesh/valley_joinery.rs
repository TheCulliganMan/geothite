//! Complete route drawings for the farm railings, bridges and glacial rocks.
//! Reserve complete source plots before any generic fence can split them.
//! The short limestone crossing upstream has its own independent drawing.

use std::sync::OnceLock;

use bevy::math::{IVec2, Quat, Vec3};
use crystal_core::northstar::leech_erratic as rocks;
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors, housewares, new_bark};
use super::leech_erratic;
use crate::city_lights;
use crate::model_storage::{include_model, pieces};
use crate::profile::CellShape;

const FARM: &str = "MnR02C00R00";
const VALLEY: &str = "MnR03C00R00";
const CROSSING: IVec2 = IVec2::new(36, 52);

fn kit() -> &'static pieces::Collection {
    static KIT: OnceLock<pieces::Collection> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_furnishings/valley.glb"), 72_000)
            .expect("the valley joinery collection must contain valid geometry")
    })
}

#[derive(Clone, Copy)]
enum Lot {
    Crossing,
    Return,
    Cedar,
    Rock(&'static str, leech_erratic::Erratic),
}

impl Lot {
    fn size(self) -> (usize, usize) {
        match self {
            Self::Crossing => (16, 12),
            Self::Return => (2, 4),
            Self::Cedar => (2, 2),
            Self::Rock(..) => (4, 4),
        }
    }

    fn owner(self) -> &'static str {
        match self {
            Self::Crossing | Self::Return => VALLEY,
            Self::Cedar => FARM,
            Self::Rock(map, _) => map,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Crossing => "northstar/valley-tied-arch",
            Self::Return => "northstar/valley-bank-rail",
            Self::Cedar => "northstar/prairie-split-rail",
            Self::Rock(..) => "northstar/trail-erratic",
        }
    }

    fn source(self, p: IVec2, s: &VisualTileSource) -> bool {
        let (x, y) = (p.x.rem_euclid(4), p.y.rem_euclid(4));
        if x != i32::from(s.subtile_column) || y != i32::from(s.subtile_row) {
            return false;
        }
        let bank = s.tileset_id.as_ref();
        let block = s.metatile_id;
        let glyph = s.tile_index;
        match self {
            Self::Rock(map, _) => rocks::trail(map, bank, p.to_array(), block, glyph).is_some(),
            Self::Cedar => {
                matches!(bank, "mn_prairie_kanto" | "kanto")
                    && glyph == if y % 2 == 0 { 0x0e } else { 0x55 }
                    && match block {
                        0x1b => x < 2,
                        0x5f => x >= 2,
                        0x56 => x < 2 && y >= 2,
                        0x77 => y >= 2,
                        _ => false,
                    }
            }
            Self::Crossing => {
                // Preserve the actual Headwaters rails at both sides.
                let row = p.y - CROSSING.y;
                matches!(bank, "mn_outdoor_headwaters_stairs" | "johto")
                    && block == [0x82, 0x01, 0x81][(row / 4) as usize]
                    && glyph == [0x20, 0x30, 6, 6, 6, 6, 6, 6, 6, 6, 0x20, 0x30][row as usize]
            }
            Self::Return => {
                matches!(bank, "mn_outdoor_headwaters_stairs" | "johto")
                    && block == 0x44 && glyph == if x == 0 { 0x4a } else { 6 }
            }
        }
    }
}

pub(super) struct Plot {
    index: usize,
    at: IVec2,
    lot: Lot,
}

impl Plot {
    fn indices(&self, stride: usize) -> impl Iterator<Item = usize> + '_ {
        let (width, depth) = self.lot.size();
        (0..width * depth).map(move |j| self.index + j / width * stride + j % width)
    }
}

pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    reserved: &mut [bool],
) -> Vec<Plot> {
    let mut plots = Vec::new();
    let relevant = |map: &str| map.starts_with("MnR");
    if !relevant(&frame.map_id) && !frame.source_regions.iter().any(|r| relevant(&r.map_id)) {
        return plots;
    }
    for (i, t) in cells.iter().enumerate() {
        if reserved[i] || t.source.subtile_column % 2 != 0 || t.source.subtile_row % 2 != 0 {
            continue;
        }
        let at = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        let lot = match frame.scenery_map_at(t.column, t.row) {
            FARM if t.source.tile_index == 0x0e => Lot::Cedar,
            VALLEY if at == CROSSING => Lot::Crossing,
            VALLEY if at.x == 52 && matches!(at.y, 60 | 64) => Lot::Return,
            map if t.source.subtile_column == 0 && t.source.subtile_row == 0 => {
                let s = &t.source;
                let Some(owner) = rocks::trail(
                    map, &s.tileset_id, at.to_array(), s.metatile_id, s.tile_index,
                ) else { continue };
                let Some(stone) = leech_erratic::Erratic::trail(owner, at.to_array()) else { continue };
                Lot::Rock(owner, stone)
            }
            _ => continue,
        };
        let (width, depth) = lot.size();
        if i % grid.width + width > grid.width || i / grid.width + depth > grid.height {
            continue;
        }
        let plot = Plot { index: i, at, lot };
        if !plot.indices(grid.width).enumerate().all(|(j, index)| {
            let t = cells[index];
            let xy = at + IVec2::new((j % width) as i32, (j / width) as i32);
            // Some south-facing post shafts mask the trainer's feet in
            // classic view. The complete WALL drawing occludes by depth here.
            !reserved[index] && t.animation_frames.is_none()
                && frame.scenery_map_at(t.column, t.row) == lot.owner()
                && frame.scenery_grid_origin_at(t.column, t.row)
                    + IVec2::new(t.column as i32, t.row as i32) == xy
                && lot.source(xy, &t.source)
        }) {
            continue;
        }
        for index in plot.indices(grid.width) {
            reserved[index] = true;
        }
        plots.push(plot);
    }
    plots
}

pub(super) fn profiles(plots: &[Plot], grid: &GridGeometry, shapes: &mut [CellShape]) {
    for plot in plots {
        for i in plot.indices(grid.width) {
            shapes[i] = CellShape::Flat;
        }
    }
}

fn path(
    mesh: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
    plot: &Plot,
    base: f32,
) {
    let (width, _) = plot.lot.size();
    for (j, i) in plot.indices(grid.width).enumerate() {
        let (w, e, n, s) = grid.bounds(i % grid.width, i / grid.width);
        let at = plot.at + IVec2::new((j % width) as i32, (j / width) as i32);
        let corners = [IVec2::ZERO, IVec2::Y, IVec2::ONE, IVec2::X]
            .map(|d| (at + d).as_vec2().to_array());
        append_quad_colors(
            mesh,
            [[w, base, n], [w, base, s], [e, base, s], [e, base, n]],
            [0., 1., 0.],
            corners.map(|[x, z]| [66_000. + x, -110_000. + z]),
            corners.map(|p| new_bark::regional_path_vertex(plot.lot.owner(), frame.snow_ground, p, grid)),
        );
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
    plots: &[Plot],
    claimed: &mut [bool],
) {
    if plots.is_empty() {
        return;
    }
    let parts = kit();
    let unit = Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height) / 8.;
    let posts: std::collections::HashMap<_, _> = plots.iter()
        .filter(|p| matches!(p.lot, Lot::Cedar))
        .map(|p| (p.at, mesh.footing_heights[p.index]))
        .collect();
    for plot in plots {
        let (width, depth) = plot.lot.size();
        let (w, _, n, _) = grid.bounds(plot.index % grid.width, plot.index / grid.width);
        let base = mesh.footing_heights[plot.index];
        let mid = Vec3::new(
            w + grid.tile_width * width as f32 * 0.5,
            base,
            n + grid.tile_height * depth as f32 * 0.5,
        );
        let center = plot.at.as_vec2() + bevy::math::Vec2::new(width as f32, depth as f32) * 0.5;
        let snow = crate::minnesota::frame_snow_cover(frame, plot.lot.owner(), center.to_array()) >= 0.5;
        let put = |out: &mut SurfaceMeshData, id: &str, at, rot| {
            housewares::place(out, &parts[id], at, unit, rot, false);
        };
        let out = &mut mesh.solid;
        match plot.lot {
            Lot::Crossing => {
                put(out, "TimberDeck", mid, Quat::IDENTITY);
                if snow {
                    put(out, "TimberRime", mid, Quat::IDENTITY);
                }
                for side in [-1., 1.] {
                    let at = mid + Vec3::Z * (42. * side * unit.z);
                    put(out, "Bow", at, Quat::IDENTITY);
                    if snow {
                        put(out, "BowSnow", at, Quat::IDENTITY);
                    }
                    let start = out.positions.len();
                    put(out, "BowGlass", at, Quat::IDENTITY);
                    let end = out.positions.len();
                    city_lights::mark_window(out, start..end, start, false);
                }
            }
            Lot::Return => {
                path(out, frame, grid, plot, base);
                let root = mid - Vec3::X * (4. * unit.x);
                put(out, "EasternReturn", root, Quat::IDENTITY);
                if snow {
                    put(out, "EasternReturnSnow", root, Quat::IDENTITY);
                }
            }
            Lot::Rock(owner, stone) => {
                let cell = [plot.index % grid.width, plot.index / grid.width];
                leech_erratic::stamp(out, frame, grid, cell, owner, plot.at.to_array(), &stone, base);
            }
            Lot::Cedar => {
                path(out, frame, grid, plot, base);
                put(out, "Cedar", mid, Quat::IDENTITY);
                let mut adjacent = 0;
                for d in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
                    if posts.get(&(plot.at + d * 2)).is_some_and(|h| (h - base).abs() < 0.001) {
                        let turn = Quat::from_rotation_y(-(d.y as f32).atan2(d.x as f32));
                        put(out, "Rails", mid, turn);
                        if snow {
                            put(out, "RailsSnow", mid, turn);
                        }
                        adjacent += 1;
                    }
                }
                if adjacent == 1 {
                    put(out, "GateMarker", mid, Quat::IDENTITY);
                }
                if snow {
                    put(out, "CedarSnow", mid, Quat::IDENTITY);
                }
            }
        }
        for i in plot.indices(grid.width) {
            claimed[i] = true;
            mesh.authored_cells[i] = Some(plot.lot.label());
        }
    }
}
