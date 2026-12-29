//! The 64px wall drawing stands on its last row. A canopy rooted at
//! the start of the drawing would sit an entire wall behind the train.
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};
use crystal_render_api::station_hall::{self, Station, rear};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData, housewares};
use crate::model_storage::{include_model, pieces};

fn part(name: &str) -> Option<&'static pieces::Piece> {
    static PARTS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    PARTS.get_or_init(|| {
        pieces::read(include_model!("models/northstar_rail/canopies.glb"), 240_000)
    }).as_ref()?.get(name)
}

pub(in crate::mesh) fn masonry(
    out: &mut SurfaceMeshData,
    g: &GridGeometry,
    map: &str,
    block: u16,
    [west, east, _, south]: [f32; 4],
) -> bool {
    if Station::named(map).is_none_or(|s| !rear(s).contains(&block)) {
        return false;
    }
    let Some(panel) = part("Masonry") else { return false };
    let root = Vec3::new((west + east) * 0.5, 0., south);
    housewares::place(out, panel, root, housewares::unit(g), Quat::IDENTITY, false);
    true
}

pub(in crate::mesh) fn append_canopy(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let Some(stop) = Station::named(&frame.map_id) else { return };
    let Ok(row) = usize::try_from(-frame.grid_origin.y) else { return };
    if row + 4 > g.height {
        return;
    }
    let (Some(bay), Some(lamp), Some(cheek)) = (part("Bay"), part("Pendant"), part("Masonry")) else {
        return;
    };
    let blocks = rear(stop);
    let unit = housewares::unit(g);
    let north = g.bounds(0, row).2;
    let foot = north + 64. * unit.z;
    let center = (blocks.len() * 2) as f32;
    let mut supported = true;
    let mut install = |piece: &pieces::Piece, x| {
        let at = Vec3::new(x, 0., foot);
        housewares::place(&mut mesh.solid, piece, at, unit, Quat::IDENTITY, false);
    };
    for (bx, &block) in blocks.iter().enumerate() {
        let col = bx as i32 * 4 - frame.grid_origin.x;
        let distance = ((bx * 4 + 2) as f32 - center).abs();
        // Four 32px segments hold the widest plate. The shorter
        // odd-width Staples hall uses just three.
        let under_plate = distance <= 6.;
        let col = usize::try_from(col).ok().filter(|&x| x + 4 <= g.width);
        let Some(col) = col.filter(|&x| {
            (0..16).all(|i| {
                let s = &cells[(row + i / 4) * g.width + x + i % 4].source;
                s.tileset_id.as_ref() == "train_station"
                    && s.metatile_id == block
                    && usize::from(s.subtile_column) == i % 4
                    && usize::from(s.subtile_row) == i / 4
                    && station_hall::rear_glyph(block, s.subtile_column, s.subtile_row)
                        == Some(s.tile_index)
            })
        }) else {
            supported &= !under_plate;
            continue;
        };
        let x = g.bounds(col, row).0 + 2. * g.tile_width;
        install(bay, x);
        if super::has_pendant(bx, blocks.len()) {
            install(lamp, x);
        }
        // At each end the illustrated upper panel crosses the original
        // solid endwall instead of the standard two-block backing.
        if (bx == 0 || bx + 1 == blocks.len()) && row + 8 <= g.height
            && (0..16).all(|i| {
                let s = &cells[(row + 4 + i / 4) * g.width + col + i % 4].source;
                s.tileset_id.as_ref() == "train_station" && s.metatile_id == 0x0f
                    && s.tile_index == 0x31 && usize::from(s.subtile_column) == i % 4
                    && usize::from(s.subtile_row) == i / 4
            })
        {
            install(cheek, x);
        }
    }
    if supported && let Some(board) = part(stop.name()) {
        let x = g.origin_x + (center - frame.grid_origin.x as f32) * g.tile_width;
        install(board, x);
    }
}
