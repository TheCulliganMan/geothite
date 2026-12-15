//! Read the installed geometry and run only the affected map setup callbacks.
use anyhow::{Context, Result};
use crystal_core::state::GameState;
use crystal_core::world::map::TilePosition;

use crate::authored_route_surface::{reachable_map_with_surf, walking_map_distances};
use crate::authored_town_geometry::kind;
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, read_verified_compiled_game_pack};

#[test]
fn current_places_dialogue_has_native_pages_and_single_screen_questions() -> Result<()> {
    let source: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/story.json"))?;
    let places = source["current_places"]
        .as_object()
        .context("field studies")?;
    assert_eq!(places.len(), 4);
    for (map, body) in places {
        for (name, raw) in body.as_object().context("place dialogue")? {
            let pages: Vec<crate::authored_dialogue::AuthoredDialoguePage> =
                serde_json::from_value(raw.clone())?;
            crate::authored_dialogue::compile(&pages).with_context(|| format!("{map}/{name}"))?;
            if matches!(
                name.as_str(),
                "MnLoonCountText" | "MnPrairiePickText" | "MnMillAskText"
            ) {
                assert_eq!(pages.len(), 1, "menu obscures {name}");
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires the built Returning Current pack in CRYSTAL_CURRENT_TARGET"]
fn current_places_approaches_callbacks_and_gift_receipts() -> Result<()> {
    let pack = read_verified_compiled_game_pack(
        std::env::var_os("CRYSTAL_CURRENT_TARGET").context("Returning Current pack")?,
    )?;
    entrances(&pack)?;
    mill_run(&pack)?;
    for (map, gift, flag) in [
        (
            "MnMankatoPrairieLab",
            "MnPrairieSeed",
            "EVENT_MN_PRAIRIE_SEED",
        ),
        ("MnMankato", "MnPrairieStone", "EVENT_MN_PRAIRIE_STONE"),
        ("MnGrandRapids", "MnMillCoat", "EVENT_MN_MILL_COAT"),
        ("MnLeechLake", "MnLoonCharm", "EVENT_MN_LOON_CHARM"),
    ] {
        let scripts = &pack.data.maps[map].scripts;
        let rows = &scripts[gift];
        assert_eq!(rows[0]["command"], "giveitem", "{gift}");
        assert_eq!(rows[1], c("iffalse", &[&format!("{gift}Full")]));
        assert_eq!(rows[2], c("setevent", &[flag]));
        assert_eq!(scripts[&format!("{gift}Full")][0]["command"], "jumptext");
    }
    for setup in ["MAPSETUP_WARP", "MAPSETUP_CONTINUE"] {
        for restored in [false, true] {
            for solved in [false, true] {
                let mut state = GameState::reset_wram_for_new_game();
                state.flags.set_event_flag(super::RESTORED, restored)?;
                state.flags.set_event_flag("EVENT_MN_MILL_BELL", solved)?;
                state
                    .flags
                    .set_event_flag("EVENT_MN_PRAIRIE_BLOOM", solved)?;
                let mut town =
                    pack.data
                        .overworld_session("MnGrandRapids", TilePosition::new(6, 24), 0)?;
                pack.data.apply_map_setup_callbacks(
                    &mut state,
                    &mut town,
                    "MnGrandRapids",
                    setup,
                )?;
                for (id, expected) in [("MN_MILL_FINN", restored), ("MN_MILL_OATLET", solved)] {
                    let actor = town
                        .objects
                        .iter()
                        .find(|o| o.object_identifier.as_deref() == Some(id))
                        .context("mill actor")?;
                    assert_eq!(town.is_object_visible(actor), expected, "{id} in {setup}");
                }
                let mut garden =
                    pack.data
                        .overworld_session("MnMankato", TilePosition::new(15, 28), 0)?;
                pack.data
                    .apply_map_setup_callbacks(&mut state, &mut garden, "MnMankato", setup)?;
                assert_eq!(
                    garden.map.metatile_at(10, 15),
                    Some(if restored { 0x54 } else { 2 })
                );
                assert_eq!(
                    garden.map.metatile_at(8, 15),
                    Some(if restored && solved { 4 } else { 2 })
                );
                assert!(!state.flags.is_event_flag_set("EVENT_MN_PRAIRIE_NOTEBOOK")?);
            }
        }
    }
    Ok(())
}

fn mill_run(pack: &CompiledGamePack) -> Result<()> {
    let town = &pack.data.maps["MnGrandRapids"];
    let dash = town
        .script_movements
        .iter()
        .find(|movement| movement.label == "MnMillDash")
        .context("Oatlet's run from the mill bell")?;
    let [mut x, mut y] = [4_u16, 11_u16];
    for step in &dash.steps {
        if step.command != "big_step" {
            assert!(matches!(step.command.as_str(), "turn_head" | "step_end"));
            continue;
        }
        match step.direction.as_deref() {
            Some("DOWN") => y += 1,
            Some("RIGHT") => x += 1,
            Some("UP") => y -= 1,
            other => anyhow::bail!("unexpected mill turn {other:?}"),
        }
        assert_eq!(kind(pack, town, [x, y])?, "FLOOR", "mill run {x},{y}");
        assert!(
            ![[18, 23], [17, 22], [19, 22]].contains(&[x, y]),
            "running into a player beside Miri"
        );
        assert!(
            town.objects
                .iter()
                .all(|actor| [actor.x, actor.y] != [x, y] || actor.script == "MN_MILL_OATLET")
        );
    }
    assert_eq!([x, y], [43, 10], "arrive beside the flour sack");
    Ok(())
}

fn entrances(pack: &CompiledGamePack) -> Result<()> {
    let town = &pack.data.maps["MnMankato"];
    let lab = &pack.data.maps["MnMankatoPrairieLab"];
    assert_eq!(kind(pack, town, [15, 27])?, "DOOR");
    assert_eq!(town.events.warps[6].target_warp_id, 3);
    assert_eq!(kind(pack, town, [15, 28])?, "FLOOR");
    assert_eq!(kind(pack, lab, [4, 10])?, "FLOOR");
    for exit in &lab.events.warps[..2] {
        assert_eq!(kind(pack, lab, [exit.x, exit.y])?, "WARP_CARPET_DOWN");
        assert_eq!(exit.target_map_constant, "MN_MANKATO");
        assert_eq!(exit.target_warp_id, 8);
    }
    for (room, from, goals) in [
        (town, [15, 28], &[[18, 29], [26, 26], [41, 18]][..]),
        (lab, [4, 10], &[[2, 9], [8, 9], [5, 6]][..]),
        (
            &pack.data.maps["MnGrandRapids"],
            [6, 24],
            &[[4, 11], [42, 11], [5, 11], [18, 23], [21, 24]][..],
        ),
    ] {
        let positions = room.objects.iter().map(|o| [o.x, o.y]).collect();
        let walk = walking_map_distances(pack, room, from, &positions)?;
        for goal in goals {
            assert!(
                walk.contains_key(goal),
                "{} lost approach {goal:?}",
                room.id
            );
        }
    }
    let lake = &pack.data.maps["MnLeechLake"];
    let positions = lake.objects.iter().map(|o| [o.x, o.y]).collect();
    let start = [32, 42];
    let walk = walking_map_distances(pack, lake, start, &positions)?;
    assert!(walk.contains_key(&[28, 18]) && walk.contains_key(&[32, 4]));
    let canoe = reachable_map_with_surf(pack, lake, start, &positions)?;
    for goal in [[50, 6], [49, 30]] {
        assert!(
            !walk.contains_key(&goal) && canoe.contains(&goal),
            "canoe stop {goal:?}"
        );
    }
    Ok(())
}
