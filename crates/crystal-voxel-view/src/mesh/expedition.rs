//! Minnesota expedition fixtures. Replace only complete, blocked drawings.
//! The map's scripts, support heights and live tile atlas remain authoritative.

use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use self::model::{Finish, Model, Paint};
use super::{GridGeometry, TerrainMeshData, append_quad, append_solid_quad};
use crate::minnesota::fixtures;
use crate::profile::CellShape;

mod archives;
mod chambers;
mod field;
mod harbor;
mod league;
mod mill;
mod model;
#[cfg(test)]
mod tests;
mod wilds;

#[derive(Clone, Copy)]
struct Site<'a> {
    atlas: &'a str,
    id: u16,
    glyph: u16,
    q: u8,
    x: i32,
    z: i32,
}

fn sheet(map: &str) -> Option<&'static str> {
    Some(match map {
        "MnBrainerdRangerStation" => "mn_echo_ranger",
        "MnBoundaryWatersSurveyShelter" => "mn_echo_shelter",
        "MnRochesterFossilLab" => "mn_echo_fossil",
        "MnGrandMaraisFieldStation" => "mn_echo_marais",
        "MnDuluthHarborWorkshop" => "mn_echo_harbor",
        "MnR01Farmhouse" => "mn_echo_farm",
        "MnGrandRapidsSurveyDepot" => "mn_echo_depot",
        "MnGrandRapids" => mill::ATLAS,
        "MnLeagueLobby" => "mn_echo_league",
        "MnLeagueChampion" => "mn_echo_champion",
        "MnLeagueHallOfFame" => "mn_ely_register",
        "MnLeagueRoom1" => "mn_ely_prairie",
        "MnLeagueRoom2" => "mn_ely_timber",
        "MnLeagueRoom3" => "mn_ely_search",
        "MnLeagueRoom4" => "mn_ely_portage",
        _ => return None,
    })
}

fn sculpt(model: &mut Model, site: Site) {
    if archives::drawing(site).is_some() {
        archives::build(model, site);
        return;
    }
    match site.atlas {
        mill::ATLAS => mill::build(model, site),
        "mn_echo_ranger" | "mn_echo_shelter" | "mn_echo_marais" | "mn_echo_fossil" => {
            field::build(model, site)
        }
        "mn_echo_harbor" | "mn_echo_farm" | "mn_echo_depot" => harbor::build(model, site),
        "mn_echo_champion" | "mn_echo_league" | "mn_ely_register" => league::build(model, site),
        "mn_ely_prairie" | "mn_ely_timber" | "mn_ely_search" | "mn_ely_portage"
            if site.id >= 0x40 =>
        {
            chambers::build(model, site)
        }
        _ => {}
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    let Some(atlas) = sheet(&frame.map_id).or_else(|| {
        frame
            .source_regions
            .iter()
            .any(|region| region.map_id.as_ref() == "MnGrandRapids")
            .then_some(mill::ATLAS)
    }) else {
        return;
    };
    let mut model = Model::default();
    for (index, tile) in cells.iter().enumerate() {
        let source = &tile.source;
        let x = index % grid.width;
        let z = index / grid.width;
        if source.tileset_id.as_ref() != atlas
            || !matches!(source.subtile_column, 0 | 2)
            || !matches!(source.subtile_row, 0 | 2)
            || x + 1 >= grid.width
            || z + 1 >= grid.height
        {
            continue;
        }
        let origin = if atlas == mill::ATLAS {
            if frame.source_map_at(tile.column, tile.row) != "MnGrandRapids" {
                continue;
            }
            frame.source_grid_origin_at(tile.column, tile.row)
        } else {
            frame.grid_origin
        };
        let local = origin + IVec2::new(x as i32, z as i32);
        if local.x < 0 || local.y < 0 || local.x % 2 != 0 || local.y % 2 != 0 {
            continue;
        }
        let site = Site {
            atlas,
            id: source.metatile_id,
            glyph: source.tile_index,
            q: source.subtile_column / 2 + 2 * (source.subtile_row / 2),
            x: local.x / 2,
            z: local.y / 2,
        };
        // Wilds splits several drawings into new block numbers. Keep the
        // current UVs but look up the furniture shape under its original ID.
        let site = wilds::original(site);
        let archive = archives::drawing(site);
        let footprint = [index, index + 1, index + grid.width, index + grid.width + 1];
        let renovated = match atlas {
            "mn_echo_league" => site.id >= 0x49,
            "mn_echo_champion" => site.id >= 0x4a,
            _ => atlas.starts_with("mn_ely_"),
        };
        if !footprint.iter().enumerate().all(|(i, &j)| {
            let part = &cells[j].source;
            !reserved[j]
                && !claimed[j]
                && mesh.authored_cells[j].is_none()
                && part.tileset_id == source.tileset_id
                && part.metatile_id == source.metatile_id
                && part.subtile_column == source.subtile_column + (i % 2) as u8
                && part.subtile_row == source.subtile_row + (i / 2) as u8
                && (!renovated || source.tile_index.checked_add(i as u16) == Some(part.tile_index))
                && match archive {
                    Some(_) if site.id != part.metatile_id => true,
                    Some(glyphs) => part.tile_index == glyphs[i],
                    None if site.id != part.metatile_id => {
                        let mut original = part.clone();
                        original.metatile_id = site.id;
                        matches!(
                            fixtures::shape(&original),
                            Some(CellShape::RaisedTop { .. })
                        )
                    }
                    None => matches!(fixtures::shape(part), Some(CellShape::RaisedTop { .. })),
                }
        }) {
            continue;
        }
        model.faces.clear();
        sculpt(&mut model, site);
        if model.faces.is_empty() {
            continue;
        }
        for j in footprint {
            claimed[j] = true;
            mesh.authored_cells[j] = Some("northstar/expedition");
        }
        place(&model, mesh, grid, x, z, site);
    }
}

fn place(
    model: &Model,
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    x: usize,
    z: usize,
    site: Site,
) {
    let (west, _, north, _) = grid.bounds(x, z);
    let origin = Vec3::new(west, 0., north);
    let scale = Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height) / 8.;
    let point = |p: [f32; 3]| (origin + Vec3::from_array(p) * scale).to_array();
    // Under the feet of the furniture, keep an uninterrupted floor even when
    // the camera fades an occluder. Shallow boards anchor the piece in shadow.
    let oak = match site.atlas {
        "mn_echo_fossil" | "mn_echo_marais" => [0.21, 0.32, 0.34],
        "mn_echo_champion" | "mn_echo_league" | "mn_ely_register" => [0.16, 0.12, 0.15],
        mill::ATLAS => [0.42, 0.27, 0.16],
        _ => [0.29, 0.145, 0.074],
    };
    for i in 0..4 {
        let a = i as f32 * 4.;
        let b = a + 4.;
        let shade = if i % 2 == 0 { 1. } else { 0.86 };
        append_solid_quad(
            &mut mesh.solid,
            [[0., 0., a], [0., 0., b], [16., 0., b], [16., 0., a]].map(point),
            [0., 1., 0.],
            [oak[0] * shade, oak[1] * shade, oak[2] * shade, 1.],
        );
    }
    let solid = mesh.solid.positions.len();
    let ink = mesh.textured.positions.len();
    let mut tall = false;
    for face in &model.faces {
        let vertices = face.points.map(point);
        let [a, b, c, _] = vertices.map(Vec3::from_array);
        let normal = (b - a).cross(c - a).normalize().to_array();
        tall |= face.points.iter().any(|p| p[1] > 13.);
        match face.finish {
            Finish::Pigment([r, g, b]) => {
                append_solid_quad(&mut mesh.solid, vertices, normal, [r, g, b, 1.])
            }
            Finish::Drawing([left, top, right, bottom]) => {
                let i = usize::from(left >= 8.);
                let j = usize::from(top >= 8.);
                let (u0, u1, v0, v1) = grid.uv(x + i, z + j);
                let u = |t: f32| u0 + (u1 - u0) * (t / 8. - i as f32);
                let v = |t: f32| v0 + (v1 - v0) * (t / 8. - j as f32);
                let uv = [
                    [u(left), v(top)],
                    [u(left), v(bottom)],
                    [u(right), v(bottom)],
                    [u(right), v(top)],
                ];
                append_quad(&mut mesh.textured, vertices, normal, uv, [1.; 4]);
            }
        }
    }
    if tall {
        let span = solid..mesh.solid.positions.len();
        if !span.is_empty() {
            mesh.solid.cutaway_ranges.push(span.clone());
            mesh.depth_coverage_solid_ranges.push(span);
        }
        if ink < mesh.textured.positions.len() {
            mesh.textured
                .cutaway_ranges
                .push(ink..mesh.textured.positions.len());
        }
    }
}
