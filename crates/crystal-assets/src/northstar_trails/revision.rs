//! Lake Country trails, roadside shifts and the Minneapolis dispatch story.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{Access, Point, Stroke, gates, layout, mazes, protected_blocks, shifts};
use crate::authored_town_geometry::{kind, reachable};
use crate::grand_marais_modpack::authoring;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, authored_town_publication,
    northstar_friend, northstar_hidden_items, northstar_journey_revision,
};

const ROUTES: &str = include_str!("../../../../planning/minnesota/routes/trails-v01.json");

/// Builds standard and hosted Trails editions with the Lake Country save lineage.
///
/// # Errors
/// Rejects a different parent pair, stale terrain, inaccessible discoveries,
/// invalid dialogue or editions that differ beyond the standard hosted overlays.
pub fn build_northstar_trails(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let story: Value =
        serde_json::from_str(include_str!("../../../../planning/minnesota/story.json"))?;
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::LAKECOUNTRY_V2_PAIR,
        36,
        northstar_friend::TRAILS,
        |pack| {
            install(pack, &story)?;
            northstar_journey_revision::install_dialogue_section(
                pack,
                &story["trail_discovery_dialogue"],
            )?;
            northstar_journey_revision::install_dialogue_section(pack, &story["trail_ice_dialogue"])
        },
    )
}

fn install(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    let plans: BTreeMap<String, Vec<Stroke>> = serde_json::from_str(ROUTES)?;
    for (name, strokes) in plans {
        let mut map = pack.data.maps.get(&name).with_context(|| name.clone())?.clone();
        let access = if name == "MnR06C00R01" {
            Access::Detour(pine_fork(pack, &map)?)
        } else {
            Access::Land
        };
        map.blocks = layout(pack, &map, &strokes, access)
            .with_context(|| format!("revising {name}"))?;
        match name.as_str() {
            "MnR09C01R01" => {
                discovery(pack, &mut map, "R09_QUARRY", "NUGGET", [24, 0], [54, 9], [53, 9])?;
            }
            "MnR12C00R01" => gunflint_clearing(pack, &mut map)?,
            "MnR13C00R02" => {
                discovery(pack, &mut map, "R13_POND", "ELIXER", [34, 31], [54, 15], [55, 15])?;
            }
            "MnR19C00R00" => rail_crossing(pack, &mut map)?,
            _ => {}
        }
        authored_town_publication::replace(pack, map)?;
    }
    mazes::install(pack)?;
    gates::install(pack, story)?;
    shifts::install(pack, &story["trail_shifts"])
}

// The two arms already join at the Fishing Guru's pier, across the north
// seam. Prove that detour on the original paths before opening the bank.
fn pine_fork(pack: &CompiledGamePack, lower: &MapModule) -> Result<[Point; 2]> {
    let upper = pack.data.maps.get("MnR06C00R00").context("pine pier")?;
    for (map, direction, other) in [(lower, "north", upper), (upper, "south", lower)] {
        ensure!(
            map.attributes.connections.iter().any(|connection| {
                connection.direction == direction
                    && connection.target_map == other.id
                    && connection.offset == 0
            }),
            "pine pier connection changed"
        );
    }
    let edge = 2 * upper.attributes.height - 1;
    for x in [40, 50] {
        ensure!(
            kind(pack, lower, [x, 0])? == "FLOOR" && kind(pack, upper, [x, edge])? == "FLOOR",
            "pine pier entrance changed"
        );
    }
    ensure!(
        reachable(pack, upper, [40, edge], false)?.contains(&[50, edge]),
        "pine pier arms no longer connect"
    );
    Ok([[40, 0], [50, 0]])
}

pub(super) fn discovery(
    pack: &mut CompiledGamePack,
    map: &mut MapModule,
    id: &str,
    item: &str,
    entry: Point,
    tile: Point,
    approach: Point,
) -> Result<()> {
    let occupied = protected_blocks(map);
    let distance = u32::from(tile[0].abs_diff(approach[0]))
        + u32::from(tile[1].abs_diff(approach[1]));
    let stop = |p| -> Result<bool> {
        Ok(matches!(kind(pack, map, p)?, "FLOOR" | "HOP_LEFT" | "HOP_RIGHT" | "HOP_DOWN"))
    };
    ensure!(
        pack.data.items.contains_key(item)
            && distance == 1
            && !occupied.contains(&[tile[0] / 2, tile[1] / 2])
            && !occupied.contains(&[approach[0] / 2, approach[1] / 2])
            && (stop(tile)? || kind(pack, map, tile)? == "WALL")
            && matches!(kind(pack, map, entry)?, "FLOOR" | "TALL_GRASS")
            && stop(approach)?
            && crate::northstar_cave_geometry::resting_tiles(pack, map, entry, false)?
                .contains(&approach),
        "unavailable walking discovery {id}"
    );
    northstar_hidden_items::place(pack, map, id, tile, item)
}

fn gunflint_clearing(pack: &CompiledGamePack, map: &mut MapModule) -> Result<()> {
    ensure!(kind(pack, map, [3, 7])? == "FLOOR", "Gunflint clearing");
    let pickup = map
        .objects
        .iter_mut()
        .find(|object| object.script == "MN_R12_ITEM_03")
        .context("Gunflint Max Repel")?;
    ensure!(
        [pickup.x, pickup.y] == [23, 7]
            && pickup.object_type == "OBJECTTYPE_ITEMBALL"
            && pickup.event_flag == "EVENT_MN_R12_ITEM_03",
        "Gunflint pickup changed"
    );
    // Keep the same object slot, script and receipt for existing saves.
    pickup.x = 3;
    ensure!(
        reachable(pack, map, [22, 0], false)?.contains(&[4, 7]),
        "Gunflint clearing cannot be approached"
    );
    authoring::refresh_event_section(map);
    Ok(())
}

fn rail_crossing(pack: &CompiledGamePack, map: &mut MapModule) -> Result<()> {
    // The last dry step is the walkable north half of the rail block.
    for y in 22..=24 {
        ensure!(kind(pack, map, [43, y])? == "FLOOR", "rail crossing");
    }
    let trainer = map
        .objects
        .iter_mut()
        .find(|object| object.script == "MN_R19_T01")
        .context("prairie crossing trainer")?;
    ensure!(
        [trainer.x, trainer.y] == [43, 21]
            && trainer.object_type == "OBJECTTYPE_TRAINER"
            && trainer.sightline_direction_override.as_deref() == Some("DOWN")
            && trainer.radius == 2,
        "prairie crossing trainer changed"
    );
    trainer.radius = 3;
    authoring::refresh_event_section(map);
    Ok(())
}
