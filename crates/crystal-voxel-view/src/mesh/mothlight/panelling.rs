//! Trace inhabited squares, including alcoves cut into the old shadow band.
//! A missing neighbour in a streaming window is never a new exterior wall.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame, timber};

use crate::mesh::housewares::{self, Suite};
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
    let out = &mut mesh.solid;
    let start = out.positions.len();
    let mut place = |suite: Suite, name: &str, at: Vec3, yaw: f32| {
        let first = out.positions.len();
        if suite.attach(out, name, at, scale, Quat::from_rotation_y(yaw))
            && name != trim.sill
        {
            out.cutaway_ranges.push(first..out.positions.len());
        }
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
                place(Suite::Panelling, trim.panel, Vec3::new(mid_x, 0., top), 0.);
                if p.x % 2 == 1 && exterior(p - IVec2::X) == Some(false)
                    && exterior(p - IVec2::ONE) == Some(true)
                {
                    place(Suite::Panelling, trim.post, Vec3::new(left, 0., top), 0.);
                }
            }
            for (direction, angle) in [(-1, FRAC_PI_2), (1, -FRAC_PI_2)] {
                let side = p + IVec2::X * direction;
                if exterior(side) != Some(true) {
                    continue;
                }
                let dx = direction as f32;
                let edge = mid_x + dx * grid.tile_width;
                // A full-height wall across the apron of an alcove masks
                // its innermost shelf from the high camera.
                let apron = exterior(side - IVec2::Y) == Some(false);
                let panel = if apron { trim.low } else { trim.panel };
                let center = Vec3::new(edge, 0., mid_z);
                place(Suite::Panelling, panel, center, angle);
                // Keep the keepsakes on the panel they belong to so that
                // the wall and its frame cut away together as the camera orbits.
                if !apron && frame.map_id.as_ref() == "MnRyansHouse" {
                    match (p.x, p.y, direction) {
                        (0, 3, -1) => place(Suite::ShopMarks, "Postcards", center, angle),
                        (9, 4, 1) => place(Suite::ShopMarks, "Compass", center, angle),
                        _ => {}
                    }
                }
                if !apron && bank.starts_with("mn_shop_") && p.y % 4 == 2
                    && (p.x == 0 || p.x + 1 == size.x as i32)
                {
                    let city = frame.map_id.starts_with("MnStPaul")
                        || frame.map_id.starts_with("MnMinneapolis");
                    let name = match (direction, p.y / 4 % 2, city) {
                        (-1, 0, false) => "Samples",
                        (1, 0, false) => "Compass",
                        (-1, 0, true) | (1, _, _) => "Pennant",
                        _ => "Postcards",
                    };
                    place(Suite::ShopMarks, name, center, angle);
                }
                if north && exterior(side - IVec2::Y) == Some(true) {
                    let at = Vec3::new(edge + dx * scale.x * 1.96, 0., top - scale.z * 1.96);
                    place(Suite::Panelling, trim.corner, at, 0.);
                } else if p.y % 2 == 1 && exterior(side - IVec2::Y) == Some(true) {
                    place(Suite::Panelling, trim.post, Vec3::new(edge, 0., top), angle);
                }
            }
            if exterior(p + IVec2::Y) == Some(true) {
                place(Suite::Panelling, trim.sill, Vec3::new(mid_x, 0., mid_z + grid.tile_height), PI);
            }
        }
    }
    out.positions.len() != start
}
