//! Complete route drawings for the farm railings, bridges and glacial rocks.
//! Reserve complete source plots before any generic fence can split them.
//! The short limestone crossing upstream has its own independent drawing.

use std::sync::OnceLock;

use bevy::math::{IVec2, Quat, Vec3};
use crystal_core::northstar::leech_erratic as rocks;
use crystal_core::northstar::trail_clues::{Clue, Site};
use crystal_core::northstar::trestles::{self, Span};
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors, housewares, new_bark};
use super::leech_erratic;
use crate::city_lights;
use crate::model_storage::{include_model, pieces};
use crate::profile::CellShape;

const FARM: &str = "MnR02C00R00";
pub(super) const FARM_CHANNEL: &str = "northstar/prairie-timber-channel";
const VALLEY: &str = "MnR03C00R00";
const UPPER: &str = "MnR03C00R01";
const BORDER: &str = "MnR20C01R00";

fn kit() -> &'static pieces::Collection {
    static KIT: OnceLock<pieces::Collection> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_furnishings/valley.glb"), 72_000)
            .expect("the valley joinery collection must contain valid geometry")
    })
}

fn trestle_kit() -> &'static pieces::Collection {
    static PARTS: OnceLock<pieces::Collection> = OnceLock::new();
    PARTS.get_or_init(|| {
        pieces::read(include_model!("models/northstar_furnishings/trestles.glb"), 145_000)
            .expect("the route trestles must contain complete deck and railing sections")
    })
}

fn trail_clue(out: &mut SurfaceMeshData, kind: Clue, mid: Vec3, unit: Vec3, snow: bool) {
    static PARTS: OnceLock<pieces::Collection> = OnceLock::new();
    let parts = PARTS.get_or_init(|| {
        pieces::read(include_model!("models/northstar_furnishings/trail-clues.glb"), 140_000)
            .expect("the trail clue collection must contain all eight landmarks")
    });
    let (key, drift) = match kind {
        Clue::Balance => ("Balance", Some("BalanceSnow")),
        Clue::Seam => ("Seam", Some("SeamSnow")),
        Clue::Cairn => ("Cairn", Some("CairnSnow")),
        Clue::Ring => ("Ring", Some("RingSnow")),
        Clue::Sapling => ("Sapling", Some("SaplingSnow")),
        Clue::Fir => ("Fir", Some("FirSnow")),
        Clue::Cones => ("Cones", None),
        Clue::Bandage => ("Bandage", None),
    };
    housewares::place(out, &parts[key], mid, unit, Quat::IDENTITY, false);
    if snow && let Some(cap) = drift {
        housewares::place(out, &parts[cap], mid, unit, Quat::IDENTITY, false);
    }
}

fn add_section(
    span: Span,
    column: i32,
    snow: bool,
    center: Vec3,
    unit: Vec3,
    out: &mut SurfaceMeshData,
) {
    let parts = trestle_kit();
    let mut place = |part: &str, drift: &str, x: f32, z: f32| {
        let at = center + Vec3::new(x, 0., z) * unit;
        housewares::place(out, &parts[part], at, unit, Quat::IDENTITY, false);
        if snow {
            housewares::place(out, &parts[drift], at, unit, Quat::IDENTITY, false);
        }
    };
    let (deck, frost, post, cap) = match span.map {
        UPPER => ("Valley", "ValleySnow", "ValleyEnd", "ValleyEndSnow"),
        "MnR06C00R01" => ("Pine", "PineSnow", "PineEnd", "PineEndSnow"),
        "MnR07C00R00" => ("Landing", "LandingSnow", "LandingEnd", "LandingEndSnow"),
        "MnR07C00R01" => ("Channel", "ChannelSnow", "LandingEnd", "LandingEndSnow"),
        "MnR09C00R00" => ("Mine", "MineSnow", "MineEnd", "MineEndSnow"),
        "MnR14C00R00" => ("Itasca", "ItascaSnow", "ItascaEnd", "ItascaEndSnow"),
        "MnR20C00R00" => ("Portage", "PortageSnow", "PortageEnd", "PortageEndSnow"),
        BORDER => ("Border", "BorderSnow", "BorderEnd", "BorderEndSnow"),
        _ => unreachable!("a single-bay model is required for {}", span.map),
    };
    place(deck, frost, 0., 0.);
    let half_depth = (span.depth * 4) as f32;
    let rail = half_depth - 6.16;
    // Only the two outermost bays have end posts. Derive them from the
    // source address so clipping a view cannot add posts in midstream.
    for (edge, side) in [(0, -1.), (span.sections - 1, 1.)] {
        if column != span.corner[0] + edge * 4 {
            continue;
        }
        if span.map == UPPER && edge == 0 {
            place("Socket", "SocketSnow", -17.8, -rail);
        } else {
            place(post, cap, 15.2 * side, -rail);
        }
        if span.map == UPPER {
            place("Turn", "TurnSnow", 17.9 * side, half_depth - 2.35);
        } else {
            place(post, cap, 15.2 * side, rail);
        }
    }
}

#[derive(Clone, Copy)]
enum Lot {
    Bridge(Span),
    FarmBridge,
    Return(&'static str),
    Cedar(&'static str),
    Rock(&'static str, leech_erratic::Erratic),
    Landmark(Site),
}

impl Lot {
    fn size(self) -> (usize, usize) {
        match self {
            Self::FarmBridge => (16, 12),
            // The lower valley arch spans four bays in a single piece.
            Self::Bridge(span) => {
                let bays = if span.map == VALLEY { span.sections as usize } else { 1 };
                (bays * 4, span.depth as usize)
            }
            Self::Return(BORDER) => (4, 2),
            Self::Return(_) => (2, 4),
            Self::Cedar(_) => (2, 2),
            Self::Rock(..) | Self::Landmark(_) => (4, 4),
        }
    }

    fn owner(self) -> &'static str {
        match self {
            Self::FarmBridge => FARM,
            Self::Bridge(span) => span.map,
            Self::Return(map) => map,
            Self::Cedar(map) => map,
            Self::Rock(map, _) => map,
            Self::Landmark(site) => site.map,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::FarmBridge => "northstar/prairie-timber-crossing",
            Self::Bridge(span) if span.map == VALLEY => "northstar/valley-tied-arch",
            Self::Bridge(_) => "northstar/trestle",
            Self::Return(BORDER) => "northstar/voyageurs-bank-rail",
            Self::Return(_) => "northstar/valley-bank-rail",
            Self::Cedar(FARM) => "northstar/prairie-split-rail",
            Self::Cedar(_) => "northstar/pine-split-rail",
            Self::Rock(..) => "northstar/trail-erratic",
            Self::Landmark(_) => "northstar/trail-clue",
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
            Self::FarmBridge => super::minnesota_route_art::crossing_source(p.x, p.y, s),
            Self::Rock(map, _) => rocks::trail(map, bank, p.to_array(), block, glyph).is_some(),
            Self::Landmark(site) => {
                Site::at(site.map, bank, p.to_array(), block, glyph) == Some(site)
            }
            Self::Cedar(map) if map != FARM => {
                trestles::pine_rail(map, bank, p.to_array(), block, glyph).is_some()
            }
            Self::Cedar(_) => {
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
            Self::Bridge(span) => {
                Span::on(span.map, bank).is_some() && span.matches(p.x, p.y, block, glyph)
            }
            Self::Return(map) => trestles::return_rail(map, bank, p.x, p.y, block, glyph),
        }
    }
}

pub(super) struct Plot {
    index: usize,
    at: IVec2,
    lot: Lot,
    water: Option<usize>,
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
    let relevant = |map: &str| {
        map.starts_with("MnR")
            || matches!(map, "MnTallTaleTrail" | "MnCedarHollow" | "MnBlueClayHollow")
    };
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
            // The front rail is also drawn with the field-fence glyph.
            // Reserve the entire crossing before considering those posts.
            FARM if at == IVec2::new(56, 44) => Lot::FarmBridge,
            FARM if t.source.tile_index == 0x0e => Lot::Cedar(FARM),
            map if map.starts_with("MnR06") && t.source.tile_index == 0x4a => {
                let s = &t.source;
                let Some(owner) = trestles::pine_rail(
                    map, &s.tileset_id, at.to_array(), s.metatile_id, s.tile_index,
                ) else {
                    continue;
                };
                Lot::Cedar(owner)
            }
            BORDER if t.source.subtile_row == 0 && t.source.subtile_column == 0
                && t.source.metatile_id == 0xba =>
            {
                Lot::Return(BORDER)
            }
            map @ (VALLEY | UPPER) if t.source.subtile_row == 0
                && matches!(t.source.metatile_id, 0x44 | 0x46) =>
            {
                Lot::Return(if map == VALLEY { VALLEY } else { UPPER })
            }
            map if t.source.subtile_column == 0 && t.source.subtile_row == 0
                && matches!(t.source.metatile_id, 0x82 | 0xd7) =>
            {
                let Some(span) = Span::on(map, &t.source.tileset_id) else { continue };
                if at.y != span.corner[1] || (map == VALLEY && at.x != span.corner[0]) {
                    continue;
                }
                Lot::Bridge(span)
            }
            map if t.source.subtile_column == 0 && t.source.subtile_row == 0 => {
                let s = &t.source;
                if let Some(site) = Site::at(
                    map, &s.tileset_id, at.to_array(), s.metatile_id, s.tile_index,
                ) {
                    Lot::Landmark(site)
                } else {
                    let Some(owner) = rocks::trail(
                        map, &s.tileset_id, at.to_array(), s.metatile_id, s.tile_index,
                    ) else { continue };
                    let Some(stone) = leech_erratic::Erratic::trail(owner, at.to_array()) else { continue };
                    Lot::Rock(owner, stone)
                }
            }
            _ => continue,
        };
        let (width, depth) = lot.size();
        if i % grid.width + width > grid.width || i / grid.width + depth > grid.height {
            continue;
        }
        let mut plot = Plot { index: i, at, lot, water: None };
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
        if matches!(lot, Lot::FarmBridge) {
            // A complete plank drawing alone cannot prove the water on a
            // cropped edge. Look up and down the ditch past both fascias.
            let row = i / grid.width;
            let column = i % grid.width;
            let same_map = |t: &VisualTile| frame.scenery_map_at(t.column, t.row) == FARM;
            if row > 1 && row + depth + 2 < grid.height
                && [row - 2, row + depth + 2].into_iter().all(|y| {
                    (6..10).all(|x| {
                        let t = cells[y * grid.width + column + x];
                        same_map(t) && crate::cave_water::standing_water_source(&t.source)
                    })
                })
            {
                plot.water = cells.iter().position(|t| {
                    same_map(t) && crate::cave_water::live_outdoor_water(t, FARM)
                });
            }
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
        let map = plot.lot.owner();
        let lawn = matches!(plot.lot, Lot::Landmark(site) if site.kind != Clue::Ring);
        let (v, colors) = if lawn {
            (-90_000., corners.map(|p| new_bark::regional_lawn_vertex(map, frame.snow_ground, p)))
        } else {
            (-110_000., corners.map(|p| new_bark::regional_path_vertex(map, frame.snow_ground, p, grid)))
        };
        append_quad_colors(
            mesh,
            [[w, base, n], [w, base, s], [e, base, s], [e, base, n]],
            [0., 1., 0.],
            corners.map(|[x, z]| [66_000. + x, v + z]),
            colors,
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
    let unit = housewares::unit(grid);
    let posts: std::collections::HashMap<_, _> = plots.iter()
        .filter(|p| matches!(p.lot, Lot::Cedar(_)))
        .map(|p| ((p.lot.owner(), p.at), mesh.footing_heights[p.index]))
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
            housewares::place(out, &kit()[id], at, unit, rot, false);
        };
        let out = &mut mesh.solid;
        match plot.lot {
            Lot::FarmBridge | Lot::Bridge(_) => {}
            Lot::Return(BORDER) => {
                path(out, frame, grid, plot, base);
                let center = mid - Vec3::Z * (1.84 * unit.z);
                let parts = trestle_kit();
                let mut rail = |name: &str, drift: &str, at| {
                    housewares::place(out, &parts[name], at, unit, Quat::IDENTITY, false);
                    if snow {
                        housewares::place(out, &parts[drift], at, unit, Quat::IDENTITY, false);
                    }
                };
                rail("BankReturn", "BankReturnSnow", center);
                if plot.at.x == 40 {
                    rail("BorderEnd", "BorderEndSnow", center - Vec3::X * (14.2 * unit.x));
                }
            }
            Lot::Return(_) => {
                path(out, frame, grid, plot, base);
                // The post is on the outer glyph of the blocked pair.
                let side = if plot.at.x.rem_euclid(4) == 0 { -1. } else { 1. };
                let root = mid + Vec3::X * (side * 4. * unit.x);
                put(out, "EasternReturn", root, Quat::IDENTITY);
                if snow {
                    put(out, "EasternReturnSnow", root, Quat::IDENTITY);
                }
            }
            Lot::Landmark(site) => {
                path(out, frame, grid, plot, base);
                trail_clue(out, site.kind, mid, unit, snow);
            }
            Lot::Rock(owner, stone) => {
                let cell = [plot.index % grid.width, plot.index / grid.width];
                leech_erratic::stamp(out, frame, grid, cell, owner, plot.at.to_array(), &stone, base);
            }
            Lot::Cedar(owner) => {
                path(out, frame, grid, plot, base);
                put(out, "Cedar", mid, Quat::IDENTITY);
                let mut adjacent = 0;
                for d in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
                    if posts
                        .get(&(owner, plot.at + d * 2))
                        .is_some_and(|h| (h - base).abs() < 0.001)
                    {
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
        for (j, i) in plot.indices(grid.width).enumerate() {
            claimed[i] = true;
            let owner = if plot.water.is_some() && (4..12).contains(&(j % width)) {
                FARM_CHANNEL
            } else {
                plot.lot.label()
            };
            mesh.authored_cells[i] = Some(owner);
        }
    }
}

/// Lay the spans after terrace and shoreline fitting. Shaping each vertex
/// against the shore independently used to bend the downstream handrail
/// toward the water and shear the caps of the landing posts.
pub(super) fn finish_decks(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
    plots: &[Plot],
) {
    let unit = housewares::unit(grid);
    for plot in plots {
        if !matches!(plot.lot, Lot::Bridge(_) | Lot::FarmBridge) {
            continue;
        }
        let (width, depth) = plot.lot.size();
        let column = plot.index % grid.width;
        let (west, _, north, _) = grid.bounds(column, plot.index / grid.width);
        let mid = Vec3::new(
            west + grid.tile_width * width as f32 * 0.5,
            0.,
            north + grid.tile_height * depth as f32 * 0.5,
        );
        let center = [
            plot.at.x as f32 + width as f32 * 0.5,
            plot.at.y as f32 + depth as f32 * 0.5,
        ];
        let snow = crate::minnesota::frame_snow_cover(frame, plot.lot.owner(), center) >= 0.5;
        let out = &mut mesh.solid;
        let first = out.positions.len();
        let Lot::Bridge(span) = plot.lot else {
            // Both banks of the farm ditch descend under the rails.
            // Let the center of the walk set the entire plank's height.
            super::minnesota_route_art::timber_crossing(
                out, west, north, grid.tile_width.min(grid.tile_height), snow,
            );
            super::public_piers::fit_deck(mesh, grid, first, plot.index, [width, depth], true);
            if let Some(donor) = plot.water {
                super::minnesota_route_art::farm_channel(mesh, grid, plot.index, donor);
            }
            continue;
        };
        if span.map == VALLEY {
            let put = |out: &mut SurfaceMeshData, id: &str, at, rot| {
                housewares::place(out, &kit()[id], at, unit, rot, false);
            };
            put(out, "TimberDeck", mid, Quat::IDENTITY);
            // The arch already has stone pillars with lamps. The eastern
            // bank guard meets the outside of the southeast pillar.
            let pier = mid + Vec3::new(68.7, 0., 45.65) * unit;
            let parts = trestle_kit();
            housewares::place(out, &parts["Turn"], pier, unit, Quat::IDENTITY, false);
            if snow {
                housewares::place(out, &parts["TurnSnow"], pier, unit, Quat::IDENTITY, false);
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
        } else {
            add_section(span, plot.at.x, snow, mid, unit, out);
        }
        // The Headwaters sheets drop from the deck to a recessed wet
        // fascia. Keep the stone courses on the other bridges.
        // Fit one complete timber bent per exposed 32px bay.
        if matches!(span.map, VALLEY | UPPER | "MnR06C00R01" | "MnR07C00R00" | "MnR07C00R01") {
            let sill = &trestle_kit()["BracedSill"];
            let half = depth as f32 * 4.;
            for bay in 0..width / 4 {
                let x = bay as f32 * 32. + 16. - width as f32 * 4.;
                for (z, turn) in [
                    (half, Quat::IDENTITY),
                    (-half, Quat::from_rotation_y(std::f32::consts::PI)),
                ] {
                    let foot = mid + Vec3::new(x, 0., z) * unit;
                    housewares::place(out, sill, foot, unit, turn, false);
                }
            }
        }
        let same = |i: usize| mesh.authored_cells[i] == Some(plot.lot.label());
        let left = usize::from(column > 0 && plot.at.x > span.corner[0] && same(plot.index - 1));
        let right = usize::from(
            column + width < grid.width
                && plot.at.x + (width as i32) < span.corner[0] + span.sections * 4
                && same(plot.index + width),
        );
        super::public_piers::fit_deck(
            mesh, grid, first, plot.index - left, [width + left + right, depth], true,
        );
    }
}
