//! Hand-reviewed optional side-path rewards. Every pickup rests at a real
//! native offshoot landmark, 19–30 walking steps from the principal road.
//! The hidden rewards use the real Itemfinder and pickup command; visible
//! balls are append-only actors placed on non-articulation floor squares.
use crate::runtime_script_authoring::{command as c, refresh_event_section};
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use crystal_core::map::BackgroundEvent;
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::world::collision::{permissions, sample_collision};
use crystal_core::world::session::raw_event_tile_to_runtime_tile_checked;
use serde_json::json;

type Point = (u16, u16);
struct Cache {
    id: &'static str,
    map: &'static str,
    tile: Point,
    approaches: [Point; 2],
    item: &'static str,
    visible: bool,
    clue: Option<(&'static str, &'static str, &'static str)>,
}
// Reviewed actual d8df318e map renders and directed native movement graph:
// no chosen square intersects a trainer ray, native trigger, warp or actor;
// visible balls neither narrow the required route nor isolate another tile.
const SOUTH: &[Cache] = &[
    Cache {
        id: "R01_FERN_EDGE",
        map: "MnR01C00R00",
        tile: (32, 36),
        approaches: [(33, 36), (32, 37)],
        item: "MIRACLE_SEED",
        visible: true,
        clue: None,
    },
    Cache {
        id: "R02_WEST_BLOSSOMS",
        map: "MnR02C00R00",
        tile: (2, 38),
        approaches: [(3, 38), (2, 39)],
        item: "TM_ROAR",
        visible: false,
        clue: Some((
            "MN_R02_WEST_BOARDText",
            "Look by the blooms",
            "at the west fence.",
        )),
    },
    Cache {
        id: "R03_BLUFF_BOULDER",
        map: "MnR03C00R00",
        tile: (35, 34),
        approaches: [(35, 33), (35, 35)],
        item: "HARD_STONE",
        visible: false,
        clue: None,
    },
    Cache {
        id: "R04_ROSE_BOWER",
        map: "MnR04C00R00",
        tile: (42, 9),
        approaches: [(42, 8), (43, 9)],
        item: "TM_SWEET_SCENT",
        visible: false,
        clue: Some((
            "MN_R04_BRIDGE_SIGNText",
            "Check the rose bed",
            "north of here.",
        )),
    },
    Cache {
        id: "R05_CLIFF_FLOWERS",
        map: "MnR05C00R01",
        tile: (31, 22),
        approaches: [(31, 23), (30, 22)],
        item: "TM_DETECT",
        visible: true,
        clue: None,
    },
    Cache {
        id: "R06_BIRD_BOX",
        map: "MnR06C00R00",
        tile: (59, 39),
        approaches: [(59, 38), (58, 39)],
        item: "SHARP_BEAK",
        visible: false,
        clue: Some((
            "MN_R06_PIER_SIGNText",
            "Bird box eastward.",
            "Watch for feathers.",
        )),
    },
    Cache {
        id: "R07_LAKESIDE_PETALS",
        map: "MnR07C00R00",
        tile: (9, 12),
        approaches: [(9, 13), (8, 12)],
        item: "MYSTIC_WATER",
        visible: false,
        clue: None,
    },
    Cache {
        id: "R08_SHORE_PATH",
        map: "MnR08C00R01",
        tile: (52, 41),
        approaches: [(52, 40), (53, 41)],
        item: "PP_UP",
        visible: true,
        clue: None,
    },
    Cache {
        id: "R09_RIDGE_BOULDER",
        map: "MnR09C00R00",
        tile: (42, 32),
        approaches: [(42, 31), (42, 33)],
        item: "TM_DIG",
        visible: false,
        clue: Some((
            "MN_R09_SIGN_03Text",
            "A miner left gear",
            "by a ridge boulder.",
        )),
    },
    Cache {
        id: "R10_FIR_SPUR",
        map: "MnR10C01R00",
        tile: (15, 4),
        approaches: [(15, 5), (14, 4)],
        item: "ELIXER",
        visible: true,
        clue: None,
    },
];
impl Cache {
    fn script(&self) -> String {
        format!("MN_OFFSHOOT_SOUTH_{}", self.id)
    }
    fn flag(&self) -> String {
        format!("EVENT_{}", self.script())
    }
}
fn token<'a>(data: &'a GameDataSet, m: &MapModule, (x, y): Point) -> Option<&'a str> {
    if x >= m.attributes.width * 2 || y >= m.attributes.height * 2 {
        return None;
    }
    let at = usize::from(y / 2) * usize::from(m.attributes.width) + usize::from(x / 2);
    let b = m.blocks.get(at)?;
    data.tilesets
        .get(&m.attributes.tileset_name)?
        .collision
        .get(&format!("{b:02x}"))?
        .get(usize::from(2 * (y % 2) + x % 2))
        .map(String::as_str)
}
fn clear(m: &MapModule, (x, y): Point) -> bool {
    !m.objects.iter().any(|a| {
        let (dx, dy) = (a.x.abs_diff(x), a.y.abs_diff(y));
        match a.spritemovedata.as_str() {
            "SPRITEMOVEDATA_PATROL_CLOCKWISE" | "SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW" => {
                x >= a.x && y >= a.y && dx <= a.move_range_x && dy <= a.move_range_y
            }
            _ => dx < a.move_range_x.max(1) && dy < a.move_range_y.max(1),
        }
    }) && !m.events.warps.iter().any(|a| (a.x, a.y) == (x, y))
        && !m.events.coord_events.iter().any(|a| (a.x, a.y) == (x, y))
        && !m.events.bg_events.iter().any(|a| (a.x, a.y) == (x, y))
        && !m
            .script_block_changes
            .iter()
            .any(|a| (a.x / 2, a.y / 2) == (x / 2, y / 2))
}
fn flag(data: &mut GameDataSet, name: &str) -> Result<()> {
    let global = &mut data.story_event_script_constants.global;
    ensure!(
        !global.contains_key(name),
        "occupied southern pickup flag {name}"
    );
    let next = global
        .iter()
        .filter(|(k, _)| k.starts_with("EVENT_"))
        .map(|(_, v)| *v)
        .max()
        .context("native event constants")?
        .checked_add(1)
        .context("pickup event overflow")?;
    u16::try_from(next)?;
    global.insert(name.into(), next);
    Ok(())
}
fn clue(m: &mut MapModule, label: &str, first: &str, second: &str) -> Result<()> {
    let rows = m
        .scripts
        .get_mut(label)
        .with_context(|| format!("{} missing offshoot clue {label}", m.id))?
        .as_array_mut()
        .context("native clue rows")?;
    let done = rows.pop().context("empty sign text")?;
    ensure!(done["command"] == "done", "{label} missing done");
    rows.push(c("para", &[&format!("\"{first}\"")]));
    rows.push(c("line", &[&format!("\"{second}\"")]));
    rows.push(done);
    Ok(())
}
fn publish(data: &mut GameDataSet, mut m: MapModule) -> Result<()> {
    refresh_event_section(&mut m);
    let id = m.id.clone();
    data.map_scripts.extend(m.scripts.clone());
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        &id,
        m.attributes
            .map_scripts_label
            .as_deref()
            .context("southern pickup scripts")?,
        m.attributes
            .map_events_label
            .as_deref()
            .context("southern pickup events")?,
        &m,
    )?;
    data.maps.remove(&id);
    let mut updated = data.assemble_map_module_from_compiled_payloads(&id)?;
    updated.attributes = m.attributes;
    updated.blocks = m.blocks;
    ensure!(
        updated.objects == m.objects
            && updated.events.warps == m.events.warps
            && updated.events.bg_events == m.events.bg_events
            && updated.events.coord_events == m.events.coord_events,
        "southern pickup publication changed {id}"
    );
    data.maps.insert(id, updated);
    Ok(())
}
impl GameDataSet {
    pub fn materialize_route_hidden_items_south(&mut self) -> Result<()> {
        for cache in SOUTH {
            let script = cache.script();
            let receipt = cache.flag();
            let mut m = self
                .maps
                .get(cache.map)
                .context("south offshoot map")?
                .clone();
            if m.scripts.contains_key(&script) {
                continue;
            }
            let item = self
                .items
                .get(cache.item)
                .with_context(|| format!("missing southern reward {}", cache.item))?;
            if cache.item.starts_with("TM_") {
                ensure!(
                    item.tmhm_index.is_some_and(|i| (1..=50).contains(&i))
                        && item.tmhm_move.is_some(),
                    "{} is not a native TM",
                    cache.item
                );
                ensure!(
                    !self
                        .maps
                        .values()
                        .filter(|m| m.id.starts_with("Mn"))
                        .any(|m| m
                            .script_field_pickups
                            .iter()
                            .any(|p| p.item_id.as_deref() == Some(cache.item))
                            || m.script_item_grants.iter().any(|g| g.item_id == cache.item)),
                    "southern TM already gifted in Minnesota: {}",
                    cache.item
                );
            }
            for p in std::iter::once(cache.tile).chain(cache.approaches) {
                ensure!(
                    token(self, &m, p) == Some("FLOOR") && clear(&m, p),
                    "{} pickup or approach not clear FLOOR at {p:?}",
                    cache.map
                );
            }
            ensure!(
                cache
                    .approaches
                    .iter()
                    .all(|&(x, y)| x.abs_diff(cache.tile.0) + y.abs_diff(cache.tile.1) == 1),
                "offshoot approach is not adjacent"
            );
            flag(self, &receipt)?;
            if cache.visible {
                // New append-only object cloned from an exact native item ball.
                let mut actor = m
                    .objects
                    .iter()
                    .find(|o| o.object_type == "OBJECTTYPE_ITEMBALL")
                    .context("native item ball donor")?
                    .clone();
                actor.x = cache.tile.0;
                actor.y = cache.tile.1;
                actor.script = script.clone();
                actor.object_identifier = Some(script.clone());
                actor.label = None;
                actor.event_flag = receipt.clone();
                actor.sprite = "SPRITE_POKE_BALL".into();
                actor.sprite_has_facings = false;
                actor.spritemovedata = "SPRITEMOVEDATA_STANDING_DOWN".into();
                actor.move_range_x = 0;
                actor.move_range_y = 0;
                actor.radius = 0;
                actor.sightline_direction_override = None;
                actor.hram_x = -1;
                actor.hram_y = -1;
                actor.pal = 0;
                m.objects.push(actor);
                m.scripts
                    .insert(script.clone(), json!([c("itemball", &[cache.item, "1"])]));
            } else {
                m.events.bg_events.push(BackgroundEvent {
                    x: cache.tile.0,
                    y: cache.tile.1,
                    event_type: "BGEVENT_ITEM".into(),
                    script: script.clone(),
                });
                m.scripts.insert(
                    script.clone(),
                    json!([c("hiddenitem", &[cache.item, &receipt])]),
                );
            }
            if let Some((label, first, second)) = cache.clue {
                clue(&mut m, label, first, second)?
            }
            publish(self, m)?;
            let map = &self.maps[cache.map];
            ensure!(
                map.script_field_pickups
                    .iter()
                    .any(|p| p.source_script == script
                        && p.item_id.as_deref() == Some(cache.item)
                        && p.event_flag.as_deref() == Some(receipt.as_str())
                        && p.quantity == 1
                        && p.command
                            == if cache.visible {
                                "itemball"
                            } else {
                                "hiddenitem"
                            }),
                "{} missing actual native pickup/Itemfinder receipt",
                cache.id
            );
        }
        Ok(())
    }
    /// Compatibility: an older save exactly under a newly installed visible,
    /// uncollected ball moves to its reviewed adjacent floor. No other saves
    /// or world/story/player state are modified.
    pub fn restore_route_hidden_items_south_landing(&self, state: &mut GameState) -> Result<()> {
        let Some((name, tile, _, _)) = state.overworld.snapshot_identity() else {
            return Ok(());
        };
        let Some(cache) = SOUTH.iter().find(|c| {
            c.visible
                && c.map == name
                && raw_event_tile_to_runtime_tile_checked(c.tile.0, c.tile.1) == Some(tile)
        }) else {
            return Ok(());
        };
        let flag = cache.flag();
        if state
            .flags
            .is_event_flag_set(&flag)
            .map_err(|e| anyhow::anyhow!("southern pickup flag: {e:?}"))?
        {
            return Ok(());
        }
        let at =
            raw_event_tile_to_runtime_tile_checked(cache.approaches[0].0, cache.approaches[0].1)
                .context("southern legacy landing")?;
        let mut session = self.overworld_session(name, at, state.frame_counter)?;
        self.apply_saved_overworld_overrides(&mut session, state)?;
        let occupied = session.occupied_tiles_checked()?;
        let landing = cache
            .approaches
            .into_iter()
            .filter_map(|(x, y)| raw_event_tile_to_runtime_tile_checked(x, y))
            .find(|&p| {
                sample_collision(&session.map, &session.tileset, p)
                    .is_some_and(|s| s.permission == permissions::FLOOR)
                    && occupied.iter().all(|a| a.tile != p)
            })
            .context("southern old-save item ball approaches occupied")?;
        if let OverworldMemory::Active { tile, .. } = &mut state.overworld {
            *tile = landing;
        }
        Ok(())
    }
}
