//! Bring the original Headwaters trainers into view on the through roads.
//! Keep their script IDs, defeat flags and optional detours intact.

use crystal_assets::GameDataSet;

type Post = (u16, u16, &'static str, u16);

pub(super) fn apply(data: &mut GameDataSet) {
    // Match the old actor and the blocks under the entire new sightline.
    // Keep one lane open after the win. The park has its own grass bypass
    // and the Fair and city invitations are authored separately.
    adjust(
        data,
        "MnR01C00R00",
        (32, 20, 3),
        &[(404, 2), (372, 186), (340, 2), (397, 2)],
        &[
            ("MN_R01_T01", (45, 27, "DOWN", 2), (40, 25, "UP", 5)),
            ("MN_R01_T02", (25, 29, "RIGHT", 2), (27, 25, "UP", 1)),
        ],
    );
    adjust(
        data,
        "MnR02C00R00",
        (30, 22, 3),
        &[(372, 157), (325, 128), (381, 49), (411, 155)],
        &[
            ("MN_R02_T02", (23, 19, "UP", 2), (24, 24, "DOWN", 1)),
            ("MN_R02_T01", (51, 21, "RIGHT", 1), (51, 21, "LEFT", 1)),
            ("MN_R02_T03", (47, 37, "UP", 2), (43, 24, "DOWN", 3)),
        ],
    );
    adjust(
        data,
        "MnR03C00R00",
        (24, 24, 3),
        &[
            (368, 2),
            (344, 243),
            (320, 235),
            (199, 2),
            (200, 233),
            (201, 2),
        ],
        &[
            ("MN_R03_T03", (15, 29, "UP", 2), (17, 30, "UP", 3)),
            ("MN_R03_T02", (15, 17, "RIGHT", 2), (15, 17, "RIGHT", 3)),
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
        "MnR05C00R01",
        (32, 24, 2),
        &[(582, 235)],
        &[("MN_R05_T01", (11, 37, "DOWN", 3), (12, 36, "RIGHT", 1))],
    );
    adjust(
        data,
        "MnR05C00R00",
        (32, 24, 3),
        &[(648, 114), (647, 134)],
        &[("MN_R05_T03", (19, 33, "RIGHT", 2), (16, 40, "LEFT", 1))],
    );
    adjust(
        data,
        "MnR06C00R01",
        (32, 20, 2),
        &[(332, 2), (300, 199), (268, 192)],
        &[("MN_R06_T01", (21, 21, "LEFT", 2), (25, 20, "UP", 3))],
    );
    adjust(
        data,
        "MnR07C00R00",
        (32, 24, 4),
        &[(456, 242)],
        &[("MN_R07_T06", (13, 31, "RIGHT", 4), (16, 28, "RIGHT", 1))],
    );
    adjust(
        data,
        "MnR08C00R01",
        (32, 24, 2),
        &[(554, 2), (553, 203)],
        &[("MN_R08_T01", (21, 37, "LEFT", 2), (20, 34, "LEFT", 2))],
    );
    adjust(
        data,
        "MnR08C00R00",
        (32, 24, 3),
        &[(77, 1)],
        &[("MN_R08_T07", (27, 17, "RIGHT", 2), (27, 5, "UP", 1))],
    );
    adjust(
        data,
        "MnR09C00R00",
        (32, 24, 3),
        &[(692, 1)],
        &[("MN_R09_T03", (41, 37, "RIGHT", 3), (41, 42, "DOWN", 1))],
    );
    adjust(
        data,
        "MnR10C00R00",
        (32, 20, 4),
        &[(358, 134), (357, 134)],
        &[("MN_R10_T02", (15, 25, "LEFT", 3), (12, 22, "LEFT", 1))],
    );
    adjust(
        data,
        "MnR11C00R02",
        (32, 24, 3),
        &[(593, 1), (594, 229)],
        &[("MN_R11_T01", (35, 23, "LEFT", 3), (34, 37, "RIGHT", 3))],
    );
    adjust(
        data,
        "MnR11C00R01",
        (32, 24, 5),
        &[(48, 229), (49, 2)],
        &[("MN_R11_T07", (33, 3, "LEFT", 1), (32, 2, "RIGHT", 3))],
    );
    adjust(
        data,
        "MnR12C00R01",
        (32, 8, 2),
        &[(61, 60), (93, 60), (125, 60)],
        &[("MN_R12_T01", (55, 1, "UP", 1), (59, 3, "DOWN", 3))],
    );
    adjust(
        data,
        "MnR13C00R00",
        (32, 24, 3),
        &[(649, 136), (650, 131)],
        &[("MN_R13_T02", (17, 39, "RIGHT", 3), (18, 41, "RIGHT", 3))],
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
    if (
        map.attributes.width,
        map.attributes.height,
        map.trainer_scripts.len(),
    ) != layout
        || blocks
            .iter()
            .any(|&(i, tile)| map.blocks.get(i) != Some(&tile))
    {
        return;
    }
    for &(script, (x, y, facing, radius), (nx, ny, direction, distance)) in edits {
        if !map.trainer_scripts.contains_key(script)
            || map
                .objects
                .iter()
                .any(|o| (o.x, o.y) == (nx, ny) && o.script != script)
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
        let Some(command) = map
            .map_event_section_commands
            .iter_mut()
            .find(|c| c.command == "object_event" && c.args.get(11).is_some_and(|id| id == script))
        else {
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
        for (room, road, outside, script) in [
            ("MnR01C00R00", (40, 20), (39, 20), "MN_R01_T01"),
            ("MnR01C00R00", (27, 24), (27, 23), "MN_R01_T02"),
            ("MnR02C00R00", (24, 25), (23, 25), "MN_R02_T02"),
            ("MnR02C00R00", (50, 21), (50, 22), "MN_R02_T01"),
            ("MnR02C00R00", (43, 26), (43, 28), "MN_R02_T03"),
            ("MnR03C00R01", (36, 1), (38, 1), "MN_R03_T01"),
            ("MnR03C00R00", (17, 17), (19, 17), "MN_R03_T02"),
            ("MnR03C00R00", (17, 27), (17, 26), "MN_R03_T03"),
            ("MnR05C00R01", (13, 36), (13, 35), "MN_R05_T01"),
            ("MnR05C00R00", (15, 40), (15, 39), "MN_R05_T03"),
            ("MnR06C00R01", (25, 17), (25, 16), "MN_R06_T01"),
            ("MnR07C00R00", (17, 28), (17, 27), "MN_R07_T06"),
            ("MnR08C00R01", (18, 34), (18, 33), "MN_R08_T01"),
            ("MnR08C00R00", (27, 4), (26, 4), "MN_R08_T07"),
            ("MnR09C00R00", (41, 43), (40, 43), "MN_R09_T03"),
            ("MnR10C00R00", (11, 22), (11, 21), "MN_R10_T02"),
            ("MnR11C00R02", (37, 37), (37, 36), "MN_R11_T01"),
            ("MnR11C00R01", (35, 2), (35, 1), "MN_R11_T07"),
            ("MnR12C00R01", (59, 6), (58, 6), "MN_R12_T01"),
            ("MnR13C00R00", (21, 41), (21, 40), "MN_R13_T02"),
        ] {
            for ((x, y), expected) in [(road, Some(script)), (outside, None)] {
                let session = data.overworld_session(room, TilePosition::new(x, y), 0)?;
                let seen = session.check_trainer_sight_checked()?;
                assert_eq!(
                    seen.as_ref().map(|t| t.script.as_str()),
                    expected,
                    "{room} ({x},{y})"
                );
            }
        }
        Ok(())
    }
}
