//! New public northern city addresses, not reused residential shells.
//! Existing walkable cells, trainers, Fly points and historic map IDs stay
//! in place. The Moorhead district adds land south of its unused boundary.
use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::minnesota_talk::northern_towns::install_room;
use crate::minnesota_talk::street_homes::{resident, warp};
use crate::runtime_script_authoring::command as c;
use crate::timber_interiors::northern_towns::{CITY_NORTH_ROOMS, DistrictRoom};
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

struct Lot {
    town: &'static str,
    bank: &'static str,
    wall: u16,
    door: u16,
}
const LOTS: &[Lot] = &[
    Lot {
        town: "MnMoorhead",
        bank: "johto_modern",
        wall: 0x88,
        door: 0x8a,
    },
    Lot {
        town: "MnBrainerd",
        bank: "mn_outdoor_johto_stairs",
        wall: 0x96,
        door: 0x97,
    },
    Lot {
        town: "MnGrandMarais",
        bank: "mn_marais_shore",
        wall: 0x95,
        door: 0x97,
    },
    Lot {
        town: "MnLeechLake",
        bank: "mn_headwaters",
        wall: 0xa5,
        door: 0xa4,
    },
    Lot {
        town: "MnMilleLacs",
        bank: "mn_headwaters",
        wall: 0xa5,
        door: 0xa4,
    },
    Lot {
        town: "MnDetroitLakes",
        bank: "mn_detroit_lakes_glacier_rail",
        wall: 0x96,
        door: 0x90,
    },
    Lot {
        town: "MnEly",
        bank: "mn_ely_snow",
        wall: 0x85,
        door: 0x8e,
    },
];

fn rows(room: &MapModule) -> Vec<Value> {
    room.map_event_section_commands
        .iter()
        .map(|r| json!({"command":r.command,"args":r.args}))
        .collect()
}
fn block(room: &MapModule, x: u16, y: u16) -> u16 {
    room.blocks[usize::from(y) * usize::from(room.attributes.width) + usize::from(x)]
}
fn set(room: &mut MapModule, x: u16, y: u16, b: u16) {
    let i = usize::from(y) * usize::from(room.attributes.width) + usize::from(x);
    room.blocks[i] = b;
}
fn exact(data: &GameDataSet, room: &MapModule, id: u16, kind: [&str; 4]) -> bool {
    data.tilesets
        .get(&room.attributes.tileset_name)
        .and_then(|bank| bank.collision.get(&format!("{id:02x}")))
        .is_some_and(|row| row.as_slice() == kind)
}
fn occupied(room: &MapModule, x: u16, y: u16) -> bool {
    room.objects.iter().any(|a| {
        if matches!(
            a.spritemovedata.as_str(),
            "SPRITEMOVEDATA_PATROL_CLOCKWISE" | "SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW"
        ) {
            x >= a.x && y >= a.y && x - a.x <= a.move_range_x && y - a.y <= a.move_range_y
        } else {
            a.x.abs_diff(x) < a.move_range_x.max(1) && a.y.abs_diff(y) < a.move_range_y.max(1)
        }
    }) || room.events.warps.iter().any(|a| (a.x, a.y) == (x, y))
        || room.events.bg_events.iter().any(|a| (a.x, a.y) == (x, y))
        || room
            .events
            .coord_events
            .iter()
            .any(|a| (a.x, a.y) == (x, y))
        || room
            .script_block_changes
            .iter()
            .any(|a| (a.x / 2, a.y / 2) == (x / 2, y / 2))
}
fn ensure_clear(data: &GameDataSet, room: &MapModule, x: u16, y: u16) -> Result<()> {
    ensure!(
        x < room.attributes.width
            && y < room.attributes.height
            && exact(data, room, block(room, x, y), ["WALL"; 4])
            && (0..2).all(|dy| (0..2).all(|dx| !occupied(room, x * 2 + dx, y * 2 + dy))),
        "northern city lot changed or occupied {} {},{} (block {:02x})",
        room.id,
        x,
        y,
        block(room, x, y)
    );
    Ok(())
}
fn expand_moorhead(data: &GameDataSet, city: &mut MapModule) -> Result<()> {
    ensure!(
        (city.attributes.width, city.attributes.height) == (16, 12)
            && city
                .attributes
                .connections
                .iter()
                .all(|c| c.direction != "south"),
        "Moorhead south expansion would shift an existing seam"
    );
    let old = city.clone();
    // Only the river's buoy boundary is extended. The old walkable town
    // remains byte-identical, except an expressly opened forest lane at the
    // old no-connection south edge. The new river cap remains impassable.
    ensure_clear(data, &old, 13, 11)?;
    let width = 16;
    for y in 12..20 {
        for x in 0..width {
            let id = if x < 5 {
                if y == 19 {
                    block(&old, x, 11)
                } else {
                    block(&old, x, 10)
                }
            } else if x == 5 && y != 19 {
                block(&old, 5, 10)
            } else {
                0x05
            };
            city.blocks.push(id);
        }
    }
    city.attributes.height = 20;
    for x in 0..5 {
        let b = block(&old, x, 11);
        ensure!(
            !exact(data, &old, b, ["FLOOR"; 4]),
            "Moorhead old south river path"
        );
        set(city, x, 11, block(&old, x, 10));
    }
    // Grain yard: riverwalk, broad paved forecourt and parallel public
    // approach. Keep the 10x6 grain building lot forest until installed.
    for y in 11..18 {
        set(city, 13, y, 0x06);
    }
    for y in 16..18 {
        for x in 6..14 {
            set(city, x, y, 0x06);
        }
    }
    for y in 12..16 {
        set(city, 6, y, 0x00);
        set(city, 12, y, 0x00);
    }
    for x in 6..13 {
        set(city, x, 12, 0x00);
    }
    for (x, y) in [
        (5, 16),
        (5, 17),
        (6, 18),
        (8, 18),
        (10, 18),
        (12, 18),
        (14, 16),
        (14, 18),
    ] {
        // The old river wall remains at column five through the new district.
        if x > 5 {
            set(city, x, y, 0x04);
        }
    }
    ensure!(
        exact(data, city, 0x06, ["FLOOR"; 4]) && exact(data, city, 0x00, ["FLOOR"; 4]),
        "native Moorhead new walkway"
    );
    Ok(())
}
fn install_front(
    data: &GameDataSet,
    city: &mut MapModule,
    lot: &Lot,
    plan: &DistrictRoom,
) -> Result<()> {
    ensure!(
        city.attributes.tileset_name == lot.bank
            && exact(data, city, lot.wall, ["WALL"; 4])
            && exact(data, city, lot.door, ["WALL", "WALL", "WALL", "DOOR"]),
        "northern city facade bank changed {}",
        city.id
    );
    let [x, y] = plan.door;
    let left = x.checked_sub(plan.offset).context("north lot left")?;
    let top = (y + 1).checked_sub(plan.depth).context("north lot top")?;
    ensure!(
        left % 2 == 0
            && top % 2 == 0
            && x % 2 == 1
            && y % 2 == 1
            && plan.frontage % 2 == 0
            && plan.depth % 2 == 0
            && left + plan.frontage <= city.attributes.width * 2
            && y + 1 < city.attributes.height * 2,
        "native north district lot bounds {}",
        city.id
    );
    for yy in top / 2..=y / 2 {
        for xx in left / 2..(left + plan.frontage) / 2 {
            ensure_clear(data, city, xx, yy)?;
        }
    }
    // The new door may only return to a public native FLOOR metatile.
    let step = block(city, x / 2, (y + 1) / 2);
    ensure!(
        exact(data, city, step, ["FLOOR"; 4]) && !occupied(city, x, y + 1),
        "northern city doorway must retain public sidewalk {} ({x},{y})",
        city.id
    );
    for yy in top / 2..=y / 2 {
        for xx in left / 2..(left + plan.frontage) / 2 {
            set(city, xx, yy, lot.wall);
        }
    }
    set(city, x / 2, y / 2, lot.door);
    Ok(())
}
/// Hand-authored public forecourts. These reuse native plank, road and
/// snow-aware surface drawings from the same bank. Only local forest cells
/// beside new doors open; no existing walking cell changes permission.
fn district_forecourt(data: &GameDataSet, city: &mut MapModule) -> Result<()> {
    // (metatile x,y, old expected collision is wall, new native paving)
    let patches: &[(u16, u16, bool, u16)] = match city.id.as_str() {
        "MnBrainerd" => &[
            (17, 10, false, 0x01),
            (18, 10, true, 0x01),
            (19, 10, true, 0x01),
            (17, 11, false, 0x01),
            (18, 11, false, 0x01),
            (19, 11, false, 0x01),
        ],
        "MnGrandMarais" => &[
            (15, 3, false, 0xbb),
            (16, 3, true, 0xbb),
            (17, 3, true, 0xbb),
            (15, 4, false, 0xbb),
            (16, 4, true, 0xbb),
            (17, 4, true, 0xbb),
        ],
        "MnLeechLake" => &[
            (9, 7, false, 0x88),
            (10, 7, false, 0x88),
            (11, 7, false, 0x88),
        ],
        "MnMilleLacs" => &[
            (7, 4, false, 0x88),
            (8, 4, false, 0x88),
            (9, 4, true, 0x88),
            (10, 4, true, 0x88),
        ],
        // The existing west-arrival scene owns (1,18), (1,19),
        // (3,18), (3,19) and moves its guide through (4..=6,18).
        // Keep those approach courses unchanged. The rightmost lane
        // (7,18) is a native FLOOR clear of the triggers and actor.
        "MnDetroitLakes" => &[],
        "MnEly" => &[(10, 14, false, 0x31), (11, 14, true, 0x31)],
        "MnMoorhead" => &[], // the new grain yard has its own broad paved courts
        _ => unreachable!("only explicit north districts"),
    };
    for &(x, y, was_wall, paving) in patches {
        let current = block(city, x, y);
        let expected = if was_wall { ["WALL"; 4] } else { ["FLOOR"; 4] };
        ensure!(
            exact(data, city, current, expected) && exact(data, city, paving, ["FLOOR"; 4]),
            "north forecourt preimage {} {x},{y} {current:02x}",
            city.id
        );
        // Door return positions are already checked by install_front. No
        // existing read/warp/coordinate trigger, moving actor or scripted
        // block may be obscured by the new plaza surface.
        ensure!(
            (0..2).all(|dy| (0..2).all(|dx| !occupied(city, x * 2 + dx, y * 2 + dy))),
            "north forecourt overlaps occupied {} {x},{y}",
            city.id
        );
        set(city, x, y, paving);
    }
    Ok(())
}
fn add_moorhead_yard(
    data: &GameDataSet,
    city: &mut MapModule,
    event_rows: &mut Vec<Value>,
) -> Result<()> {
    for (id, sprite, (x, y), facing, lines) in [
        (
            "MnWcnMoorheadDockWorker",
            "SPRITE_MN_VAR_RIVER_WARDEN",
            (12, 29),
            "RIGHT",
            [
                "Grain barges used",
                "to load here.",
                "The yard is open",
                "to visitors.",
            ],
        ),
        (
            "MnWcnMoorheadScaleClerk",
            "SPRITE_CLERK",
            (29, 33),
            "LEFT",
            [
                "The exchange",
                "weighs each sack.",
                "A fair measure",
                "helps every farm.",
            ],
        ),
    ] {
        ensure!(
            exact(data, city, block(city, x / 2, y / 2), ["FLOOR"; 4]) && !occupied(city, x, y),
            "Moorhead new worker footing"
        );
        let (actor, row) = resident(id, sprite, (x, y), facing);
        let label = format!("{id}Text");
        city.scripts
            .insert(id.into(), json!([c("jumptextfaceplayer", &[&label])]));
        city.scripts.insert(
            label,
            compile(
                &lines
                    .chunks(2)
                    .map(|l| AuthoredDialoguePage {
                        lines: l.iter().map(|s| s.to_string()).collect(),
                    })
                    .collect::<Vec<_>>(),
            )?,
        );
        city.objects.push(actor);
        event_rows.push(row);
    }
    Ok(())
}
impl GameDataSet {
    /// Run after every existing story, town and exploration layer. Existing
    /// flags and map IDs keep their previous values; these add new rooms only.
    pub fn materialize_world_city_north(&mut self) -> Result<()> {
        for plan in CITY_NORTH_ROOMS.iter() {
            if self.maps.contains_key(&plan.name) {
                continue;
            }
            let lot = LOTS
                .iter()
                .find(|l| l.town == plan.town)
                .context("north city lot plan")?;
            let mut city = self
                .maps
                .get(lot.town)
                .with_context(|| lot.town.to_owned())?
                .clone();
            let old_warps = city.events.warps.clone();
            let old_people = city.objects.clone();
            let old_connections = city.attributes.connections.clone();
            let constant = city
                .attributes
                .map_constant
                .clone()
                .context("north city map constant")?;
            let old_flags = self.story_event_script_constants.global.clone();
            if lot.town == "MnMoorhead" {
                expand_moorhead(self, &mut city)?;
            }
            install_front(self, &mut city, lot, plan)?;
            district_forecourt(self, &mut city)?;
            if let Some(shop) = &plan.shop {
                ensure!(
                    shop.stock.iter().all(|id| self.items.contains_key(id))
                        && !self.marts.0.contains_key(&shop.id),
                    "northern city native supplies {}",
                    shop.id
                );
                self.marts.0.insert(shop.id.clone(), shop.stock.clone());
            }
            // All map and event IDs append. The second exterior warp is the
            // ordinary public-floor return landing, as in all district rooms.
            let mut events = rows(&city);
            let insert = events
                .iter()
                .position(|r| r["command"] == "def_coord_events")
                .context("north city warp section")?;
            let [x, y] = plan.door;
            let sidewalk = u16::try_from(old_warps.len())?
                .checked_add(2)
                .context("north doorway capacity")?;
            events.splice(
                insert..insert,
                [
                    warp(x, y, &plan.constant, 3),
                    warp(x, y + 1, &constant, sidewalk),
                ],
            );
            ensure!(
                plan.residents
                    .iter()
                    .all(|p| !p.sprite.starts_with("SPRITE_MN_VAR_")
                        || self.sprite_palette_defaults.contains_key(&p.sprite)),
                "northern city actual regional uniform unavailable {}",
                plan.name
            );
            install_room(self, &city, plan, sidewalk)?;
            if lot.town == "MnMoorhead" {
                add_moorhead_yard(self, &mut city, &mut events)?;
            }
            let meta = self
                .runtime_map_metadata
                .get_mut(&constant)
                .context("north city metadata")?;
            meta.width = city.attributes.width;
            meta.height = city.attributes.height;
            self.map_dimensions.insert(
                constant,
                json!({"width":city.attributes.width,"height":city.attributes.height}),
            );
            self.map_attributes
                .insert(lot.town.into(), city.attributes.clone());
            self.publish_street(city, events)?;
            let installed = &self.maps[lot.town];
            ensure!(
                installed.events.warps[..old_warps.len()] == old_warps
                    && installed.objects[..old_people.len()] == old_people
                    && installed.attributes.connections == old_connections
                    && self.story_event_script_constants.global == old_flags,
                "northern city changed existing actor, warp, seam or flag {}",
                lot.town
            );
        }
        Ok(())
    }
}
