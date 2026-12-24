//! Private staging input for the read-only guide. Sample compiled terrain and
//! trainer sight at map setup without loading a save or advancing game time.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_assets::{GameDataSet, northstar_friend};
use crystal_core::world::collision::{
    PlayerTraversalState, can_enter_tile, can_jump_ledge, sample_collision,
};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::{
    LedgeJumpOutcome, PlayerMovementState, StepOptions, StepOutcome, attempt_ledge_jump, attempt_step,
};
use crystal_core::world::session::{
    OverworldSession, connection_for_tile_checked, object_event_initial_facing,
};
use serde_json::{Value, json};

const DIRECTIONS: [Direction; 4] = [
    Direction::Up,
    Direction::Right,
    Direction::Down,
    Direction::Left,
];

fn room(data: &GameDataSet, name: &str) -> Result<Value> {
    let module = &data.maps[name];
    let map = data.overworld_map(name)?;
    let tileset = data.tileset_collision(&module.attributes.tileset_name)?;
    let width = i16::try_from(module.attributes.width * 2)?;
    let height = i16::try_from(module.attributes.height * 2)?;
    let mut rows = Vec::new();
    let mut seams = Vec::new();
    let mut jumps = Vec::new();
    let mut legend = BTreeMap::new();
    let options = StepOptions {
        force_step_after_turn: true,
        ..StepOptions::default()
    };
    for y in 0..height {
        let mut row = String::new();
        for x in 0..width {
            let tile = TilePosition::new(x, y);
            let sample = sample_collision(&map, &tileset, tile).context("missing collision")?;
            legend.entry(sample.permission).or_insert_with(|| {
                &data.tilesets[&module.attributes.tileset_name].collision
                    [&format!("{:02x}", sample.metatile_id)][sample.quadrant]
            });
            let mut mask = 0u8;
            if DIRECTIONS
                .into_iter()
                .any(|dir| can_enter_tile(&map, &tileset, tile, dir, PlayerTraversalState::Walk))
            {
                mask = 16;
                for (i, dir) in DIRECTIONS.into_iter().enumerate() {
                    let mut player = PlayerMovementState::new(tile);
                    // Input checks ledges before normal steps. The skipped tile
                    // cannot trigger sight, occupancy or a walk-over event.
                    if can_jump_ledge(&map, &tileset, tile, dir, options.stride_tiles) {
                        if let LedgeJumpOutcome::Jumped { to, .. } =
                            attempt_ledge_jump(&mut player, dir, &map, &tileset, options)
                        {
                            jumps.push([x, y, to.x, to.y]);
                        }
                        continue;
                    }
                    let StepOutcome::Moved { to, .. } =
                        attempt_step(&mut player, dir, &map, &tileset, options)
                    else {
                        continue;
                    };
                    if (0..width).contains(&to.x) && (0..height).contains(&to.y) {
                        mask |= 1 << i;
                    } else if let Some(trigger) = connection_for_tile_checked(&map, to)? {
                        // An edge may be wider than the destination. Only the
                        // lanes resolved by the runtime can be used as links.
                        if let Ok(transition) = data.resolve_connection_transition(&trigger) {
                            let dst = transition.destination;
                            seams.push(json!({"x":x,"y":y,"to":dst.map_name,"toX":dst.tile.x,"toY":dst.tile.y,
                                "direction":trigger.connection.direction}));
                        }
                    }
                }
            }
            write!(row, "{:02x}{mask:02x}", sample.permission)?;
        }
        rows.push(row);
    }
    let mut session = OverworldSession::with_events_and_objects(
        map,
        module.events.clone(),
        module.objects.clone(),
        tileset,
        TilePosition::new(0, 0),
    );
    let mut actors = Vec::new();
    for (i, actor) in module.objects.iter().enumerate() {
        let mut sight = Vec::new();
        if actor.object_type == "OBJECTTYPE_TRAINER" && actor.radius > 0 {
            let origin = TilePosition::new(i16::try_from(actor.x)?, i16::try_from(actor.y)?);
            // Regional patrols may use eight squares even with a shorter
            // authored range. The core decides visibility and line of sight.
            for distance in 1..=i16::try_from(actor.radius.max(8))? {
                for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                    let x = origin.x + dx * distance;
                    let y = origin.y + dy * distance;
                    if !(0..width).contains(&x) || !(0..height).contains(&y) {
                        continue;
                    }
                    session.player.tile = TilePosition::new(x, y);
                    session.begin_map_object_setup();
                    session.finish_map_object_setup()?;
                    if session
                        .check_trainer_sight_checked_with_filter(|o| o.script == actor.script)?
                        .is_some()
                    {
                        sight.push([x, y]);
                    }
                }
            }
        }
        let movement = &session.objects[i].spritemovedata;
        let facing = object_event_initial_facing(movement);
        actors.push(json!({"script":actor.script,"facing":facing,"sightOverride":actor.sightline_direction_override,
            "movement":movement,"sight":sight}));
    }
    // Keep the published subset limited to encounter slots and their
    // conditions. No raw script streams or game state enter the public site.
    let mut encounters = Vec::new();
    if let Some(wild) = data.wild_encounters_for_map(name) {
        if let Some(table) = &wild.grass {
            encounters.push(json!({"method":"grass","rates":wild.grass_rates,"slots":table}));
        }
        if let Some(table) = &wild.water {
            encounters.push(json!({"method":"water","rate":wild.water_rate,"slots":table}));
        }
        for zone in &wild.zones {
            encounters.push(json!({"method":"grass","zone":zone.id,"bounds":[zone.min_x,zone.min_y,zone.max_x,zone.max_y],
                "rates":zone.grass_rates,"slots":zone.grass}));
        }
        for (id, swarm) in &wild.swarm_overrides {
            encounters.push(json!({"method":"swarm","swarm":id,"flag":swarm.engine_flag,
                "rates":swarm.grass_rates,"slots":swarm.grass}));
        }
    }
    if let Some(field) = data.field_encounters.get(name) {
        for (method, table) in &field.tables {
            encounters.push(json!({"method":method,"slots":table}));
        }
    }
    Ok(
        json!({"width":width,"height":height,"rows":rows,"legend":legend,"seams":seams,"jumps":jumps,
        "actors":actors,"encounters":encounters}),
    )
}

#[path = "atlas.rs"]
mod atlas;

pub(super) fn export(
    data: &GameDataSet,
    manifest: &Value,
    index: &Value,
    out: &Path,
) -> Result<()> {
    let mut rooms = BTreeMap::new();
    for view in manifest["maps"].as_array().context("views")? {
        for section in view["sections"].as_array().context("sections")? {
            let id = section["map"].as_str().context("room")?;
            let spatial = room(data, id).with_context(|| format!("reviewing {id}"))?;
            ensure!(rooms.insert(id, spatial).is_none(), "repeated room {id}");
        }
    }
    let mut catalog = BTreeMap::new();
    for post in index["posts"].as_array().context("trainers")? {
        for team in post["teams"].as_array().context("teams")? {
            let id = team["id"].as_str().context("party ID")?;
            let party = data
                .trainers
                .get(id)
                .context("party")?
                .party
                .iter()
                .map(|p| json!({"species":p.species,"level":p.level}))
                .collect::<Vec<_>>();
            catalog.insert(id, party);
        }
    }
    let stop = &northstar_friend::STOPS[2];
    let world = serde_json::from_slice(&fs::read(out.join("world-audit.json"))?)?;
    let review = json!({"atlas":atlas::previews(out, manifest, &world)?, "schema":1, "source":index["source"],"packSha256": index["packSha256"],
        "contentSha256":index["contentSha256"],"version":index["version"],"edition":index["edition"],
        "practice":{"flags":northstar_friend::PRACTICE,"actor":stop.actor,"completion":stop.done},
        "rooms": rooms,"catalog":catalog,
        "manifestSha256":super::hash(&out.join("manifest.json"))?,
        "trainersSha256":super::hash(&out.join("trainers.json"))?,
        "worldSha256":super::hash(&out.join("world-audit.json"))?});
    fs::write(out.join("review-input.json"), serde_json::to_vec(&review)?)?;
    Ok(())
}
