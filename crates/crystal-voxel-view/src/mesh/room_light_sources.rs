//! Light anchors come from complete, modeled fixtures. Repeated atlas glyphs
//! in the padding and incomplete drawings cannot light the room.

use bevy::prelude::{Vec2, Vec3};
use crystal_render_api::timber::{self, Detail, Fixture};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::Room;
use crate::city_lights::Emitter;
use crate::interior_models::ModelKind;
use crate::mesh::modeled_interiors::Placement;
use crate::mesh::{GridGeometry, TerrainMeshData};

const HONEY: Vec3 = Vec3::new(0.93, 0.47, 0.11);
const GLASS: Vec3 = Vec3::new(0.09, 0.28, 0.41);

fn pool(room: &mut Room, center: Vec2, height: f32, radius: f32, tint: Vec3) {
    let position = room.fixture_center(center, height);
    room.fixtures.push(Emitter::lamp(position, radius / room.scale.y, tint));
    room.illuminate(center, radius, |p| {
        let d = p - Vec3::Y * height;
        let falloff = (1. - d.length_squared() / (radius * radius)).max(0.);
        tint * falloff * falloff
    });
}

fn window(room: &mut Room, center: Vec2, width: f32, drift: f32) {
    room.windows = true;
    let position = room.fixture_center(center, 2.625);
    let half_width = width * 0.5 / room.scale.x;
    let half_height = 0.9375 / room.scale.y;
    room.fixtures.push(Emitter::pane(position, Vec3::Z, half_width, half_height));
    room.illuminate(center, 11., |p| {
        // Trace back to the plane of the window. Its opening is 13.5–28.5px
        // above the floor. Feather both the frame and the center sash.
        let x = (p.x - drift * p.z).abs();
        let y = (p.y + 0.41 * p.z - 2.625).abs();
        let sides = ((width * 0.5 + 0.33 - x) / 0.86).clamp(0., 1.);
        let ends = ((1.21 - y) / 0.51).clamp(0., 1.);
        let sash = 1. - 0.62 * (1. - x * 1.28).max(0.) - 0.34 * (1. - y * 3.2).max(0.);
        let pane = sides * ends * sash * (p.z * 0.65).clamp(0., 1.);
        // Broader reflected sky around the opening, separate from direct
        // light so the original painted lake is still legible.
        let offset = Vec3::new(x * 1.32, p.y - 2., p.z - 1.);
        let sky = (1. - offset.length_squared() / 63.).max(0.);
        Vec3::new(1.04, 0.82, 0.43) * pane + Vec3::new(0.43, 0.46, 0.46) * sky * sky
    });
}

fn lake_windows(
    room: &mut Room,
    mesh: &TerrainMeshData,
    grid: &GridGeometry,
    cells: &[&VisualTile],
) {
    // Both Winona builders mount the lake as the first quad of the north
    // artwork. Sample inside it to avoid choosing an adjacent atlas cell.
    for (range, plane) in &mesh.camera_wall_textured_ranges {
        if plane[1] != 1. || range.len() < 4 {
            continue;
        }
        let uv = &mesh.textured.uvs[range.start..range.start + 4];
        let x = ((uv[0][0] + uv[2][0]) * 0.5 * grid.width as f32) as usize;
        let z = ((uv[0][1] + uv[2][1]) * 0.5 * grid.height as f32) as usize;
        if x >= grid.width || z >= grid.height {
            continue;
        }
        let source = &cells[z * grid.width + x].source;
        // The kitchen's afternoon patch is painted down the east aisle.
        // The survey panorama looks across the room toward the tank.
        let (width, drift) = match (source.tileset_id.as_ref(), source.metatile_id) {
            ("mn_echo_loft" | "mn_echo_kitchen", 0x40) => (4., 0.43),
            ("mn_echo_survey", 0x5d) => (8., -0.43),
            _ => continue,
        };
        let (left, _, _, _) = grid.bounds(x, z);
        let anchor = room.local([left, 0., plane[2]]);
        window(
            room,
            Vec2::new(anchor.x + width * 0.5, anchor.z),
            width,
            drift,
        );
        // The kitchen's chandelier and lantern shelf share the original
        // 0x11 cabinet immediately west of the window. Its two halves can
        // resolve to the native sheet even on a repainted pack.
        if source.tileset_id.as_ref() == "mn_echo_kitchen"
            && x >= 4
            && z + 4 <= grid.height
            && (0..4).all(|row| {
                (0..4).all(|col| {
                    let s = &cells[(z + row) * grid.width + x - 4 + col].source;
                    matches!(s.tileset_id.as_ref(), "players_house" | "mn_echo_kitchen")
                        && s.metatile_id == 0x11
                        && usize::from(s.subtile_column) == col
                        && usize::from(s.subtile_row) == row
                })
            })
        {
            let fitting = Vec2::new(anchor.x - 2., anchor.z + 1.8);
            pool(room, fitting, 2., 5.8, HONEY * 0.73);
            pool(room, fitting + Vec2::X, 1., 2.7, HONEY * 0.48);
        }
    }
}

pub(super) fn add(
    room: &mut Room,
    mesh: &TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    placements: &[Placement],
) {
    lake_windows(room, mesh, grid, cells);
    let origin = frame.grid_origin.as_vec2();
    let size = Vec2::new(room.width as f32, room.height as f32);
    let in_room = |corner: Vec2| corner.cmpge(Vec2::ZERO).all() && corner.cmplt(size).all();
    for p in placements {
        let corner = origin + Vec2::new(p.column as f32, p.row as f32);
        if !in_room(corner) {
            continue;
        }
        let center = corner + Vec2::new(p.width as f32 * 0.5, p.height as f32);
        match p.kind {
            ModelKind::WindowWall => window(room, center, p.width as f32, 0.43),
            ModelKind::Computer
            | ModelKind::Television
            | ModelKind::LabWorkstation
            | ModelKind::HealingConsole
            | ModelKind::ArcadeMachine
            | ModelKind::ArcadePair
            | ModelKind::GateTerminal => pool(room, center, 1.65, 3.3, GLASS),
            ModelKind::HealingMachine => pool(room, center, 1.45, 4.3, Vec3::new(0.44, 0.15, 0.16)),
            _ => {}
        }
    }
    for (i, (tile, owner)) in cells.iter().zip(&mesh.authored_cells).enumerate() {
        let s = &tile.source;
        if *owner != Some("northstar/mothlight")
            || !s.subtile_column.is_multiple_of(2)
            || !s.subtile_row.is_multiple_of(2)
        {
            continue;
        }
        let corner = origin + Vec2::new((i % grid.width) as f32, (i / grid.width) as f32);
        if !in_room(corner) {
            continue;
        }
        let panel = corner + Vec2::new(2., 1.8);
        if s.tileset_id.as_ref() == "mn_mothlight_loft" && s.metatile_id == 0x41 {
            if s.subtile_column == 0 && s.subtile_row == 0 {
                window(room, corner + Vec2::new(2., 4.), 4., 0.43);
            }
        } else if let Some((fixture, 0, 0)) = timber::section(s.tile_index) {
            match fixture {
                Fixture::Window => window(room, panel, 4., 0.43),
                Fixture::Hearth => pool(room, panel, 0.63, 5.1, Vec3::new(1.27, 0.45, 0.06)),
                Fixture::Chandelier => pool(room, panel, 2.5, 6., HONEY),
                _ => {}
            }
        } else {
            match timber::detail(s.tile_index) {
                Some(Detail::Lantern) => pool(room, corner + Vec2::new(1., 1.9), 2.33, 4.6, HONEY),
                Some(Detail::Lamp) => {
                    let z = if s.subtile_row == 0 { 0.74 } else { 1.22 };
                    pool(room, corner + Vec2::new(1., z), 2.1, 3.4, HONEY);
                }
                _ => {}
            }
        }
    }
}
