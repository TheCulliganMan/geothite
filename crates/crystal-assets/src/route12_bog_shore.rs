//! The broad straight south Gunflint portage was a 65-step road. Connected
//! tamarack shoulders and shoreline pine lobes make it an actual bog walk.
//! Only dry ground changes: no water, cliffs, Cut tree, battle, gate, reward,
//! native object index, sightline, map dimensions, or connection changes.
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::world::{map::TilePosition, session::OverworldSession};
use std::collections::{BTreeMap, BTreeSet};

const MAP: &str = "MnR12C00R01";
const TILESET: &str = "mn_winter_gunflint";
// (Native 32px metatile x,y, exact source after boundary_landing::portage,
// native pine canopy already present on this map). Three connected banks,
// not independent posts. Leave all seven original actor aprons intact.
const PATCHES: &[(u16, u16, u16, u16)] = &[
    // Western bog peninsula: backed by the existing wet bank, leaves the
    // south two-tile meadow lane open below Rosa's field station.
    (7, 3, 0x3d, 0x6e),
    (6, 4, 0x36, 0x70),
    (7, 4, 0x36, 0x71),
    (6, 5, 0x3c, 0x6f),
    (7, 5, 0x3c, 0x72),
    // Irregular north-side pine fringe above the portage.
    (20, 4, 0x3c, 0x6d),
    (21, 4, 0x36, 0x71),
    // The ranger-camp ridge bends the lane around the original berry cache;
    // the item remains approachable directly from its south and east.
    (24, 3, 0x36, 0x6e),
    (24, 4, 0x36, 0x72),
    (25, 4, 0x36, 0x70),
];

// Repaint the visible native dirt ribbon around the new silhouettes.
// Collision-identical FLOOR donors, not grass removal. The old straight
// road no longer runs into trees, and existing camp/upper junctions remain.
const TRAIL_PAINT: &[(u16, u16, u16, u16)] = &[
    (5, 5, 0x3c, 0x36),
    (8, 5, 0x3c, 0x36),
    (10, 2, 0x3c, 0x36),
    (11, 2, 0x3c, 0x36),
    (22, 3, 0x3c, 0x36),
    (23, 2, 0x3c, 0x36),
    (25, 2, 0x3c, 0x36),
    (25, 3, 0x3c, 0x36),
    (26, 3, 0x3c, 0x36),
    (27, 3, 0x3c, 0x36),
    (28, 3, 0x3c, 0x36),
    (29, 3, 0x3c, 0x36),
    (26, 4, 0x36, 0x3c),
    (27, 4, 0x36, 0x3c),
    (28, 4, 0x36, 0x3c),
    (29, 4, 0x36, 0x3c),
    (30, 4, 0x36, 0x3c),
];

fn collision<'a>(data: &'a GameDataSet, block: u16) -> Result<&'a [String]> {
    data.tilesets
        .get(TILESET)
        .and_then(|t| t.collision.get(&format!("{block:02x}")))
        .map(Vec::as_slice)
        .context("Gunflint native collision")
}
fn at<'a>(data: &'a GameDataSet, room: &MapModule, x: u16, y: u16) -> Option<&'a str> {
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return None;
    }
    let b = *room
        .blocks
        .get(usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2))?;
    collision(data, b)
        .ok()?
        .get(usize::from(2 * (y % 2) + x % 2))
        .map(String::as_str)
}
fn occupied(room: &MapModule, x: u16, y: u16) -> bool {
    room.objects.iter().any(|o| {
        (o.x, o.y) == (x, y)
            || if o.spritemovedata.contains("PATROL_CLOCKWISE") {
                x >= o.x && y >= o.y && x - o.x <= o.move_range_x && y - o.y <= o.move_range_y
            } else {
                x.abs_diff(o.x) < o.move_range_x.max(1) && y.abs_diff(o.y) < o.move_range_y.max(1)
            }
    }) || room.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
        || room.events.warps.iter().any(|e| (e.x, e.y) == (x, y))
        || room
            .events
            .coord_events
            .iter()
            .any(|e| (e.x, e.y) == (x, y))
        || room
            .script_block_changes
            .iter()
            .any(|e| (e.x / 2, e.y / 2) == (x / 2, y / 2))
}

/// The same initial native sight predicate as the public Guide. A connected
/// new grove is not allowed to silently reduce any authored trainer's rays.
fn rays(data: &GameDataSet, room: &MapModule) -> Result<BTreeMap<String, BTreeSet<(i16, i16)>>> {
    let mut map = data.overworld_map(MAP)?;
    map.metatile_ids = room.blocks.clone();
    let tileset = data.tileset_collision(TILESET)?;
    let mut s = OverworldSession::with_events_and_objects(
        map,
        room.events.clone(),
        room.objects.clone(),
        tileset,
        TilePosition::new(0, 0),
    );
    let mut result = BTreeMap::new();
    for a in &room.objects {
        if a.object_type != "OBJECTTYPE_TRAINER" {
            continue;
        }
        let mut points = BTreeSet::new();
        for distance in 1..=i16::try_from(a.radius.max(8))? {
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let p = (a.x as i16 + dx * distance, a.y as i16 + dy * distance);
                if p.0 < 0 || p.1 < 0 || p.0 >= 64 || p.1 >= 16 {
                    continue;
                }
                s.player.tile = TilePosition::new(p.0, p.1);
                s.begin_map_object_setup();
                s.finish_map_object_setup()?;
                if s.check_trainer_sight_checked_with_filter(|o| o.script == a.script)?
                    .is_some()
                {
                    points.insert(p);
                }
            }
        }
        result.insert(a.script.clone(), points);
    }
    Ok(result)
}

impl GameDataSet {
    pub fn materialize_route12_bog_shore(&mut self) -> Result<()> {
        let prior = self
            .maps
            .get(MAP)
            .context("Gunflint south portage")?
            .clone();
        ensure!(
            prior.attributes.tileset_name == TILESET
                && (prior.attributes.width, prior.attributes.height) == (32, 8),
            "Gunflint source map extent/tileset"
        );
        let mut room = prior.clone();
        let sight = rays(self, &prior)?;
        for &(x, y, old, new) in PATCHES {
            ensure!(
                x > 0 && x + 1 < 32 && y > 0 && y + 1 < 8,
                "no portage seam edits"
            );
            let idx = usize::from(y) * 32 + usize::from(x);
            if room.blocks[idx] == new {
                continue;
            }
            ensure!(
                room.blocks[idx] == old,
                "Gunflint source preimage {x},{y}: installed {:02x}, expected {old:02x}",
                room.blocks[idx]
            );
            ensure!(
                collision(self, old)?
                    .iter()
                    .all(|s| matches!(s.as_str(), "FLOOR" | "TALL_GRASS"))
                    && collision(self, new)?.iter().all(|s| s == "WALL"),
                "native land only {x},{y}"
            );
            for dx in 0..2 {
                for dy in 0..2 {
                    let p = (x * 2 + dx, y * 2 + dy);
                    ensure!(
                        !occupied(&room, p.0, p.1)
                            && !sight
                                .values()
                                .any(|s| s.contains(&(p.0 as i16, p.1 as i16))),
                        "protected native portage object/route ray {p:?}"
                    );
                }
            }
            room.blocks[idx] = new;
        }
        for &(x, y, old, new) in TRAIL_PAINT {
            let i = usize::from(y) * 32 + usize::from(x);
            if room.blocks[i] == new {
                continue;
            }
            ensure!(
                room.blocks[i] == old
                    && collision(self, old)? == collision(self, new)?
                    && collision(self, old)?.iter().all(|s| s == "FLOOR"),
                "Gunflint path paint source {x},{y}: installed {:02x}",
                room.blocks[i]
            );
            room.blocks[i] = new;
        }
        ensure!(
            rays(self, &room)? == sight,
            "Gunflint original trainer sight changed"
        );
        // The supply ball's exact original southern/eastern approaches and
        // Max Repel clearing are untouched. Preserve the original headbutt
        // tree, and all upper-map cave / Cut / hidden cache geometry.
        for (x, y) in [(51, 6), (52, 5), (4, 7), (29, 10)] {
            ensure!(
                at(self, &room, x, y) == at(self, &prior, x, y),
                "historic optional portage approach changed"
            );
        }
        ensure!(
            room.objects == prior.objects
                && room.events == prior.events
                && room.attributes == prior.attributes
                && room.scripts == prior.scripts,
            "Gunflint changed authored events"
        );
        let label = room
            .attributes
            .blocks_label
            .clone()
            .context("Gunflint block label")?;
        let encoded = room
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        self.map_blocks.insert(label, encode_base64_bytes(&encoded));
        self.maps.insert(MAP.into(), room);
        Ok(())
    }

    /// Existing saves only under one of these exact new native pine blocks
    /// need a local safe ground landing. No flag, facing, inventory, battle,
    /// object or map memory changes. Never choose an actor/warp/trigger.
    pub fn restore_route12_bog_shore_landing(&self, state: &mut GameState) {
        let OverworldMemory::Active { map_name, tile, .. } = &mut state.overworld else {
            return;
        };
        if map_name != MAP {
            return;
        }
        let Some(room) = self.maps.get(MAP) else {
            return;
        };
        let (Ok(x), Ok(y)) = (u16::try_from(tile.x), u16::try_from(tile.y)) else {
            return;
        };
        if !PATCHES.iter().any(|&(mx, my, _, new)| {
            x / 2 == mx
                && y / 2 == my
                && room.blocks.get(usize::from(my) * 32 + usize::from(mx)) == Some(&new)
        }) {
            return;
        }
        let mut best = None;
        for yy in y.saturating_sub(6).max(1)..=(y + 6).min(14) {
            for xx in x.saturating_sub(6).max(1)..=(x + 6).min(62) {
                if occupied(room, xx, yy) || at(self, room, xx, yy) != Some("FLOOR") {
                    continue;
                }
                let p = (xx.abs_diff(x) + yy.abs_diff(y), yy, xx);
                if best.is_none_or(|old| p < old) {
                    best = Some(p);
                }
            }
        }
        if let Some((_, yy, xx)) = best {
            tile.x = xx as i16;
            tile.y = yy as i16;
        }
    }
}
