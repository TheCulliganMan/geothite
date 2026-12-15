//! Map-local review of both lake approaches and the optional Granite Den study.
use anyhow::{Context, Result};
use serde_json::Value;

use super::{CLAW, ITASCA, LENS, MILLE, STUDY};
use crate::authored_dialogue::AuthoredDialoguePage;
use crate::authored_route_surface::walking_map_distances;
use crate::grand_marais_modpack::authoring::command as c;
use crate::{authored_town_geometry, read_verified_compiled_game_pack};

#[test]
fn beacon_directions_name_the_rod_and_each_rock_without_visual_cues() -> Result<()> {
    let story: Value =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/story.json"))?;
    let maps = &story["beacon_trails"];
    for (id, label, destination, action) in [
        ("MnMilleLacs", "MnLakeBothText", "ROUTE 3", "GOOD ROD"),
        ("MnMilleLacs", "MnLakeKeyText", "ROUTE 3", "GOOD ROD"),
        ("MnMilleLacs", "MnLakeStartText", "FOCUS BAND", "Hook two"),
        ("MnMilleLacs", "MnLakeAwardText", "FOCUS BAND", "1 HP"),
        ("MnMilleLacs", "MnLakeAwardFullText", "FOCUS BAND", "slot"),
        ("MnLeechLake", "MnLoonCharmText", "BRIGHTPOWDER", "hold"),
        ("MnLeechLake", "MnLoonCharmFullText", "BRIGHTPOWDER", "slot"),
        (
            "MnBemidji",
            "MnCanoeFindBothText",
            "LAKE ITASCA",
            "MILLE LACS",
        ),
        (
            "MnBemidji",
            "MnCanoeFindBothText",
            "WHIRLPOOL",
            "Face right",
        ),
        ("MnBemidji", "MnCanoeLensText", "SCOPE LENS", "both rocks"),
        (
            "MnBemidji",
            "MnCanoeFindItascaText",
            "LAKE ITASCA",
            "Face right",
        ),
        (
            "MnBemidji",
            "MnCanoeFindMilleText",
            "MILLE LACS",
            "Face right",
        ),
        (
            "MnLeechLake",
            "MN_LEECH_SHORE_FISHERText",
            "east bank",
            "WHIRLPOOL",
        ),
        ("MnR17Cave1F", "MnGraniteDarkText", "ROUTE 1", "FLASH"),
    ] {
        let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(maps[id][label].clone())?;
        let words = pages
            .into_iter()
            .flat_map(|page| page.lines)
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            words.contains(destination) && words.contains(action),
            "{label}: {words}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn beacon_eddies_open_only_the_carved_rocks() -> Result<()> {
    let pack = read_verified_compiled_game_pack(
        std::env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?,
    )?;
    for (id, bank, [x, y], name, flag, other) in [
        (
            "MnLakeItasca",
            [26, 21],
            [36, 4],
            "MnCanoeItasca",
            ITASCA,
            MILLE,
        ),
        (
            "MnMilleLacs",
            [29, 22],
            [42, 8],
            "MnCanoeMille",
            MILLE,
            ITASCA,
        ),
    ] {
        let room = &pack.data.maps[id];
        // Ordinary Surf reach excludes a current that would push the rider back.
        let closed = authored_town_geometry::reachable(&pack, room, bank, true)?;
        assert!(closed.contains(&[x, y + 1]), "approach at {id}");
        assert!(!closed.contains(&[x, y]), "cannot read from the current");
        for neighbor in [[x + 1, y - 1], [x + 1, y + 1], [x + 2, y]] {
            assert!(!closed.contains(&neighbor), "{id} bypass at {neighbor:?}");
        }
        let mut open = room.clone();
        open.blocks[usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2)] =
            0x36;
        let path = authored_town_geometry::reachable(&pack, &open, bank, true)?;
        assert_eq!(
            path.difference(&closed).copied().collect::<Vec<_>>(),
            vec![[x, y]]
        );
        assert_eq!(
            authored_town_geometry::kind(&pack, &open, [x + 1, y])?,
            "BUOY"
        );
        assert!(
            room.events
                .bg_events
                .iter()
                .any(|e| [e.x, e.y] == [x + 1, y] && e.script == name)
        );
        let rows = room.scripts[name].as_array().context("rock script")?;
        assert!(rows.contains(&c("setevent", &[flag])));
        assert!(rows.contains(&c("checkevent", &[other])));
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn beacon_flash_and_rod_rewards_keep_full_pack_retries() -> Result<()> {
    let pack = read_verified_compiled_game_pack(
        std::env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?,
    )?;
    let den = &pack.data.maps["MnR17Cave1F"];
    assert_eq!(den.attributes.palette.as_deref(), Some("dark"));
    assert_eq!(den.attributes.time_of_day.as_deref(), Some("dark"));
    let occupied = den.objects.iter().map(|o| [o.x, o.y]).collect();
    let distances = walking_map_distances(&pack, den, [7, 24], &occupied)?;
    assert!(
        distances.contains_key(&[23, 15]),
        "stand south of the researcher"
    );
    let rows = den.scripts["MN_INTERIOR_R17_LICHEN_READER"]
        .as_array()
        .context("researcher")?;
    assert!(rows.windows(4).any(|ops| ops
        == [
            c("checkevent", &[STUDY]),
            c("iftrue", &["MnGraniteClaw"]),
            c("checkflag", &["STATUSFLAGS_FLASH"]),
            c("iffalse", &["MnGraniteDark"]),
        ]));
    for (id, label, item, flag) in [
        ("MnR17Cave1F", "MnGraniteClaw", "QUICK_CLAW", CLAW),
        ("MnBemidji", "MnCanoeLens", "SCOPE_LENS", LENS),
        (
            "MnLeechLake",
            "MnLoonCharm",
            "BRIGHTPOWDER",
            "EVENT_MN_LOON_CHARM",
        ),
        (
            "MnMilleLacs",
            "MnLakeAward",
            "FOCUS_BAND",
            "EVENT_MN_LAKE_PRIZE",
        ),
        (
            "MnR18C00R00",
            "MN_R18_DOCK_RANGER",
            "GOOD_ROD",
            "EVENT_MN_SHORE_WATCH_REWARDED",
        ),
    ] {
        let ops = pack.data.maps[id].scripts[label]
            .as_array()
            .context("gift")?;
        assert!(
            ops.windows(3)
                .any(|trio| trio[0] == c("giveitem", &[item, "1"])
                    && trio[1]["command"] == "iffalse"
                    && trio[2] == c("setevent", &[flag])),
            "{label} gift must succeed first"
        );
    }
    let ranger = pack.data.maps["MnR18C00R00"].scripts["MN_R18_DOCK_RANGER"]
        .as_array()
        .context("ranger")?;
    assert!(!ranger.contains(&c("checkitem", &["SUPER_ROD"])));
    assert!(ranger.windows(2).any(|ops| ops
        == [
            c("checkitem", &["GOOD_ROD"]),
            c("iftrue", &["MN_R18_WatchHasRod"])
        ]));
    Ok(())
}
