//! Bind interactions to the machinery drawn on the map, including the second
//! half of wide consoles. Leave warp activation and existing quest scripts alone.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::json;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring;
use crate::grand_marais_modpack::authoring::command;
use crate::{
    CompiledGamePack, MapModule, authored_town_geometry, authored_town_publication,
    northstar_lair_authoring, northstar_story_revision,
};

const SHELTER: &str = "MnBoundaryWatersSurveyShelter";
const CORE: &str = "MnIronDrillCore";
const RECEIVER: &str = "MN_BOUNDARY_SURVEY_RECEIVER";
const SUPPLIES: &str = "MN_BOUNDARY_SURVEY_SUPPLIES";
const HATCH: &str = "MnIntakeHatchSign";

#[derive(Deserialize)]
struct Story {
    pump_control_dialogue: BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>>,
}

/// Reject shifted fixtures or newly occupied tiles before publishing any reads.
pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let story: Story =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    for name in [SHELTER, CORE] {
        let mut map = pack.data.maps.get(name).context(name)?.clone();
        for (label, pages) in story.pump_control_dialogue.get(name).context(name)? {
            ensure!(
                !pack.data.map_scripts.contains_key(label),
                "occupied text {label}"
            );
            map.scripts
                .insert(label.clone(), authored_dialogue::compile(pages)?);
        }
        if name == SHELTER {
            shelter(pack, &mut map)?;
        } else {
            // Only the red switch starts the choreographed walk to Finn. Starting
            // it one tile farther east would send the player through the motor.
            check_read(&map, [18, 4], "MnNDrillStop")?;
            ensure!(
                map.scripts.contains_key("MnNDrillPowerAfter"),
                "missing motor status"
            );
            map.scripts.insert(
                "MnMotorGauge".into(),
                json!([
                    command("checkevent", &["EVENT_MN_DRILL_STOPPED"]),
                    command("iftrue", &["MnNDrillPowerAfter"]),
                    command("jumptext", &["MnMotorGaugeText"]),
                ]),
            );
            read_faces(pack, &mut map, "MnMotorGauge", &[[19, 4]])?;
        }
        northstar_story_revision::publish(pack, map)?;
    }

    for (name, script, anchor, faces) in [
        (
            "MnIronHaulage",
            "MnIronPressureHAUL",
            [34, 6],
            [[35, 6], [34, 7], [35, 7]].as_slice(),
        ),
        (
            "MnIronVentilation",
            "MnIronPressureVENT",
            [17, 17],
            &[[16, 17]],
        ),
        (
            "MnIronSump",
            "MnIronSumpGateRead",
            [24, 21],
            &[[24, 20], [25, 21]],
        ),
        (
            "MnIronPumpGallery",
            "MnNDrillGalleryFeed",
            [28, 16],
            &[[29, 16], [28, 17], [29, 17]],
        ),
        (
            "MnGrandRapidsSurveyDepot",
            "MN_GR_ARCHIVE",
            [7, 5],
            &[[6, 5]],
        ),
        (
            "MnDuluthHarborWorkshop",
            "MN_INTERIOR_DETAIL_HARBOR_SIGNAL_LOG",
            [12, 7],
            &[[13, 7]],
        ),
    ] {
        widen_control(pack, name, anchor, script, faces)?;
    }
    headquarters(pack)
}

// Both the intake and Beacon are built from earlier, independent archives.
// Apply the same switch footprints and panel addresses in either build.
pub(super) fn headquarters(pack: &mut CompiledGamePack) -> Result<()> {
    for (name, script, anchor, faces) in [
        (
            "MnIceCargoBasement",
            "MnNICEBreaker",
            [23, 17],
            [[22, 16], [23, 16], [22, 17]].as_slice(),
        ),
        ("MnIceRelayFloor", "MnNICEHolding", [20, 2], &[[21, 2]]),
    ] {
        widen_control(pack, name, anchor, script, faces)?;
    }
    transfer_panels(pack)
}

fn widen_control(
    pack: &mut CompiledGamePack,
    name: &str,
    anchor: [u16; 2],
    script: &str,
    faces: &[[u16; 2]],
) -> Result<()> {
    let mut map = pack
        .data
        .maps
        .get(name)
        .with_context(|| format!("missing {name}"))?
        .clone();
    check_read(&map, anchor, script)?;
    read_faces(pack, &mut map, script, faces)?;
    authoring::refresh_event_section(&mut map);
    authored_town_publication::replace(pack, map)
}

fn check_read(map: &MapModule, at: [u16; 2], script: &str) -> Result<()> {
    ensure!(
        map.scripts.contains_key(script)
            && map.events.bg_events.iter().any(|event| {
                [event.x, event.y] == at
                    && event.event_type == "BGEVENT_READ"
                    && event.script == script
            }),
        "missing {} control {script} at {at:?}",
        map.id
    );
    Ok(())
}

pub(super) fn read_faces(
    pack: &CompiledGamePack,
    map: &mut MapModule,
    script: &str,
    faces: &[[u16; 2]],
) -> Result<()> {
    for &at in faces {
        ensure!(
            matches!(
                authored_town_geometry::kind(pack, map, at)?,
                "WALL" | "BOOKSHELF"
            ) && map
                .events
                .bg_events
                .iter()
                .all(|event| [event.x, event.y] != at)
                && map.objects.iter().all(|actor| [actor.x, actor.y] != at),
            "occupied or missing {} fixture {script} at {at:?}",
            map.id
        );
        northstar_lair_authoring::read(map, at, script);
    }
    Ok(())
}

fn shelter(pack: &CompiledGamePack, map: &mut MapModule) -> Result<()> {
    check_read(map, [12, 3], RECEIVER)?;
    check_read(map, [3, 0], "MN_BOUNDARY_SURVEY_ROUTE_MAP")?;
    check_read(map, [12, 8], SUPPLIES)?;
    ensure!(
        map.events
            .warps
            .iter()
            .any(|warp| [warp.x, warp.y] == [13, 8]
                && warp.target_map_constant == "MN_BOUNDARY_INTAKE")
            && map
                .script_block_changes
                .iter()
                .any(|change| change.source_script == RECEIVER
                    && [change.x, change.y] == [12, 8]
                    && change.block_id == 0x0a),
        "expected the shelter radio to open the intake stairs"
    );
    // The supplies belong on the writing desk. The shutter previously kept
    // advertising field supplies after it had turned into the intake stairs.
    map.events
        .bg_events
        .retain(|event| event.script != SUPPLIES);
    read_faces(pack, map, SUPPLIES, &[[2, 9], [3, 9], [4, 9]])?;
    read_faces(pack, map, "MN_BOUNDARY_SURVEY_ROUTE_MAP", &[[2, 0]])?;
    read_faces(pack, map, RECEIVER, &[[12, 2], [13, 2], [13, 3]])?;
    map.scripts.insert(
        HATCH.into(),
        json!([
            command("checkevent", &["EVENT_MN_ARC_LINK_SENT"]),
            command("iftrue", &["MnIntakeHatchOpen"]),
            command("checkevent", &["EVENT_MN_SURVEY_CHIEF_DEFEATED"]),
            command("iftrue", &["MnIntakeHatchCall"]),
            command("jumptext", &["MnIntakeHatchHeldText"]),
        ]),
    );
    for label in ["MnIntakeHatchCall", "MnIntakeHatchOpen"] {
        map.scripts.insert(
            label.into(),
            json!([command("jumptext", &[&format!("{label}Text")])]),
        );
    }
    // Reading the hatch is separate from stepping onto the active ladder.
    read_faces(pack, map, HATCH, &[[12, 8], [13, 8], [12, 9]])
}

fn transfer_panels(pack: &mut CompiledGamePack) -> Result<()> {
    // Each previous read was one cell east of its plate, on unmarked floor.
    // The active pad and the paired arrival warp keep their original positions.
    for (name, letters) in [
        ("MnIceMaintenance", "ACDF"),
        ("MnIceOperations", "CGH"),
        ("MnIceRecords", "BDEH"),
        ("MnIceTransfer", "ABEFG"),
    ] {
        let mut map = pack.data.maps.get(name).context(name)?.clone();
        for letter in letters.chars() {
            let label = format!("{name}Panel{letter}");
            let events = &map.events.bg_events;
            let index = events
                .iter()
                .position(|event| event.script == label)
                .context("transfer sign")?;
            let event = &events[index];
            let old = [event.x, event.y];
            let pad = [event.x.checked_sub(1).context("transfer pad")?, event.y];
            ensure!(
                event.event_type == "BGEVENT_READ"
                    && authored_town_geometry::kind(pack, &map, old)? == "FLOOR"
                    && authored_town_geometry::kind(pack, &map, pad)? == "WARP_PANEL"
                    && map.events.warps.iter().any(|warp| [warp.x, warp.y] == pad)
                    && events.iter().all(|other| [other.x, other.y] != pad),
                "missing or occupied transfer pad {label}"
            );
            map.events.bg_events[index].x = pad[0];
        }
        authoring::refresh_event_section(&mut map);
        authored_town_publication::replace(pack, map)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use anyhow::{Context, Result, ensure};
    use crystal_core::state::GameState;
    use crystal_core::systems::script_control::ScriptControlAction;
    use crystal_core::world::map::{Direction, TilePosition};
    use crystal_core::world::movement::StepOptions;
    use crystal_core::world::session::OverworldSession;

    use super::{HATCH, RECEIVER, SHELTER, Story};

    #[test]
    fn control_signs_fit_native_pages() -> Result<()> {
        let story: Story =
            serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
        for labels in story.pump_control_dialogue.values() {
            for pages in labels.values() {
                crate::authored_dialogue::compile(pages)?;
            }
        }
        Ok(())
    }

    fn expect_read(session: &OverworldSession, script: &str) -> Result<()> {
        let hit = session
            .check_interaction_checked(1)
            .map_err(|error| anyhow::anyhow!("{error}"))?
            .with_context(|| format!("missing {script}"))?;
        ensure!(
            hit.script == script,
            "expected {script}, found {}",
            hit.script
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires the intake revision in CRYSTAL_WINONA_TEST_PACK"]
    fn control_faces_read_and_step_independently() -> Result<()> {
        let pack = crate::read_verified_compiled_game_pack(PathBuf::from(
            std::env::var_os("CRYSTAL_WINONA_TEST_PACK").context("intake pack")?,
        ))?;
        let data = pack.data();
        for x in [12, 13] {
            let mut state = GameState::reset_wram_for_new_game();
            let mut radio = data.overworld_session(SHELTER, TilePosition::new(x, 4), 0)?;
            radio.player.facing = Direction::Up;
            expect_read(&radio, RECEIVER)?;
            let mut hatch = data.overworld_session(SHELTER, TilePosition::new(13, 7), 0)?;
            hatch.player.facing = Direction::Down;
            expect_read(&hatch, HATCH)?;
            let closed = hatch
                .step_and_check_warp_checked(Direction::Down, StepOptions::default())
                .map_err(|error| anyhow::anyhow!("{error:?}"))?;
            ensure!(
                closed.warp.is_none() && hatch.player.tile == TilePosition::new(13, 7),
                "hatch leaked"
            );
            state
                .flags
                .set_event_flag("EVENT_MN_SURVEY_CHIEF_DEFEATED", true)?;
            data.check_script_flag_in_session(&mut state, &hatch, SHELTER, HATCH, 2)?;
            ensure!(
                matches!(data.apply_script_control_command_in_session(&mut state, &hatch, SHELTER, HATCH, 3)?,
                ScriptControlAction::Jump { target_script, .. } if target_script == "MnIntakeHatchCall"),
                "missing radio directions"
            );

            data.apply_script_flag_mutation_in_session(
                &mut state, &mut radio, SHELTER, RECEIVER, 12,
            )?;
            data.apply_script_block_change_in_session(
                &mut state, &mut radio, SHELTER, RECEIVER, 13,
            )?;
            radio.player.tile = TilePosition::new(13, 7);
            radio.player.facing = Direction::Down;
            expect_read(&radio, HATCH)?;
            data.check_script_flag_in_session(&mut state, &radio, SHELTER, HATCH, 0)?;
            ensure!(
                matches!(data.apply_script_control_command_in_session(&mut state, &radio, SHELTER, HATCH, 1)?,
                ScriptControlAction::Jump { target_script, .. } if target_script == "MnIntakeHatchOpen"),
                "closed sign on open stairs"
            );
            let stairs = radio
                .step_and_check_warp_checked(Direction::Down, StepOptions::default())
                .map_err(|error| anyhow::anyhow!("{error:?}"))?
                .warp
                .context("open intake stairs")?;
            ensure!(
                stairs.warp.target_map_constant == "MN_BOUNDARY_INTAKE"
                    && stairs.warp.target_warp_id == 2,
                "wrong hatch destination"
            );
        }
        let mut count = 0;
        for name in [
            "MnIceMaintenance",
            "MnIceOperations",
            "MnIceRecords",
            "MnIceTransfer",
        ] {
            let events = &data.map_module(name)?.events;
            for sign in events
                .bg_events
                .iter()
                .filter(|event| event.script.contains("Panel"))
            {
                let pad = TilePosition::new(i16::try_from(sign.x)?, i16::try_from(sign.y)?);
                let mut floor =
                    data.overworld_session(name, TilePosition::new(pad.x + 1, pad.y), 0)?;
                floor.player.facing = Direction::Left;
                expect_read(&floor, &sign.script)?;
                let transfer = floor
                    .step_and_check_warp_checked(Direction::Left, StepOptions::default())
                    .map_err(|error| anyhow::anyhow!("{error:?}"))?
                    .warp
                    .context("transfer pad")?;
                ensure!(transfer.tile == pad, "sign and transfer disagree");
                count += 1;
            }
        }
        ensure!(count == 16, "expected eight pairs of transfer pads");
        Ok(())
    }
}
