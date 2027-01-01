//! Independent interaction fixtures for native 2D and 3D rescue captures.
//! Only the approach, partner and prerequisite flags are supplied. Every
//! subsequent position, page and decision comes from the visible controller.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result, bail, ensure};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_runtime::{CrystalRuntime, RuntimeVerticalMenuSnapshot};

use super::super::{
    VisibleShellController, mark_runtime_snapshot_dirty, selected_vertical_menu,
    visible_field_dialogue_is_entirely_consumed,
};
use super::duluth_story::press;
use super::interior_life::fixture_at_tile;
use super::northstar_ice_lair::{actions, choice, event, page};
use super::r10_gallery::settle;

struct Review {
    root: AssetRoot,
    runtime: CrystalRuntime,
    output: PathBuf,
}

impl Review {
    fn load(scene: &str) -> Result<Self> {
        let path = PathBuf::from(env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?);
        let root = AssetRoot::new(path.parent().context("pack directory")?);
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &root,
            read_loaded_verified_compiled_game_pack(&path)?,
        )?;
        let directory =
            PathBuf::from(env::var_os("CRYSTAL_RESCUE_CAPTURE").context("fresh output")?);
        fs::create_dir_all(&directory)?;
        let output = directory.join(scene);
        fs::create_dir(&output).with_context(|| format!("need a fresh directory at {output:?}"))?;
        Ok(Self {
            root,
            runtime,
            output,
        })
    }

    fn approach(
        &self,
        map: &str,
        tile: (i16, i16),
        facing: Direction,
        events: &[&str],
    ) -> Result<VisibleShellController> {
        let mut c = fixture_at_tile(&self.root, &self.runtime, map, tile);
        let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
        let data = self.runtime.data();
        assert_eq!(data.pokemon["PIPULSE"].type1, "ELECTRIC");
        if map == "MnIronDrillCore" {
            let lead = data.create_pokemon("BIRCHIT", 30, Default::default())?;
            assert!(state.storage.party.add_pokemon(lead));
        }
        let partner = data.create_pokemon("PIPULSE", 30, Default::default())?;
        assert!(state.storage.party.add_pokemon(partner));
        state.sync_party_from_storage();
        for event in events {
            state.flags.set_event_flag(event, true)?;
        }
        data.apply_map_setup_callbacks(state, world, map, "MAPSETUP_DOOR")?;
        world.set_player_facing(facing);
        mark_runtime_snapshot_dirty(&mut c.shell);
        c.wait_frames(128)?;
        assert_eq!(
            c.snapshot()?.overworld.tile,
            TilePosition::new(tile.0, tile.1)
        );
        self.save(&mut c, "01-before")?;
        press(&mut c, GameButton::A);
        Ok(c)
    }

    fn save(&self, c: &mut VisibleShellController, name: &str) -> Result<()> {
        let path = self.output.join(format!("{name}.crystalsave"));
        ensure!(!path.exists(), "duplicate checkpoint {path:?}");
        c.save(path)
    }

    fn resume_menu(
        &self,
        path: PathBuf,
        expected: &RuntimeVerticalMenuSnapshot,
        selected: usize,
    ) -> Result<VisibleShellController> {
        let mut c =
            VisibleShellController::load_save(self.root.clone(), self.runtime.clone(), path, None)?;
        let menu = c.snapshot()?.ui.menu.context("restored rescue choice")?;
        assert_eq!(menu.menu_id, expected.header_label);
        assert_eq!(
            selected_vertical_menu(&menu, &c.shell.menu_cursor)?,
            expected
        );
        let cursor = c.shell.menu_cursor.as_ref().context("restored cursor")?;
        assert_eq!(
            cursor.option_index, selected,
            "Continue at {}",
            menu.menu_id
        );
        Ok(c)
    }

    fn decision(&self, c: &mut VisibleShellController, name: &str, option: &str) -> Result<()> {
        for _ in 0..24 {
            c.wait_frames(128)?;
            let raw = c.shell.shell.presentation_snapshot()?;
            if visible_field_dialogue_is_entirely_consumed(&c.shell, &raw) {
                if option == "YES"
                    && raw.ui.pending_yes_no.is_some()
                    && c.shell.yes_no_cursor.is_some()
                {
                    self.save(c, name)?;
                    choice(c, true);
                    return Ok(());
                }
                if let Some(menu) = raw.ui.menu.filter(|m| m.window_open)
                    && let Some(cursor) = &c.shell.menu_cursor
                {
                    let rows = selected_vertical_menu(&menu, &c.shell.menu_cursor)?;
                    let target = rows
                        .options
                        .iter()
                        .position(|s| s.trim_start_matches(['>', ' ']) == option)
                        .with_context(|| format!("missing {option} in {:?}", rows.options))?;
                    if cursor.option_index == target {
                        self.save(c, name)?;
                        // Older saves carry just the core's menu header.
                        let legacy = self.output.join(format!("{name}-core.crystalsave"));
                        c.shell.shell.clone().save(&legacy)?;
                        self.resume_menu(legacy.clone(), rows, 0)?;
                        fs::remove_file(legacy)?;
                        // Continue before the script has received an answer.
                        let path = self.output.join(format!("{name}.crystalsave"));
                        *c = self.resume_menu(path, rows, target)?;
                        press(c, GameButton::A);
                        return Ok(());
                    }
                    press(c, GameButton::Down);
                    continue;
                }
            }
            press(c, GameButton::A);
        }
        bail!("could not reach {option} for {name}")
    }
}

fn actor(c: &VisibleShellController, id: &str, expected: Option<(i16, i16)>) -> Result<()> {
    let world = c.shell.shell.session().overworld();
    let object = world
        .objects
        .iter()
        .find(|o| o.object_identifier.as_deref() == Some(id))
        .with_context(|| format!("missing {id}"))?;
    assert_eq!(world.is_object_visible(object), expected.is_some(), "{id}");
    if let Some((x, y)) = expected {
        assert_eq!(
            world.object_runtime_tile_by_id(id)?,
            TilePosition::new(x, y),
            "{id}"
        );
    }
    Ok(())
}

fn check_staging(c: &VisibleShellController, expected: &[(&str, u16, u16)]) -> Result<()> {
    let original = Arc::new(c.shell.shell.presentation_snapshot()?);
    let mut view = Arc::clone(&original);
    super::super::northstar_rescue::stage(&mut view, &c.shell);
    let staged = &view.visible_objects[original.visible_objects.len()..];
    let positions: Vec<_> = staged
        .iter()
        .map(|o| (o.sprite.as_str(), o.x, o.y))
        .collect();
    assert_eq!(positions, expected);
    assert_eq!(view.visible_objects.len(), view.visible_object_slots.len());
    assert_eq!(
        original.visible_objects,
        c.shell.shell.presentation_snapshot()?.visible_objects
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET and fresh CRYSTAL_RESCUE_CAPTURE"]
fn finn_climbs_from_the_ladder() -> Result<()> {
    let review = Review::load("mine")?;
    let mut c = review.approach(
        "MnIronDrillCore",
        (18, 5),
        Direction::Up,
        &[
            "EVENT_MN_DRILL_FEED_ISOLATED",
            "EVENT_MN_REED_MINE_DEFEATED",
            "EVENT_MN_DRILL_TEST_WITNESSED",
        ],
    )?;
    page(&mut c, "MnNDrillPowerText");
    if review
        .runtime
        .data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_MINE_CREW")
    {
        page(&mut c, "MnFinnLadderText");
        actor(&c, "MN_NDRILL_FINN", None)?;
        review.save(&mut c, "05-ladder")?;
        page(&mut c, "MnNDrillPowerDoneText");
        actor(&c, "MN_NDRILL_FINN", Some((17, 9)))?;
        review.save(&mut c, "06-finn")?;
        page(&mut c, "MnNDrillMeterQuestText");
        assert!(event(&c, "EVENT_MN_DRILL_STOPPED"));
        assert!(!event(&c, "EVENT_MN_MINE_INSTRUMENT_RECOVERED"));
        let maps = &review.runtime.data().maps;
        assert!(maps["MnR09C00R00"].events.warps.iter().any(|w|
            (w.x,w.y)==(40,41) && review.runtime.data().map_name_for_constant(&w.target_map_constant)
                .is_ok_and(|map|map=="MnR09Cave1F")));
        assert!(maps["MnR09C00R00"].attributes.connections.iter().any(|w|
            w.direction=="east" && w.target_map=="MnR09C01R00"));
        assert!(maps["MnR09C01R00"].attributes.connections.iter().any(|w|
            w.direction=="east" && w.target_map=="MnGrandRapids"));
        assert!(maps["MnGrandRapids"].events.warps.iter().any(|w|
            (w.x,w.y)==(21,23) && w.target_map_constant=="MN_GRAND_RAPIDS_SURVEY_DEPOT"));
        super::winona::cinematic_read(&mut c,"MnNDrillMeterQuestText",&[
            "both pump starts", "HALE sent REED", "SURVEY DEPOT in GRAND RAPIDS",
            "ROUTE 9 east", "RECLAIMED QUARRY", "Cross the railway",
            "east into town", "clock over the door"]);
        assert!(event(&c, "EVENT_MN_MINE_INSTRUMENT_RECOVERED"));
        assert_eq!(c.shell.shell.session().state().bag.key_items.get("FINN_METER"), Some(&1));
        assert!(!event(&c,"EVENT_MN_DEPOT_CLEARED"));
        return review.save(&mut c, "07-safe");
    }
    choice(&mut c, true);
    page(&mut c, "MnFindFinnText");
    check_staging(&c, &[])?;
    actor(&c, "MN_NDRILL_FINN", None)?;
    review.save(&mut c, "02-knocks")?;
    review.decision(&mut c, "03-choice", "ASK PARTNER")?;
    review.decision(&mut c, "03-first", "NEXT PARTNER")?;
    review.decision(&mut c, "03-second", "SEND")?;
    page(&mut c, "MnAssistLadderElectricText");
    check_staging(&c, &[("PIPULSE", 16, 9)])?;
    review.save(&mut c, "04-flash")?;
    page(&mut c, "MnFinnLadderText");
    review.save(&mut c, "05-ladder")?;
    page(&mut c, "MnNDrillPowerDoneText");
    actor(&c, "MN_NDRILL_FINN", Some((17, 9)))?;
    review.save(&mut c, "06-finn")?;
    page(&mut c, "MnNDrillCrewReadyText");
    choice(&mut c, false);
    settle(&mut c, "Finn safe, meter still with the crew");
    assert!(event(&c, "EVENT_MN_PARTNER_LADDER"));
    assert!(event(&c, "EVENT_MN_DRILL_STOPPED"));
    review.save(&mut c, "07-safe")
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET and fresh CRYSTAL_RESCUE_CAPTURE"]
fn ellis_leaves_the_cell() -> Result<()> {
    let review = Review::load("dispatch")?;
    let mut c = review.approach(
        "MnMinneapolisDispatchOffice",
        (11, 6),
        Direction::Right,
        &[
            "EVENT_MN_REED_JOINED_ICE",
            "EVENT_MN_ICE_HOLDING_POWER_OFF",
            "EVENT_MN_ICE_ENFORCER_DEFEATED",
        ],
    )?;
    let ellis = "MN_ICE_CAPTIVE_DISPATCHER";
    page(&mut c, "MnMPCellReadyText");
    actor(&c, ellis, Some((15, 5)))?;
    choice(&mut c, true);
    actions::CELL.show(&mut c);
    let ask = if actions::installed(&c, "MnCellHelp") { "ASK PARTNER" } else { "YES" };
    review.decision(&mut c, "02-choice", ask)?;
    page(&mut c, "MnAssistCellElectricText");
    check_staging(&c, &[("PIPULSE", 11, 7)])?;
    review.save(&mut c, "03-spark")?;
    page(&mut c, "MnMPCellReleaseText");
    review.save(&mut c, "04-latch")?;
    let reload = |name: &str, expected| -> Result<VisibleShellController> {
        let loaded = VisibleShellController::load_save(
            review.root.clone(),
            review.runtime.clone(),
            review.output.join(format!("{name}.crystalsave")),
            None,
        )?;
        assert_eq!(
            loaded
                .shell
                .shell
                .session()
                .overworld()
                .map
                .metatile_at(6, 3),
            Some(expected),
            "gate after Continue at {name}"
        );
        Ok(loaded)
    };
    c = reload("04-latch", 0x38)?;
    page(&mut c, "MnFlowEllisAtDeskText");
    actor(&c, ellis, Some((11, 11)))?;
    review.save(&mut c, "05-desk")?;
    c = reload("05-desk", 5)?;
    actor(&c, ellis, Some((11, 11)))?;
    settle(&mut c, "Ellis left the room");
    actor(&c, ellis, None)?;
    assert!(event(&c, "EVENT_MN_PARTNER_CELL"));
    assert!(event(&c, "EVENT_MN_ICE_CAPTIVE_RESCUED"));
    review.save(&mut c, "06-free")?;
    actor(&reload("06-free", 5)?, ellis, None)
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET and fresh CRYSTAL_RESCUE_CAPTURE"]
fn kettlurk_escapes_and_the_crew_crosses() -> Result<()> {
    let review = Review::load("intake")?;
    let mut c = review.approach(
        "MnBoundaryIntake",
        (13, 12),
        Direction::Up,
        &[
            "EVENT_MN_ARC_LINK_SENT",
            "EVENT_MN_REED_BOUNDARY_DEFEATED",
            "EVENT_MN_VERDIGRIM_FOREMAN_FLED",
            "EVENT_MN_VERDIGRIM_EXPOSED",
            "EVENT_MN_VERDIGRIM_PINNED",
            "EVENT_MN_VERDIGRIM_GREEN_WATER",
            "EVENT_MN_VERDIGRIM_COUNTER_CURRENT",
            "EVENT_MN_VERDIGRIM_DRILL_STOPPED",
            "EVENT_MN_VERDIGRIM_OUTLET_CLOSED",
            "EVENT_MN_ROLL_DECIDED",
        ],
    )?;
    page(&mut c, "MnVerdigrimBypassAskText");
    choice(&mut c, true);
    page(&mut c, "MnArcIntakeOpenText");
    actor(&c, "MN_ARC_KETTLURK", Some((23, 7)))?;
    review.save(&mut c, "02-outflow")?;
    page(&mut c, "MnArcIntakeEscapeText");
    actor(&c, "MN_ARC_KETTLURK", Some((22, 13)))?;
    review.save(&mut c, "03-escape")?;
    page(&mut c, "MnIvyCrossingText");
    actor(&c, "MN_ARC_KETTLURK", None)?;
    review.save(&mut c, "04-crossing")?;
    page(&mut c, "MnLifeRopeText");
    actor(&c, "MN_ARC_INTAKE_IVY", Some((9, 15)))?;
    actor(&c, "MN_ARC_INTAKE_FINN", Some((11, 15)))?;
    review.save(&mut c, "05-crew")?;
    actions::ROPE.show(&mut c);
    let ask = if actions::installed(&c, "MnRopeHelp") { "ASK PARTNER" } else { "YES" };
    review.decision(&mut c, "06-choice", ask)?;
    page(&mut c, "MnAssistRopeElectricText");
    check_staging(&c, &[("SPRITE_SAILOR", 10, 17), ("PIPULSE", 12, 15)])?;
    review.save(&mut c, "07-loop")?;
    page(&mut c, "MnLifeBootAskText");
    review.decision(&mut c, "08-boot", "ASK IVY")?;
    page(&mut c, "MnLifeHelpText");
    review.save(&mut c, "09-pull")?;
    page(&mut c, "MnArcIntakeCrewText");
    check_staging(&c, &[("SPRITE_SAILOR", 10, 16)])?;
    review.save(&mut c, "10-stairs")?;
    for _ in 0..2 {
        press(&mut c, GameButton::A);
        c.wait_frames(128)?;
    }
    check_staging(&c, &[("SPRITE_SAILOR", 10, 15)])?;
    review.save(&mut c, "10-landing")?;
    settle(&mut c, "acknowledged crew clearance");
    assert!(event(&c, "EVENT_MN_PARTNER_ROPE"));
    assert!(event(&c, "EVENT_MN_KETTLURK_RELEASED"));
    assert!(event(&c, "EVENT_MN_SURVEY_RESTORED"));
    check_staging(&c, &[])?;
    review.save(&mut c, "11-clear")
}
