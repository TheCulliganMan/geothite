//! Small residential streets in the two opening towns. New door pairs and
//! speaking residents follow the existing slots, including the route wardens.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::world::session::OverworldSession;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::street_homes::{Home, Neighbor, resident, warp};
use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};

#[path = "neighborhood_homes/interiors.rs"]
pub(crate) mod interiors;

type Tile = (u16, u16);

struct Lot {
    name: &'static str,
    constant: &'static str,
    door: Tile,
    script: &'static str,
    sprite: &'static str,
    guest: Option<Neighbor>,
}

struct Street {
    name: &'static str,
    constant: &'static str,
    sheet: &'static str,
    digest: &'static str,
    warps: usize,
    actors: usize,
    homes: [Lot; 3],
    neighbors: &'static [Neighbor],
    // Full-floor blocks only. Keep colored paving, the dock, hidden items
    // and the two sides of the Winona checkpoint in their original positions.
    walk: &'static [Tile],
}

const STREETS: [Street; 2] = [
    Street {
        name: "MnWinona",
        constant: "MN_WINONA",
        sheet: "johto_glacier_rail",
        digest: "a3eb4e7a17e828d3744533e09a3e6bd910834dc1f78fc40d6ac2bbdaeddd767c",
        warps: 10,
        actors: 7,
        homes: [
            Lot {
                name: "MnWinonaNetHouse",
                constant: "MN_WINONA_NET_HOUSE",
                door: (19, 13),
                script: "MN_W_NET_MENDER",
                sprite: "SPRITE_FISHER",
                guest: Some(("MN_W_KNOT_KID", "SPRITE_TWIN", (8, 4), "LEFT")),
            },
            Lot {
                name: "MnWinonaQuiltHouse",
                constant: "MN_WINONA_QUILT_HOUSE",
                door: (7, 15),
                script: "MN_W_QUILTER",
                sprite: "SPRITE_GRANNY",
                guest: Some(("MN_W_PATCH_KID", "SPRITE_YOUNGSTER", (3, 3), "RIGHT")),
            },
            Lot {
                name: "MnWinonaBirdHouse",
                constant: "MN_WINONA_BIRD_HOUSE",
                door: (21, 7),
                script: "MN_W_BIRDER",
                sprite: "SPRITE_LASS",
                guest: None,
            },
        ],
        neighbors: &[
            ("MN_W_TREE_FAN", "SPRITE_YOUNGSTER", (5, 10), "RIGHT"),
            ("MN_W_COMMUTER", "SPRITE_GENTLEMAN", (10, 9), "UP"),
            ("MN_W_BERRY_KID", "SPRITE_BUG_CATCHER", (12, 22), "LEFT"),
            ("MN_W_DOCK_FAN", "SPRITE_POKEFAN_F", (21, 22), "RIGHT"),
            ("MN_W_RAIL_KID", "SPRITE_TWIN", (5, 6), "UP"),
            ("MN_W_SILK_FAN", "SPRITE_TEACHER", (11, 13), "LOOK_AROUND"),
            ("MN_W_TRAVELER", "SPRITE_COOLTRAINER_F", (16, 12), "UP"),
            ("MN_W_BOATMAN", "SPRITE_SAILOR", (23, 9), "RIGHT"),
            ("MN_W_MART_FAN", "SPRITE_GRAMPS", (10, 25), "LEFT"),
            ("MN_W_KITE_KID", "SPRITE_LASS", (16, 23), "LOOK_AROUND"),
        ],
        walk: &[(6, 16), (8, 16), (10, 16)],
    },
    Street {
        name: "MnRochester",
        constant: "MN_ROCHESTER",
        sheet: "johto_modern",
        digest: "b59c48222440f9b35a5d3c993acd621a6bc41214b88b2d9617d5be3b7e643642",
        warps: 12,
        actors: 4,
        homes: [
            Lot {
                name: "MnRochesterTeaHouse",
                constant: "MN_ROCHESTER_TEA_HOUSE",
                door: (25, 25),
                script: "MN_RC_NIGHT_NURSE",
                sprite: "SPRITE_TEACHER",
                guest: None,
            },
            Lot {
                name: "MnRochesterCameraHouse",
                constant: "MN_ROCHESTER_CAMERA_HOUSE",
                door: (15, 25),
                script: "MN_RC_PHOTOGRAPHER",
                sprite: "SPRITE_POKEFAN_M",
                guest: Some(("MN_RC_PORTRAIT_KID", "SPRITE_TWIN", (6, 3), "LEFT")),
            },
            Lot {
                name: "MnRochesterBikeHouse",
                constant: "MN_ROCHESTER_BIKE_HOUSE",
                door: (11, 17),
                script: "MN_RC_RIDER",
                sprite: "SPRITE_SUPER_NERD",
                guest: Some(("MN_RC_BIKE_DAD", "SPRITE_GRAMPS", (2, 3), "RIGHT")),
            },
        ],
        neighbors: &[
            ("MN_RC_HEART_FAN", "SPRITE_LASS", (8, 11), "UP"),
            ("MN_RC_CLINIC_VISITOR", "SPRITE_GRAMPS", (12, 6), "DOWN"),
            ("MN_RC_BACKER", "SPRITE_POKEFAN_F", (33, 13), "LEFT"),
            ("MN_RC_FOSSIL_KID", "SPRITE_YOUNGSTER", (20, 21), "DOWN"),
            ("MN_RC_POND_WATCH", "SPRITE_FISHER", (29, 26), "RIGHT"),
            ("MN_RC_WINDOW_FAN", "SPRITE_GRANNY", (5, 6), "DOWN"),
            ("MN_RC_RESEARCHER", "SPRITE_SCIENTIST", (20, 6), "RIGHT"),
            ("MN_RC_COLLECTOR", "SPRITE_SUPER_NERD", (34, 8), "LEFT"),
            (
                "MN_RC_RUNNER",
                "SPRITE_COOLTRAINER_M",
                (11, 12),
                "LOOK_AROUND",
            ),
            ("MN_RC_DANCER", "SPRITE_BEAUTY", (16, 12), "LEFT"),
            ("MN_RC_DRUMMER", "SPRITE_ROCKER", (28, 12), "DOWN"),
            ("MN_RC_BALL_KID", "SPRITE_BUG_CATCHER", (32, 20), "UP"),
            ("MN_RC_TIMEKEEPER", "SPRITE_GENTLEMAN", (7, 24), "RIGHT"),
            ("MN_RC_PICNIC_FAN", "SPRITE_TWIN", (18, 28), "LOOK_AROUND"),
            ("MN_RC_STREAM_FAN", "SPRITE_COOLTRAINER_F", (34, 28), "UP"),
        ],
        walk: &[
            (14, 26),
            (16, 26),
            (18, 26),
            (22, 26),
            (24, 26),
            (26, 26),
            (24, 20),
            (24, 28),
            (26, 28),
        ],
    },
];

impl Street {
    fn matches(&self, map: &MapModule) -> bool {
        if map.attributes.tileset_name != self.sheet
            || map.attributes.map_constant.as_deref() != Some(self.constant)
            || map.events.warps.len() != self.warps
            || map.objects.len() < self.actors
            || map.blocks.len()
                != usize::from(map.attributes.width) * usize::from(map.attributes.height)
        {
            return false;
        }
        let Ok(original) = map
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()
        else {
            return false;
        };
        format!("{:x}", Sha256::digest(original)) == self.digest
    }

    fn reserved(&self, tile: Tile) -> bool {
        self.homes.iter().any(|lot| {
            let (x, y) = lot.door;
            ((x - 1..=x + 2).contains(&tile.0) && (y - 3..=y).contains(&tile.1))
                || tile == (x, y + 1)
        }) || self.neighbors.iter().any(|n| n.2 == tile)
    }
}

impl GameDataSet {
    pub(super) fn materialize_neighborhood_homes(&mut self) -> Result<()> {
        let dialogue: BTreeMap<String, Value> = serde_json::from_slice(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/neighborhood_homes.json"
        )))?;
        for street in &STREETS {
            let Some(town) = self.maps.get(street.name) else {
                continue;
            };
            if !street.matches(town)
                || street.homes.iter().any(|lot| {
                    self.maps.contains_key(lot.name)
                        || self.runtime_map_metadata.contains_key(lot.constant)
                        || !self.maps.contains_key(interiors::layout(lot.name).template)
                })
                || town.objects.iter().any(|a| street.reserved((a.x, a.y)))
                || town
                    .events
                    .warps
                    .iter()
                    .any(|e| street.reserved((e.x, e.y)))
                || town
                    .events
                    .coord_events
                    .iter()
                    .any(|e| street.reserved((e.x, e.y)))
                || town
                    .events
                    .bg_events
                    .iter()
                    .any(|e| street.reserved((e.x, e.y)))
            {
                continue;
            }
            let Some(sheet) = self.tilesets.get(street.sheet) else {
                continue;
            };
            let cells = |id: &str, expected: [&str; 4]| {
                sheet
                    .collision
                    .get(id)
                    .is_some_and(|c| c.as_slice() == expected)
            };
            if !["08", "09", "11"].iter().all(|key| cells(key, ["WALL"; 4]))
                || !cells("1a", ["WALL", "WALL", "WALL", "DOOR"])
                || !cells("01", ["FLOOR"; 4])
            {
                continue;
            }
            let mut town = town.clone();
            for label in street
                .homes
                .iter()
                .map(|l| l.script)
                .chain(street.homes.iter().filter_map(|l| l.guest.map(|g| g.0)))
                .chain(street.neighbors.iter().map(|n| n.0))
            {
                let key = format!("{label}Text");
                let body = dialogue
                    .get(&key)
                    .with_context(|| format!("missing {key}"))?;
                self.map_scripts.insert(key.clone(), body.clone());
                self.map_scripts.insert(
                    label.to_owned(),
                    json!([command("jumptextfaceplayer", &[&key])]),
                );
            }
            let mut events: Vec<Value> = town
                .map_event_section_commands
                .iter()
                .map(|row| json!({"command":row.command,"args":row.args}))
                .collect();
            let split = events
                .iter()
                .position(|e| e["command"] == "def_coord_events")
                .context("town warp section")?;
            let width = usize::from(town.attributes.width);
            let block = |x: u16, y: u16| usize::from(y / 2) * width + usize::from(x / 2);
            let mut additions = Vec::new();
            for (i, lot) in street.homes.iter().enumerate() {
                let (x, y) = lot.door;
                let base = block(x, y);
                town.blocks[base - width..base - width + 2].copy_from_slice(&[0x08, 0x09]);
                town.blocks[base..base + 2].copy_from_slice(&[0x1a, 0x11]);
                let landing = u16::try_from(street.warps + 2 * i + 2)?;
                additions.push(warp(x, y, lot.constant, 3));
                additions.push(warp(x, y + 1, street.constant, landing));
                self.install_street_home(
                    &town,
                    Home {
                        name: lot.name.into(),
                        constant: lot.constant,
                        script: lot.script,
                        sprite: lot.sprite,
                        layout: interiors::layout(lot.name),
                        guest: lot.guest,
                    },
                    landing,
                )?;
            }
            for &(x, y) in street.walk {
                let at = block(x, y);
                let id = format!("{:02x}", town.blocks[at]);
                ensure!(
                    self.tilesets[street.sheet].collision[&id].as_slice() == ["FLOOR"; 4],
                    "street overlaps a fixture in {} at {x},{y}",
                    street.name
                );
                town.blocks[at] = 0x01;
            }
            events.splice(split..split, additions);
            for &(script, sprite, at, facing) in street.neighbors {
                let (actor, event) = resident(script, sprite, at, facing);
                town.objects.push(actor);
                events.push(event);
                for key in [script.to_string(), format!("{script}Text")] {
                    town.scripts
                        .insert(key.clone(), self.map_scripts[&key].clone());
                }
            }
            self.publish_street(town, events)?;
        }
        Ok(())
    }

    // A prior save replaces the freshly initialized live slots with its old
    // list. Keep only newcomers already in the normal spawn viewport, so they
    // are solid and can answer A on the first frame after Continue.
    pub(crate) fn arriving_neighbors(
        world: &OverworldSession,
        state: &GameState,
    ) -> Vec<&'static str> {
        let Some(street) = STREETS.iter().find(|s| s.name == world.map.name) else {
            return Vec::new();
        };
        let Some(saved) = state.map_object_overrides.get(street.name) else {
            return Vec::new();
        };
        street
            .neighbors
            .iter()
            .filter_map(|&(id, _, _, _)| {
                if saved.objects.contains_key(id) || saved.hidden_object_identifiers.contains(id) {
                    return None;
                }
                world.object_struct_slot(id).map(|_| id)
            })
            .collect()
    }

    /// Move an old outdoor position only if a new home or neighbor now occupies it.
    /// The original event slots, party, facing and progression stay intact.
    pub fn restore_neighborhood_landing(&self, state: &mut GameState) {
        let OverworldMemory::Active { map_name, tile, .. } = &mut state.overworld else {
            return;
        };
        let Some(street) = STREETS.iter().find(|s| s.name == map_name.as_str()) else {
            return;
        };
        let Some(town) = self.maps.get(street.name) else {
            return;
        };
        let (Ok(x), Ok(y)) = (u16::try_from(tile.x), u16::try_from(tile.y)) else {
            return;
        };
        for (i, lot) in street.homes.iter().enumerate() {
            let (door, row) = lot.door;
            if (door - 1..=door + 2).contains(&x)
                && (row - 3..=row).contains(&y)
                && town
                    .events
                    .warps
                    .get(street.warps + 2 * i)
                    .is_some_and(|w| w.target_map == lot.constant)
            {
                tile.x = door as i16;
                tile.y = (row + 1) as i16;
                return;
            }
        }
        if street.neighbors.iter().any(|n| {
            n.2 == (x, y)
                && town
                    .objects
                    .iter()
                    .any(|a| a.script == n.0 && (a.x, a.y) == (x, y))
        }) {
            tile.x -= 1;
        }
    }
}
