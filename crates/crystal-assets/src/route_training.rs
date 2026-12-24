//! Headwaters road encounters. Existing event indices, trainer parties and
//! defeat callbacks stay intact. Movement starts at each native event tile.

mod iron_descent;
mod recruits;
pub(crate) mod river_valley;
mod terrain;

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use self::recruits::Recruit;
use crate::{GameDataSet, MapModule};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Post {
    tile: [u16; 2],
    movement: String,
    travel: [u16; 2],
    radius: u16,
}

type Posts = BTreeMap<String, BTreeMap<String, Post>>;

fn footing(data: &GameDataSet, map: &MapModule, [x, y]: [u16; 2]) -> bool {
    let width = map.attributes.width;
    if x / 2 >= width || y / 2 >= map.attributes.height {
        return false;
    }
    let index = usize::from(y / 2) * usize::from(width) + usize::from(x / 2);
    let Some(block) = map.blocks.get(index) else {
        return false;
    };
    let cell = usize::from((y % 2) * 2 + x % 2);
    data.tilesets
        .get(&map.attributes.tileset_name)
        .and_then(|tiles| tiles.collision.get(&format!("{block:02x}")))
        .and_then(|cells| cells.get(cell))
        .is_some_and(|tile| matches!(tile.as_str(), "FLOOR" | "TALL_GRASS"))
}

impl Post {
    fn perimeter(&self) -> impl Iterator<Item = [u16; 2]> {
        let [width, height] = self.travel;
        (0..=height).flat_map(move |dy| {
            (0..=width)
                .filter(move |&dx| dx == 0 || dx == width || dy == 0 || dy == height)
                .map(move |dx| [self.tile[0] + dx, self.tile[1] + dy])
        })
    }

    fn install(&self, room: &mut MapModule, id: &str) -> Result<()> {
        let Some(actor) = room.objects.iter_mut().find(|actor| {
            actor.script == id
                && actor.object_identifier.as_deref() == Some(id)
                && actor.object_type == "OBJECTTYPE_TRAINER"
                && [actor.x, actor.y] == self.tile
                && actor.radius > 0
        }) else {
            return Ok(());
        };
        let Some(row) = room.map_event_section_commands.iter_mut().find(|row| {
            row.command == "object_event"
                && row.args.len() == 13
                && row.args[9] == "OBJECTTYPE_TRAINER"
                && row.args[11] == id
        }) else {
            return Ok(());
        };
        let [width, height] = self.travel;
        let valid = match self.movement.as_str() {
            "PATROL_CLOCKWISE" | "PATROL_CLOCKWISE_SLOW" => width > 0 && height > 0,
            "WALK_LEFT_RIGHT" => width > 0 && height == 0,
            "WALK_UP_DOWN" => height > 0 && width == 0,
            "SPINCLOCKWISE" | "SPINCOUNTERCLOCKWISE" | "STANDING_UP" | "STANDING_DOWN"
            | "STANDING_RIGHT" | "STANDING_LEFT" => self.travel == [0, 0],
            _ => false,
        };
        ensure!(valid && (1..=5).contains(&self.radius), "invalid road post {id}");
        actor.spritemovedata = format!("SPRITEMOVEDATA_{}", self.movement);
        actor.move_range_x = width;
        actor.move_range_y = height;
        actor.radius = self.radius;
        // A pinned sight direction would survive a turn and see backwards.
        actor.sightline_direction_override =
            self.movement.strip_prefix("STANDING_").map(str::to_owned);
        row.args[3].clone_from(&actor.spritemovedata);
        row.args[4] = width.to_string();
        row.args[5] = height.to_string();
        row.args[10] = self.radius.to_string();
        Ok(())
    }
}

impl GameDataSet {
    /// Install the road roster after the garden and fixed approach posts,
    /// before the phone derives its list of available rematches.
    /// Returns the installed trainer IDs and their portrait templates.
    ///
    /// # Errors
    /// Reports malformed native trainer data or conflicting script identities.
    pub fn materialize_route_training(&mut self) -> Result<Vec<(String, String)>> {
        let posts: Posts = serde_json::from_str(include_str!(
            "../../../planning/minnesota/routes/trainer-movement.json"
        ))?;
        let mut additions: Vec<Recruit> = serde_json::from_slice(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/route_recruits.json"
        )))?;
        let valley = river_valley::install(self)?;
        let descent = iron_descent::install(self)?;
        // An edited pack can replace a road or supply its own encounter.
        // Only append to compatible sections. Never displace an occupant.
        additions.retain(|row| {
            (valley || !river_valley::new_post(&row.map, &row.id))
                && self.trainers.get(&row.id).is_none()
                && self.maps.get(&row.map).is_some_and(|map| {
                    footing(self, map, row.tile)
                        && !map.objects.iter().any(|o| [o.x, o.y] == row.tile)
                })
        });
        recruits::install(self, &additions)?;
        for (name, entries) in posts {
            let Some(map) = self.maps.get(&name) else {
                continue;
            };
            let mut reserved: BTreeSet<_> = map.objects.iter().map(|o| [o.x, o.y]).collect();
            reserved.extend(map.events.warps.iter().map(|e| [e.x, e.y]));
            reserved.extend(map.events.coord_events.iter().map(|e| [e.x, e.y]));
            reserved.extend(map.events.bg_events.iter().map(|e| [e.x, e.y]));
            let mut plans = Vec::new();
            for (id, post) in entries {
                let Some(request) = map.trainer_scripts.get(&id) else {
                    continue;
                };
                if request.trainer_id != id || request.event_flag.is_empty() {
                    continue;
                }
                if post.perimeter().all(|tile| {
                    (tile == post.tile || !reserved.contains(&tile)) && footing(self, map, tile)
                }) {
                    reserved.extend(post.perimeter());
                    plans.push((id, post));
                }
            }
            let map = self.maps.get_mut(&name).context("road section")?;
            for (id, post) in plans {
                post.install(map, &id)?;
            }
        }
        if valley {
            river_valley::publish(self)?;
        }
        if descent {
            iron_descent::publish(self)?;
        }
        Ok(additions.into_iter().map(|row| (row.id, row.template)).collect())
    }
}
