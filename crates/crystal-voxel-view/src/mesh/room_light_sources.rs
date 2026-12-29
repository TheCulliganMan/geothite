//! Light anchors come from complete, modeled fixtures. Repeated atlas glyphs
//! in the padding and incomplete drawings cannot light the room.

use bevy::prelude::{Vec2, Vec3};
use crystal_render_api::timber::{self, Fixture, Mount};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::Room;
use crate::city_lights::Emitter;
use crate::interior_models::ModelKind;
use crate::mesh::modeled_interiors::Placement;
use crate::mesh::{GridGeometry, TerrainMeshData};
use crate::scenery_finish::{ATLAS_LIGHT_UV, ATLAS_VIEW_UV};

const HONEY: Vec3 = Vec3::new(0.93, 0.47, 0.11);
const GLASS: Vec3 = Vec3::new(0.09, 0.28, 0.41);

fn pool(room: &mut Room, center: Vec2, height: f32, radius: f32, tint: Vec3) {
    let position = room.fixture_center(center, height);
    room.fixtures.push(Emitter::lamp(position, radius / room.scale.y, tint));
    room.illuminate(center, radius, |p, path| {
        let emitter = Vec3::Y * height;
        let d = p - emitter;
        let falloff = (1. - d.length_squared() / (radius * radius)).max(0.);
        if falloff == 0. {
            return Vec3::ZERO;
        }
        tint * falloff * falloff * (0.32 + 0.68 * path.visibility(p, emitter))
    });
}

fn window(room: &mut Room, center: Vec2, width: f32, drift: f32) {
    daylight(room, center, width, drift, Vec3::Z);
}

fn daylight(room: &mut Room, center: Vec2, width: f32, drift: f32, inward: Vec3) {
    light_from_window(room, center, width, drift, inward, 1.);
}

fn light_from_window(
    room: &mut Room,
    center: Vec2,
    width: f32,
    drift: f32,
    inward: Vec3,
    height_scale: f32,
) {
    room.windows = true;
    let across = Vec3::Y.cross(inward);
    let position = room.fixture_center(center, 2.625 * height_scale);
    let half_width = width * 0.5 * (across / room.scale).length();
    let half_height = 0.9375 * height_scale / room.scale.y;
    room.fixtures.push(Emitter::pane(position, inward, half_width, half_height));
    room.illuminate(center, 11., |offset, path| {
        let p = Vec3::new(offset.dot(across), offset.y, offset.dot(inward));
        // Trace back to the plane of the window. Its opening is 13.5–28.5px
        // above the floor. Feather both the frame and the center sash.
        let x = (p.x - drift * p.z).abs();
        let y = ((p.y + 0.41 * p.z) / height_scale - 2.625).abs();
        let sides = ((width * 0.5 + 0.33 - x) / 0.86).clamp(0., 1.);
        let ends = ((1.21 - y) / 0.51).clamp(0., 1.);
        let sash = 1. - 0.62 * (1. - x * 1.28).max(0.) - 0.34 * (1. - y * 3.2).max(0.);
        let pane = sides * ends * sash * (p.z * 0.65).clamp(0., 1.);
        let direct = if pane > 0. {
            let emitter = across * (p.x - drift * p.z) + Vec3::Y * (p.y + 0.41 * p.z);
            pane * (0.12 + 0.88 * path.visibility(offset, emitter))
        } else {
            0.
        };
        // Broader reflected sky around the opening, separate from direct
        // light so the original painted lake is still legible.
        let offset = Vec3::new(x * 1.32, p.y - 2., p.z - 1.);
        let sky = (1. - offset.length_squared() / 63.).max(0.);
        Vec3::new(1.04, 0.82, 0.43) * direct + Vec3::new(0.43, 0.46, 0.46) * sky * sky
    });
}

fn side_window(room: &mut Room, corner: Vec2) {
    let inward = if corner.x == 0. { Vec3::X } else { Vec3::NEG_X };
    let pane = corner + Vec2::new(2. + 1.43 * inward.x, 2.);
    daylight(room, pane, 4., 0.35, inward);
}

fn lake_windows(
    room: &mut Room,
    mesh: &TerrainMeshData,
    grid: &GridGeometry,
    cells: &[&VisualTile],
) {
    // Sample inside the first quad to avoid choosing an adjacent atlas cell.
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
        if !matches!(source.tileset_id.as_ref(), "mn_echo_loft" | "mn_echo_kitchen")
            || source.metatile_id != 0x40
        {
            continue;
        }
        let (left, _, _, _) = grid.bounds(x, z);
        let anchor = room.local([left, 0., plane[2]]);
        window(room, Vec2::new(anchor.x + 2., anchor.z), 4., 0.43);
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

// Read the actual luminous surface. A cropped desk or bare top has no emitter.
fn emitter(room: &Room, mesh: &TerrainMeshData, bounds: [f32; 4]) -> Option<Vec3> {
    luminous_center(room, mesh, bounds, ATLAS_LIGHT_UV[0])
}

fn luminous_center(
    room: &Room,
    mesh: &TerrainMeshData,
    bounds: [f32; 4],
    material: f32,
) -> Option<Vec3> {
    let [west, north, east, south] = bounds;
    let mut count = 0;
    let mut center = Vec3::ZERO;
    for (&point, uv) in mesh.solid.positions.iter().zip(&mesh.solid.uvs) {
        if uv[0] != material {
            continue;
        }
        let p = room.local(point);
        if (west..east).contains(&p.x) && (north..south).contains(&p.z) {
            center += p;
            count += 1;
        }
    }
    (count > 0).then(|| center / count as f32)
}

// The lowered side of the shade points at the journal.
fn reading_lamp(room: &mut Room, mesh: &TerrainMeshData) {
    let Some(center) = emitter(room, mesh, [8., 8., 12., 10.]) else { return };
    room.illuminate(Vec2::new(center.x, center.z), 3.45, |p, path| {
        let ray = p - Vec3::Y * center.y;
        let cone = ray.normalize_or_zero().dot(Vec3::new(0.37, -0.81, 0.45)).max(0.);
        let edge = (1. - ray.length_squared() / 11.9).max(0.);
        let light = path.visibility(p, Vec3::Y * center.y);
        Vec3::new(0.97, 0.63, 0.29) * (0.13 + 1.31 * cone) * edge * edge * light
    });
}

fn treatment_light(room: &mut Room, corner: Vec2, name: &str) {
    match name {
        "si_exam_0_0" => {
            // The jointed shade aims down and left towards the pillow.
            let center = corner + Vec2::new(2.94, 1.96);
            room.illuminate(center, 2.68, |p, path| {
                let source = Vec3::Y * 2.85;
                let ray = p - source;
                let cone = ray.normalize_or_zero().dot(Vec3::new(-0.41, -0.85, 0.33));
                let edge = (1. - ray.length_squared() / 7.18).max(0.);
                let spot = ((cone - 0.68) / 0.32).clamp(0., 1.);
                Vec3::new(0.79, 0.94, 1.08) * spot * edge * edge * path.visibility(p, source)
            });
        }
        "si_exam_2_0" => pool(room, corner + Vec2::new(2.94, 2.51), 2.43, 2.4, GLASS),
        "medEcgA" => pool(room, corner + Vec2::new(2.56, 3.06), 2.77, 3.81, GLASS * 1.27),
        "medStorageA" | "medSupplyKitA" => {
            pool(room, corner + Vec2::new(2., 2.87), 3.67, 3.12, GLASS * 0.66)
        }
        "rangerStoveA" => {
            pool(room, corner + Vec2::new(2.58, 2.14), 1.66, 4.65, Vec3::new(1.21, 0.42, 0.065))
        }
        "clinicMonitor" | "clinicConsole" => {
            pool(room, corner + Vec2::new(2., 2.55), 2.16, 2.99, GLASS)
        }
        _ => {}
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
    match frame.map_id.as_ref() {
        "MnWinonaHome2F" => reading_lamp(room, mesh),
        "MnR19DetroitGate" => {
            for x in [4., 16.] {
                if let Some(p) = luminous_center(room, mesh, [x - 4., 0., x + 4., 2.], ATLAS_VIEW_UV[0]) {
                    window(room, Vec2::new(x, p.z), 8., if x < 10. { 0.33 } else { -0.33 });
                }
            }
        }
        "MnGrandMaraisLighthouse" | "MnR11SplitRockLighthouse"
        | "MnGrandMaraisLighthouseQuarters" | "MnR11SplitRockLighthouseQuarters"
        | "MnGrandMaraisLighthouseLantern" | "MnR11SplitRockLighthouseLantern" => {
            let (west, span, lamps): (f32, f32, &[[f32; 4]]) = match frame.map_id.as_ref() {
                "MnGrandMaraisLighthouse" => (4., 12., &[]),
                "MnR11SplitRockLighthouse" => (8., 8., &[[16., 8., 20., 12.]]),
                "MnGrandMaraisLighthouseQuarters" => (12., 8., &[[20., 16., 24., 20.]]),
                "MnR11SplitRockLighthouseQuarters" => (12., 8., &[
                    [16., 8., 20., 12.], [4., 12., 8., 16.], [24., 16., 26., 20.],
                ]),
                "MnR11SplitRockLighthouseLantern" => (8., 16., &[[4., 20., 8., 24.]]),
                _ => (8., 16., &[]),
            };
            if let Some(p) = luminous_center(room, mesh, [west, 2., west + span, 4.], ATLAS_VIEW_UV[0]) {
                light_from_window(room, Vec2::new(west + span * 0.5, p.z), span, -0.21, Vec3::Z, 0.68);
            }
            for &bounds in lamps {
                if let Some(p) = emitter(room, mesh, bounds) {
                    pool(room, Vec2::new(p.x, p.z + 0.43), p.y, 4.06, HONEY * 0.83);
                }
            }
        }
        "MnItascaGatehouse" | "MnGrandMaraisShoreGate" | "MnTallTaleForestGate" => {
            if let Some(p) = luminous_center(room, mesh, [6., 0., 14., 2.], ATLAS_VIEW_UV[0]) {
                light_from_window(room, Vec2::new(10., p.z), 8., 0.27, Vec3::Z, 0.718);
            }
            for bounds in [[0., 0., 4., 4.], [16., 0., 20., 4.], [6., 6., 8., 8.]] {
                if let Some(p) = emitter(room, mesh, bounds) {
                    pool(room, Vec2::new(p.x, p.z + 0.49), p.y, 4.68, HONEY * 0.89);
                }
            }
        }
        "MnGrandMaraisFieldStation" | "MnMinneapolisArrivalInfo" | "MnBrainerdRangerStation" => {
            let bays: &[[f32; 4]] = match frame.map_id.as_ref() {
                "MnGrandMaraisFieldStation" => &[[0., 0., 4., 4.], [20., 0., 24., 4.], [24., 0., 28., 4.]],
                "MnMinneapolisArrivalInfo" => &[[24., 0., 28., 4.], [28., 0., 32., 4.]],
                _ => &[[24., 4., 28., 8.], [4., 8., 8., 12.]],
            };
            for &bounds in bays {
                if let Some(p) = emitter(room, mesh, bounds) {
                    pool(room, Vec2::new(p.x, p.z + 0.74), p.y, 3.82, HONEY * 0.61);
                }
            }
        }
        "MnWinonaFieldStation" => {
            if mesh.authored_cells.contains(&Some("northstar/winona-lake-window")) {
                window(room, Vec2::new(10., 2.), 4., -0.43);
            }
            // The river lamp spills onto the edge of the aisle. The smaller
            // microscope light and the three socket rings stay close to the bench.
            for (bounds, range, tint) in [
                ([0., 12., 8., 13.], 4.7, Vec3::new(0.09, 0.46, 0.57)),
                ([12., 12., 15.4, 16.], 2.42, Vec3::new(0.19, 0.39, 0.41)),
                ([12., 6., 18., 8.], 3.75, HONEY * 0.57),
            ] {
                if let Some(p) = emitter(room, mesh, bounds) {
                    pool(room, Vec2::new(p.x, p.z + 0.61), p.y, range, tint);
                }
            }
        }
        "MnWcnLeechLakeHatcheryLab" => {
            for bounds in [[4., 4., 16., 5.], [4., 16., 12., 17.]] {
                if let Some(p) = emitter(room, mesh, bounds) {
                    pool(room, Vec2::new(p.x, p.z + 0.74), p.y, 5.95, GLASS * 1.37);
                }
            }
            if let Some(p) = emitter(room, mesh, [20., 4., 28., 8.]) {
                pool(room, Vec2::new(p.x, p.z + 0.27), p.y, 3.74, HONEY * 0.78);
            }
        }
        "MnStPaulUnionDepot" => {
            // The two lamps each cast a separate pool when the clock is up.
            // During the broadcast, light comes from the lower ICE lettering.
            for x in [30.3, 33.7] {
                if let Some(p) = emitter(room, mesh, [x - 0.35, 24.6, x + 0.35, 25.4]) {
                    pool(room, Vec2::new(p.x, p.z + 0.7), p.y, 5.68, HONEY * 0.69);
                }
            }
            if let Some(p) = emitter(room, mesh, [29., 25.5, 35., 25.94]) {
                pool(room, Vec2::new(p.x, p.z + 0.26), p.y, 3.69, GLASS * 1.32);
            }
            if let Some(p) = emitter(room, mesh, [8., 21.67, 12., 22.07]) {
                pool(room, Vec2::new(p.x, p.z + 0.53), p.y, 4.41, HONEY * 0.76);
            }
            if let Some(p) = emitter(room, mesh, [8., 22.07, 10., 24.]) {
                let hue = if p.y < 0. { HONEY } else { Vec3::new(0.72, 0.08, 0.04) };
                pool(room, Vec2::new(p.x, p.z + 0.16), p.y, 2.06, hue * 0.64);
            }
        }
        "MnStaplesStation" => {
            if let Some(p) = emitter(room, mesh, [4., 21., 6., 22.]) {
                pool(room, Vec2::new(p.x, p.z), p.y, 4.86, HONEY * 1.24);
            }
        }
        "MnDuluthCargoOffice" => {
            for x in [36.54, 41.9, 47.46] {
                if let Some(p) = emitter(room, mesh, [x - 0.39, 4., x + 0.39, 5.]) {
                    pool(room, Vec2::new(p.x, p.z + 0.53), p.y, 6.36, HONEY * 0.78);
                }
            }
        }
        "MnMinneapolisBookbinder" => {
            if let Some(p) = emitter(room, mesh, [2., 2., 4., 4.]) {
                pool(room, Vec2::new(p.x, p.z + 0.28), p.y, 3.68, HONEY);
            }
        }
        "MnRochesterFossilLab" => {
            for (x, width, tint) in [
                (20., 4., Vec3::new(0.16, 0.34, 0.32)),
                (24., 4., Vec3::new(0.12, 0.43, 0.36)),
                (28., 2., Vec3::new(0.13, 0.54, 0.42)),
                (30., 2., Vec3::new(0.32, 0.23, 0.59)),
            ] {
                if let Some(p) = emitter(room, mesh, [x, 4., x + width, 8.]) {
                    pool(room, Vec2::new(p.x, p.z + 0.45), p.y, 3.52, tint);
                }
            }
        }
        _ => {}
    }
    let origin = frame.grid_origin.as_vec2();
    let size = Vec2::new(room.width as f32, room.height as f32);
    if let Some(stop) = crystal_render_api::station_hall::Station::named(&frame.map_id) {
        let bays = crystal_render_api::station_hall::rear(stop).len();
        for n in 0..bays {
            let x = (n * 4 + 2) as f32;
            if !crate::mesh::station_hall::has_pendant(n, bays) {
                continue;
            }
            if let Some(p) = emitter(room, mesh, [x - 0.51, 8.7, x + 0.51, 9.63])
                && p.y > 4.9
            {
                pool(room, Vec2::new(p.x, p.z + 0.46), p.y, 7.85, HONEY * 0.76);
            }
        }
    }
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
        if *owner == Some("northstar/service") && s.subtile_column == 0 && s.subtile_row == 0
            && let Some(names) = timber::bay(s.tile_index)
        {
            let corner = origin + Vec2::new((i % grid.width) as f32, (i / grid.width) as f32);
            if s.tileset_id.starts_with("mn_clinic_") {
                treatment_light(room, corner, names[0]);
                continue;
            }
            if names[0] == "rangerCrownL" {
                pool(room, corner + Vec2::new(3., 1.82), 2.86, 4.31, HONEY);
            }
            for (j, name) in names.iter().enumerate() {
                if *name == "storeLantern" {
                    let x = 1. + (j % 2) as f32 * 2.;
                    let z = if j < 2 { 2. } else { 3. };
                    pool(room, corner + Vec2::new(x, z), 1.88, 2.84, HONEY * 0.6);
                }
            }
            continue;
        }
        if *owner == Some("northstar/room-relief") && crate::pokecenter::is_lobby(&frame.map_id) {
            let x = (i % grid.width) as i32 + frame.grid_origin.x;
            let z = (i / grid.width) as i32 + frame.grid_origin.y;
            match (x, z) {
                (4, 2) | (18, 2) => pool(room, Vec2::new(x as f32 + 1., 3.57), 2.44, 2.92, GLASS),
                (6, 0) => {
                    pool(room, Vec2::new(8., 1.86), 2.52, 3.65, Vec3::new(0.39, 0.068, 0.066))
                }
                _ => {}
            }
            continue;
        }
        if *owner == Some("northstar/casement")
            && s.subtile_row.is_multiple_of(2) && s.subtile_column.is_multiple_of(2)
            && let Some(pane) = timber::pane(s.tile_index)
            && pane.column == 0
        {
            let corner = origin + Vec2::new((i % grid.width) as f32, (i / grid.width) as f32);
            let half = f32::from(pane.width);
            window(room, corner + Vec2::new(half, 1.43), 2. * half, 0.43);
            continue;
        }
        if *owner == Some("northstar/room-relief")
            && matches!(frame.map_id.as_ref(), "MnDuluthDockSupplies" | "MnDuluthHillSupplies")
            && (i % grid.width) as i32 + frame.grid_origin.x == 14
            && (i / grid.width) as i32 + frame.grid_origin.y == 4
            && i % grid.width + 4 <= grid.width
            && mesh.authored_cells[i..i + 4].iter().all(|&id| id == *owner)
        {
            window(room, Vec2::new(16., 5.43), 4., 0.43);
            continue;
        }
        if *owner == Some("northstar/farm-kitchen") {
            let x = (i % grid.width) as i32 + frame.grid_origin.x;
            let z = (i / grid.width) as i32 + frame.grid_origin.y;
            match (x, z) {
                (0, 4) => pool(room, Vec2::new(1.94, 8.14), 0.93, 3.7, Vec3::new(1.1, 0.31, 0.05)),
                (22, 10) => pool(room, Vec2::new(23., 11.), 2.43, 5.49, HONEY),
                (18 | 22, 2) => pool(room, Vec2::new(x as f32 + 1., 3.5), 1.8, 1.7, GLASS),
                _ => {}
            }
            continue;
        }
        if *owner == Some("northstar/home") && s.subtile_column == 0 && s.subtile_row == 3
            && matches!(s.metatile_id, 0x03 | 0x11)
        {
            let x = (i % grid.width) as f32;
            let z = (i / grid.width) as f32;
            pool(room, origin + Vec2::new(x + 1., z + 1.), 1.52, 3.21, GLASS);
        }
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
        if s.tileset_id.as_ref() == "mn_mothlight" {
            if s.subtile_column == 0 && s.subtile_row == 0 {
                match s.metatile_id {
                    0x42 | 0x63 => pool(room, corner + Vec2::splat(4.), 2.59, 4.92, HONEY * 0.79),
                    0x4d => pool(room, corner + Vec2::new(2., 4.), 1.46, 7.18, HONEY),
                    0x44 | 0x52 => side_window(room, corner),
                    0x45 if corner.y > 0. && corner.y < 56. => {
                        pool(room, corner + Vec2::splat(2.), 1.94, 4.69, HONEY * 0.65);
                    }
                    _ => {}
                }
            }
        } else if s.tileset_id.as_ref() == "mn_mothlight_loft" && s.metatile_id == 0x41 {
            if s.subtile_column == 0 && s.subtile_row == 0 {
                if corner.y == 4. {
                    window(room, corner + Vec2::new(2., 3.43), 4., 0.43);
                } else {
                    side_window(room, corner);
                }
            }
        } else if let Some((fixture, 0, 0)) = timber::section(s.tile_index) {
            match fixture {
                Fixture::Window | Fixture::ReadingWindow => window(room, panel, 4., 0.43),
                Fixture::Hearth => pool(room, panel, 0.63, 5.1, Vec3::new(1.27, 0.45, 0.06)),
                Fixture::Chandelier => pool(room, panel, 2.5, 6., HONEY),
                _ => {}
            }
        } else if let Some(drawing) = timber::drawing(s.tile_index) {
            if drawing.mount == Mount::Case(0, 0) {
                pool(room, corner + Vec2::new(2., 3.17), 1.53, 3.14, HONEY * 0.73);
            } else if drawing.mount == Mount::Marquee(0) {
                let ink = if drawing.name == "CORNER" { GLASS } else { HONEY };
                for x in [1.84, 6.16] {
                    pool(room, corner + Vec2::new(x, 1.89), 2.51, 4.47, ink);
                }
            }
            match drawing.name {
                "keys" if s.subtile_column == 0 => {
                    pool(room, corner + Vec2::new(2., 0.4), 1.28, 2.91, HONEY * 0.7);
                }
                "flame" => {
                    let glow = if frame.map_id.as_ref() == "MnDuluthPotteryHouse" {
                        Vec2::new(0.85, 1.74)
                    } else {
                        Vec2::new(1., 1.96)
                    };
                    pool(room, corner + glow, 0.83, 4.62, Vec3::new(1.34, 0.43, 0.08));
                }
                "screen" | "keyboard" => {
                    pool(room, corner + Vec2::new(1., 1.91), 2.11, 3.01, GLASS)
                }
                "storeLantern" | "beacon" => {
                    pool(room, corner + Vec2::splat(1.), 1.28, 2.83, HONEY * 0.6);
                }
                "OilLamp" => pool(room, corner + Vec2::new(1., 1.82), 2.86, 4.31, HONEY),
                "lantern" => pool(room, corner + Vec2::new(1., 1.65), 2.29, 4.6, HONEY),
                "lamp" | "lanternShelf" => {
                    let offset = match drawing.mount {
                        Mount::Bench(x, z) => Vec2::new(1.108 - x as f32 * 0.216, 1.108 - z as f32 * 0.216),
                        _ => Vec2::new(1., 1.15),
                    };
                    pool(room, corner + offset, 2.28, 3.4, HONEY);
                }
                _ => {}
            }
        }
    }
}
