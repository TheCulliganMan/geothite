//! Give the retired road crews independent off-road posts and conversations.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

use super::Point;
use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::authored_town_geometry::kind;
use crate::grand_marais_modpack::authoring::command;
use crate::northstar_public_roads::GATES;
use crate::{CompiledGamePack, MapModule, northstar_story_revision};

#[derive(Deserialize)]
struct Shift {
    at: Point,
    face: String,
}

pub(super) fn install(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    let mut shifts: BTreeMap<String, Shift> = serde_json::from_value(story["trail_shifts"].clone())?;
    for posts in GATES.chunk_by(|a, b| a.map == b.map) {
        let name = posts[0].map;
        let mut map = pack.data.maps.get(name).context(name)?.clone();
        remove_road_callback(&mut map)?;
        for post in posts {
            // The upper pool still calls this movement from its current check.
            map.scripts.retain(|label, _| {
                !label.starts_with(post.root) || label == "MnMPNorthCheckOneStep"
            });
            for (id, period, mask) in [
                (post.actors[0], "Day", 0b011),
                (post.actors[1], "Night", 0b100),
            ] {
                let shift = shifts.remove(id).with_context(|| format!("missing shift for {id}"))?;
                let station = post.root.trim_start_matches("Mn").trim_end_matches("Check");
                let script = format!("MnShift{station}{period}Talk");
                place(pack, &mut map, id, shift, script, mask, &story["character_dialogue"][name])?;
            }
        }
        northstar_story_revision::publish(pack, map)?;
    }
    ensure!(shifts.is_empty(), "unknown road crew members: {:?}", shifts.keys());
    Ok(())
}

fn remove_road_callback(map: &mut MapModule) -> Result<()> {
    let callback = format!("MnPublicRoads{}Open", map.id.trim_start_matches("Mn"));
    ensure!(map.scripts.remove(&callback).is_some(), "missing {callback}");
    map.map_script_section_commands.retain(|row| {
        !(row.command == "callback" && row.args.get(1) == Some(&callback))
    });
    for (index, row) in map.map_script_section_commands.iter_mut().enumerate() {
        row.command_index = index;
    }
    if map.id == "MnGrandMarais" {
        // Entering by water also ran the old inward disappear script.
        map.events.coord_events.retain(|e| e.script_name != "MnMaraisCoastWaterIn");
        map.scripts.remove("MnMaraisCoastWaterIn");
    }
    Ok(())
}

fn place(
    pack: &CompiledGamePack,
    map: &mut MapModule,
    id: &str,
    shift: Shift,
    script: String,
    mask: i16,
    dialogue: &Value,
) -> Result<()> {
    let [x, y] = shift.at;
    ensure!(kind(pack, map, shift.at)? == "FLOOR", "invalid post for {id}");
    let front = match shift.face.as_str() {
        "DOWN" => [x, y + 1],
        "UP" if y > 0 => [x, y - 1],
        "RIGHT" => [x + 1, y],
        "LEFT" if x > 0 => [x - 1, y],
        _ => anyhow::bail!("invalid facing for {id}"),
    };
    ensure!(kind(pack, map, front)? == "FLOOR", "no approach to {id}");
    for tile in [shift.at, front] {
        ensure!(
            !map.objects.iter().any(|o| [o.x, o.y] == tile)
                && !map.events.warps.iter().any(|e| [e.x, e.y] == tile)
                && !map.events.coord_events.iter().any(|e| [e.x, e.y] == tile)
                && !map.events.bg_events.iter().any(|e| [e.x, e.y] == tile),
            "occupied post or approach for {id}"
        );
    }
    let actor = map
        .objects
        .iter_mut()
        .find(|o| o.object_identifier.as_deref() == Some(id))
        .with_context(|| format!("missing road worker {id}"))?;
    actor.x = x;
    actor.y = y;
    actor.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{}", shift.face);
    actor.hram_x = -1;
    actor.hram_y = mask;
    let text = format!("{script}Text");
    let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(dialogue[&text].clone())
        .with_context(|| format!("road crew dialogue {id}/{text}"))?;
    actor.script = script.clone();
    let talk = json!([command("jumptextfaceplayer", &[&text])]);
    ensure!(
        map.scripts.insert(script, talk).is_none()
            && map.scripts.insert(text, authored_dialogue::compile(&pages)?).is_none(),
        "duplicate conversation for {id}"
    );
    Ok(())
}
