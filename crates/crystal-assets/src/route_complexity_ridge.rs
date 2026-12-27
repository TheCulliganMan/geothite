//! Original Minnesota terrain: a northwoods shoreline walk around Leech Lake,
//! and a wooded iron-ridge skirt toward Duluth. No new trainer identities,
//! gates, encounter tables, warps, or ledges. Reuse native seasonal banks.

use anyhow::{Context, Result, ensure};
use crystal_core::state::{BattleMemory, GameState, OverworldMemory};
use crystal_core::world::map::TilePosition;
use crystal_core::world::session::object_event_initial_facing;
use std::collections::BTreeSet;

use crate::runtime_script_authoring::refresh_event_section;
use crate::{GameDataSet, MapModule, encode_base64_bytes};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Footing {
    Ground,
    Forest,
}
struct Terrain(&'static str, u16, u16, u16, Footing, Footing);
const TERRAIN: &[Terrain] = &[
    Terrain(
        "MnR08C00R00",
        20,
        18,
        0xa4,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R00",
        20,
        19,
        0x8e,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R00",
        21,
        16,
        0xa6,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R00",
        21,
        18,
        0x9c,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R00",
        21,
        19,
        0xa4,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R00",
        22,
        16,
        0x9d,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R00",
        22,
        17,
        0xa6,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R00",
        22,
        18,
        0x8f,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R00",
        22,
        19,
        0x9c,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R00",
        23,
        17,
        0x9d,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R00",
        23,
        18,
        0xa6,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R00",
        23,
        19,
        0x8f,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R01",
        11,
        21,
        0xce,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R01",
        12,
        21,
        0xd6,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R01",
        13,
        21,
        0xc0,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain("MnR08C01R01", 1, 18, 0xa1, Footing::Ground, Footing::Forest),
    Terrain("MnR08C01R01", 5, 18, 0xa1, Footing::Ground, Footing::Forest),
    Terrain("MnR08C01R01", 6, 18, 0xa1, Footing::Ground, Footing::Forest),
    Terrain("MnR08C00R00", 11, 1, 0x01, Footing::Forest, Footing::Ground),
    Terrain("MnR08C00R01", 8, 9, 0x01, Footing::Forest, Footing::Ground),
    Terrain("MnR08C00R01", 10, 9, 0x01, Footing::Forest, Footing::Ground),
    Terrain(
        "MnR10C00R00",
        14,
        11,
        0xf0,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain("MnR10C00R00", 15, 9, 0xae, Footing::Ground, Footing::Forest),
    Terrain(
        "MnR10C00R00",
        15,
        10,
        0xae,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR10C00R00",
        15,
        11,
        0xae,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR10C00R00",
        15,
        12,
        0xae,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain("MnR10C01R00", 1, 13, 0xf2, Footing::Ground, Footing::Forest),
    Terrain("MnR10C01R00", 2, 13, 0x05, Footing::Ground, Footing::Forest),
    Terrain(
        "MnR10C01R00",
        12,
        12,
        0xf2,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR10C01R00",
        13,
        12,
        0x05,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR10C01R00",
        14,
        13,
        0x05,
        Footing::Ground,
        Footing::Forest,
    ),
    Terrain(
        "MnR08C00R01",
        12,
        22,
        0x01,
        Footing::Ground,
        Footing::Ground,
    ),
    Terrain("MnR08C00R01", 9, 9, 0x01, Footing::Ground, Footing::Ground),
];
struct Post(
    &'static str,
    &'static str,
    (u16, u16),
    (u16, u16),
    &'static str,
    u16,
    u16,
);
const POSTS: &[Post] = &[
    // The camp cook guards the south trail throat. The old ray was two tiles.
    Post(
        "MnR08C00R01",
        "MN_R08_T01",
        (20, 34),
        (25, 45),
        "RIGHT",
        2,
        2,
    ),
    // A former obscured spinner becomes a forester checking the north passage.
    Post(
        "MnR08C00R00",
        "MN_R08_T04",
        (15, 19),
        (23, 2),
        "RIGHT",
        3,
        3,
    ),
    // Turn a four-step vertical glance into a four-step cross-trail lookout.
    Post(
        "MnR08C00R01",
        "MN_R08_T11",
        (18, 17),
        (21, 18),
        "LEFT",
        4,
        4,
    ),
    // A five-square east-shore lane has no loophole around the old patrol.
    Post("MnR08C01R01", "MN_R08_T08", (5, 37), (4, 37), "RIGHT", 4, 5),
    // Move the original Duluth outlet trainer one square to the natural notch.
    Post(
        "MnR10C01R00",
        "MN_R10_T16",
        (28, 23),
        (29, 23),
        "DOWN",
        2,
        2,
    ),
];

fn bank(id: &str) -> &'static str {
    match id {
        "MnR08C00R00" => "mn_winter_headwaters_stairs",
        "MnR08C00R01" | "MnR08C01R01" => "mn_headwaters_thaw",
        "MnR10C00R00" | "MnR10C01R00" => "mn_iron_descent_thaw",
        _ => "",
    }
}
fn collision<'a>(data: &'a GameDataSet, room: &MapModule, block: u16) -> Option<&'a [String]> {
    data.tilesets
        .get(&room.attributes.tileset_name)?
        .collision
        .get(&format!("{block:02x}"))
        .map(Vec::as_slice)
}
fn index(room: &MapModule, x: u16, y: u16) -> Option<usize> {
    (x < room.attributes.width && y < room.attributes.height)
        .then_some(usize::from(y) * usize::from(room.attributes.width) + usize::from(x))
}
fn kind<'a>(data: &'a GameDataSet, room: &MapModule, x: u16, y: u16) -> Option<&'a str> {
    let block = *room.blocks.get(index(room, x / 2, y / 2)?)?;
    collision(data, room, block)?
        .get(usize::from(2 * (y % 2) + x % 2))
        .map(String::as_str)
}
fn ground(value: &str) -> bool {
    matches!(value, "FLOOR" | "TALL_GRASS")
}
fn fits(values: &[String], footing: Footing) -> bool {
    values.len() == 4
        && values.iter().all(|v| match footing {
            Footing::Ground => ground(v),
            Footing::Forest => v == "WALL",
        })
}
fn occupied(room: &MapModule, x: u16, y: u16) -> bool {
    room.objects.iter().any(|o| (o.x, o.y) == (x, y))
        || room.events.warps.iter().any(|e| (e.x, e.y) == (x, y))
        || room.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
        || room
            .events
            .coord_events
            .iter()
            .any(|e| (e.x, e.y) == (x, y))
}
fn publish(data: &mut GameDataSet, mut room: MapModule) -> Result<()> {
    refresh_event_section(&mut room);
    let id = room.id.clone();
    let bytes = room
        .blocks
        .iter()
        .copied()
        .map(u8::try_from)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    data.map_blocks.insert(
        room.attributes
            .blocks_label
            .clone()
            .context("ridge blocks label")?,
        encode_base64_bytes(&bytes),
    );
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        &id,
        room.attributes
            .map_scripts_label
            .as_deref()
            .context("ridge scripts label")?,
        room.attributes
            .map_events_label
            .as_deref()
            .context("ridge events label")?,
        &room,
    )?;
    data.maps.remove(&id);
    let mut rebuilt = data.assemble_map_module_from_compiled_payloads(&id)?;
    rebuilt.blocks = room.blocks;
    rebuilt.attributes = room.attributes;
    data.maps.insert(id, rebuilt);
    Ok(())
}

impl GameDataSet {
    pub fn materialize_route_complexity_ridge(&mut self) -> Result<()> {
        let maps: BTreeSet<_> = TERRAIN
            .iter()
            .map(|e| e.0)
            .chain(POSTS.iter().map(|p| p.0))
            .collect();
        for id in maps {
            let mut room = self
                .maps
                .get(id)
                .with_context(|| format!("ridge room {id}"))?
                .clone();
            ensure!(
                room.attributes.tileset_name == bank(id),
                "unexpected terrain bank {id}"
            );
            for &Terrain(_, x, y, block, before, after) in TERRAIN.iter().filter(|e| e.0 == id) {
                ensure!(
                    x > 0
                        && y > 0
                        && x + 1 < room.attributes.width
                        && y + 1 < room.attributes.height,
                    "ridge edits must not touch a seam {id} {x},{y}"
                );
                let i = index(&room, x, y).context("ridge block index")?;
                if room.blocks[i] == block {
                    continue;
                }
                ensure!(
                    fits(
                        collision(self, &room, room.blocks[i]).context("ridge original footing")?,
                        before
                    ),
                    "ridge original footing changed {id} {x},{y}"
                );
                ensure!(
                    fits(
                        collision(self, &room, block).context("ridge authored footing")?,
                        after
                    ),
                    "ridge target footing invalid {id} {x},{y}"
                );
                for dy in 0..2 {
                    for dx in 0..2 {
                        ensure!(
                            !occupied(&room, 2 * x + dx, 2 * y + dy),
                            "ridge terrain over actor/door/event {id} {x},{y}"
                        );
                    }
                }
                ensure!(
                    !room
                        .script_block_changes
                        .iter()
                        .any(|c| (c.x / 2, c.y / 2) == (x, y)),
                    "ridge terrain over scripted change {id} {x},{y}"
                );
                room.blocks[i] = block;
            }
            for &Post(_, script, old, new, direction, old_radius, new_radius) in
                POSTS.iter().filter(|p| p.0 == id)
            {
                let i = room
                    .objects
                    .iter()
                    .position(|o| o.script == script)
                    .with_context(|| format!("ridge post {script}"))?;
                if (room.objects[i].x, room.objects[i].y) == new
                    && room.objects[i].radius == new_radius
                {
                    continue;
                }
                ensure!(
                    (room.objects[i].x, room.objects[i].y) == old
                        && room.objects[i].radius == old_radius
                        && room.objects[i].object_type == "OBJECTTYPE_TRAINER",
                    "ridge original post changed {script}"
                );
                ensure!(
                    new_radius >= old_radius
                        && !occupied(&room, new.0, new.1)
                        && kind(self, &room, new.0, new.1).is_some_and(ground),
                    "ridge unsafe trainer post {script}"
                );
                let o = &mut room.objects[i];
                o.x = new.0;
                o.y = new.1;
                o.radius = new_radius;
                o.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{direction}");
                o.sightline_direction_override = Some(direction.into());
                o.move_range_x = 0;
                o.move_range_y = 0;
            }
            publish(self, room)?;
        }
        Ok(())
    }

    /// Existing journeys retain battle receipts and live scripts. Only when
    /// a save is on a newly blocked footprint do we choose the nearest safe
    /// ground, preferring the earlier side of the road on equal distance.
    pub fn restore_route_complexity_ridge_landing(&self, state: &mut GameState) {
        let Some((name, tile, _, mode)) = state
            .overworld
            .snapshot_identity()
            .map(|(name, tile, facing, mode)| (name.to_owned(), tile, facing, mode))
        else {
            return;
        };
        let Some(room) = self.maps.get(&name) else {
            return;
        };
        if room.attributes.tileset_name != bank(&name) || bank(&name).is_empty() {
            return;
        }
        let (Ok(x), Ok(y)) = (u16::try_from(tile.x), u16::try_from(tile.y)) else {
            return;
        };
        let changed = TERRAIN.iter().any(|&Terrain(id, bx, by, block, _, after)| {
            id == name
                && (bx, by) == (x / 2, y / 2)
                && after == Footing::Forest
                && index(room, bx, by)
                    .and_then(|i| room.blocks.get(i))
                    .copied()
                    == Some(block)
        });
        // Check the effective saved footing as well as the installed map.
        // A legitimate saved block override must not trigger a relocation.
        let effective_kind = |xx: u16, yy: u16| {
            state
                .map_block_overrides
                .get(&name)
                .and_then(|m| m.get(&(xx / 2, yy / 2)))
                .and_then(|block| collision(self, room, *block))
                .and_then(|row| row.get(usize::from(2 * (yy % 2) + xx % 2)))
                .map(String::as_str)
                .or_else(|| kind(self, room, xx, yy))
        };
        // Restrict migration to an actual impassable changed tile, never a
        // road/grass cell or a player surfing on an adjacent lake.
        if changed
            && effective_kind(x, y) == Some("WALL")
            && mode.traversal_state() == crystal_core::world::collision::PlayerTraversalState::Walk
        {
            let live = state.map_object_overrides.get(&name);
            let mut best = None;
            for yy in 0..room.attributes.height * 2 {
                for xx in 0..room.attributes.width * 2 {
                    if !effective_kind(xx, yy).is_some_and(ground) || occupied(room, xx, yy) {
                        continue;
                    }
                    let target = TilePosition::new(xx as i16, yy as i16);
                    if live.is_some_and(|m| {
                        m.objects.values().any(|o| (o.x, o.y) == (xx, yy))
                            || m.object_structs
                                .structs
                                .iter()
                                .any(|o| o.live_tile == target || o.last_tile == Some(target))
                    }) {
                        continue;
                    }
                    let distance = x.abs_diff(xx) + y.abs_diff(yy);
                    let earlier = if name.starts_with("MnR08") {
                        yy >= y
                    } else {
                        xx <= x
                    };
                    let score = (distance, !earlier, yy, xx);
                    if best.as_ref().is_none_or(|(old, _)| score < *old) {
                        best = Some((score, target));
                    }
                }
            }
            if let Some((_, target)) = best {
                if let OverworldMemory::Active { tile, .. } = &mut state.overworld {
                    *tile = target
                }
            }
        }
        // Do not move a suspended battle actor or force an in-progress patrol
        // to teleport. A fresh entry naturally uses the new authored posts.
        if !matches!(state.battle, BattleMemory::Inactive)
            || state.script_runtime.next_script.is_some()
        {
            return;
        }
        let OverworldMemory::Active { tile, .. } = &state.overworld else {
            return;
        };
        let Some(memory) = state.map_object_overrides.get_mut(&name) else {
            return;
        };
        if memory.following.is_some() || memory.object_structs.following_queued_step.is_some() {
            return;
        }
        for &Post(_, script, old, new, _, _, radius) in POSTS.iter().filter(|p| p.0 == name) {
            let Some(i) = room
                .objects
                .iter()
                .position(|o| o.script == script && (o.x, o.y) == new && o.radius == radius)
            else {
                continue;
            };
            let old_tile = TilePosition::new(old.0 as i16, old.1 as i16);
            let new_tile = TilePosition::new(new.0 as i16, new.1 as i16);
            if *tile == new_tile
                || memory.objects.values().any(|o| (o.x, o.y) == new)
                || memory
                    .object_structs
                    .structs
                    .iter()
                    .any(|o| o.live_tile == new_tile || o.last_tile == Some(new_tile))
            {
                continue;
            }
            let Some(raw) = memory.objects.get(script) else {
                continue;
            };
            if (raw.x, raw.y) != old {
                continue;
            }
            if let Some(slot) = memory
                .object_structs
                .structs
                .iter_mut()
                .find(|o| usize::from(o.map_object_index) == i + 1)
            {
                if slot.initial_tile != old_tile
                    || slot.live_tile != old_tile
                    || slot.step_duration.is_some()
                    || slot.last_tile_occupied_remaining_frames != 0
                    || slot.strength_moving
                    || slot.sliding
                    || slot.normal_following
                    || slot.following_not_exact_leader_slot.is_some()
                {
                    continue;
                }
                slot.initial_tile = new_tile;
                slot.live_tile = new_tile;
                slot.last_tile = None;
                slot.facing = object_event_initial_facing(&room.objects[i].spritemovedata);
            }
            if let Some(raw) = memory.objects.get_mut(script) {
                raw.x = new.0;
                raw.y = new.1;
            }
        }
    }
}
