//! Trace inhabited squares, including alcoves cut into the old shadow band.
//! A missing neighbour in a streaming window is never a new exterior wall.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame, timber};

use super::windows;
use crate::mesh::housewares::{self, Suite};
use crate::mesh::northstar_walls::wall_range;
use crate::mesh::{GridGeometry, TerrainMeshData};

struct Finish {
    panel: &'static str,
    low: &'static str,
    post: &'static str,
    corner: &'static str,
    sill: &'static str,
}

fn finish(map: &str, bank: &str) -> Finish {
    if bank.starts_with("mn_home_traditional_")
        || ["MnBemidji", "MnBoundary", "MnGrandRapids", "MnGunflint", "MnEly", "MnIron"]
            .iter().any(|prefix| map.starts_with(prefix))
    {
        Finish { panel: "Pine", low: "PineReturn", post: "PinePost", corner: "PineCorner", sill: "PineSill" }
    } else if bank.starts_with("mn_shop_") || bank == "mn_echo_survey"
        || ["MnDuluth", "MnDetroitLakes", "MnGrandMarais", "MnLake", "MnNorthShore"]
            .iter().any(|prefix| map.starts_with(prefix))
    {
        Finish { panel: "Lake", low: "LakeReturn", post: "LakePost", corner: "LakeCorner", sill: "LakeSill" }
    } else {
        Finish { panel: "Craft", low: "CraftReturn", post: "CraftPost", corner: "CraftCorner", sill: "CraftSill" }
    }
}

fn side_window(map: &str, west: bool) -> Option<windows::Opening> {
    let pair = if map.starts_with("MnDuluth") {
        ["liftView2x0", "liftView2x2"]
    } else if map.starts_with("MnMinneapolis") || map.starts_with("MnStPaul") {
        ["cityView2x0", "cityView2x1"]
    } else if ["Lake", "Shore", "Marais", "Harbor", "Winona", "River"]
        .iter()
        .any(|place| map.contains(place))
    {
        ["lakeView2x0", "lakeView2x1"]
    } else {
        ["woodView2x0", "woodView2x1"]
    };
    windows::assemble(timber::Pane { view: pair[usize::from(west)], width: 2, column: 0 })
}

pub(in crate::mesh) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) -> bool {
    let Some(size) = frame.source_map_size_core_tiles else { return false };
    if !frame.map_id.starts_with("Mn") || grid.width < 2 || grid.height < 2
        || mesh.authored_cells.contains(&Some("northstar/room-relief"))
    {
        return false;
    }
    let laboratory = frame.map_id.as_ref() == "MnWinonaFieldStation"
        && matches!(size.to_array(), [10, 12] | [18, 12])
        && mesh.authored_cells.contains(&Some("northstar/winona-lake-window"));
    let bank = if laboratory {
        "mn_echo_survey"
    } else {
        let Some(bank) = cells.iter().find_map(|tile| {
            let s = &tile.source;
            let bank = s.tileset_id.as_ref();
            ((bank.starts_with("mn_home_") || bank.starts_with("mn_shop_"))
                && (timber::open(s.tile_index) || timber::outside(s.tile_index))).then_some(bank)
        }) else { return false };
        bank
    };
    let trim = finish(&frame.map_id, bank);
    let scale = housewares::unit(grid);
    // Use absolute source coordinates to keep seams and post spacing stable.
    // Some retail sheets leave their all-zero outer blocks undrawn.
    let exterior = |p: IVec2| -> Option<bool> {
        if p.x < 0 || p.y < 0 || p.x >= size.x as i32 || p.y >= size.y as i32 {
            return Some(true);
        }
        let origin = p * 2 - frame.grid_origin;
        let x = usize::try_from(origin.x).ok()?;
        let z = usize::try_from(origin.y).ok()?;
        if x + 1 >= grid.width || z + 1 >= grid.height {
            return None;
        }
        let first = z * grid.width + x;
        // The two-row apron along the survey annex is outside its usable
        // floor. Continue the return at the seam of the two rooms.
        if laboratory {
            return Some(p.x >= 10 && p.y >= 10);
        }
        let id = cells.get(first)?.source.metatile_id;
        if id == u16::MAX {
            return None;
        }
        let mut void = None;
        for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let s = &cells.get(first + dz * grid.width + dx)?.source;
            if s.tileset_id.as_ref() != bank || s.metatile_id != id
                || s.subtile_column != (p.x % 2 * 2) as u8 + dx as u8
                || s.subtile_row != (p.y % 2 * 2) as u8 + dz as u8
            {
                return None;
            }
            let dark = timber::outside(s.tile_index)
                || (bank.starts_with("mn_shop_") && id == 0 && s.tile_index == 0);
            if void.replace(dark).is_some_and(|other| other != dark) {
                return None;
            }
        }
        void
    };
    let start = mesh.solid.positions.len();
    let side_views = [side_window(&frame.map_id, true), side_window(&frame.map_id, false)];
    let place = |mesh: &mut TerrainMeshData, suite: Suite, name: &str, at: Vec3, yaw: f32| {
        suite.attach(&mut mesh.solid, name, at, scale, Quat::from_rotation_y(yaw));
    };
    for z in (frame.grid_origin.y.rem_euclid(2) as usize..grid.height - 1).step_by(2) {
        for x in (frame.grid_origin.x.rem_euclid(2) as usize..grid.width - 1).step_by(2) {
            let p = (frame.grid_origin + IVec2::new(x as i32, z as i32)) / 2;
            if exterior(p) != Some(false) || frame.boundary_warps.contains(&p) {
                continue;
            }
            let (left, mid_x, top, mid_z) = grid.bounds(x, z);
            let north = exterior(p - IVec2::Y) == Some(true);
            if north {
                let first = mesh.solid.positions.len();
                place(mesh, Suite::Panelling, trim.panel, Vec3::new(mid_x, 0., top), 0.);
                if p.x % 2 == 1 && exterior(p - IVec2::X) == Some(false)
                    && exterior(p - IVec2::ONE) == Some(true)
                {
                    place(mesh, Suite::Panelling, trim.post, Vec3::new(left, 0., top), 0.);
                }
                wall_range(mesh, first, [0., 1., top]);
            }
            for (direction, angle, view) in [(-1, FRAC_PI_2, side_views[0]), (1, -FRAC_PI_2, side_views[1])] {
                let offset = IVec2::X * direction;
                let side = p + offset;
                if exterior(side) != Some(true) {
                    continue;
                }
                let dx = direction as f32;
                let edge = mid_x + dx * grid.tile_width;
                let center = Vec3::new(edge, 0., mid_z);
                let first = mesh.solid.positions.len();
                let apron = exterior(side - IVec2::Y) == Some(false);
                // A house can have up to two squares of unpainted border.
                // Follow the actual facade, keeping internal recesses solid.
                let outer = p.x == 0 || p.x + 1 == size.x as i32
                    || (bank.starts_with("mn_home_")
                        && (if direction < 0 { p.x <= 2 } else { p.x + 3 >= size.x as i32 })
                        && exterior(side + offset) == Some(true));
                // Both halves must be consecutive full-height exterior
                // panels. Reserve solid backing for the range and keepsakes.
                let half = (p.y - 3).rem_euclid(6);
                let a = p - IVec2::Y * half;
                let opening = view.filter(|_| {
                    outer && half <= 1 && !laboratory && frame.map_id.as_ref() != "MnRyansHouse"
                        && !(frame.map_id.as_ref() == "MnNorthShoreSmokehouse" && direction < 0)
                        && exterior(a + offset - IVec2::Y) == Some(true)
                        && [a, a + IVec2::Y].into_iter().all(|q| {
                            if exterior(q) != Some(false) || exterior(q + offset) != Some(true)
                                || frame.boundary_warps.contains(&q)
                            {
                                return false;
                            }
                            let at = q * 2 - frame.grid_origin;
                            let tile = cells[at.y as usize * grid.width + at.x as usize].source.tile_index;
                            !matches!(timber::section(tile),
                                Some((timber::Fixture::Kitchen | timber::Fixture::Hearth, _, _)))
                                && !timber::drawing(tile).is_some_and(|d| {
                                    d.name == "books" || d.mount == timber::Mount::Stock
                                })
                        })
                });
                if let Some(window) = opening {
                    if half == 1 {
                        continue;
                    }
                    let turn = Quat::from_rotation_y(angle);
                    let at = center + Vec3::Z * grid.tile_height - turn * Vec3::Z * (1.85 * scale.z);
                    window.place(&mut mesh.solid, at, scale * Vec3::new(1., 1., 0.27), turn);
                } else {
                    let panel = if apron { trim.low } else { trim.panel };
                    place(mesh, Suite::Panelling, panel, center, angle);
                }
                if !apron && opening.is_none() && outer {
                    let mark = if frame.map_id.as_ref() == "MnRyansHouse" {
                        match (p.x, p.y, direction) {
                            (0, 3, -1) => Some("Postcards"),
                            (9, 4, 1) => Some("Compass"),
                            _ => None,
                        }
                    } else if bank.starts_with("mn_shop_") && p.y % 4 == 2 {
                        let city = frame.map_id.starts_with("MnStPaul")
                            || frame.map_id.starts_with("MnMinneapolis");
                        Some(match (direction, p.y / 4 % 2, city) {
                            (-1, 0, false) => "Samples",
                            (1, 0, false) => "Compass",
                            (-1, 0, true) | (1, _, _) => "Pennant",
                            _ => "Postcards",
                        })
                    } else if p.y == 6 && !laboratory {
                        Some(if direction < 0 { "Postcards" } else { "Compass" })
                    } else {
                        None
                    };
                    if let Some(name) = mark {
                        place(mesh, Suite::ShopMarks, name, center, angle);
                    }
                }
                if north && exterior(side - IVec2::Y) == Some(true) {
                    let at = Vec3::new(edge + dx * scale.x * 1.96, 0., top - scale.z * 1.96);
                    place(mesh, Suite::Panelling, trim.corner, at, 0.);
                } else if p.y % 2 == 1 && exterior(side - IVec2::Y) == Some(true) {
                    place(mesh, Suite::Panelling, trim.post, Vec3::new(edge, 0., top), angle);
                }
                wall_range(mesh, first, [-dx, 0., -dx * edge]);
            }
            if exterior(p + IVec2::Y) == Some(true) {
                let at = Vec3::new(mid_x, 0., mid_z + grid.tile_height);
                place(mesh, Suite::Panelling, trim.sill, at, PI);
                if p.y + 1 == size.y as i32
                    && !frame.boundary_warps.contains(&(p - IVec2::Y))
                {
                    let first = mesh.solid.positions.len();
                    place(mesh, Suite::Panelling, trim.panel, at, PI);
                    if p.x % 2 == 1 {
                        place(mesh, Suite::Panelling, trim.post, Vec3::new(left, 0., at.z), PI);
                    }
                    wall_range(mesh, first, [0., -1., -at.z]);
                }
            }
        }
    }
    mesh.solid.positions.len() != start
}
