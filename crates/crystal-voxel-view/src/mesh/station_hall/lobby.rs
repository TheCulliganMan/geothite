//! Glacier Line furnishings use the same resolved plots as their classic
//! drawings. The post and its earned stamp are one removable assembly.
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};
use crystal_render_api::station_hall::{Floor, Station};
use crystal_render_api::station_hall::depot::Part;
use crystal_render_api::{VisualTile, VisualTileSource};

use super::{
    Placement, native_station_chair_source, native_station_plant_source, native_station_ticket_source,
    native_station_waiting,
};
use crate::interior_models::ModelKind;
use crate::mesh::{GridGeometry, TerrainMeshData, housewares, station_hall};
use crate::model_storage::{include_model, pieces};
use crate::train_station;

fn stamp(stop: Station, block: u16) -> Option<&'static str> {
    Some(match (stop, block) {
        (_, 0x40) => "Envelope",
        (Station::Winona, 0x41) => "WINONA",
        (Station::UnionDepot, 0x42) => "ST_PAUL",
        (Station::StCloud, 0x43) => "ST_CLOUD",
        (Station::Staples, 0x44) => "STAPLES",
        (Station::DetroitLakes, 0x45) => "DETROIT_LAKES",
        _ => return None,
    })
}

pub(super) fn post_local(map: &str, s: &VisualTileSource) -> Option<(u8, u8, usize, usize)> {
    let (x, y) = (s.subtile_column, s.subtile_row);
    if s.tileset_id.as_ref() != "train_station" || x >= 4 || y >= 2 {
        return None;
    }
    stamp(Station::named(map)?, s.metatile_id)?;
    let first = 0x84 + (s.metatile_id - 0x40) * 8;
    (s.tile_index == first + u16::from(y * 4 + x)).then_some((x, y, 4, 2))
}

pub(super) fn is_post(map: &str, p: &Placement, cells: &[&VisualTile], g: &GridGeometry) -> bool {
    let block = cells[p.row * g.width + p.column].source.metatile_id;
    p.kind == ModelKind::VendingMachine
        && (p.width, p.height) == (4, 2)
        && p.indices(g.width).enumerate().all(|(n, i)| {
            let s = &cells[i].source;
            s.metatile_id == block
                && post_local(map, s) == Some(((n % 4) as u8, (n / 4) as u8, 4, 2))
        })
}

fn boarding(name: &str) -> Option<&'static pieces::Piece> {
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_rail/boarding.glb"), 96_000)
    }).as_ref()?.get(name)
}

fn waybills(name: &str) -> Option<&'static pieces::Piece> {
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_rail/waybills.glb"), 210_000)
    }).as_ref()?.get(name)
}

fn concourse(name: &str) -> Option<&'static pieces::Piece> {
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_rail/concourse.glb"), 270_000)
    }).as_ref()?.get(name)
}

fn passenger(name: &str) -> Option<&'static pieces::Piece> {
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_rail/passenger.glb"), 127_000)
    }).as_ref()?.get(name)
}

fn clock(name: &str) -> Option<&'static pieces::Piece> {
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_rail/stationclock.glb"), 185_000)
    }).as_ref()?.get(name)
}

fn studio(name: &str) -> Option<&'static pieces::Piece> {
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_rail/ticketoffice.glb"), 172_000)
    }).as_ref()?.get(name)
}

pub(super) fn depot_local(s: &VisualTileSource) -> Option<(u8, u8, usize, usize)> {
    let (part, x, width) = Part::read(s.tile_index)?;
    let top = if matches!(part, Part::Steps | Part::Shutter) { 2 } else { 0 };
    let y = s.subtile_row.checked_sub(top)?;
    (s.tileset_id.as_ref() == "train_station" && x % 4 == s.subtile_column && y < 2)
        .then_some((x, y, width, 2))
}

struct Dial {
    face: &'static pieces::Piece,
    y: f32,
    radius: f32,
}


struct Assembly {
    body: &'static pieces::Piece,
    overlay: Option<&'static pieces::Piece>,
    dial: Option<Dial>,
    stairwell: bool,
    spans: usize,
}

fn resolve(
    map: &str,
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: &Placement,
    xy: [i32; 2],
) -> Option<Assembly> {
    let first = &cells[p.row * g.width + p.column].source;
    if first.tileset_id.as_ref() != "train_station" {
        return None;
    }
    let stop = Station::named(map)?;
    let mut spans = 1;
    let mut overlay = None;
    let mut dial = None;
    let mut stairwell = false;
    let body = if stop == Station::UnionDepot && p.kind == ModelKind::WallPanel
        && let Some((part, 0, width)) = Part::read(first.tile_index)
        && (p.width, p.height) == (width, 2)
        && p.indices(g.width).enumerate().all(|(n, i)| {
            let s = &cells[i].source;
            let (x, y) = (n % width, n / width);
            let spot = [xy[0] + x as i32, xy[1] + y as i32];
            Part::at(s.metatile_id, spot) == Some(part)
                && depot_local(s) == Some((x as u8, y as u8, width, 2))
        })
    {
        match part {
            Part::Clock => {
                dial = Some(Dial { face: clock("GrandDial")?, y: 28.754, radius: 9.238 });
                clock("Clock")?
            }
            Part::Sign => studio("Studio")?,
            Part::Steps => {
                stairwell = true;
                studio("Steps")?
            }
            Part::Shutter => studio("Shutter")?,
            Part::Banner => clock("Ice")?,
            Part::Cordon => studio("Cordon")?,
            Part::Cases => studio("Luggage")?,
        }
    } else if p.kind == ModelKind::StationTurnstile
        && (p.width, p.height) == (2, 4)
        && p.indices(g.width).enumerate().all(|(n, i)| {
            let s = &cells[i].source;
            s.metatile_id == first.metatile_id
                && train_station::gate_local(map, s) == Some(((n % 2) as u8, (n / 2) as u8))
        })
    {
        boarding("Scanner")?
    } else if p.kind == ModelKind::WallPanel
        && matches!(p.width, 2 | 4)
        && p.height == 2
        && p.indices(g.width).enumerate().all(|(n, i)| {
            train_station::railing_local(map, &cells[i].source)
                == Some(((n % p.width) as u8, (n / p.width) as u8, p.width, 2))
        })
    {
        spans = p.width / 2;
        boarding("Rail")?
    } else if native_station_chair_source(map, p, cells, g) {
        boarding("Seat")?
    } else if native_station_ticket_source(map, p, cells, g) {
        concourse("Fares")?
    } else if stop == Station::DetroitLakes && xy == [8, 28] && first.metatile_id == 0x1d
        && native_station_plant_source(map, p, cells, g)
    {
        passenger("Portage")?
    } else if native_station_plant_source(map, p, cells, g) {
        concourse(match (first.metatile_id, p.height) {
            (0x1d | 0x1e, 4) => "Laurel",
            (0x26 | 0x27, 4) => "BayTree",
            (_, 2) => "Iris2",
            (_, 3) => "Iris3",
            (_, 4) => "Iris4",
            _ => return None,
        })?
    } else if native_station_waiting::matches(map, p, cells, g) {
        match (stop, first.metatile_id, first.subtile_column, xy) {
            (Station::Staples, 0x24, 0, [4, 20]) => passenger("Switch")?,
            (Station::Staples, 0x25, 0, [8, 20]) => passenger("SignalLog")?,
            (Station::Winona, 0x25, 2, [10, 20]) => passenger("IceLog")?,
            (_, 0x24, 0, _) => {
                dial = Some(Dial { face: waybills("SmallDial")?, y: 26.188, radius: 5.18 });
                waybills("Cloakroom")?
            }
            (_, 0x25, 0, _) => waybills("Stops")?,
            (_, 0x25, 2, _) => waybills("Departures")?,
            _ => return None,
        }
    } else if is_post(map, p, cells, g) {
        overlay = Some(waybills(stamp(stop, first.metatile_id)?)?);
        waybills("Post")?
    } else {
        return None;
    };
    Some(Assembly { body, overlay, dial, stairwell, spans })
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    map: &str,
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: &Placement,
    origin: [i32; 2],
    furniture: &[Placement],
) -> bool {
    let xy = [origin[0] + p.column as i32, origin[1] + p.row as i32];
    let Some(assembly) = resolve(map, cells, g, p, xy) else { return false };
    let Some(stop) = Station::named(map) else { return false };
    let base = match cells[p.row * g.width + p.column].source.metatile_id {
        6..=8 => Floor::Platform,
        0x20..=0x23 => Floor::Garden,
        _ => Floor::Hall,
    };
    if !assembly.stairwell {
        for index in p.indices(g.width) {
            let (x, z) = (index % g.width, index / g.width);
            let tile = [origin[0] + x as i32, origin[1] + z as i32];
            station_hall::pave(&mut mesh.solid, stop, base, tile, g.bounds(x, z).into());
        }
    }
    let scale = housewares::unit(g);
    let width = p.width as f32 * g.tile_width / assembly.spans as f32;
    let west = g.origin_x + p.column as f32 * g.tile_width;
    let z = g.origin_z + (p.row as f32 + p.height as f32 * 0.5) * g.tile_height;
    for n in 0..assembly.spans {
        let at = Vec3::new(west + (n as f32 + 0.5) * width, 0., z);
        let out = &mut mesh.solid;
        let first = out.positions.len();
        housewares::place(out, assembly.body, at, scale, Quat::IDENTITY, false);
        if let Some(part) = assembly.overlay {
            housewares::place(out, part, at, scale, Quat::IDENTITY, false);
        }
        if let Some(dial) = &assembly.dial {
            housewares::dial(out, dial.face, at, scale, Quat::IDENTITY, dial.y, dial.radius);
        }
        // Four seats share the traveller's paddle. Omit it if the bench
        // is cropped, missing a section, or replaced by a custom fixture.
        if map == "MnWinonaStation" && xy == [24, 24]
            && native_station_chair_source(map, p, cells, g)
            && [2, 4, 6].into_iter().all(|dx| furniture.iter().any(|seat| {
                seat.column == p.column + dx && seat.row == p.row
                    && native_station_chair_source(map, seat, cells, g)
            }))
            && let Some(paddle) = passenger("Paddle")
        {
            let base = at + Vec3::new(24., 0., 6.71) * scale;
            housewares::place(out, paddle, base, scale, Quat::IDENTITY, false);
        }
        if !assembly.stairwell {
            out.cutaway_ranges.push(first..out.positions.len());
        }
    }
    true
}
