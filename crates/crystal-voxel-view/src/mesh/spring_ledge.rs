//! Place the low deposits on the same water that surrounds them, with
//! the camp raised to match the adjacent walking lane.
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};
use crystal_render_api::minnesota_places::spring::Detail;

use super::{GridGeometry, TerrainMeshData, VisualTile, VisualWorldFrame};
use crate::cave::CAVE_SHELF_HEIGHT;
use crate::model_storage::{include_model, pieces};
use crate::profile::SOURCE_TILE_HEIGHT;

pub(in crate::mesh) fn fit(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    pools: &mut [Option<usize>],
) {
    static SHELF: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    let map = frame.map_id.as_ref();
    if !matches!(map, "MnR12Cave1F" | "MnR20Cave1F") {
        return;
    }
    let Some(parts) = SHELF.get_or_init(|| {
        pieces::read(include_model!("models/northstar_geology/spring_ledge.glb"), 14_000)
    }) else {
        return;
    };
    let scale = Vec3::new(g.tile_width, g.tile_height, g.tile_height) / SOURCE_TILE_HEIGHT;
    for (i, tile) in cells.iter().enumerate() {
        let s = &tile.source;
        if s.subtile_column != 0 || s.subtile_row != 0 || s.tileset_id.as_ref() != "cave" {
            continue;
        }
        let Some(detail) = Detail::at(map, s.metatile_id) else { continue };
        let (col, row) = (i % g.width, i / g.width);
        let depth = detail.glyphs().len() / 4;
        if col + 4 > g.width || row + depth > g.height {
            continue;
        }
        let indices = || (0..depth * 4).map(|n| i + n % 4 + n / 4 * g.width);
        if !indices().enumerate().all(|(n, at)| {
            let sample = &cells[at].source;
            sample.tileset_id == s.tileset_id
                && sample.metatile_id == s.metatile_id
                && usize::from(sample.subtile_column) == n % 4
                && usize::from(sample.subtile_row) == n / 4
                && sample.tile_index == detail.glyphs()[n]
        }) {
            continue;
        }
        let (name, height) = match detail {
            Detail::Quartz => ("SpringQuartz", 0.),
            Detail::Amethyst => ("RainyVein", 0.),
            Detail::Bench => ("RestBench", CAVE_SHELF_HEIGHT),
        };
        let Some(piece) = parts.get(name) else { continue };
        // Use a neighbouring animated donor only where the water actually
        // meets this island. The northern outcrop can also sit on dry rock.
        if detail != Detail::Bench {
            let water = indices().find_map(|at| {
                [
                    at.checked_sub(g.width),
                    (at % g.width > 0).then(|| at - 1),
                    (at % g.width + 1 < g.width).then_some(at + 1),
                    (at + g.width < cells.len()).then_some(at + g.width),
                ]
                .into_iter()
                .flatten()
                .find_map(|next| pools[next])
            });
            if let Some(donor) = water {
                for at in indices() {
                    pools[at] = Some(donor);
                    mesh.authored_cells[at] = Some("cave:spring-rock");
                }
            }
        }
        let (w, _, n, _) = g.bounds(col, row);
        let root = Vec3::new(
            w + 2. * g.tile_width,
            height * scale.y,
            n + depth as f32 * 0.5 * g.tile_height,
        );
        let angle = if detail == Detail::Bench {
            0.
        } else {
            let x = col as i32 + frame.grid_origin.x;
            let z = row as i32 + frame.grid_origin.y;
            ((x / 4 + 3 * (z / 4)).rem_euclid(4) as f32) * std::f32::consts::FRAC_PI_2
        };
        piece.append_finished(&mut mesh.solid, root, scale, Quat::from_rotation_y(angle),
            |_, normal, color, _, finish| (color * (0.76 + 0.34 * normal.y), finish));
    }
}
