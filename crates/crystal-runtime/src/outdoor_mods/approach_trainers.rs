//! Bring the original Headwaters trainers into view on the through roads.
//! Keep their script IDs, defeat flags and optional detours intact.

use crystal_assets::GameDataSet;

type Post = (u16, u16, &'static str, u16);

pub(super) fn apply(data: &mut GameDataSet) {
    // Each post is (x, y, facing, sight distance). Match the blocks under
    // the new sightlines and the old roster before touching a route. Later
    // revisions already have additional trainers, including at Amy's post.
    adjust(
        data,
        "MnR01C00R00",
        (32, 20, 3),
        &[(438, 2), (406, 187), (374, 185), (460, 2), (428, 3), (396, 2)],
        &[
            ("MN_R01_T01", (45, 27, "DOWN", 2), (45, 27, "UP", 4)),
            ("MN_R01_T02", (25, 29, "RIGHT", 2), (25, 29, "UP", 5)),
        ],
    );
    adjust(
        data,
        "MnR02C00R00",
        (30, 22, 3),
        &[(325, 128), (381, 49), (411, 155)],
        &[
            ("MN_R02_T01", (51, 21, "RIGHT", 1), (51, 21, "LEFT", 1)),
            ("MN_R02_T03", (47, 37, "UP", 2), (43, 24, "DOWN", 3)),
        ],
    );
    adjust(
        data,
        "MnR03C00R01",
        (21, 8, 1),
        &[(18, 2)],
        &[("MN_R03_T01", (37, 1, "RIGHT", 1), (37, 1, "LEFT", 1))],
    );
    adjust(
        data,
        "MnR03C00R00",
        (24, 24, 3),
        &[(344, 243), (345, 1), (200, 233), (201, 2)],
        &[
            ("MN_R03_T03", (15, 29, "UP", 2), (15, 29, "RIGHT", 4)),
            ("MN_R03_T02", (15, 17, "RIGHT", 2), (15, 17, "RIGHT", 3)),
        ],
    );
}

fn adjust(
    data: &mut GameDataSet,
    room: &str,
    layout: (u16, u16, usize),
    blocks: &[(usize, u16)],
    edits: &[(&str, Post, Post)],
) {
    let Some(map) = data.maps.get_mut(room) else {
        return;
    };
    if (map.attributes.width, map.attributes.height, map.trainer_scripts.len()) != layout
        || blocks.iter().any(|&(i, tile)| map.blocks.get(i) != Some(&tile))
    {
        return;
    }
    for &(script, (x, y, facing, radius), (nx, ny, direction, distance)) in edits {
        if !map.trainer_scripts.contains_key(script)
            || map.objects.iter().any(|o| (o.x, o.y) == (nx, ny) && o.script != script)
        {
            continue;
        }
        let Some(actor) = map.objects.iter_mut().find(|o| {
            o.script == script
                && o.object_type == "OBJECTTYPE_TRAINER"
                && (o.x, o.y, o.radius) == (x, y, radius)
                && o.sightline_direction_override.as_deref() == Some(facing)
                && o.spritemovedata.strip_prefix("SPRITEMOVEDATA_STANDING_") == Some(facing)
        }) else {
            continue;
        };
        let Some(command) = map.map_event_section_commands.iter_mut().find(|c| {
            c.command == "object_event" && c.args.get(11).is_some_and(|id| id == script)
        }) else {
            continue;
        };
        actor.x = nx;
        actor.y = ny;
        actor.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{direction}");
        actor.sightline_direction_override = Some(direction.to_owned());
        actor.radius = distance;
        command.args[0] = nx.to_string();
        command.args[1] = ny.to_string();
        command.args[3].clone_from(&actor.spritemovedata);
        command.args[10] = distance.to_string();
    }
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result};
    use crystal_core::world::map::TilePosition;

    #[test]
    #[ignore = "requires the original Headwaters MN_APPROACH_PACK"]
    fn direct_road_sight() -> Result<()> {
        let path = std::env::var_os("MN_APPROACH_PACK").context("Headwaters pack path")?;
        let pack = crystal_assets::read_verified_compiled_game_pack(path)?;
        let mut data = pack.into_parts().1;
        super::apply(&mut data);
        for (room, road, bypass, script) in [
            ("MnR01C00R00", (45, 23), (45, 22), "MN_R01_T01"),
            ("MnR01C00R00", (25, 24), (25, 23), "MN_R01_T02"),
            ("MnR02C00R00", (50, 21), (50, 22), "MN_R02_T01"),
            ("MnR02C00R00", (43, 26), (43, 28), "MN_R02_T03"),
            ("MnR03C00R01", (36, 1), (38, 1), "MN_R03_T01"),
            ("MnR03C00R00", (19, 29), (20, 29), "MN_R03_T03"),
            ("MnR03C00R00", (17, 17), (19, 17), "MN_R03_T02"),
        ] {
            for ((x, y), expected) in [(road, Some(script)), (bypass, None)] {
                let session = data.overworld_session(room, TilePosition::new(x, y), 0)?;
                let seen = session.check_trainer_sight_checked()?;
                assert_eq!(seen.as_ref().map(|t| t.script.as_str()), expected, "{room} ({x},{y})");
            }
        }
        Ok(())
    }
}
