//! Returns follow the station's shadow blocks. A missing part of a
//! streaming frame never closes the track or adds a wall on the platform.
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::OnceLock;

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::station_hall::Station;
use crystal_render_api::{VisualTile, VisualWorldFrame, timber};

use crate::mesh::{GridGeometry, TerrainMeshData, housewares};
use crate::model_storage::{include_model, pieces};

struct Panels {
    tunnel: pieces::Piece,
    glazing: pieces::Piece,
    coping: pieces::Piece,
    porch: pieces::Piece,
    lamp: pieces::Piece,
}

fn panels() -> Option<&'static Panels> {
    static PARTS: OnceLock<Option<Panels>> = OnceLock::new();
    PARTS.get_or_init(|| {
        let mut kit = pieces::read(include_model!("models/northstar_rail/headhouse.glb"), 135_000)?;
        Some(Panels {
            tunnel: kit.remove("Tunnel")?,
            glazing: kit.remove("Glass")?,
            coping: kit.remove("Return")?,
            porch: kit.remove("Porch")?,
            lamp: kit.remove("Sidelight")?,
        })
    }).as_ref()
}

#[derive(PartialEq)]
enum Plot {
    Shadow,
    Hall,
    Track,
    Threshold,
}

pub(in crate::mesh) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> bool {
    let Some(stop) = Station::named(&frame.map_id) else { return false };
    let Some(size) = frame.source_map_size_core_tiles else { return false };
    let [w, h] = stop.size();
    if [size.x as i32 * 2, size.y as i32 * 2] != [w, h] || cells.len() != g.width * g.height {
        return false;
    }
    let Some(kit) = panels() else { return false };
    let plot = |p: IVec2| -> Option<Plot> {
        if p.x < 0 || p.x >= w / 4 || p.y < 2 || p.y >= h / 4 {
            return None;
        }
        let root = p * 4 - frame.grid_origin;
        let x = usize::try_from(root.x).ok()?;
        let y = usize::try_from(root.y).ok()?;
        if x + 4 > g.width || y + 4 > g.height {
            return None;
        }
        let first = y * g.width + x;
        let cell = &cells[first].source;
        let shadow = cell.metatile_id == 0x0f && timber::bay(cell.tile_index).is_none();
        let mut threshold = true;
        for j in 0..16 {
            let s = &cells[first + j / 4 * g.width + j % 4].source;
            if s.tileset_id.as_ref() != "train_station"
                || usize::from(s.subtile_column) != j % 4
                || usize::from(s.subtile_row) != j / 4
            {
                return None;
            }
            if shadow && (s.metatile_id != 0x0f || s.tile_index != 0x31) {
                return None;
            }
            if j >= 8 {
                threshold &= s.tile_index == if j < 12 { 0x0e } else { 0x1e };
            }
        }
        if shadow {
            Some(Plot::Shadow)
        } else if p.y == h / 4 - 1 && threshold {
            Some(Plot::Threshold)
        } else if p.y == 2 {
            (cell.metatile_id == 0x14).then_some(Plot::Track)
        } else {
            Some(Plot::Hall)
        }
    };
    let scale = housewares::unit(g);
    let start = mesh.solid.positions.len();
    let mut install = |piece: &pieces::Piece, center: Vec3, yaw: f32| {
        let out = &mut mesh.solid;
        let first = out.positions.len();
        housewares::place(out, piece, center, scale, Quat::from_rotation_y(yaw), false);
        out.cutaway_ranges.push(first..out.positions.len());
    };
    for row in 2..h / 4 {
        for column in 0..w / 4 {
            let p = IVec2::new(column, row);
            let Some(kind) = plot(p) else { continue };
            if kind == Plot::Shadow {
                continue;
            }
            let local = p * 4 - frame.grid_origin;
            let (west, _, north, _) = g.bounds(local.x as usize, local.y as usize);
            let center = Vec3::new(west + 2. * g.tile_width, 0., north + 2. * g.tile_height);
            for s in [-1, 1] {
                if plot(p + IVec2::X * s) != Some(Plot::Shadow) {
                    continue;
                }
                let dx = Vec3::X * scale.x * s as f32;
                let edge = center + dx * 16.;
                let angle = -(s as f32) * FRAC_PI_2;
                let piece = match kind {
                    Plot::Track => &kit.tunnel,
                    Plot::Threshold => {
                        install(&kit.lamp, edge + dx * 3.25 + Vec3::Z * scale.z * 12., 0.);
                        &kit.porch
                    }
                    _ => &kit.glazing,
                };
                install(piece, edge, angle);
            }
            if kind == Plot::Hall && plot(p + IVec2::Y) == Some(Plot::Shadow) {
                install(&kit.coping, center + Vec3::Z * scale.z * 16., PI);
            }
            if kind == Plot::Hall && plot(p - IVec2::Y) == Some(Plot::Shadow) {
                install(&kit.glazing, center - Vec3::Z * scale.z * 16., 0.);
            }
        }
    }
    mesh.solid.positions.len() > start
}
