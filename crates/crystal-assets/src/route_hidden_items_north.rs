//! Readable northern-route caches at existing mushrooms, rocks, logs and flowers.
//! Native hidden-item events are optional, visible to Itemfinder and preserve all
//! authored geometry, trainers, story gates, collision and warp records.
use crate::runtime_script_authoring::{append_scene, command as c, refresh_event_section};
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use crystal_core::map::BackgroundEvent;
use serde_json::json;

type Point = (u16, u16);
struct Cache {
    map: &'static str,
    id: &'static str,
    item: &'static str,
    target: Point,
    approach: Point,
    ground: &'static str,
}

// Coordinates refer to the installed world, not editor metatiles. Each
// approach is native FLOOR even in green weather; no frozen water, Surf,
// waterfall, rock-smash or progression bypass is required to claim these.
const CACHES: &[Cache] = &[
    // Rocky North Shore mushroom pocket east of the main trail.
    Cache {
        map: "MnR11C00R01",
        id: "SHORE_MUSHROOM",
        item: "PP_UP",
        target: (55, 21),
        approach: (56, 21),
        ground: "WALL",
    },
    // Gold trail marker nestled in a cedar glade.
    Cache {
        map: "MnR12C00R00",
        id: "CEDAR_MARKER",
        item: "RARE_CANDY",
        target: (22, 23),
        approach: (22, 24),
        ground: "WALL",
    },
    // Lone glacial boulder beside the inlet; an advanced Dragon technique.
    Cache {
        map: "MnR13C00R01",
        id: "GLACIAL_BOULDER",
        item: "TM_DRAGONBREATH",
        target: (41, 7),
        approach: (41, 8),
        ground: "WALL",
    },
    // Mossy log at the dead end of the spur; search its foot from the west.
    Cache {
        map: "MnR14C00R00",
        id: "FALLEN_CEDAR",
        item: "MAX_ETHER",
        target: (55, 30),
        approach: (54, 30),
        ground: "FLOOR",
    },
    // Stone corner overlooking the dam; rewarding the rail-side excursion.
    Cache {
        map: "MnR15C00R00",
        id: "DAM_STONE",
        item: "TM_IRON_TAIL",
        target: (25, 19),
        approach: (25, 20),
        ground: "WALL",
    },
    // Remote ledge behind the upper wheat-field walking lanes.
    Cache {
        map: "MnR16C00R00",
        id: "PRAIRIE_LEDGE",
        item: "HP_UP",
        target: (49, 17),
        approach: (49, 16),
        ground: "WALL",
    },
    // A visibly split tree stump set into the pines below the trail.
    Cache {
        map: "MnR17C00R00",
        id: "SPLIT_STUMP",
        item: "TM_PROTECT",
        target: (33, 43),
        approach: (33, 44),
        ground: "WALL",
    },
    // Wildflower pocket on the inland side of the lakeshore. Not a second
    // reward for the Mille Lacs island research or fishing circuit.
    Cache {
        map: "MnR18C00R00",
        id: "SHORE_FLOWERS",
        item: "MYSTIC_WATER",
        target: (48, 3),
        approach: (48, 2),
        ground: "FLOOR",
    },
    // Red mushrooms at the forest fringe; a late Ghost/Specialist technique.
    Cache {
        map: "MnR19C00R01",
        id: "RED_MUSHROOMS",
        item: "TM_CURSE",
        target: (37, 7),
        approach: (38, 7),
        ground: "WALL",
    },
    // A rock face on the far side of the river trail, outside the main track.
    Cache {
        map: "MnR20C01R00",
        id: "BORDER_ROCK",
        item: "MAX_REVIVE",
        target: (15, 28),
        approach: (16, 28),
        ground: "WALL",
    },
];

fn collision<'a>(data: &'a GameDataSet, room: &MapModule, (x, y): Point) -> Option<&'a str> {
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return None;
    }
    let idx = usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2);
    let b = *room.blocks.get(idx)?;
    data.tilesets
        .get(&room.attributes.tileset_name)?
        .collision
        .get(&format!("{b:02x}"))?
        .get(usize::from(y % 2 * 2 + x % 2))
        .map(String::as_str)
}

fn occupied(room: &MapModule, (x, y): Point) -> bool {
    room.objects
        .iter()
        .any(|o| x.abs_diff(o.x) < o.move_range_x.max(1) && y.abs_diff(o.y) < o.move_range_y.max(1))
        || room.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
        || room.events.warps.iter().any(|e| (e.x, e.y) == (x, y))
        || room
            .events
            .coord_events
            .iter()
            .any(|e| (e.x, e.y) == (x, y))
        || room
            .script_block_changes
            .iter()
            .any(|e| e.x / 2 == x / 2 && e.y / 2 == y / 2)
}

impl GameDataSet {
    /// Appended after the existing discoveries and southern cache layer, so
    /// every established flag keeps its native save number.
    pub fn materialize_route_hidden_items_north(&mut self) -> Result<()> {
        self.install_northern_caches(CACHES)?;
        self.dam_stone_clue()
    }

    // Install after the new trail terrain and all older event numbers.
    pub(crate) fn install_arrowhead_caches(&mut self) -> Result<()> {
        let mut caches = Vec::new();
        for (map, id, item, x, y) in [
            ("MnElyShorePass", "TOR_POINT", "MAX_ETHER", 20, 3),
            ("MnElyShorePass", "SUNSET_CAIRN", "RARE_CANDY", 66, 69),
            ("MnBoundaryWaters", "ISLAND_JETTY", "MAX_REPEL", 114, 7),
            ("MnR13C00R00", "WIND_TOR", "PP_UP", 70, 27),
            ("MnR13C00R01", "CEDAR_BLIND", "MAX_REVIVE", 120, 35),
            ("MnR13C00R02", "TWIN_POND", "HP_UP", 118, 21),
        ] {
            caches.push(Cache { map, id, item, target: (x,y), approach: (x,y+1), ground: "WALL" });
        }
        self.install_northern_caches(&caches)
    }

    fn install_northern_caches(&mut self, caches: &[Cache]) -> Result<()> {
        for cache in caches {
            let label = format!("MN_OFFSHOOT_NORTH_{}", cache.id);
            let flag = format!("EVENT_{label}");
            let mut room = self
                .maps
                .get(cache.map)
                .with_context(|| cache.map.to_owned())?
                .clone();
            if self.story_event_script_constants.global.contains_key(&flag) {
                ensure!(
                    room.script_field_pickups
                        .iter()
                        .any(|p| p.source_script == label
                            && p.event_flag.as_deref() == Some(flag.as_str())
                            && p.item_id.as_deref() == Some(cache.item)),
                    "northern offshoot partial receipt {flag}"
                );
                continue;
            }
            let item = self
                .items
                .get(cache.item)
                .with_context(|| format!("native route reward {}", cache.item))?;
            if cache.item.starts_with("TM_") {
                ensure!(
                    item.tmhm_index.is_some_and(|v| (1..=50).contains(&v)),
                    "offshoot requires a real installed TM"
                );
            }
            ensure!(
                collision(self, &room, cache.target) == Some(cache.ground)
                    && collision(self, &room, cache.approach) == Some("FLOOR")
                    && cache.target.0.abs_diff(cache.approach.0)
                        + cache.target.1.abs_diff(cache.approach.1)
                        == 1
                    && !occupied(&room, cache.target)
                    && !occupied(&room, cache.approach)
                    && !self.map_scripts.contains_key(&label)
                    && !room.scripts.contains_key(&label),
                "northern offshoot placement {} {:?} ({:?}) -> {:?} ({:?})",
                cache.map,
                cache.approach,
                collision(self, &room, cache.approach),
                cache.target,
                collision(self, &room, cache.target)
            );
            let global = &mut self.story_event_script_constants.global;
            let next = global
                .iter()
                .filter(|(k, _)| k.starts_with("EVENT_"))
                .map(|(_, v)| *v)
                .max()
                .context("native events")?
                .checked_add(1)
                .context("northern cache flag overflow")?;
            u16::try_from(next)?;
            global.insert(flag.clone(), next);
            room.scripts.insert(
                label.clone(),
                json!([c("hiddenitem", &[cache.item, &flag])]),
            );
            room.events.bg_events.push(BackgroundEvent {
                x: cache.target.0,
                y: cache.target.1,
                event_type: "BGEVENT_ITEM".into(),
                script: label.clone(),
            });
            refresh_event_section(&mut room);
            let scripts = room
                .attributes
                .map_scripts_label
                .clone()
                .context("offshoot native scripts")?;
            let events = room
                .attributes
                .map_events_label
                .clone()
                .context("offshoot native events")?;
            self.map_scripts.extend(room.scripts.clone());
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                cache.map,
                &scripts,
                &events,
                &room,
            )?;
            self.maps.remove(cache.map);
            let revised = self.assemble_map_module_from_compiled_payloads(cache.map)?;
            ensure!(
                revised.objects == room.objects
                    && revised.events.warps == room.events.warps
                    && revised.events.coord_events == room.events.coord_events
                    && revised.blocks == room.blocks,
                "northern offshoot changed historic events or geometry"
            );
            ensure!(
                revised
                    .script_field_pickups
                    .iter()
                    .any(|p| p.source_script == label
                        && p.command == "hiddenitem"
                        && p.item_id.as_deref() == Some(cache.item)
                        && p.event_flag.as_deref() == Some(flag.as_str())
                        && p.quantity == 1),
                "native receipt/Itemfinder missing {label}"
            );
            self.maps.insert(cache.map.into(), revised);
        }
        Ok(())
    }

    fn dam_stone_clue(&mut self) -> Result<()> {
        // The west entrance sign currently points to the dam and Detroit
        // travel circuit, but nothing tells a player the optional metal
        // technique is hidden at the little west-bank stone ledge. Keep
        // every existing direction and append a physical local clue.
        const DAM_MAP: &str = "MnR15C00R00";
        const DAM_SIGN: &str = "MN_R15_SIGN_01Text";
        const MARKER: &str = "\"Old dam lesson\"";
        let room = &self.maps[DAM_MAP];
        ensure!(
            room.events.bg_events.iter().any(|e| e.script == "MN_R15_SIGN_01" && (e.x, e.y) == (3, 21))
                && room.events.bg_events.iter().any(|e| e.script == "MN_OFFSHOOT_NORTH_DAM_STONE" && (e.x, e.y) == (25, 19))
                && collision(self, room, (25, 20)) == Some("FLOOR"),
            "Route 15 real sign and stone cache approach"
        );
        if !room.scripts[DAM_SIGN].as_array().context("native dam sign")?.iter().any(|r| r["args"][0] == MARKER) {
            crate::world_quests_north::edit(self, DAM_MAP, |room| {
                append_scene(room, DAM_SIGN, "MnWestDamStoneText")
            })?;
        }
        Ok(())
    }
}
