//! Extend the stock Mankato town in place. The eight original warp numbers,
//! seven object slots, story triggers and two connections retain their meaning.
use std::collections::BTreeMap;

use super::street_homes::{Home, resident, warp};
use anyhow::{Context, Result, ensure};
use crystal_core::state::{GameState, OverworldMemory};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};

#[path = "mankato_valley/interiors.rs"]
pub(crate) mod interiors;

const CITY: &str = "MnMankato";
const TOWN: &str = "MN_MANKATO";
const ORIGINAL: &str = "3ea67d91586d06bd1e7535f73e0a4b2a10d2c7adb0cce394536d96f57a19e9db";

struct Address {
    suffix: &'static str,
    constant: &'static str,
    door: (u16, u16),
    script: &'static str,
    sprite: &'static str,
}

impl Address {
    fn name(&self) -> String {
        format!("{CITY}{}", self.suffix)
    }

    fn frontage(&self) -> (u16, u16) {
        if self.suffix == "CampusHall" {
            (self.door.0 - 2, 6)
        } else {
            (self.door.0 - 1, 4)
        }
    }

    fn install(&self, city: &mut MapModule) {
        let (left, width) = self.frontage();
        let index = usize::from((self.door.1 - 3) / 2 * city.attributes.width + left / 2);
        let bottom = index + usize::from(city.attributes.width);
        // Only the south threshold is a door. These are the native Johto
        // 6x4 and 4x4 collision groups, including their different door offsets.
        if width == 6 {
            city.blocks[index..index + 3].copy_from_slice(&[0xd6, 0xd7, 0xd8]);
            city.blocks[bottom..bottom + 3].copy_from_slice(&[0xdb, 0xdc, 0xdd]);
        } else {
            city.blocks[index..index + 2].copy_from_slice(&[0x08, 0x09]);
            city.blocks[bottom..bottom + 2].copy_from_slice(&[0x1a, 0x11]);
        }
    }
}

// Append only. Every lot adds an entrance and a passive sidewalk address.
const ADDRESSES: [Address; 10] = [
    Address {
        suffix: "StoneHouse",
        constant: "MN_MANKATO_STONE_HOUSE",
        door: (7, 5),
        script: "MN_MK_MASON",
        sprite: "SPRITE_GRAMPS",
    },
    Address {
        suffix: "MusicHouse",
        constant: "MN_MANKATO_MUSIC_HOUSE",
        door: (13, 5),
        script: "MN_MK_PIANIST",
        sprite: "SPRITE_BEAUTY",
    },
    Address {
        suffix: "StudentHouse",
        constant: "MN_MANKATO_STUDENT_HOUSE",
        door: (19, 5),
        script: "MN_MK_STUDENT",
        sprite: "SPRITE_SUPER_NERD",
    },
    Address {
        suffix: "CampusHall",
        constant: "MN_MANKATO_CAMPUS_HALL",
        door: (32, 11),
        script: "MN_MK_GEOLOGIST",
        sprite: "SPRITE_SCIENTIST",
    },
    Address {
        suffix: "Press",
        constant: "MN_MANKATO_PRESS",
        door: (21, 21),
        script: "MN_MK_PRINTER",
        sprite: "SPRITE_GENTLEMAN",
    },
    Address {
        suffix: "Bakery",
        constant: "MN_MANKATO_BAKERY",
        door: (29, 21),
        script: "MN_MK_BAKER",
        sprite: "SPRITE_POKEFAN_F",
    },
    Address {
        suffix: "RiverHouse",
        constant: "MN_MANKATO_RIVER_HOUSE",
        door: (41, 15),
        script: "MN_MK_ANGLER",
        sprite: "SPRITE_FISHER",
    },
    Address {
        suffix: "WeaverHouse",
        constant: "MN_MANKATO_WEAVER_HOUSE",
        door: (9, 27),
        script: "MN_MK_WEAVER",
        sprite: "SPRITE_GRANNY",
    },
    Address {
        suffix: "SeedHouse",
        constant: "MN_MANKATO_SEED_HOUSE",
        door: (21, 27),
        script: "MN_MK_SEEDER",
        sprite: "SPRITE_LASS",
    },
    Address {
        suffix: "BoatHouse",
        constant: "MN_MANKATO_BOAT_HOUSE",
        door: (29, 31),
        script: "MN_MK_BUILDER",
        sprite: "SPRITE_SAILOR",
    },
];

const NEIGHBORS: [(&str, &str, (u16, u16), &str); 4] = [
    ("MN_MK_WHISTLER", "SPRITE_YOUNGSTER", (11, 7), "UP"),
    ("MN_MK_CLASSMATE", "SPRITE_LASS", (35, 13), "LEFT"),
    ("MN_MK_NEWSIE", "SPRITE_BUG_CATCHER", (37, 20), "DOWN"),
    ("MN_MK_GROWER", "SPRITE_POKEFAN_F", (17, 29), "UP"),
];

impl GameDataSet {
    pub(super) fn materialize_mankato_valley(&mut self) -> Result<()> {
        let Some(city) = self.maps.get(CITY) else {
            return Ok(());
        };
        if city.attributes.tileset_name != "johto"
            || (city.attributes.width, city.attributes.height) != (24, 18)
            || city.events.warps.len() != 8
            || city.events.warps[6].target_map != "MN_MANKATO_PRAIRIE_LAB"
            || city.objects.len() != 7
            || city.objects[6].script != "MN_CASEY_GREYTAG"
            || ADDRESSES.iter().any(|a| {
                self.maps.contains_key(&a.name())
                    || self.runtime_map_metadata.contains_key(a.constant)
                    || !self.maps.contains_key(interiors::layout(a.suffix).template)
            })
        {
            return Ok(());
        }
        let Ok(original) = city
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()
        else {
            return Ok(());
        };
        if format!("{:x}", Sha256::digest(original)) != ORIGINAL {
            return Ok(());
        }
        let Some(sheet) = self.tilesets.get(&city.attributes.tileset_name) else {
            return Ok(());
        };
        if !["08", "09", "11", "d6", "d7", "d8", "db", "dd"]
            .iter()
            .all(|&id| {
                sheet
                    .collision
                    .get(id)
                    .is_some_and(|c| c.as_slice() == ["WALL"; 4])
            })
            || !sheet
                .collision
                .get("1a")
                .is_some_and(|c| c.as_slice() == ["WALL", "WALL", "WALL", "DOOR"])
            || !sheet
                .collision
                .get("dc")
                .is_some_and(|c| c.as_slice() == ["WALL", "WALL", "DOOR", "WALL"])
            || !sheet
                .collision
                .get("01")
                .is_some_and(|c| c.as_slice() == ["FLOOR"; 4])
        {
            return Ok(());
        }

        // The canoe-house footprint deliberately occupies the former west
        // pond walk. Restore a public two-square bypass immediately west of
        // it, not through the house or across the original pond rail. The
        // complete town fingerprint above authenticates the native tree
        // verge, but never bulldoze a custom event or overlapping actor.
        let bypass = [(13_usize, 15_usize), (13, 16)];
        let bypass_cell = |x: u16, y: u16| (26..=27).contains(&x) && (30..=33).contains(&y);
        let bypass_clear = sheet
            .collision
            .get("05")
            .is_some_and(|c| c.as_slice() == ["WALL"; 4])
            && bypass.iter().all(|&(x, y)| city.blocks[y * 24 + x] == 0x05)
            && !city.events.warps.iter().any(|w| bypass_cell(w.x, w.y))
            && !city.events.coord_events.iter().any(|e| bypass_cell(e.x, e.y))
            && !city.events.bg_events.iter().any(|e| bypass_cell(e.x, e.y))
            && !city.script_block_changes.iter().any(|e| {
                bypass.contains(&(usize::from(e.x / 2), usize::from(e.y / 2)))
            })
            && !city.objects.iter().any(|o| {
                (26_u16..=27).any(|x| (30_u16..=33).any(|y| {
                    x.abs_diff(o.x) <= u16::from(o.move_range_x)
                        && y.abs_diff(o.y) <= u16::from(o.move_range_y)
                }))
            });

        let mut city = city.clone();
        let mut dialogue: BTreeMap<String, Value> = serde_json::from_slice(include_bytes!(
            concat!(env!("OUT_DIR"), "/mankato_valley.json")
        ))?;
        for label in ADDRESSES
            .iter()
            .map(|a| a.script)
            .chain(NEIGHBORS.iter().map(|n| n.0))
        {
            let text = format!("{label}Text");
            ensure!(
                dialogue.contains_key(&text),
                "missing Mankato dialogue for {label}"
            );
            dialogue.insert(
                label.into(),
                json!([command("jumptextfaceplayer", &[&text])]),
            );
        }
        if dialogue
            .keys()
            .any(|key| self.map_scripts.contains_key(key))
        {
            return Ok(());
        }
        self.map_scripts.extend(dialogue);
        let mut events: Vec<Value> = city
            .map_event_section_commands
            .iter()
            .map(|row| json!({"command": row.command, "args": row.args}))
            .collect();
        let split = events
            .iter()
            .position(|e| e["command"] == "def_coord_events")
            .context("Mankato warp section")?;
        let mut additions = Vec::new();
        for (index, address) in ADDRESSES.iter().enumerate() {
            let sidewalk = 10 + 2 * u16::try_from(index)?;
            let (x, y) = address.door;
            address.install(&mut city);
            additions.push(warp(x, y, address.constant, 3));
            additions.push(warp(x, y + 1, TOWN, sidewalk));
            self.install_street_home(
                &city,
                Home {
                    name: address.name(),
                    constant: address.constant,
                    script: address.script,
                    sprite: address.sprite,
                    layout: interiors::layout(address.suffix),
                    guest: None,
                    exhibits: &[],
                },
                sidewalk,
            )?;
        }
        // Remove flower animation from the paved rows only. Each replaced
        // group has four floor cells. Leave all neighboring beds in bloom.
        for (x, y) in [
            (6, 3),
            (9, 3),
            (14, 6),
            (16, 6),
            (18, 6),
            (19, 6),
            (16, 7),
            (13, 8),
            (15, 11),
            (13, 13),
            (14, 13),
        ] {
            city.blocks[y * 24 + x] = 0x01;
        }
        // Join the canoe shop's front step to the boardwalk on its east.
        city.blocks[16 * 24 + 14] = 0x01;
        if bypass_clear {
            for (x, y) in bypass {
                city.blocks[y * 24 + x] = 0x01;
            }
        }
        events.splice(split..split, additions);
        for (script, sprite, tile, facing) in NEIGHBORS {
            let (actor, command) = resident(script, sprite, tile, facing);
            city.objects.push(actor);
            events.push(command);
            for key in [script.to_owned(), format!("{script}Text")] {
                city.scripts
                    .insert(key.clone(), self.map_scripts[&key].clone());
            }
        }
        self.publish_street(city, events)
    }

    /// Move only a saved player covered by a new footprint to its public sidewalk.
    /// Existing map events, party, facing and all progression remain unchanged.
    pub fn restore_mankato_valley_landing(&self, state: &mut GameState) {
        let OverworldMemory::Active { map_name, tile, .. } = &mut state.overworld else {
            return;
        };
        if map_name != CITY
            || !self.maps.get(CITY).is_some_and(|city| {
                city.events
                    .warps
                    .get(8)
                    .is_some_and(|w| w.target_map == ADDRESSES[0].constant)
                    && city
                        .events
                        .warps
                        .get(26)
                        .is_some_and(|w| w.target_map == ADDRESSES[9].constant)
            })
        {
            return;
        }
        let (Ok(x), Ok(y)) = (u16::try_from(tile.x), u16::try_from(tile.y)) else {
            return;
        };
        for address in &ADDRESSES {
            let (left, width) = address.frontage();
            let (door, row) = address.door;
            if (left..left + width).contains(&x) && (row - 3..=row).contains(&y) {
                tile.x = door as i16;
                tile.y = row as i16 + 1;
                return;
            }
        }
        if NEIGHBORS.iter().any(|n| n.2 == (x, y)) {
            tile.x -= 1;
        }
    }
}
