//! Snelling Avenue meets the southeast plaza inside the fair's trainer perimeter.
use std::ops::RangeInclusive;

use anyhow::{Context, Result};
use crystal_core::map::{BackgroundEvent, MapEventSectionCommand, WarpEvent};
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::systems::fair_food::FAIR_MAP;
use crystal_core::world::map::TilePosition;

use crate::{GameDataSet, MapModule};

const CITY: &str = "MnStPaul";
const CITY_ID: &str = "MN_ST_PAUL";
const FAIR_ID: &str = "MN_STATE_FAIRGROUNDS";
const ROAD: &str = "MnR05C00R02";
const SPUR: usize = 4 * 32;
// Continue the mixed pine canopy down to the bluff. Leave the grassy
// shoulder at column 8 and the warden's north-south road in place.
const GROVE: [u16; 8] = [0xc1, 0xc8, 0xc5, 0xc4, 0xbc, 0xc2, 0xac, 0xbe];
const DIRECTORY: &str = "MnFairGroundsMap";
// One-based actor slot, script, old x on row 2, new x on row 4.
const GUARDS: [(u8, &str, u16, u16); 2] = [
    (8, "MN_ST_PAUL_FAIR_GUARD_WEST", 28, 27),
    (9, "MN_ST_PAUL_FAIR_GUARD_EAST", 29, 30),
];

impl GameDataSet {
    /// Replace the open-roads edition's woodland shortcut with Gate 5.
    /// Unrecognized layouts retain their original directions and exits.
    ///
    /// Returns an error if a changed map or its dialogue cannot be encoded.
    pub fn materialize_st_paul_fair_gate(&mut self) -> Result<()> {
        let (Some(city), Some(fair), Some(road)) =
            (self.maps.get(CITY), self.maps.get(FAIR_MAP), self.maps.get(ROAD))
        else {
            return Ok(());
        };
        if !annex(city) || !east_plaza(fair) || !woodland_spur(road) {
            return Ok(());
        }
        let collision = |room: &MapModule, block: &str, kind: &str| {
            self.tilesets.get(&room.attributes.tileset_name)
                .and_then(|sheet| sheet.collision.get(block))
                .is_some_and(|cells| cells.as_slice() == [kind; 4])
        };
        if !collision(city, "05", "LADDER")
            || !collision(city, "31", "FLOOR")
            || !collision(city, "0a", "FLOOR")
            || !collision(city, "55", "FLOOR")
            || !collision(fair, "06", "LADDER")
            || !collision(fair, "71", "FLOOR")
            || !collision(fair, "05", "WALL")
            || !collision(road, "02", "FLOOR")
            || GROVE.iter().any(|block| !collision(road, &format!("{block:02x}"), "WALL"))
        {
            return Ok(());
        }

        let city = self.maps.get_mut(CITY).context("St. Paul annex")?;
        city.blocks[14] = 0x05;
        city.blocks[2 * 40 + 15] = 0x0a;
        for (slot, script, _, x) in GUARDS {
            let guard = &mut city.objects[usize::from(slot - 1)];
            (guard.x, guard.y) = (x, 4);
            let row = city.map_event_section_commands.iter_mut()
                .find(|row| {
                    row.command == "object_event" && row.args.get(11).is_some_and(|id| id == script)
                })
                .context("St. Paul gate officer")?;
            row.args[0] = x.to_string();
            row.args[1] = "4".into();
        }
        // Preserve all prior warp indices. Each lane has a trigger and a
        // separate FLOOR anchor so arrival never fires the reverse warp.
        add_lane(city, (28, 1), 2, FAIR_ID, 8)?;
        add_lane(city, (29, 1), 2, FAIR_ID, 10)?;

        let fair = self.maps.get_mut(FAIR_MAP).context("State Fair east plaza")?;
        fair.blocks[33 * 48 + 46] = 0x71;
        fair.blocks[34 * 48 + 46] = 0x71;
        fair.blocks[35 * 48 + 46] = 0x06;
        add_lane(fair, (92, 70), 69, CITY_ID, 82)?;
        add_lane(fair, (93, 70), 69, CITY_ID, 84)?;
        // The directory faces the two-lane walk to the gate.
        fair.events.bg_events.push(BackgroundEvent {
            x: 94,
            y: 66,
            event_type: "BGEVENT_READ".into(),
            script: DIRECTORY.into(),
        });
        insert_event(fair, "def_object_events", "bg_event", ["94", "66", "BGEVENT_READ", DIRECTORY])?;

        // Retire both halves only after installing both return lanes. Earlier
        // badge-gated packs still need their original entrance.
        fair.blocks[32 * 48 + 47] = 0x05;
        disconnect(fair, ROAD);
        let road = self.maps.get_mut(ROAD).context("Route 5 south")?;
        road.blocks[SPUR..SPUR + GROVE.len()].copy_from_slice(&GROVE);
        disconnect(road, FAIR_MAP);

        for name in [CITY, FAIR_MAP, ROAD] {
            let room = self.maps.get_mut(name).context("fair gate map")?;
            for (index, row) in room.map_event_section_commands.iter_mut().enumerate() {
                row.command_index = index;
            }
            let attributes = &room.attributes;
            self.map_attributes.insert(name.to_owned(), attributes.clone());
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                name,
                attributes.map_scripts_label.as_deref().context("gate scripts")?,
                attributes.map_events_label.as_deref().context("gate events")?,
                room,
            )?;
            let bytes = room.blocks.iter().copied().map(u8::try_from).collect::<Result<Vec<_>, _>>()?;
            let label = attributes.blocks_label.as_ref().context("gate blocks")?;
            self.map_blocks.insert(label.clone(), crate::encode_base64_bytes(&bytes));
        }
        self.apply_minnesota_dialogue(include_bytes!(concat!(env!("OUT_DIR"), "/fair_gate.json")))
    }

    /// The safe floor just inside Gate 5, for recovery and old-save relocation.
    /// Original packs with a woodland crossing retain their own landing.
    pub fn fair_gate_landing(&self) -> Option<TilePosition> {
        let fair = self.maps.get(FAIR_MAP)?;
        let city = self.maps.get(CITY)?;
        let road = self.maps.get(ROAD)?;
        let entry = city.events.warps.get(80)?;
        let anchor = fair.events.warps.get(7)?;
        let exit = fair.events.warps.get(6)?;
        (entry.target_map == FAIR_ID && (entry.x, entry.y, entry.target_warp_id) == (28, 1, 8)
            && anchor.target_map == FAIR_ID && (anchor.x, anchor.y) == (92, 69)
            && exit.target_map == CITY_ID && (exit.x, exit.y, exit.target_warp_id) == (92, 70, 82)
            && !fair.attributes.connections.iter().any(|link| link.target_map == ROAD)
            && !road.attributes.connections.iter().any(|link| link.target_map == FAIR_MAP))
            .then_some(TilePosition::new(92, 69))
    }

    /// Move only the two old stationary gate officers in saved object memory.
    /// A player saved on their new posts resumes a step south on the sidewalk.
    pub fn restore_st_paul_fair_gate(&self, state: &mut GameState) {
        let Some(city) = self.maps.get(CITY) else { return };
        if !city.events.warps.get(80).is_some_and(|warp| {
            (warp.x, warp.y, warp.target_warp_id) == (28, 1, 8) && warp.target_map == FAIR_ID
        }) {
            return;
        }
        for (slot, script, old_x, x) in GUARDS {
            if !city.objects.get(usize::from(slot - 1)).is_some_and(|guard| {
                guard.script == script && (guard.x, guard.y) == (x, 4)
            }) {
                continue;
            }
            let old = TilePosition::new(old_x as i16, 2);
            let post = TilePosition::new(x as i16, 4);
            if let OverworldMemory::Active { map_name, tile, .. } = &mut state.overworld
                && map_name == CITY && *tile == post
            {
                tile.y = 5;
            }
            let Some(memory) = state.map_object_overrides.get_mut(CITY) else { continue };
            if let Some(guard) = memory.objects.get_mut(script)
                && (guard.x, guard.y) == (old_x, 2)
            {
                (guard.x, guard.y) = (x, 4);
            }
            for guard in &mut memory.object_structs.structs {
                if guard.map_object_index != slot {
                    continue;
                }
                if guard.initial_tile == old {
                    guard.initial_tile = post;
                }
                if guard.live_tile == old {
                    guard.live_tile = post;
                }
                if guard.last_tile == Some(old) {
                    guard.last_tile = Some(post);
                }
            }
        }
    }
}

fn annex(city: &MapModule) -> bool {
    city.attributes.tileset_name == "kanto_glacier_rail"
        && city.attributes.map_constant.as_deref() == Some(CITY_ID)
        && (city.attributes.width, city.attributes.height) == (40, 34)
        && city.blocks.len() == 40 * 34
        && city.blocks[13..16] == [0x13; 3]
        && city.blocks[53..56] == [0x0f, 0x31, 0x0f]
        && city.blocks[93..96] == [0x0a, 0x55, 0x0f]
        && city.events.warps.len() == 80
        && !city.objects.iter().any(|o| matches!((o.x, o.y), (27..=30, 3..=5)))
        && GUARDS.iter().all(|&(slot, id, old_x, _)| {
            city.objects.get(usize::from(slot - 1)).is_some_and(|guard| {
                guard.object_identifier.as_deref() == Some(id)
                    && guard.script == id && (guard.x, guard.y) == (old_x, 2)
            })
        })
}

fn disconnect(room: &mut MapModule, target: &str) {
    let attrs = &mut room.attributes;
    attrs.connections.retain(|link| link.target_map != target);
    attrs.connection_flags = (!attrs.connections.is_empty()).then(|| {
        attrs.connections.iter()
            .map(|link| link.direction.to_ascii_uppercase())
            .collect::<Vec<_>>()
            .join(" | ")
    });
}

fn woodland_spur(road: &MapModule) -> bool {
    road.attributes.tileset_name == "mn_headwaters"
        && (road.attributes.width, road.attributes.height) == (32, 8)
        && road.attributes.connections.iter().any(|link| {
            link.direction == "west" && link.target_map == FAIR_MAP && link.offset == -28
        })
        && road.blocks.len() == 32 * 8
        && road.blocks[SPUR..SPUR + GROVE.len()] == [0x01; GROVE.len()]
        && road.blocks[SPUR + 9] == 0x02
        && !occupied(road, 0..=15, 8..=9)
}

fn occupied(room: &MapModule, xs: RangeInclusive<u16>, ys: RangeInclusive<u16>) -> bool {
    let inside = |x, y| xs.contains(&x) && ys.contains(&y);
    room.objects.iter().any(|o| inside(o.x, o.y))
        || room.events.warps.iter().any(|w| inside(w.x, w.y))
        || room.events.bg_events.iter().any(|e| inside(e.x, e.y))
        || room.events.coord_events.iter().any(|e| inside(e.x, e.y))
}

fn east_plaza(fair: &MapModule) -> bool {
    fair.attributes.tileset_name == "mn_state_fair_native"
        && fair.attributes.map_constant.as_deref() == Some(FAIR_ID)
        && (fair.attributes.width, fair.attributes.height) == (48, 36)
        && fair.attributes.connections.iter().any(|link| {
            link.direction == "east" && link.target_map == ROAD && link.offset == 28
        })
        && fair.blocks.len() == 48 * 36
        && fair.blocks[32 * 48 + 46..32 * 48 + 48] == [0x71; 2]
        && fair.blocks[33 * 48 + 46..33 * 48 + 48] == [0x02, 0x05]
        && fair.blocks[34 * 48 + 46] == 0x02
        && fair.blocks[35 * 48 + 45..35 * 48 + 48] == [0x05; 3]
        && fair.events.warps.len() == 6
        && fair.scripts.contains_key(DIRECTORY)
        && !occupied(fair, 92..=95, 64..=71)
}

fn add_lane(
    room: &mut MapModule,
    (x, y): (u16, u16),
    landing: u16,
    target: &str,
    exit: i16,
) -> Result<()> {
    let home = if room.id == CITY { CITY_ID } else { FAIR_ID };
    let index = u16::try_from(room.events.warps.len())? + 1;
    for (index, y, map, id) in [
        (index, y, target, exit),
        (index + 1, landing, home, i16::try_from(index + 1)?),
    ] {
        room.events.warps.push(WarpEvent {
            index,
            x,
            y,
            target_map_constant: map.into(),
            target_map: map.into(),
            target_warp_id: id,
        });
        insert_event(
            room,
            "def_coord_events",
            "warp_event",
            [&x.to_string(), &y.to_string(), map, &id.to_string()],
        )?;
    }
    Ok(())
}

fn insert_event(room: &mut MapModule, before: &str, command: &str, args: [&str; 4]) -> Result<()> {
    let index = room.map_event_section_commands.iter()
        .position(|row| row.command == before)
        .with_context(|| format!("missing {before} in {}", room.id))?;
    room.map_event_section_commands.insert(index, MapEventSectionCommand {
        command: command.into(),
        args: args.into_iter().map(str::to_owned).collect(),
        command_index: index,
    });
    Ok(())
}
