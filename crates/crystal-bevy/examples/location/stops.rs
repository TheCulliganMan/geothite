//! Choose a fresh, playable point after installing the region's street and trail edits.

use std::collections::HashSet;

use anyhow::{Context, Result};
use crystal_assets::GameDataSet;
use crystal_core::world::collision::{
    PlayerTraversalState, can_enter_tile, permissions, sample_raw_collision,
};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::OverworldSession;

/// Give each destination equal odds, independently of the size of its street grid.
pub(super) fn city(data: &GameDataSet) -> Result<String> {
    let mut choices: Vec<_> = data
        .maps
        .iter()
        .filter(|(name, module)| {
            name.starts_with("Mn")
                && (matches!(module.attributes.environment.as_deref(), Some("TOWN" | "CITY"))
                    || matches!(name.as_str(), "MnLakeItasca" | "MnMilleLacs"))
        })
        .map(|(name, _)| name)
        .collect();
    fastrand::shuffle(&mut choices);
    choices
        .pop()
        .cloned()
        .context("no Minnesota towns in this pack")
}

/// Shuffle routes before sections so long multi-map trails don't dominate.
/// A lake-only section has no place to start a walk. Continue on the next
/// section, propagating actual map or collision errors to the player.
pub(super) fn route(data: &GameDataSet, selector: &str) -> Result<(String, (i16, i16))> {
    let mut routes: Vec<u8> = if selector == "any" {
        (1..=20).collect()
    } else {
        let route = selector.parse::<u8>().context("--route-stop expects any or 1 through 20")?;
        anyhow::ensure!((1..=20).contains(&route), "Minnesota routes run from 1 to 20");
        vec![route]
    };
    fastrand::shuffle(&mut routes);
    for route in routes {
        let prefix = format!("MnR{route:02}C");
        let mut sections: Vec<_> = data
            .maps
            .keys()
            .filter(|key| {
                key.strip_prefix(&prefix).is_some_and(|rest| {
                    matches!(rest.as_bytes(), [b'0'..=b'9', b'0'..=b'9', b'R', b'0'..=b'9', b'0'..=b'9'])
                })
            })
            .collect();
        if let Some(stop) = first_walk(data, &mut sections)? {
            return Ok(stop);
        }
    }
    anyhow::bail!("no connected walk on Minnesota route {selector}")
}

/// Pick an installed chamber using the same set as the actual 3D cutaway.
/// Frozen floors and ladders never qualify as a dry starting square.
pub(super) fn cave(data: &GameDataSet) -> Result<(String, (i16, i16))> {
    let mut rooms: Vec<_> = data
        .maps
        .keys()
        .filter(|key| crystal_voxel_view::minnesota_cave(key))
        .collect();
    first_walk(data, &mut rooms)?.context("no connected walk in a Minnesota cave")
}

fn first_walk(
    data: &GameDataSet,
    maps: &mut [&String],
) -> Result<Option<(String, (i16, i16))>> {
    fastrand::shuffle(maps);
    for &name in maps.iter() {
        if let Some(position) = open_point(data, name)? {
            return Ok(Some((name.clone(), position)));
        }
    }
    Ok(None)
}

pub(super) fn point(data: &GameDataSet, name: &str) -> Result<(i16, i16)> {
    open_point(data, name)?.with_context(|| format!("no open stopping point on {name}"))
}

/// Use the installed collision bank. Exclude even inactive actor anchors and script triggers.
fn open_point(data: &GameDataSet, name: &str) -> Result<Option<(i16, i16)>> {
    let module = data.map_module(name)?;
    let map = data.overworld_map(name)?;
    let tiles = data.tileset_collision(&module.attributes.tileset_name)?;
    let (width, height) = map.checked_tile_bounds().context("map bounds overflow")?;
    let (width, height) = (i16::try_from(width)?, i16::try_from(height)?);
    let events = &module.events;
    let occupied: HashSet<_> = events
        .warps
        .iter()
        .map(|p| (p.x, p.y))
        .chain(events.coord_events.iter().map(|p| (p.x, p.y)))
        .chain(events.bg_events.iter().map(|p| (p.x, p.y)))
        .chain(module.objects.iter().map(|p| (p.x, p.y)))
        .collect();
    let mut open = HashSet::new();
    for y in 0..height {
        for x in 0..width {
            let p = TilePosition::new(x, y);
            if !occupied.contains(&(x as u16, y as u16))
                && sample_raw_collision(&map, &tiles, p)
                    .is_some_and(|sample| sample.permission == permissions::FLOOR)
                && can_enter_tile(&map, &tiles, p, Direction::Down, PlayerTraversalState::Walk)
            {
                open.insert(p);
            }
        }
    }
    let mut candidates = connected_stops(&open, width, height);
    fastrand::shuffle(&mut candidates);
    // A walkable tile can still open straight into a trainer challenge.
    // Check only the initial arrangement, before entering the live map.
    let mut scene = OverworldSession::with_events_and_objects(
        map,
        events.clone(),
        module.objects.clone(),
        tiles,
        TilePosition::new(0, 0),
    );
    for p in candidates {
        scene.player.tile = p;
        scene.begin_map_object_setup();
        scene.finish_map_object_setup()?;
        if scene.check_trainer_sight_checked()?.is_none() {
            return Ok(Some((p.x, p.y)));
        }
    }
    Ok(None)
}

// A few open tiles can be an island in a pond or a courtyard behind a
// locked gate. Apply the same minimum street size as the city camera draws.
fn connected_stops(open: &HashSet<TilePosition>, width: i16, height: i16) -> Vec<TilePosition> {
    const MIN_STREET: usize = 30;
    const DIRECTIONS: [Direction; 4] = [
        Direction::Up,
        Direction::Right,
        Direction::Down,
        Direction::Left,
    ];
    let mut visited = HashSet::new();
    let mut candidates = Vec::new();
    let mut street = Vec::new();
    for &start in open {
        if !visited.insert(start) {
            continue;
        }
        street.clear();
        street.push(start);
        let mut cursor = 0;
        while cursor < street.len() {
            let p = street[cursor];
            cursor += 1;
            for direction in DIRECTIONS {
                let next = p.moved(direction);
                if open.contains(&next) && visited.insert(next) {
                    street.push(next);
                }
            }
        }
        if street.len() < MIN_STREET {
            continue;
        }
        for &p in &street {
            if p.x < 2 || p.y < 2 || p.x >= width - 2 || p.y >= height - 2 {
                continue;
            }
            let mut exits = 0;
            let mut trail = false;
            for direction in DIRECTIONS {
                let next = p.moved(direction);
                if open.contains(&next) {
                    exits += 1;
                    trail |= open.contains(&next.moved(direction));
                }
            }
            if exits >= 3 && trail {
                candidates.push(p);
            }
        }
    }
    candidates
}
