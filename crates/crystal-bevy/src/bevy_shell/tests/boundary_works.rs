//! Isolated seven-badge checkpoints. Inside the works, all movement, battles,
//! recovery and rescue choices use the production controller.
use std::path::PathBuf;

use anyhow::Result;
use crystal_assets::AssetRoot;
use crystal_core::input::GameButton::{A, B, Down, Left, Right, Up};
use crystal_core::models::Dv;
use crystal_core::save::write_save_game_for_modpack;
use crystal_core::state::OverworldMemory;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::MovementMode;
use crystal_runtime::{CrystalRuntime, RuntimeBattleKind};

use super::super::{
    RuntimeBadgeRegion, VisibleShellController, mark_runtime_snapshot_dirty,
    visible_field_dialogue_is_entirely_consumed,
};
use super::minnesota_gyms::northstar_arc_campaign::switch_lead;
use super::minnesota_research_access::choices;
use super::northstar_ice_lair::{actions, choice, event, page, path, save, talk, walk};
use super::winona::{at, finish, press, travel};
use super::{boundary_waters, interior_life, minneapolis, rochester_earned};

const SHELTER: &str = "MnBoundaryWatersSurveyShelter";
const LANDING: &str = "MnBoundaryLanding";
const RESERVOIR: &str = "MnBoundaryReservoir";
const CROSSING: &str = "MnBoundaryCrossing";
const INTAKE: &str = "MnBoundaryIntake";
const ALERT: &str = "EVENT_MN_RADIO_ICE_ALERT";
const CLEAR: &str = "EVENT_MN_RADIO_ICE_CLEAR";
const CHIEF: &str = "EVENT_MN_SURVEY_CHIEF_DEFEATED";
const LATCH: &str = "EVENT_MN_BASIN_LATCH";
const LINK: &str = "EVENT_MN_ARC_LINK_SENT";
const GUARD: &str = "EVENT_MN_BASIN_GUARD";
const WORKER: &str = "EVENT_MN_BASIN_WORKER";
const DIVERTED: &str = "EVENT_MN_BASIN_DIVERTED";
const RESCUE: &str = "EVENT_MN_BASIN_RESCUE";
const WATCH: &str = "EVENT_MN_BASIN_WATCH";
const ISOLATED: &str = "EVENT_MN_BASIN_ISOLATED";
const POWER: &str = "EVENT_MN_BASIN_POWER";
const DRAINED: &str = "EVENT_MN_BASIN_DRAINED";
const PONTOON: &str = "EVENT_MN_BASIN_PONTOON";
const EVAC: &str = "EVENT_MN_BASIN_EVAC";
const WEST: &str = "EVENT_MN_BASIN_WEST";
const EAST: &str = "EVENT_MN_BASIN_EAST";
const KEEPER: &str = "EVENT_MN_BASIN_KEEPER";
const REEDBED: &str = "EVENT_MN_BASIN_REEDBED";
const LAKE: &str = "EVENT_MN_BASIN_LAKE";
const KIT: &str = "EVENT_MN_BASIN_KIT";
const FOREMAN: &str = "EVENT_MN_BASIN_FOREMAN";
const SEEN: &str = "EVENT_MN_INTAKE_FIRST_SEEN";
const REED: &str = "EVENT_MN_REED_BOUNDARY_DEFEATED";
const DRIVE: &str = "EVENT_MN_VERDIGRIM_DRILL_STOPPED";
const OUTLET: &str = "EVENT_MN_VERDIGRIM_OUTLET_CLOSED";
const BYPASS: &str = "EVENT_MN_VERDIGRIM_CLEAN_BYPASS";
const RELEASED: &str = "EVENT_MN_KETTLURK_RELEASED";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const AIR: &[&str] = &[
    ALERT,
    "EVENT_MN_RADIO_ICE_PASS",
    "EVENT_MN_RADIO_ICE_ROOK",
    "EVENT_MN_RADIO_ICE_POWER",
    "EVENT_MN_RADIO_ICE_TOKEN",
    "EVENT_MN_RADIO_ICE_TRAIN",
    "EVENT_MN_RADIO_ICE_PARCEL",
    "EVENT_MN_RADIO_ICE_GUARD",
    "EVENT_MN_RADIO_ICE_TECH",
    "EVENT_MN_RADIO_ICE_FIRST",
    "EVENT_MN_RADIO_ICE_SECOND",
    "EVENT_MN_RADIO_ICE_TUNED",
    "EVENT_MN_RADIO_ICE_FEED",
    "EVENT_MN_RADIO_ICE_BELL",
];

fn checkpoint(
    root: &AssetRoot,
    r: &CrystalRuntime,
    map: &str,
    tile: (i16, i16),
    flags: &[&str],
) -> Result<VisibleShellController> {
    let mut c = interior_life::fixture(root, r, map, tile);
    for i in 0..7 {
        c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, i)?;
    }
    let state = c.shell.shell.session_mut().state_mut();
    for i in 1..=7 {
        state
            .flags
            .set_event_flag(&format!("EVENT_MN_GYM_{i}_DEFEATED"), true)?;
    }
    for flag in [
        "EVENT_MN_ICE_CAPTIVE_RESCUED",
        "EVENT_MN_DISPATCH_NOTE",
        "EVENT_MN_COURIER_DEFEATED",
        "EVENT_MN_REED_STPAUL_DEFEATED",
        "EVENT_MN_HEADWATERS_REPORT",
        "EVENT_MN_DRILL_STOPPED",
        "EVENT_MN_DEPOT_FOREMAN_DEFEATED",
        "EVENT_MN_REED_MINE_DEFEATED",
        "EVENT_MN_LIGHTHOUSE_SIGNAL",
    ]
    .into_iter()
    .chain(flags.iter().copied())
    {
        state.flags.set_event_flag(flag, true)?;
    }
    if flags.contains(&CLEAR) {
        for &flag in AIR {
            state.flags.set_event_flag(flag, true)?;
        }
    }
    // Wild on Route 11 in Lighthouse Heath. The same local lead can be
    // the player's only survivor in the independent blackout checkpoint.
    let local = r
        .data()
        .create_pokemon("SPLITBEAM", 40, Dv::from_non_hp(8, 8, 8, 8))?;
    assert!(state.storage.party.add_pokemon(local));
    state.sync_party_from_storage();
    let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
    r.data()
        .apply_map_setup_callbacks(state, world, map, "MAPSETUP_WARP")?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(48)?;
    Ok(c)
}

fn shot(mut c: VisibleShellController, label: &str) -> Result<VisibleShellController> {
    c.wait_frames(30)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    minneapolis::capture(c, "CRYSTAL_RADIO_ART", &format!("boundary-{label}"))
}

fn enter(c: &mut VisibleShellController, r: &CrystalRuntime) {
    walk(c, r, (13, 7));
    travel(c, Down, LANDING, (43, 68));
}

fn sealed(c: &mut VisibleShellController, r: &CrystalRuntime) {
    walk(c, r, (13, 7));
    assert_eq!(
        c.shell.shell.session().overworld().map.metatile_at(6, 4),
        Some(11)
    );
    press(c, Down);
    press(c, Down);
    at(c, SHELTER, (13, 7));
    assert!(!event(c, SEEN));
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_cedar_tackle_counter_and_rack() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut c = checkpoint(&root, &r, SHELTER, (8, 5), &[ALERT])?;
    let funds = c.shell.shell.session().state().money;
    // The counter backs onto the south wall. Both ends face the aisle.
    for x in [2, 4] {
        let tile = (x, 8);
        walk(&mut c, &r, tile);
        talk(&mut c, Down);
        page(&mut c, "MN_BOUNDARY_SURVEY_SUPPLIESText");
        for _ in 0..64 {
            if c.shell.shop_top_cursor.is_some()
                && c.shell.shop_welcome_seen
                && c.shell.shop_notice.is_none()
            {
                break;
            }
            press(&mut c, A);
        }
        assert!(c.shell.shop_top_cursor.is_some());
        let shop = c.snapshot()?.pending_shop.expect("Cedar Tackle counter");
        assert_eq!(shop.mart_id, "MART_MN_CEDAR_TACKLE");
        assert_eq!(
            shop.inventory,
            [
                "GREAT_BALL",
                "ULTRA_BALL",
                "SUPER_REPEL",
                "FRESH_WATER",
                "SUPER_POTION",
                "FULL_HEAL",
                "REVIVE",
            ]
        );
        press(&mut c, A);
        assert!(c.shell.shop_top_cursor.is_none() && c.snapshot()?.pending_shop.is_some());
        if x == 2 {
            c = shot(c, "cedar-stock")?;
        }
        press(&mut c, B);
        boundary_waters::close_service(&mut c);
        assert_eq!(c.shell.shell.session().state().money, funds);
        at(&mut c, SHELTER, tile);
    }
    for (tile, direction, label) in [
        ((5, 8), Down, "MnCedarKitText"),
        ((4, 3), Left, "MnCedarClerkWaitingText"),
        ((11, 8), Right, "MnCedarPaddlesText"),
        ((13, 7), Down, "MnCedarPaddlesText"),
    ] {
        walk(&mut c, &r, tile);
        talk(&mut c, direction);
        page(&mut c, label);
        finish(&mut c);
        at(&mut c, SHELTER, tile);
    }
    sealed(&mut c, &r);
    assert!([CHIEF, CLEAR, LATCH, LINK].iter().all(|f| !event(&c, f)));
    shot(c, "cedar-shop")?;

    // On a save between winning the radio and making the call, it is
    // still possible to recover the clue at either half of the receiver.
    let mut c = checkpoint(&root, &r, SHELTER, (13, 7), &[CLEAR, CHIEF])?;
    talk(&mut c, Down);
    page(&mut c, "MnCedarPaddlesText");
    finish(&mut c);
    assert!(!event(&c, LATCH) && !event(&c, LINK));
    walk(&mut c, &r, (13, 4));
    talk(&mut c, Up);
    page(&mut c, "MnArcLinkText");
    finish(&mut c);
    assert!(event(&c, LATCH) && !event(&c, LINK));
    sealed(&mut c, &r);
    Ok(())
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_signal_and_legacy_saves() -> Result<()> {
    let (root, r, _) = interior_life::load();
    // Unalerted old saves can hear the warning from either end of the room.
    for (tile, facing, label, repeat) in [
        ((8, 5), Right, "hale", "MnCedarHaleWaitingText"),
        ((12, 4), Up, "receiver", "MnRadioStandbyText"),
    ] {
        let mut c = checkpoint(&root, &r, SHELTER, tile, &[])?;
        talk(&mut c, facing);
        page(&mut c, "MnRadioAlarmText");
        c = shot(c, &format!("alarm-{label}"))?;
        finish(&mut c);
        c = save(&mut c, &root, &r, &format!("works-alarm-{label}"));
        assert!(event(&c, ALERT));
        talk(&mut c, facing);
        page(&mut c, repeat);
        finish(&mut c);
        assert!(!event(&c, CHIEF) && !event(&c, LINK) && !event(&c, CLEAR));
        sealed(&mut c, &r);
    }

    // Winning against Bell does not clear the emergency until the microphone
    // is live. A prior Hale win alone cannot open a route into the new rooms.
    let mut c = checkpoint(&root, &r, SHELTER, (13, 7), &[CHIEF, LINK, ALERT])?;
    c = save(&mut c, &root, &r, "works-old-link");
    sealed(&mut c, &r);
    press(&mut c, A);
    page(&mut c, "MnCedarPaddlesText");
    finish(&mut c);
    assert!(event(&c, LINK) && !event(&c, CLEAR) && !event(&c, LATCH));
    shot(c, "lift-shut")?;
    let mut c = checkpoint(&root, &r, "MnStPaulUnionDepot", (4, 12), &[ALERT])?;
    travel(&mut c, Up, "MnDepotSorting", (15, 22));
    let mut c = checkpoint(&root, &r, "MnIceTransmitter", (9, 6), AIR)?;
    talk(&mut c, Up);
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, CLEAR));
    let tech = "MN_N2_LATE_TOWERTECH";
    let lamps = |c: &VisibleShellController| {
        let map = &c.shell.shell.session().overworld().map;
        [(4,0),(4,1),(4,2),(3,2),(5,2)].map(|(x,y)| map.metatile_at(x,y))
    };
    let old_lamps = lamps(&c);
    let visible_tech = |c: &VisibleShellController| {
        let world = c.shell.shell.session().overworld();
        world.objects.iter().find(|o| o.object_identifier.as_deref() == Some(tech))
            .is_some_and(|o| world.is_object_visible(o))
    };
    assert!(!visible_tech(&c));
    talk(&mut c, Up);
    choice(&mut c, true);
    page(&mut c, "MnN2LateRadioTechReadyText");
    assert!(visible_tech(&c));
    assert_eq!(c.shell.shell.session().overworld().object_runtime_tile_by_id(tech)?, TilePosition::new(7,6));
    assert_eq!(lamps(&c), old_lamps);
    assert!(!event(&c, CLEAR));
    c = shot(c, "transmitter-tech-red-relay")?;
    page(&mut c, "MnRadioLiveText");
    assert!(visible_tech(&c));
    assert_ne!(lamps(&c), old_lamps);
    assert!(!event(&c, CLEAR));
    page(&mut c, "MnN2LateRadioTechClearText");
    assert!(event(&c, CLEAR) && visible_tech(&c));
    c = shot(c, "transmitter-tech-clear-relay")?;
    page(&mut c, "MnRadioReturnText");
    finish(&mut c);
    assert!(!visible_tech(&c));
    c = save(&mut c, &root, &r, "works-live");
    assert!(event(&c, CLEAR) && !event(&c, CHIEF));
    assert!(!visible_tech(&c));
    Ok(())
}

fn leave_works(c: &mut VisibleShellController, r: &CrystalRuntime) {
    walk(c, r, (4, 18));
    travel(c, Right, LANDING, (71, 4));
    walk(c, r, (43, 68));
    let hm = &r.data().items["HM_FLY"];
    let before = c.shell.shell.session().state().bag.quantity(hm);
    let room = &r.data().maps[SHELTER];
    let prefix = format!("MnQFly{SHELTER}Entry");
    let fly_labels = room.map_script_section_commands.iter()
        .filter(|row| row.command == "scene_script")
        .filter_map(|row| row.args.first())
        .filter(|label| label.starts_with(&prefix))
        .map(|label| {
            let rows = room.scripts[label].as_array().expect("native arrival recovery");
            assert!(rows.iter().any(|op| op["command"]=="checkflag" && op["args"]==serde_json::json!(["ENGINE_STORMBADGE"])));
            assert!(rows.iter().any(|op| op["command"]=="checkitem" && op["args"]==serde_json::json!(["HM_FLY"])));
            assert!(rows.iter().any(|op| op["command"]=="verbosegiveitem" && op["args"]==serde_json::json!(["HM_FLY","1"])));
            format!("{label}Text")
        }).collect::<Vec<_>>();
    let expects_fly = before == 0 && !fly_labels.is_empty();
    if expects_fly {
        assert!(c.shell.shell.session().state().badges.johto[4], "the retreat fixture has already earned the Wind Badge");
    }
    travel(c, Down, SHELTER, (12, 7));
    // The first frame on the landing tile can still be owned by the native
    // warp or arrival program. These isolated seven-badge fixtures never
    // visited Saven, so the authentic legacy FLY recovery can grant HM02.
    // Acknowledge only its real item notice and its authenticated dialogue;
    // never dismiss a choice, trainer battle or unrelated story scene.
    let mut notice_pages = Vec::<String>::new();
    let mut pages = Vec::new();
    for _ in 0..128 {
        if !c.has_pending_script_work() {
            break;
        }
        let s = c.snapshot().expect("Cedar return");
        assert!(s.ui.pending_yes_no.is_none() && s.battle.is_none(), "unexpected choice or battle during Cedar retreat");
        if let Some(text) = s.ui.text {
            let words = text.asm_text.as_deref().unwrap_or_default();
            if text.label == "visible-shell:field-notice" && expects_fly {
                let page = words.split_whitespace().collect::<Vec<_>>().join(" ");
                let expected = ["CHRIS received HM02.", "CHRIS put the HM02 in", "HM02 in the TM POCKET."];
                if notice_pages.last() != Some(&page) {
                    assert_eq!(Some(page.as_str()), expected.get(notice_pages.len()).copied(), "unexpected HM02 receipt page");
                    notice_pages.push(page);
                }
                assert_eq!(c.shell.shell.session().state().bag.quantity(hm), 1);

                press(c, A);
            } else if expects_fly && notice_pages.len() == 3 && fly_labels.contains(&text.label) {
                if pages.last().is_none_or(|old| old != words) {pages.push(words.to_owned());}
                press(c, A);
            } else {
                panic!("unexpected scene during earned Cedar retreat: {text:?}");
            }
        } else {
            c.wait_frames(1).expect("settle actual Cedar arrival");
        }
    }
    assert!(!c.has_pending_script_work(),
        "Cedar retreat failed to settle: native={:?}, warp={:?}, scene={:?}",
        c.shell.shell.pending_script_work_reason(), c.shell.visible_walk_warp_phase,
        c.shell.pending_scene_script);
    if expects_fly {
        assert_eq!(notice_pages, ["CHRIS received HM02.", "CHRIS put the HM02 in", "HM02 in the TM POCKET."], "the complete real HM02 grant and pocket receipt must be visible");
        let heard=pages.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
        for phrase in ["SAVEN left a spare HM FLY", "WIND BADGE allows FLY", "TM/HM", "town you have visited"] {
            assert!(heard.contains(phrase), "missing recovery dialogue {phrase}: {heard}");
        }
    }
    assert_eq!(c.shell.shell.session().state().bag.quantity(hm), if expects_fly {1} else {before},
        "the legitimate reusable machine is granted exactly once");
    at(c, SHELTER, (12, 7));
}

fn enter_intake(c: &mut VisibleShellController, r: &CrystalRuntime) {
    walk(c, r, (71, 4));
    travel(c, Up, INTAKE, (4, 19));
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_continue_retired_rooms() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let dir = PathBuf::from(
        std::env::var_os("CRYSTAL_NORTHSTAR_EVENTS_SAVE_DIR").expect("isolated checkpoint folder"),
    );
    std::fs::create_dir_all(&dir)?;
    let base = checkpoint(&root, &r, SHELTER, (13, 7), &[CLEAR, CHIEF, LINK])?;
    let first = r.data().runtime_map_metadata_for_name(LANDING)?;
    let group = u8::try_from(first.group_id)?;
    let start = u8::try_from(first.map_id)?;
    let progress = [
        GUARD, WORKER, DIVERTED, RESCUE, WATCH, ISOLATED, POWER, DRAINED, PONTOON, EVAC, FOREMAN,
    ];
    // Recreate individual checkpoints in the shipped numeric room order.
    // Only the envelope writer can still encode those old room references.
    for (offset, (name, from, count, destination)) in [
        ("MnBoundaryLift", (13, 11), 2, LANDING),
        ("MnBoundarySluice", (23, 6), 3, LANDING),
        ("MnBoundaryTurbine", (21, 9), 11, LANDING),
        ("MnBoundaryCistern", (15, 20), 7, RESERVOIR),
        ("MnBoundarySubstation", (9, 25), 5, RESERVOIR),
        ("MnBoundaryDocks", (9, 8), 10, RESERVOIR),
    ]
    .into_iter()
    .enumerate()
    {
        let mut old = base.shell.shell.session().state().clone();
        for flag in &progress[..count] {
            old.flags.set_event_flag(flag, true)?;
        }
        assert!(
            old.bag
                .add_item(&r.data().items["SUPER_POTION"], 2)
                .expect("medicine in previous save")
        );
        old.overworld = OverworldMemory::Active {
            map_name: name.into(),
            tile: TilePosition::new(from.0, from.1),
            facing: Direction::Left,
            mode: MovementMode::Normal,
        };
        old.map_object_overrides.clear();
        old.map_object_overrides.entry(name.into()).or_default();
        old.map_block_overrides
            .entry(name.into())
            .or_default()
            .insert((1, 1), 1);
        old.previous_warp_map_name = Some("MnBoundaryLift".into());
        old.previous_warp_index = Some(3);
        old.backup_warp_map_name = Some("MnBoundaryLift".into());
        old.roaming_map_history.current_map_group = group;
        old.roaming_map_history.current_map_number = start + u8::try_from(offset)?;
        let file = dir.join(format!("works-prior-{name}.crystalsave"));
        write_save_game_for_modpack(
            &file,
            old.clone(),
            r.modpack(),
            &r.pack_identity().content_hash,
        )?;
        let loaded = r.load_save(&file)?;
        assert_eq!(loaded.flags, old.flags);
        assert_eq!(loaded.storage, old.storage);
        assert_eq!(loaded.bag, old.bag);
        assert!(!loaded.map_block_overrides.contains_key(name));
        assert!(!loaded.map_object_overrides.contains_key(name));
        assert!(loaded.previous_warp_map_name.is_none() && loaded.previous_warp_index.is_none());
        assert!(loaded.backup_warp_map_name.is_none() && loaded.backup_warp_index.is_none());
        let number = r.data().runtime_map_metadata_for_name(destination)?.map_id;
        assert_eq!(
            u16::from(loaded.roaming_map_history.current_map_number),
            number
        );
        let resumed = r.resume_overworld_session(&root, loaded)?;
        let room = resumed.overworld();
        assert_eq!(room.map.name, destination);
        let x = if destination == LANDING { 43 } else { 7 };
        assert_eq!(room.player.tile, TilePosition::new(x, 68));
        assert_eq!(room.player.facing, Direction::Up);
        for actor in &room.objects {
            let hidden = match actor.script.as_str() {
                "MN_BASIN_GUARD" => true,
                "MN_BASIN_FISH" => count >= 4,
                "MN_BASIN_WATCH" => count >= 5,
                "MN_BASIN_FOREMAN" => count == 11,
                _ => continue,
            };
            assert_eq!(
                room.is_object_visible(actor),
                !hidden,
                "{name}: {}",
                actor.script
            );
        }
    }
    // Trainer battles can also leave an old numeric room in roaming history
    // after the player returns upstairs. Do not reinterpret a live reused ID.
    let mut outside = base.shell.shell.session().state().clone();
    outside.roaming_map_history.current_map_group = group;
    outside.roaming_map_history.current_map_number = start + 5;
    outside.roaming_map_history.last_map_group = group;
    outside.roaming_map_history.last_map_number = start + 2;
    let file = dir.join("works-prior-history.crystalsave");
    write_save_game_for_modpack(
        &file,
        outside.clone(),
        r.modpack(),
        &r.pack_identity().content_hash,
    )?;
    let loaded = r.load_save(&file)?;
    assert_eq!(loaded.roaming_map_history.current_map_number, start + 5);
    assert_eq!(loaded.roaming_map_history.last_map_number, start);
    assert_eq!(loaded.overworld, outside.overworld);
    assert_eq!(loaded.map_object_overrides, outside.map_object_overrides);
    Ok(())
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_unseen_legacy_escape() -> Result<()> {
    let (root, r, _) = interior_life::load();
    // An older save can be one step off the landing before the first scene.
    // Backtracking must be possible without granting a win or a rescue.
    let mut c = checkpoint(&root, &r, INTAKE, (4, 18), &[CHIEF, LINK])?;
    c = save(&mut c, &root, &r, "works-before-witness");
    leave_works(&mut c, &r);
    c = save(&mut c, &root, &r, "works-backstairs");
    assert!(event(&c, CHIEF) && event(&c, LINK));
    assert!(event(&c, "EVENT_MN_BASIN_BACKSTAIR"));
    for flag in [
        CLEAR, SEEN, GUARD, RESCUE, WATCH, EVAC, WEST, EAST, KEEPER, REEDBED, LAKE, FOREMAN, REED,
        RESTORED,
    ] {
        assert!(!event(&c, flag), "unexpected {flag} on retreat");
    }
    Ok(())
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_shelter_and_intake() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut open = checkpoint(&root, &r, SHELTER, (13, 7), &[CHIEF, LINK, CLEAR])?;
    let open = save(&mut open, &root, &r, "works-link-without-latch");
    assert!(!event(&open, LATCH));
    assert_eq!(
        open.shell.shell.session().overworld().map.metatile_at(6, 4),
        Some(10)
    );
    let mut open = shot(open, "lift-open")?;
    walk(&mut open, &r, (13, 4));
    talk(&mut open, Up);
    page(&mut open, "MnArcLinkAfterText");
    super::winona::cinematic_read(&mut open,"MnArcLinkAfterText",&["paddles", "southeast", "B1 FREIGHT LANDING"]);
    assert!(event(&open, LINK) && !event(&open, LATCH));
    enter(&mut open, &r);
    assert!(!event(&open, GUARD) && !event(&open, RESTORED));

    // These legacy players earned the passage before the broadcast existed.
    for proof in [RESTORED, "EVENT_MN_GYM_8_DEFEATED", "ENGINE_RISINGBADGE"] {
        let mut flags = vec![CHIEF, LINK];
        if proof != "ENGINE_RISINGBADGE" {
            flags.push(proof);
        }
        let mut c = checkpoint(&root, &r, SHELTER, (13, 7), &flags)?;
        if proof == "ENGINE_RISINGBADGE" {
            c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, 7)?;
            let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
            r.data()
                .apply_map_setup_callbacks(state, world, SHELTER, "MAPSETUP_WARP")?;
            mark_runtime_snapshot_dirty(&mut c.shell);
        }
        if proof == RESTORED {
            let map = &c.shell.shell.session().overworld().map;
            assert_eq!(map.metatile_at(6, 1), Some(9));
            let room = crystal_assets::timber_interiors::resolve(
                SHELTER,
                &r.data().maps[SHELTER].attributes.tileset_name,
                usize::from(map.width),
                &map.metatile_ids,
                &[],
            )?
            .expect("returning to the shelter keeps the lodge interior");
            assert!(room.cells[5 * 16 + 8].is_some());
            assert!(room.cells[3 * 16 + 12].is_none(), "keep the unlit radio");
            c = shot(c, "lift-restored")?;
        }
        enter(&mut c, &r);
        enter_intake(&mut c, &r);
        if proof == RESTORED {
            c = shot(c, "motor-stair")?;
        }
        assert!(
            [
                CLEAR, GUARD, WORKER, DIVERTED, RESCUE, WATCH, POWER, DRAINED, PONTOON, EVAC, WEST,
                EAST, KEEPER, REEDBED, LAKE, FOREMAN
            ]
            .iter()
            .all(|f| !event(&c, f))
        );
    }

    let mut c = checkpoint(
        &root,
        &r,
        INTAKE,
        (17, 12),
        &[
            CHIEF,
            LINK,
            SEEN,
            REED,
            "EVENT_MN_VERDIGRIM_EXPOSED",
            "EVENT_MN_VERDIGRIM_PINNED",
            "EVENT_MN_VERDIGRIM_GREEN_WATER",
            "EVENT_MN_VERDIGRIM_COUNTER_CURRENT",
            "EVENT_MN_VERDIGRIM_FOREMAN_FLED",
            DRIVE,
        ],
    )?;
    c = save(&mut c, &root, &r, "works-mid-intake");
    c = shot(c, "old-intake")?;
    leave_works(&mut c, &r);
    c = save(&mut c, &root, &r, "works-old-escape");
    enter(&mut c, &r);
    enter_intake(&mut c, &r);
    assert!(event(&c, DRIVE) && event(&c, REED));
    assert!(
        [
            CLEAR, GUARD, WEST, EAST, KEEPER, REEDBED, LAKE, FOREMAN, OUTLET, BYPASS, RESTORED
        ]
        .iter()
        .all(|f| !event(&c, f))
    );
    walk(&mut c, &r, (21, 20));
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    assert!(event(&c, OUTLET) && !event(&c, BYPASS));
    Ok(())
}

fn battle(
    mut c: VisibleShellController,
    r: &CrystalRuntime,
    id: &str,
    won: &str,
    label: &str,
) -> Result<VisibleShellController> {
    for _ in 0..64 {
        if c.snapshot()?.battle.is_some() {
            break;
        }
        press(&mut c, A);
    }
    c.wait_frames(60)?;
    let battle = c.snapshot()?.battle.expect("Boundary trainer");
    assert!(
        matches!(&battle.kind, RuntimeBattleKind::Trainer { trainer_id, .. } if trainer_id == id)
    );
    let levels: Vec<_> = battle.enemy_party.iter().map(|p| p.level).collect();
    if won == KEEPER {
        assert_eq!(levels, [37, 38]);
        assert_eq!(battle.enemy_party[0].species.id, "TRAPNACK");
        assert_eq!(battle.enemy_party[1].species.id, "DEEPULSE");
    }
    assert!(!event(&c, won));
    c = shot(c, label)?;
    let first_turn = c.shell.deterministic_battle_actions.len();
    let success = rochester_earned::try_battle(&mut c, r, id, won);
    let turns: Vec<_> = c
        .shell
        .deterministic_battle_actions
        .iter()
        .skip(first_turn)
        .map(|f| f.action())
        .collect();
    let state = c.shell.shell.session().state();
    let team: Vec<_> = state
        .storage
        .party
        .pokemon
        .iter()
        .flatten()
        .map(|p| (&p.species.id, p.level, p.hp, p.max_hp))
        .collect();
    let potions = state.bag.quantity(&r.data().items["SUPER_POTION"]);
    eprintln!(
        "Boundary {id} {levels:?} won={success} turns={} potions={potions} {team:?} {turns:?}",
        turns.len()
    );
    assert!(success && event(&c, won), "{id}");
    assert!(!event(&c, RESTORED));
    Ok(c)
}

fn healthy(c: &mut VisibleShellController, r: &CrystalRuntime) -> Result<()> {
    assert!(c.snapshot()?.party.slots.iter().all(|s| {
        let p = &s.pokemon;
        p.hp == p.max_hp
            && p.status.is_none()
            && p.moves
                .iter()
                .all(|m| m.current_pp == r.data().moves[&m.name].pp)
    }));
    Ok(())
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_guard_blackout() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut c = checkpoint(&root, &r, LANDING, (43, 59), &[CLEAR, CHIEF, LINK])?;
    let state = c.shell.shell.session_mut().state_mut();
    state.last_spawn_map_constant = Some("MN_BOUNDARY_WATERS_SURVEY_SHELTER".into());
    state.storage.party.pokemon[0]
        .as_mut()
        .expect("last survivor")
        .hp = 1;
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    talk(&mut c, Up);
    assert!(!rochester_earned::try_battle(
        &mut c,
        &r,
        "MN_BASIN_GUARD",
        GUARD
    ));
    c = save(&mut c, &root, &r, "works-guard-loss");
    at(&mut c, SHELTER, (3, 6));
    assert!(event(&c, LINK) && event(&c, CLEAR));
    assert!(!event(&c, GUARD) && !event(&c, WORKER));
    healthy(&mut c, &r)?;
    enter(&mut c, &r);
    walk(&mut c, &r, (43, 59));
    talk(&mut c, Up);
    page(&mut c, "MnBasinGuardSeenText");
    assert!(!event(&c, GUARD));
    Ok(())
}

fn lead(c: &mut VisibleShellController, species: &str) -> Result<()> {
    let slot = c
        .snapshot()?
        .party
        .slots
        .iter()
        .position(|p| p.pokemon.species.id == species && p.pokemon.hp > 0);
    if let Some(slot) = slot {
        switch_lead(c, slot);
    }
    Ok(())
}

fn open_paddle_rack(
    mut c: VisibleShellController,
    root: &AssetRoot,
    r: &CrystalRuntime,
) -> Result<VisibleShellController> {
    if r.data().maps[SHELTER]
        .scripts
        .contains_key("MnN2LateCedarLegacyDispatch0")
    {
        finish(&mut c);
        assert!(event(&c, CHIEF) && event(&c, LATCH) && event(&c, LINK));
        assert!(!event(&c, GUARD));
        assert_eq!(
            c.shell.shell.session().overworld().map.metatile_at(6, 4),
            Some(10)
        );
        c = save(&mut c, root, r, "works-auto-rack");
        return shot(c, "cedar-stairs");
    }
    c = save(&mut c, root, r, "works-hale");
    assert!(event(&c, CHIEF) && event(&c, LATCH) && !event(&c, LINK));
    walk(&mut c, r, (12, 4));
    talk(&mut c, Up);
    page(&mut c, "MnCedarHintText");
    finish(&mut c);
    sealed(&mut c, r);
    press(&mut c, A);
    page(&mut c, "MnCedarPullText");
    c = shot(c, "cedar-latch")?;
    choice(&mut c, false);
    finish(&mut c);
    c = save(&mut c, root, r, "works-leave-paddles");
    assert!(event(&c, LATCH) && !event(&c, LINK));
    sealed(&mut c, r);
    press(&mut c, A);
    choice(&mut c, true);
    page(&mut c, "MnCedarOpenedText");
    assert!(event(&c, LINK) && !event(&c, GUARD));
    finish(&mut c);
    press(&mut c, A);
    page(&mut c, "MnCedarStepsText");
    finish(&mut c);
    c = save(&mut c, root, r, "works-open-paddles");
    at(&mut c, SHELTER, (13, 7));
    assert_eq!(
        c.shell.shell.session().overworld().map.metatile_at(6, 4),
        Some(10)
    );
    shot(c, "cedar-stairs")
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_signs_and_cut_checkpoint() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let base = [CLEAR, CHIEF, LINK];
    // The directory is next to the actual arrival aisle. Approaching
    // from the east, rather than below the sign, still reads its face.
    for (progress, label) in [
        (vec![], "MnBasinFreightPlanText"),
        (vec![GUARD, WORKER, DIVERTED], "MnBasinNetReadyText"),
        (
            vec![GUARD, WORKER, DIVERTED, RESCUE],
            "MnBasinReservoirReadyText",
        ),
    ] {
        let flags = base.into_iter().chain(progress).collect::<Vec<_>>();
        let mut c = checkpoint(&root, &r, LANDING, (40, 67), &flags)?;
        talk(&mut c, Left);
        page(&mut c, label);
        finish(&mut c);
        for flag in [GUARD, WORKER, DIVERTED, RESCUE, WATCH, FOREMAN] {
            assert_eq!(event(&c, flag), flags.contains(&flag));
        }
    }
    // The dam's WEST sign is placed at the east-facing side of the deck.
    // It must be readable even though its bottom-left face has no path.
    let flags = [CLEAR, CHIEF, LINK, GUARD, WORKER, DIVERTED, RESCUE, WATCH];
    let mut c = checkpoint(&root, &r, RESERVOIR, (8, 29), &flags)?;
    talk(&mut c, Left);
    page(&mut c, "MnBasinSwitchOrderText");
    finish(&mut c);
    assert!(!event(&c, ISOLATED) && !event(&c, POWER));
    walk(&mut c, &r, (32, 36));
    talk(&mut c, Up);
    page(&mut c, "MnBasinCutText");
    finish(&mut c);
    assert!(event(&c, ISOLATED) && !event(&c, POWER));
    // Reading a completed switch twice is safe. Starting the WEST line
    // before cutting EAST still trips the relay in the main fixture.
    talk(&mut c, Up);
    page(&mut c, "MnBasinAlreadyCutText");
    finish(&mut c);
    assert!(event(&c, ISOLATED) && !event(&c, POWER));
    walk(&mut c, &r, (9, 26));
    talk(&mut c, Up);
    page(&mut c, "MnBasinStartText");
    finish(&mut c);
    assert!(event(&c, POWER) && !event(&c, DRAINED));

    // Either branch remains the same maze, but the map at the fork can
    // tell the player where work remains on a return to this location.
    for (progress, label) in [
        (vec![], "MnBasinForkPlanText"),
        (vec![WEST], "MnBasinEastNoticeText"),
        (vec![EAST], "MnBasinWestNoticeText"),
        (vec![WEST, EAST], "MnBasinBothFloatsText"),
    ] {
        let flags = flags
            .into_iter()
            .chain([ISOLATED, POWER, DRAINED, PONTOON, EVAC])
            .chain(progress)
            .collect::<Vec<_>>();
        let mut c = checkpoint(&root, &r, CROSSING, (49, 69), &flags)?;
        talk(&mut c, Right);
        page(&mut c, label);
        finish(&mut c);
        assert_eq!(event(&c, WEST), flags.contains(&WEST));
        assert_eq!(event(&c, EAST), flags.contains(&EAST));
        assert!(!event(&c, KEEPER));
    }
    Ok(())
}

#[test]
#[ignore = "isolated actual B2 entry and crew-rescue motivation"]
fn boundary_reservoir_arrival_explains_flooded_crew_and_pump_order() -> Result<()> {
    const INTRO: &str = "EVENT_MN_N2_RESERVOIR_SEEN";
    let (root,r,_) = interior_life::load();
    let mut c = checkpoint(&root,&r,LANDING,(7,4),&[CLEAR,CHIEF,LINK,GUARD,WORKER,DIVERTED,RESCUE,
        "EVENT_MN_N2_LANDING_SEEN"])?;
    assert!(!event(&c,INTRO) && !event(&c,WATCH) && !event(&c,EVAC));
    travel(&mut c,Up,RESERVOIR,(7,68));
    page(&mut c,"MnN2LateReservoirText");
    assert!(!event(&c,INTRO));
    assert!(c.snapshot()?.visible_object_runtime_tiles.contains_key("MN_N2_LATE_RESERVOIR"));
    let briefing = r.data().maps[RESERVOIR].script_text_bodies["MnN2LateReservoirText"]
        .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    for phrase in ["crew is stranded", "flooded crossing", "WICK guards the pumps", "EAST feed first",
        "WEST pump will overload", "DRAIN", "WINCH", "pontoon", "PILOT", "northeast dock"] {
        assert!(briefing.contains(phrase), "actual B2 worker briefing: {briefing}");
    }
    finish(&mut c);
    assert!(event(&c,INTRO));
    for flag in [WATCH,ISOLATED,POWER,DRAINED,PONTOON,EVAC] {assert!(!event(&c,flag));}
    Ok(())
}

fn reservoir(
    mut c: VisibleShellController,
    root: &AssetRoot,
    r: &CrystalRuntime,
) -> Result<VisibleShellController> {
    walk(&mut c, r, (43, 42));
    talk(&mut c, Up);
    page(&mut c, "MnBasinMotorLockedText");
    finish(&mut c);
    assert!(path(&mut c, r, (59, 49)).is_none());
    assert!(path(&mut c, r, (43, 39)).is_none());
    walk(&mut c, r, (7, 4));
    travel(&mut c, Up, RESERVOIR, (7, 68));
    walk(&mut c, r, (17, 49));
    assert!(path(&mut c, r, (33, 36)).is_none());
    // Keep Bankmaw in front for Canalarm's electric attacks.
    c = shot(c, "watch-post")?;
    talk(&mut c, Up);
    c = battle(c, r, "MN_BASIN_WATCH", WATCH, "watch")?;
    walk(&mut c, r, (35, 22));
    talk(&mut c, Up);
    page(&mut c, "MnBasinDrainColdText");
    c = shot(c, "cistern")?;
    finish(&mut c);
    assert!(!event(&c, DRAINED));
    assert!(path(&mut c, r, (75, 42)).is_none());
    walk(&mut c, r, (9, 26));
    talk(&mut c, Up);
    page(&mut c, "MnBasinOverloadText");
    c = shot(c, "overload")?;
    finish(&mut c);
    assert!(!event(&c, POWER) && !event(&c, ISOLATED));
    walk(&mut c, r, (33, 36));
    talk(&mut c, Up);
    finish(&mut c);
    c = save(&mut c, root, r, "works-isolated");
    assert!(event(&c, ISOLATED) && !event(&c, POWER));
    walk(&mut c, r, (9, 26));
    talk(&mut c, Up);
    finish(&mut c);
    c = shot(c, "substation")?;
    assert!(event(&c, POWER));
    walk(&mut c, r, (35, 22));
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    c = save(&mut c, root, r, "works-drained");
    assert!(event(&c, DRAINED) && !event(&c, PONTOON));
    c = shot(c, "drained")?;
    walk(&mut c, r, (75, 42));
    assert!(path(&mut c, r, (57, 10)).is_none());
    c = shot(c, "docks")?;
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    assert!(event(&c, PONTOON) && !event(&c, EVAC));
    walk(&mut c, r, (57, 10));
    assert!(path(&mut c, r, (79, 3)).is_none());
    talk(&mut c, Up);
    page(&mut c, "MnBasinPilotText");
    c = shot(c, "pilot")?;
    finish(&mut c);
    c = save(&mut c, root, r, "works-pilot");
    assert!(event(&c, EVAC) && !event(&c, FOREMAN));
    walk(&mut c, r, (79, 4));
    travel(&mut c, Up, LANDING, (79, 4));
    Ok(c)
}

fn raise_floats(
    mut c: VisibleShellController,
    root: &AssetRoot,
    r: &CrystalRuntime,
    order: [&str; 2],
) -> Result<VisibleShellController> {
    let route = if order[0] == WEST {
        "west-first"
    } else {
        "east-first"
    };
    assert!(path(&mut c, r, (49, 41)).is_none());
    for (index, flag) in order.into_iter().enumerate() {
        // Each outer walk restores a shortcut and one half of the central span.
        let (control, bridge, top, bottom, gauge, side) = match flag {
            WEST => ((25, 40), 27, 44, 55, 47, "West"),
            EAST => ((73, 38), 71, 42, 57, 51, "East"),
            _ => unreachable!("unknown float"),
        };
        walk(&mut c, r, (gauge, 60));
        talk(&mut c, Up);
        page(&mut c, &format!("MnBasin{side}LowText"));
        finish(&mut c);
        assert!(path(&mut c, r, (bridge, bottom)).is_none());
        if flag == WEST && index == 1 {
            // Optional supplies are off the main rescue route.
            walk(&mut c, r, (21, 52));
            let item = &r.data().items["HYPER_POTION"];
            let before = c.shell.shell.session().state().bag.quantity(item);
            for _ in 0..2 {
                talk(&mut c, Up);
                finish(&mut c);
                assert!(event(&c, KIT));
                assert_eq!(
                    c.shell.shell.session().state().bag.quantity(item),
                    before + 1
                );
            }
        }
        walk(&mut c, r, control);
        if index == 0 {
            c = shot(c, &format!("narrows-{route}"))?;
        }
        talk(&mut c, Up);
        page(&mut c, &format!("MnBasin{side}Text"));
        choice(&mut c, false);
        finish(&mut c);
        assert!(!event(&c, flag) && path(&mut c, r, (bridge, top)).is_none());
        talk(&mut c, Up);
        choice(&mut c, true);
        if index == 1 && r.data().maps[CROSSING].scripts.contains_key("MnQualityBasinPairEngaged") {
            page(&mut c, "MnQualityBasinPairEngagedText");
        } else {
            page(&mut c, &format!("MnBasin{side}DoneText"));
        }
        finish(&mut c);
        assert!(path(&mut c, r, (bridge, bottom)).is_some());
        c = save(&mut c, root, r, &format!("works-{route}-{index}"));
        at(&mut c, CROSSING, control);
        assert!(event(&c, flag) && !event(&c, KEEPER));
        c = shot(c, &format!("falls-{route}-{index}"))?;
        walk(&mut c, r, (bridge, top));
        walk(&mut c, r, (bridge, bottom));
        walk(&mut c, r, (gauge, 60));
        talk(&mut c, Up);
        if index == 1 && r.data().maps[CROSSING].scripts.contains_key("MnQualityBasinPairEngaged") {
            page(&mut c, "MnBasinBothFloatsText");
        } else {
            page(&mut c, &format!("MnBasin{side}HighText"));
        }
        finish(&mut c);
        assert_eq!(path(&mut c, r, (49, 41)).is_some(), index == 1);
    }
    assert!(event(&c, WEST) && event(&c, EAST));
    Ok(c)
}

#[test]
#[ignore = "requires final installed Basin and isolated event checkpoints"]
fn boundary_works_paired_interlock_reports_real_gauge_state() -> Result<()> {
    let (root, r, _) = interior_life::load();
    assert!(r.data().maps[CROSSING].scripts.contains_key("MnQualityBasinPairEngaged"));
    let flags = [
        CLEAR, CHIEF, LINK, GUARD, WORKER, DIVERTED, RESCUE, WATCH, ISOLATED,
        POWER, DRAINED, PONTOON, EVAC,
    ];
    for (first, second, control, notice, first_text) in [
        (WEST, EAST, (73, 38), (37, 60), "MnBasinWestHighText"),
        (EAST, WEST, (25, 40), (63, 60), "MnBasinEastHighText"),
    ] {
        let earned = flags.into_iter().chain([first]).collect::<Vec<_>>();
        let mut c = checkpoint(&root, &r, CROSSING, notice, &earned)?;
        talk(&mut c, Up);
        page(&mut c, first_text);
        finish(&mut c);
        assert!(event(&c, first) && !event(&c, second));
        assert!(path(&mut c, &r, (49, 41)).is_none());
        let gauge = |c: &VisibleShellController| {
            let m = &c.shell.shell.session().overworld().map;
            [m.metatile_at(23, 29), m.metatile_at(25, 29)]
        };
        assert_eq!(gauge(&c).map(|g| g == Some(9)), [first == WEST, first == EAST]);
        // Start directly at the other real control, a focused save checkpoint
        // rather than walking the whole cavern or campaign.
        let mut c = checkpoint(&root, &r, CROSSING, control, &earned)?;
        talk(&mut c, Up);
        choice(&mut c, false);
        finish(&mut c);
        assert!(!event(&c, second));
        talk(&mut c, Up);
        choice(&mut c, true);
        page(&mut c, "MnQualityBasinPairEngagedText");
        finish(&mut c);
        assert_eq!(gauge(&c), [Some(9), Some(9)]);
        assert!(event(&c, first) && event(&c, second));
        assert!(path(&mut c, &r, (49, 41)).is_some());
        talk(&mut c, Up);
        page(&mut c, "MnBasinBothFloatsText");
        finish(&mut c);
        for held in [KEEPER, REEDBED, LAKE, FOREMAN, REED, RELEASED, RESTORED] {
            assert!(!event(&c, held), "paired floats gave {held}");
        }
        let mut c = checkpoint(&root, &r, CROSSING, notice, &flags.into_iter()
            .chain([first, second]).collect::<Vec<_>>())?;
        talk(&mut c, Up);
        page(&mut c, "MnBasinBothFloatsText");
        finish(&mut c);
        assert_eq!(gauge(&c), [Some(9), Some(9)]);
    }
    Ok(())
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_reverse_floats_and_old_foreman() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut flags = vec![
        CLEAR, CHIEF, LINK, GUARD, WORKER, DIVERTED, RESCUE, WATCH, ISOLATED, POWER, DRAINED,
        PONTOON, EVAC,
    ];
    let mut c = checkpoint(&root, &r, LANDING, (43, 4), &flags)?;
    travel(&mut c, Up, CROSSING, (49, 76));
    c = raise_floats(c, &root, &r, [EAST, WEST])?;
    walk(&mut c, &r, (49, 76));
    travel(&mut c, Down, LANDING, (43, 4));
    // A real return is distinct from an injected checkpoint. Both solved
    // floats and the prior evacuation must survive, and the Landing's open
    // ladder must be rebuilt by the native door callback before another step.
    for flag in [EVAC, WEST, EAST] {
        assert!(event(&c, flag), "return lost actual receipt {flag}");
    }
    let world = c.shell.shell.session().overworld();
    let block = world.map.metatile_ids[world.map.width as usize + 21];
    let bank = &r.data().maps[LANDING].attributes.tileset_name;
    assert_eq!(
        r.data().tilesets[bank].collision[&format!("{block:02x}")][3],
        "LADDER",
        "the actual return callback must leave the north ladder open; block={block}"
    );
    // This synthetic old-B1 checkpoint predates the mandatory cinematic:
    // the first actual return correctly stages the worker's overview. Do
    // not send directions while its real waitbutton owns the joypad.
    const LANDING_INTRO: &str = "EVENT_MN_N2_LANDING_SEEN";
    assert!(!event(&c, LANDING_INTRO));
    page(&mut c, "MnN2LateLandingText");
    at(&mut c, LANDING, (43, 4));
    assert!(!event(&c, LANDING_INTRO), "receipt precedes the real text acknowledgement");
    finish(&mut c);
    assert!(event(&c, LANDING_INTRO));
    assert!(event(&c, EVAC) && event(&c, WEST) && event(&c, EAST));
    travel(&mut c, Up, CROSSING, (49, 76));
    for (x, top, bottom) in [(27, 44, 55), (71, 42, 57)] {
        walk(&mut c, &r, (x, bottom));
        walk(&mut c, &r, (x, top));
        walk(&mut c, &r, (x, bottom));
    }
    walk(&mut c, &r, (49, 41));
    assert!(event(&c, KIT) && !event(&c, KEEPER) && !event(&c, FOREMAN));

    // A save after Rusk but before the Intake scene already earned passage.
    flags.push(FOREMAN);
    let mut old = checkpoint(&root, &r, LANDING, (71, 13), &flags)?;
    old = save(&mut old, &root, &r, "works-old-foreman");
    enter_intake(&mut old, &r);
    assert!(event(&old, FOREMAN));
    for flag in [LATCH, WEST, EAST, KEEPER, REEDBED, LAKE, REED] {
        assert!(!event(&old, flag), "legacy passage gave {flag}");
    }
    Ok(())
}

fn waterworks_locks(
    mut c: VisibleShellController,
    root: &AssetRoot,
    r: &CrystalRuntime,
) -> Result<VisibleShellController> {
    walk(&mut c, r, (71, 13));
    talk(&mut c, Up);
    page(&mut c, "MnBasinMotorFloodedText");
    finish(&mut c);
    assert!(!event(&c, FOREMAN) && !event(&c, LAKE));
    walk(&mut c, r, (43, 4));
    travel(&mut c, Up, CROSSING, (49, 76));
    c = shot(c, "fork")?;
    c = raise_floats(c, root, r, [WEST, EAST])?;
    assert!(!event(&c, KIT));
    walk(&mut c, r, (49, 47));
    c = shot(c, "fork-span")?;
    walk(&mut c, r, (49, 41));
    assert!(path(&mut c, r, (41, 10)).is_none());
    talk(&mut c, Up);
    page(&mut c, "MnBasinKeeperSeenText");
    c = battle(c, r, "MN_BASIN_KEEPER", KEEPER, "vale")?;
    c = save(&mut c, root, r, "works-keeper");
    assert!(event(&c, KEEPER) && !event(&c, REEDBED));
    assert!(path(&mut c, r, (57, 12)).is_none());
    walk(&mut c, r, (63, 26));
    talk(&mut c, Up);
    page(&mut c, "MnBasinSiltText");
    finish(&mut c);
    for (tile, flag, lever) in [((41, 10), REEDBED, "Reedbed"), ((57, 12), LAKE, "Lake")] {
        walk(&mut c, r, tile);
        talk(&mut c, Up);
        page(&mut c, &format!("MnBasin{lever}Text"));
        choice(&mut c, false);
        finish(&mut c);
        assert!(!event(&c, flag) && !event(&c, LAKE));
        talk(&mut c, Up);
        choice(&mut c, true);
        page(&mut c, &format!("MnBasin{lever}DoneText"));
        finish(&mut c);
        c = save(&mut c, root, r, &format!("works-{lever}"));
        assert!(event(&c, flag) && !event(&c, FOREMAN));
        c = shot(c, &format!("locks-{lever}"))?;
    }
    walk(&mut c, r, (49, 76));
    travel(&mut c, Down, LANDING, (43, 4));
    Ok(c)
}

fn rescue(
    mut c: VisibleShellController,
    root: &AssetRoot,
    r: &CrystalRuntime,
) -> Result<VisibleShellController> {
    for (tile, flag, label) in [
        ((17, 12), DRIVE, "drive"),
        ((21, 20), OUTLET, "outlet"),
        ((13, 12), BYPASS, "bypass"),
    ] {
        walk(&mut c, r, tile);
        talk(&mut c, Up);
        choice(&mut c, false);
        finish(&mut c);
        assert!(!event(&c, flag));
        talk(&mut c, Up);
        choice(&mut c, true);
        if flag == BYPASS {
            break;
        }
        finish(&mut c);
        c = save(&mut c, root, r, &format!("works-{label}"));
        assert!(event(&c, flag) && !event(&c, BYPASS) && !event(&c, RELEASED));
        c = shot(c, label)?;
    }
    page(&mut c, "MnVerdigrimBypassDoneText");
    assert!(event(&c, BYPASS));
    c = shot(c, "clean-water")?;
    page(&mut c, "MnArcIntakeEscapeText");
    assert!(!event(&c, RELEASED));
    c = shot(c, "escape")?;
    let maps=&r.data().maps;
    assert!(maps["MnGrandMarais"].attributes.connections.iter().any(|e|
        e.direction=="north" && e.target_map=="MnMaraisCedarApproach"));
    assert!(maps["MnMaraisCedarApproach"].events.warps.iter().any(|e|
        (e.x,e.y)==(12,4) && r.data().map_name_for_constant(&e.target_map_constant).is_ok_and(|m|m=="MnDevilsKettle")));
    // Read the real escape sequence without consuming the following crew
    // rescue decision. The optional creature detour grants no battle receipt.
    let mut seen=Vec::new();
    for _ in 0..96 {
        let Some(text)=c.snapshot()?.ui.text else {break};
        if text.label!="MnArcIntakeEscapeText" {break}
        if let Some(page)=text.asm_text && seen.last()!=Some(&page) {seen.push(page);}
        press(&mut c,A);
    }
    let actual=seen.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
    for clue in ["wave crest sags","clean current","Both horns rise","KETTLURK is free","DEVIL'S KETTLE","north road out of GRAND MARAIS","stone steps","CEDAR APPROACH","ranger by the falls"] {
        assert!(actual.contains(clue),"actual mandatory escape did not say {clue}: {actual}");
    }
    actions::ROPE.show(&mut c);
    assert!(event(&c, RELEASED) && !event(&c, RESTORED));
    actions::ROPE.pick(&mut c, "GO ALONE");
    page(&mut c, "MnLifeBootAskText");
    for _ in 0..16 {
        c.wait_frames(128)?;
        let view = c.shell.shell.presentation_snapshot()?;
        if c.shell.menu_cursor.is_some()
            && visible_field_dialogue_is_entirely_consumed(&c.shell, &view)
        {
            choices::select(&mut c, Some("LIFT THE STEP"));
            break;
        }
        press(&mut c, A);
    }
    page(&mut c, "MnLifeLiftText");
    page(&mut c, "MnArcIntakeCrewText");
    c = shot(c, "crew")?;
    page(&mut c, "MnArcIntakeDoneText");
    assert!(!event(&c, RESTORED));
    let claimed = event(&c, "EVENT_MN_MASTER_BALL_RECEIVED");
    let ball = &r.data().items["MASTER_BALL"];
    let before = c.shell.shell.session().state().bag.quantity(ball);
    super::winona::cinematic_read(&mut c, "MnArcIntakeDoneText",
        &["WINONA", "TAMARACK inside the FIELD STATION", "MASTER BALL",
            "whenever you visit", "No need to turn back now", "CEDAR TACKLE", "eighth badge", "ELY"]);
    assert_eq!(event(&c, "EVENT_MN_MASTER_BALL_RECEIVED"), claimed);
    assert_eq!(c.shell.shell.session().state().bag.quantity(ball), before,
        "the optional home reward is not handed out by the Intake scene");
    c = save(&mut c, root, r, "works-restored");
    at(&mut c, INTAKE, (13, 15));
    for flag in [
        CLEAR,
        CHIEF,
        LATCH,
        LINK,
        GUARD,
        WORKER,
        DIVERTED,
        RESCUE,
        WATCH,
        POWER,
        DRAINED,
        PONTOON,
        EVAC,
        WEST,
        EAST,
        KEEPER,
        REEDBED,
        LAKE,
        FOREMAN,
        SEEN,
        REED,
        DRIVE,
        OUTLET,
        BYPASS,
        RELEASED,
        "EVENT_MN_VERDIGRIM_CONTAINED",
        RESTORED,
    ] {
        assert!(event(&c, flag), "missing {flag} after Continue");
    }
    shot(c, "restored")
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_six_battles_and_restoration() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let mut c = checkpoint(&root, &r, SHELTER, (8, 5), &[CLEAR])?;
    // Grass starter plus Mudnip (R3), Bristub (R5), Vanechick (R2)
    // and Pelletor (R9). Use only level moves and ordinary DVs.
    let state = c.shell.shell.session_mut().state_mut();
    for (species, level) in [
        ("CYPRIELLE", 38),
        ("BANKMAW", 38),
        ("LATCHQUILL", 37),
        ("SILOHAWK", 37),
        ("MESABLAST", 37),
    ] {
        let partner = r
            .data()
            .create_pokemon(species, level, Dv::from_non_hp(8, 8, 8, 8))?;
        assert!(state.storage.party.add_pokemon(partner));
    }
    assert!(
        state
            .bag
            .add_item(&r.data().items["SUPER_POTION"], 5)
            .expect("five Super Potions")
    );
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    let _ = play_earned(c, &r, &root)?;
    Ok(())
}

/// Full six-battle floor route on the campaign's carried party. This helper
/// is separate from the older bounded checkpoint fixture above.
pub(super) fn play_earned(
    mut c: VisibleShellController,
    r: &CrystalRuntime,
    root: &AssetRoot,
) -> Result<VisibleShellController> {
    finish(&mut c);
    walk(&mut c, r, (8, 5));
    c = shot(c, "shelter")?;
    talk(&mut c, Right);
    page(&mut c, "MnBoundarySurveyChiefSeenText");
    c = battle(c, &r, "MN_LODE_CHIEF", CHIEF, "hale")?;
    c = open_paddle_rack(c, &root, &r)?;
    walk(&mut c, &r, (4, 7));
    talk(&mut c, Left);
    finish(&mut c);
    healthy(&mut c, &r)?;
    // Water hits Pelletor twice over. Bankmaw also withstands Braclaw.
    lead(&mut c, "BANKMAW")?;
    enter(&mut c, &r);
    walk(&mut c, &r, (43, 59));
    assert!(path(&mut c, &r, (39, 50)).is_none());
    c = shot(c, "landing")?;
    talk(&mut c, Up);
    c = battle(c, &r, "MN_BASIN_GUARD", GUARD, "grit")?;
    walk(&mut c, &r, (39, 50));
    assert!(path(&mut c, &r, (15, 10)).is_none());
    talk(&mut c, Up);
    page(&mut c, "MnBasinWorkerText");
    finish(&mut c);
    c = save(&mut c, &root, &r, "works-worker");
    assert!(event(&c, WORKER) && !event(&c, DIVERTED));
    assert!(path(&mut c, &r, (7, 3)).is_none());
    assert!(path(&mut c, &r, (27, 39)).is_none());
    walk(&mut c, &r, (15, 10));
    c = shot(c, "sluice")?;
    talk(&mut c, Up);
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, DIVERTED));
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    c = save(&mut c, &root, &r, "works-valve");
    assert!(event(&c, DIVERTED) && !event(&c, RESCUE));
    assert!(path(&mut c, &r, (27, 39)).is_some());
    assert!(path(&mut c, &r, (7, 3)).is_none());
    walk(&mut c, &r, (19, 30));
    c = shot(c, "barbelisk")?;
    talk(&mut c, Up);
    page(&mut c, "MnBasinFishFreeText");
    choice(&mut c, true);
    page(&mut c, "MnBasinFishAwayText");
    c = shot(c, "fish-free")?;
    finish(&mut c);
    c = save(&mut c, &root, &r, "works-fish");
    assert!(event(&c, RESCUE) && !event(&c, FOREMAN));
    walk(&mut c, &r, (27, 39));
    walk(&mut c, &r, (39, 50));
    talk(&mut c, Up);
    choice(&mut c, true);
    finish(&mut c);
    healthy(&mut c, &r)?;
    c = reservoir(c, &root, &r)?;
    lead(&mut c, "SPLITBEAM")?;
    walk(&mut c, &r, (59, 49));
    c = shot(c, "east")?;
    walk(&mut c, &r, (43, 39));
    c = waterworks_locks(c, &root, &r)?;
    walk(&mut c, &r, (71, 13));
    c = shot(c, "turbine")?;
    talk(&mut c, Up);
    c = battle(c, &r, "MN_BASIN_FOREMAN", FOREMAN, "rusk")?;
    c = save(&mut c, &root, &r, "works-rusk");
    finish_earned_intake(c, r, root)
}

/// Resume the authoritative checkpoint saved after Rusk's actual battle.
/// No new battles, flags, party members, HP or items are manufactured.
fn finish_earned_intake(
    mut c: VisibleShellController,
    r: &CrystalRuntime,
    root: &AssetRoot,
) -> Result<VisibleShellController> {
    for receipt in [
        CLEAR, CHIEF, LATCH, LINK, GUARD, WORKER, DIVERTED, RESCUE, WATCH, ISOLATED, POWER,
        DRAINED, PONTOON, EVAC, WEST, EAST, KEEPER, REEDBED, LAKE, FOREMAN,
    ] {
        assert!(event(&c, receipt), "earned pre-intake receipt {receipt}");
    }
    assert!(!event(&c, SEEN) && !event(&c, REED) && !event(&c, RESTORED));
    enter_intake(&mut c, &r);
    if r.data().maps[INTAKE]
        .scripts
        .contains_key("MnN2LateIntakeScene")
    {
        // The newly unavoidable worker scene owns movement until its
        // last page is acknowledged. Only then walk into the separate
        // original Kettlurk intake coordinate trigger.
        page(&mut c, "MnN2LateIntakeText");
        let speech = r.data().maps[INTAKE].script_text_bodies["MnN2LateIntakeText"]
            .commands.iter().filter_map(|row| row.args.first())
            .map(|line| line.trim_matches('"')).collect::<Vec<_>>().join(" ");
        assert!(speech.contains("LOOBIT we sheltered in Rochester's ward"));
        assert!(!speech.contains("GILLPUP"), "current roster and ward actor are LOOBIT");
        assert!(speech.contains("Stop REED. Shut down the drill, close the dirty outlet and then open the clean bypass."));
        finish(&mut c);
        assert!(event(&c, "EVENT_MN_N2_INTAKE_SEEN"));
        assert!(!event(&c, SEEN));
    }
    for _ in 0..8 {
        press(&mut c, Up);
        if c.snapshot()?.ui.text_window_open {
            break;
        }
    }
    page(&mut c, "MnArcIntakeSeenText");
    choice(&mut c, true);
    page(&mut c, "MnVerdigrimGreenText");
    c = shot(c, "intake")?;
    finish(&mut c);
    assert!(event(&c, SEEN) && event(&c, "EVENT_MN_VERDIGRIM_COUNTER_CURRENT"));
    walk(&mut c, &r, (17, 12));
    talk(&mut c, Up);
    page(&mut c, "MnVerdigrimDeniedText");
    finish(&mut c);
    assert!(!event(&c, DRIVE));
    // Latchquill resists the opening Slash and cannot be poisoned.
    lead(&mut c, "LATCHQUILL")?;
    walk(&mut c, &r, (14, 9));
    talk(&mut c, Right);
    choice(&mut c, true);
    c = battle(c, &r, "MN_REED_BOUNDARY", REED, "reed")?;
    c = rescue(c, &root, &r)?;
    leave_works(&mut c, &r);
    walk(&mut c, &r, (12, 4));
    talk(&mut c, Up);
    page(&mut c, "MnBoundarySurveyReceiverAlreadyText");
    c = shot(c, "safe")?;
    finish(&mut c);
    walk(&mut c, &r, (3, 8));
    talk(&mut c, Down);
    page(&mut c, "MnCedarReopenedText");
    // The restored Cedar clerk opens the normal native shop. Advance its
    // greeting before sending directional/menu input; the text frontend
    // otherwise owns Down and will never move the shop cursor.
    for _ in 0..64 {
        if c.shell.shop_top_cursor.is_some()
            && c.shell.shop_welcome_seen
            && c.shell.shop_notice.is_none()
        {
            break;
        }
        press(&mut c, A);
    }
    assert!(c.shell.shop_top_cursor.is_some() && c.shell.shop_welcome_seen);
    assert_eq!(
        c.snapshot()?
            .pending_shop
            .expect("reopened physical store")
            .mart_id,
        "MART_MN_CEDAR_TACKLE"
    );
    press(&mut c, B);
    boundary_waters::close_service(&mut c);
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, true, true, true, true, true, false]
    );
    Ok(c)
}

#[test]
#[ignore = "requires actual previously earned works-rusk checkpoint, not an authored fixture"]
fn boundary_works_resume_earned_rusk_and_restoration() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let path = PathBuf::from(
        std::env::var_os("CRYSTAL_N2_WORKS_RUSK_SAVE")
            .expect("actual prior native Rusk checkpoint"),
    );
    let mut c = VisibleShellController::load_save(root.clone(), r.clone(), path, None)?;
    c.set_runtime_journal_enabled(false);
    assert_eq!(c.snapshot()?.overworld.map_name, LANDING);
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, true, true, true, true, true, false]
    );
    let c = finish_earned_intake(c, &r, &root)?;
    for receipt in [REED, DRIVE, OUTLET, BYPASS, RELEASED, RESTORED] {
        assert!(
            event(&c, receipt),
            "actual resumed intake receipt {receipt}"
        );
    }
    Ok(())
}

/// Synthetic legacy checkpoint, not a recovered player's save: it contains
/// exactly the old late-depot receipts but none of the new story's proof flags.
/// A player who already stopped Bell must not replay North Bell, the radio
/// panic or Union Depot to enter the waterworks under the new story.
#[test]
#[ignore = "requires Basin and isolated event saves"]
fn boundary_works_legacy_cleared_depot_can_begin_and_continue() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let old = ["EVENT_MN_DEPOT_CLEARED", CLEAR, ALERT];
    let mut c = checkpoint(&root, &r, "MnBoundaryWaters", (43, 20), &old)?;
    let earlier = [
        "EVENT_MN_N2_NORTH_BELL_BRIEFED",
        "EVENT_MN_N2_NORTH_BELL_DECK_SEEN",
        "EVENT_MN_N2_NORTH_BELL_GUARD_WON",
        "EVENT_MN_N2_NORTH_BELL_CLEARED",
        "EVENT_MN_N2_DEPOT_INTRO_SEEN",
        "EVENT_MN_N2_SORTING_SEEN",
        "EVENT_MN_N2_STUDIO_SEEN",
        "EVENT_MN_N2_YARD_SEEN",
        "EVENT_MN_N2_TRANSMITTER_SEEN",
    ];
    for f in earlier {
        assert!(!event(&c, f), "unexpected replay receipt: {f}");
    }
    assert!(old.iter().all(|f| event(&c, f)));
    assert!(!event(&c, CHIEF) && !event(&c, LINK) && !event(&c, RESTORED));
    // A bounded, ordinary-DV battle party for this isolated compatibility test.
    let state = c.shell.shell.session_mut().state_mut();
    for (species, level) in [
        ("CYPRIELLE", 38),
        ("BANKMAW", 38),
        ("LATCHQUILL", 37),
        ("SILOHAWK", 37),
        ("MESABLAST", 37),
    ] {
        let partner = r
            .data()
            .create_pokemon(species, level, Dv::from_non_hp(8, 8, 8, 8))?;
        assert!(state.storage.party.add_pokemon(partner));
    }
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    finish(&mut c);
    travel(&mut c, Up, SHELTER, (8, 11));
    finish(&mut c);
    walk(&mut c, &r, (8, 5));
    talk(&mut c, Right);
    page(&mut c, "MnBoundarySurveyChiefSeenText");
    assert!(!event(&c, CHIEF));
    let confession = r.data().maps[SHELTER].script_text_bodies["MnBoundarySurveyChiefSeenText"]
        .commands.iter().filter_map(|row| row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    for phrase in ["changed those station IDs", "homes and boat docks", "saw the risks", "paid ICE to clear the shores", "Copper and nickel", "pumps stay on"] {
        assert!(confession.contains(phrase), "actual Hale battle dialogue: {confession}");
    }
    assert!(!event(&c, CHIEF));
    c = battle(c, &r, "MN_LODE_CHIEF", CHIEF, "legacy-depot-hale")?;
    c = open_paddle_rack(c, &root, &r)?;
    enter(&mut c, &r);
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_N2_LANDING_SEEN"));
    c = save(&mut c, &root, &r, "legacy-cleared-depot-landing");
    finish(&mut c);
    at(&mut c, LANDING, (43, 68));
    assert!(old.iter().all(|f| event(&c, f)));
    assert!(event(&c, CHIEF) && event(&c, LINK));
    assert!(!event(&c, RESTORED));
    for f in earlier {
        assert!(!event(&c, f), "earlier story replayed: {f}");
    }
    shot(c, "legacy-depot-landing-continue")?;
    Ok(())
}

#[test]
#[ignore = "isolated actual B3 arrival and physical lock checkpoint"]
fn boundary_crossing_mandatory_cue_names_west_reeds_before_east_lake() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let flags = [CLEAR, CHIEF, LINK, GUARD, WORKER, DIVERTED, RESCUE, WATCH,
        ISOLATED, POWER, DRAINED, PONTOON, EVAC, "EVENT_MN_N2_LANDING_SEEN"];
    let room = &r.data().maps[CROSSING];
    assert!(room.events.bg_events.iter().any(|e| (e.x,e.y)==(41,9) && e.script=="MnBasinReedbed"));
    assert!(room.events.bg_events.iter().any(|e| (e.x,e.y)==(57,11) && e.script=="MnBasinLake"));
    let after = room.scripts["MnBasinKeeperAfterText"].as_array().unwrap().iter()
        .filter_map(|row|row["args"][0].as_str())
        .map(|row|row.trim_matches('"')).collect::<Vec<_>>().join(" ");
    assert!(after.contains("REEDS gate on the west bank first") && after.contains("east walkway to LAKE"));
    let mut c = checkpoint(&root, &r, LANDING, (43,4), &flags)?;
    travel(&mut c, Up, CROSSING, (49,76));
    // Only the two floats may be operated in either order. VALE requires
    // both floats; the west reeds raise the east path BEFORE the lake gate.
    super::winona::cinematic_read(&mut c,"MnN2LateCrossingText",&[
        "Both have to rise. WEST brass wheel. EAST fish ladder. Either one first.",
        "Beat VALE on the middle bridge. Then clear the west REED BED. The reeds catch the mud and lift the east walkway. Open the LAKE gate on that side. Let's send clean water home."]);
    assert!(event(&c,"EVENT_MN_N2_CROSSING_SEEN"));
    for flag in [WEST, EAST, KEEPER, REEDBED, LAKE, FOREMAN, RESTORED] { assert!(!event(&c,flag)); }
    assert!(path(&mut c,&r,(49,41)).is_none());
    // An already-earned keeper victory still does not open the east control
    // prematurely: the real REEDS control is the only way to lift that walk.
    let earned = flags.into_iter().chain([WEST,EAST,KEEPER,"EVENT_MN_N2_CROSSING_SEEN"]).collect::<Vec<_>>();
    let mut c = checkpoint(&root,&r,CROSSING,(41,10),&earned)?;
    assert!(path(&mut c,&r,(57,12)).is_none());
    talk(&mut c,Up);
    choice(&mut c,true);
    super::winona::cinematic_read(&mut c,"MnBasinReedbedDoneText",&["Return south along the west path",
        "passage just north of VALE's bridge","Cross east","raised east walkway north","LAKE", "east bank"]);
    assert!(event(&c,REEDBED) && !event(&c,LAKE) && !event(&c,FOREMAN));
    assert!(path(&mut c,&r,(57,12)).is_some());
    // The actual authored return is a long winding west-side retreat,
    // crossing at y34 north of the keeper (49,40), then north up the
    // just-opened east path; no heading straight across the top pool.
    walk(&mut c,&r,(49,34));
    walk(&mut c,&r,(63,25));
    walk(&mut c,&r,(57,12));
    assert!(event(&c,REEDBED) && !event(&c,LAKE) && !event(&c,FOREMAN));
    Ok(())
}

#[test]
#[ignore = "isolated solved/unsolved Boundary Works checkpoint"]
fn boundary_quality_service_lift_is_one_way_and_does_not_skip_rusk() -> Result<()> {
    let (root, r, _) = interior_life::load();
    // Begin on the static dry square facing the final control, not at a
    // campaign start. Every preceding earned receipt is present.
    let flags = [
        CLEAR,
        CHIEF,
        LINK,
        GUARD,
        WORKER,
        DIVERTED,
        RESCUE,
        WATCH,
        ISOLATED,
        POWER,
        DRAINED,
        PONTOON,
        EVAC,
        WEST,
        EAST,
        KEEPER,
        REEDBED,
        "EVENT_MN_N2_CROSSING_SEEN",
        "EVENT_MN_N2_LANDING_SEEN",
    ];
    let mut c = checkpoint(&root, &r, CROSSING, (56, 12), &flags)?;
    talk(&mut c, Up);
    choice(&mut c, false);
    finish(&mut c);
    at(&mut c, CROSSING, (56, 12));
    assert!(!event(&c, LAKE) && !event(&c, FOREMAN));
    talk(&mut c, Up);
    choice(&mut c, true);
    page(&mut c, "MnBasinLakeDoneText");
    let objective = r.data().maps[CROSSING].script_text_bodies["MnBasinLakeDoneText"]
        .commands.iter().filter_map(|row|row.args.first()).map(|line|line.trim_matches('"')).collect::<Vec<_>>().join(" ");
    let ordered = [
        "Both creeks rush into the lake!",
        "But the main INTAKE below is still drawing water.",
        "The service lift hums again.",
        "Read the LAKE panel to ride back up to B1.",
        "Beat RUSK at the east motor hall.",
        "North of the motor the INTAKE stairs lead down to REED.",
    ];
    let mut remainder = objective.as_str();
    for instruction in ordered {
        remainder = remainder
            .split_once(instruction)
            .unwrap_or_else(|| panic!("missing or out-of-order post-LAKE instruction {instruction}: {objective}"))
            .1;
    }
    finish(&mut c);
    assert!(event(&c, LAKE) && !event(&c, FOREMAN));
    talk(&mut c, Up);
    page(&mut c, "MnQualityBasinServiceLiftText");
    choice(&mut c, false);
    finish(&mut c);
    at(&mut c, CROSSING, (56, 12));
    talk(&mut c, Up);
    page(&mut c, "MnQualityBasinServiceLiftText");
    c = shot(c, "quality-lift-prompt")?;
    choice(&mut c, true);
    finish(&mut c);
    at(&mut c, LANDING, (70, 10));
    assert!(event(&c, LAKE));
    assert!(!event(&c, FOREMAN) && !event(&c, REED) && !event(&c, RESTORED));
    assert!(path(&mut c, &r, (71, 11)).is_some());
    shot(c, "quality-lift-return")?;
    Ok(())
}

#[test]
#[ignore = "isolated restored Intake checkpoint"]
fn boundary_quality_intake_freight_lift_requires_the_rescue() -> Result<()> {
    let (root, r, _) = interior_life::load();
    // Inspect the effective runtime's closing pages, AFTER every overlay.
    // Character continuity used to erase the elevator directions entirely.
    let closing = r.data().maps[INTAKE].scripts["MnArcIntakeDoneText"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|row| row["args"][0].as_str())
        .map(|row| row.trim_matches('"'))
        .collect::<Vec<_>>()
        .join(" ");
    let field_station = &r.data().maps["MnWinonaFieldStation"];
    assert!(field_station.objects.iter().any(|o| o.script == "MN_W_TAMARACK"));
    let reward = field_station.scripts["MnRewardTamarack"].as_array().expect("actual claim program");
    assert!(reward.iter().any(|op| op["command"] == "checkevent"
        && op["args"][0] == "EVENT_MN_SURVEY_RESTORED"));
    assert!(reward.iter().any(|op| op["command"] == "giveitem"
        && op["args"] == serde_json::json!(["MASTER_BALL","1"])));
    assert!(reward.iter().any(|op| op["command"] == "setevent"
        && op["args"][0] == "EVENT_MN_MASTER_BALL_RECEIVED"));
    let ordered = [
        "TAMARACK inside the FIELD STATION",
        "MASTER BALL",
        "No need to turn back now",
        "Read CLEAN BYPASS again",
        "up to CEDAR TACKLE",
        "ride to DULUTH",
        "eighth badge",
        "north to ELY",
    ];
    let mut remainder = closing.as_str();
    for instruction in ordered {
        remainder = remainder
            .split_once(instruction)
            .unwrap_or_else(|| {
                panic!("missing or out-of-order rescue direction {instruction}: {closing}")
            })
            .1;
    }
    let base = [
        CLEAR,
        CHIEF,
        LINK,
        GUARD,
        WORKER,
        DIVERTED,
        RESCUE,
        WATCH,
        ISOLATED,
        POWER,
        DRAINED,
        PONTOON,
        EVAC,
        WEST,
        EAST,
        KEEPER,
        REEDBED,
        LAKE,
        FOREMAN,
        SEEN,
        REED,
        DRIVE,
        OUTLET,
        BYPASS,
        RELEASED,
        "EVENT_MN_N2_INTAKE_SEEN",
        "EVENT_MN_N2_CEDAR_INTRO_SEEN",
    ];
    // A save made after setting the bypass but before receiving the
    // restoration receipt never gets the service lift.
    let mut c = checkpoint(&root, &r, INTAKE, (13, 12), &base)?;
    talk(&mut c, Up);
    page(&mut c, "MnVerdigrimAlreadyText");
    finish(&mut c);
    at(&mut c, INTAKE, (13, 12));
    assert!(!event(&c, RESTORED));
    let flags = base.into_iter().chain([RESTORED]).collect::<Vec<_>>();
    let mut c = checkpoint(&root, &r, INTAKE, (13, 12), &flags)?;
    talk(&mut c, Up);
    page(&mut c, "MnQualityIntakeReturnText");
    choice(&mut c, false);
    finish(&mut c);
    at(&mut c, INTAKE, (13, 12));
    talk(&mut c, Up);
    page(&mut c, "MnQualityIntakeReturnText");
    c = shot(c, "quality-intake-return-prompt")?;
    choice(&mut c, true);
    finish(&mut c);
    at(&mut c, SHELTER, (8, 6));
    assert!(event(&c, RESTORED) && event(&c, RELEASED));
    shot(c, "quality-intake-return")?;
    Ok(())
}

/// Cross-component native receipt for the rescue payoff. The isolated starting
/// checkpoint owns only already-earned seven-badge/restoration prerequisites.
/// All subsequent interactions, movement, warps and dialogue are production input.
#[test]
#[ignore = "requires final Northstar Basin pack, isolated restored Intake checkpoint"]
fn boundary_quality_rescue_lift_to_actual_harbor_engineer_cold_read() -> Result<()> {
    const HARBOR: &str = "EVENT_MN_N2_HARBOR_RESTORED_SEEN";
    const SPEAKER: &str = "MN_N2_LATE_HARBORTHANKS";
    let (root,r,_) = interior_life::load();
    let flags = [
        CLEAR, CHIEF, LINK, GUARD, WORKER, DIVERTED, RESCUE, WATCH,
        ISOLATED, POWER, DRAINED, PONTOON, EVAC, WEST, EAST, KEEPER,
        REEDBED, LAKE, FOREMAN, SEEN, REED, DRIVE, OUTLET, BYPASS,
        RELEASED, RESTORED, "EVENT_MN_N2_INTAKE_SEEN",
        "EVENT_MN_N2_CEDAR_INTRO_SEEN", "EVENT_MN_DEPOT_CLEARED",
    ];
    let mut c = checkpoint(&root,&r,INTAKE,(13,12),&flags)?;
    let badges = [true,true,true,true,true,true,true,false];
    assert_eq!(c.shell.shell.session().state().badges.johto,badges);
    assert!(!event(&c,HARBOR));
    talk(&mut c,Up);
    page(&mut c,"MnQualityIntakeReturnText");
    choice(&mut c,true);
    finish(&mut c);
    at(&mut c,SHELTER,(8,6));
    // Exact existing permanent shop assistant (3,3) is accessible from
    // the return lift, not a second fixture spawned at the conversation.
    let clerk = r.data().maps[SHELTER].objects.iter()
        .find(|o|o.object_identifier.as_deref()==Some("MN_BOUNDARY_SURVEY_ASSISTANT"))
        .expect("actual Cedar clerk");
    assert_eq!((clerk.x,clerk.y),(3,3));
    assert!(path(&mut c,&r,(4,3)).is_some());
    walk(&mut c,&r,(4,3));
    talk(&mut c,Left);
    page(&mut c,"MnQFlyCedarShuttleText");
    choice(&mut c,true);
    // No interaction/A input or explicit scene arming after the actual
    // transportation selection. The city itself must schedule the engineer.
    c.wait_frames(512)?;
    let snap=c.snapshot()?;
    assert_eq!(snap.overworld.map_name,"MnDuluth");
    assert!(snap.ui.text.as_ref().is_some_and(|t|t.label=="MnN2LateHarborThanksText"),
        "return shuttle did not automatically summon the engineer: {:?}",snap.ui.text);
    let actor=snap.visible_object_runtime_tiles.get(SPEAKER).expect("engineer physically present");
    assert!((actor.x-snap.overworld.tile.x).abs()<=4 && (actor.y-snap.overworld.tile.y).abs()<=4,
        "engineer must be visible beside the actual arrival");
    assert!(!event(&c,HARBOR));
    c=shot(c,"quality-freight-shuttle-harbor-engineer")?;
    super::winona::cinematic_read(&mut c,"MnN2LateHarborThanksText",
        &["NOREK","DULUTH GYM","HARBOR BADGE","ELY","LEAGUE"]);
    assert!(event(&c,HARBOR) && event(&c,RELEASED) && event(&c,RESTORED));
    assert_eq!(c.shell.shell.session().state().badges.johto,badges);
    assert!(!event(&c,"EVENT_MN_GYM_8_DEFEATED"));
    assert!(!c.snapshot()?.visible_object_runtime_tiles.contains_key(SPEAKER));
    Ok(())
}

#[test]
#[ignore = "actual B1 Grit battle and physical west lock handoff; no later campaign replay"]
fn boundary_works_real_worker_moves_to_west_lock_after_grit() -> Result<()> {
    const ACTOR:&str="MN_BASIN_WORKER";
    let (root,r,_)=interior_life::load();
    let map=&r.data().maps[LANDING];
    assert!(map.scripts.contains_key("MnN2LateBasinWorkerApproach"));
    assert!(map.objects.iter().any(|o|o.object_identifier.as_deref()==Some(ACTOR)&&(o.x,o.y)==(39,49)));
    let mut c=checkpoint(&root,&r,LANDING,(43,59),&[CLEAR,CHIEF,LATCH,LINK])?;
    let state=c.shell.shell.session_mut().state_mut();
    let mut partner=r.data().create_pokemon("BANKMAW",85,Dv::default())?;
    assert!(partner.species.tmhm_learnset.iter().any(|m|m=="SURF"));
    partner.moves.retain(|m|m.name!="SURF");partner.moves.insert(0,crystal_core::models::LearnedMove{name:"SURF".into(),current_pp:r.data().moves["SURF"].pp,pp_ups:0});partner.moves.truncate(4);
    assert!(state.storage.party.add_pokemon(partner));state.sync_party_from_storage();mark_runtime_snapshot_dirty(&mut c.shell);
    lead(&mut c,"BANKMAW")?;
    assert!(!event(&c,GUARD));assert!(!event(&c,WORKER));
    assert!(path(&mut c,&r,(39,50)).is_none(),"Grit must still seal the worker's route");
    talk(&mut c,Up);
    assert!(rochester_earned::try_battle(&mut c,&r,"MN_BASIN_GUARD",GUARD));finish(&mut c);
    assert!(event(&c,GUARD));assert!(!event(&c,WORKER));
    walk(&mut c,&r,(39,50));
    assert_ne!(c.shell.shell.session().overworld().map.metatile_at(16,25),Some(1));
    assert!(path(&mut c,&r,(15,10)).is_none());
    talk(&mut c,Up);page(&mut c,"MnBasinWorkerText");
    at(&mut c,LANDING,(39,50));
    let s=c.snapshot()?;
    assert_eq!(s.visible_object_runtime_tiles[ACTOR],TilePosition::new(35,50));
    assert_eq!(s.visible_object_facings[ACTOR],Direction::Left);
    assert!(event(&c,WORKER));assert!(!event(&c,DIVERTED));assert!(!event(&c,RESCUE));
    assert_eq!(c.shell.shell.session().overworld().map.metatile_at(16,25),Some(1));
    if let Some(folder)=std::env::var_os("NORTHSTAR_STORY_PROOF_DIR") {
        let dir=PathBuf::from(folder);std::fs::create_dir_all(&dir)?;
        c.save(dir.join("30-basin-west-lock.crystalsave"))?;
        c=minneapolis::capture(c,"NORTHSTAR_STORY_PROOF_DIR","30-basin-west-lock")?;
    }
    super::winona::cinematic_read(&mut c,"MnBasinWorkerText",&["west lock","brass valve","BARBELISK","net"]);
    assert_eq!(c.shell.shell.session().overworld().object_runtime_tile_by_id(ACTOR)?,TilePosition::new(39,49));
    c=save(&mut c,&root,&r,"basin-real-west-lock");
    assert_eq!(c.shell.shell.session().overworld().object_runtime_tile_by_id(ACTOR)?,TilePosition::new(39,49));
    assert_eq!(c.shell.shell.session().overworld().map.metatile_at(16,25),Some(1));
    assert!(event(&c,GUARD)&&event(&c,WORKER));assert!(!event(&c,DIVERTED));
    walk(&mut c,&r,(15,10));
    assert!(!event(&c,DIVERTED)&&!event(&c,RESCUE));
    assert!(path(&mut c,&r,(7,3)).is_none(),"next floor still requires the real valve and fish rescue");
    Ok(())
}

#[test]
#[ignore = "actual local valve and Barbelisk release choices; no earlier dungeon replay"]
fn boundary_works_barbelisk_visibly_relaxes_before_native_swim_and_rescue() -> Result<()> {
    const FISH:&str="MN_BASIN_FISH";
    let (root,r,_)=interior_life::load();
    let map=&r.data().maps[LANDING];
    assert!(map.scripts.contains_key("MnN2LateBasinFishReliefText"));
    assert!(map.objects.iter().any(|o|o.object_identifier.as_deref()==Some(FISH)&&o.sprite=="SPRITE_BARBELISK"&&(o.x,o.y)==(19,29)));
    let mut c=checkpoint(&root,&r,LANDING,(15,10),&[CLEAR,CHIEF,LATCH,LINK,GUARD,WORKER])?;
    assert!(!event(&c,DIVERTED));assert!(!event(&c,RESCUE));
    talk(&mut c,Up);choice(&mut c,false);finish(&mut c);assert!(!event(&c,DIVERTED));
    talk(&mut c,Up);choice(&mut c,true);finish(&mut c);assert!(event(&c,DIVERTED));assert!(!event(&c,RESCUE));
    walk(&mut c,&r,(19,30));talk(&mut c,Up);page(&mut c,"MnBasinFishFreeText");
    choice(&mut c,false);finish(&mut c);assert!(!event(&c,RESCUE));
    assert_eq!(c.snapshot()?.visible_object_runtime_tiles[FISH],TilePosition::new(19,29));
    talk(&mut c,Up);choice(&mut c,true);page(&mut c,"MnN2LateBasinFishReliefText");
    at(&mut c,LANDING,(19,30));
    let s=c.snapshot()?;assert_eq!(s.visible_object_runtime_tiles[FISH],TilePosition::new(19,29));
    assert!(!event(&c,RESCUE));assert!(s.battle.is_none());
    assert_eq!(c.shell.shell.session().overworld().map.metatile_at(8,14),Some(6));
    assert_eq!(c.shell.shell.session().overworld().map.metatile_at(9,14),Some(6));
    if let Some(folder)=std::env::var_os("NORTHSTAR_STORY_PROOF_DIR") {
        let dir=PathBuf::from(folder);std::fs::create_dir_all(&dir)?;
        c.save(dir.join("31-basin-barbelisk-relief.crystalsave"))?;
        c=minneapolis::capture(c,"NORTHSTAR_STORY_PROOF_DIR","31-basin-barbelisk-relief")?;
    }
    page(&mut c,"MnBasinFishAwayText");
    assert!(event(&c,RESCUE));assert!(!c.snapshot()?.visible_object_runtime_tiles.contains_key(FISH));
    super::winona::cinematic_read(&mut c,"MnBasinFishAwayText",&["BARBELISK","northwest","DAM","reservoir"]);
    assert!(!event(&c,WATCH));assert!(!event(&c,EVAC));assert!(!event(&c,RESTORED));
    c=save(&mut c,&root,&r,"basin-barbelisk-shared-relief");
    assert!(event(&c,DIVERTED)&&event(&c,RESCUE));
    assert!(!c.snapshot()?.visible_object_runtime_tiles.contains_key(FISH));
    assert!(path(&mut c,&r,(7,3)).is_some(),"real north stair only now available");
    Ok(())
}

#[test]
#[ignore = "actual local winch, dock pilot interaction and return lift; no replay of earlier floors"]
fn boundary_works_pilot_visibly_signals_at_dock_after_real_winch() -> Result<()> {
    const PILOT:&str="MN_BASIN_PILOT";
    let (root,r,_)=interior_life::load();
    let map=&r.data().maps[RESERVOIR];
    assert!(map.scripts.contains_key("MnN2LateBasinPilotSignal"));
    assert!(map.objects.iter().any(|o|o.object_identifier.as_deref()==Some(PILOT)&&(o.x,o.y)==(57,9)));
    let mut c=checkpoint(&root,&r,RESERVOIR,(75,42),&[CLEAR,CHIEF,LATCH,LINK,GUARD,WORKER,DIVERTED,RESCUE,WATCH,ISOLATED,POWER,DRAINED])?;
    assert!(!event(&c,PONTOON));assert!(!event(&c,EVAC));
    assert!(path(&mut c,&r,(57,10)).is_none(),"real dock is inaccessible before winch");
    talk(&mut c,Up);choice(&mut c,false);finish(&mut c);assert!(!event(&c,PONTOON));
    talk(&mut c,Up);choice(&mut c,true);finish(&mut c);assert!(event(&c,PONTOON));assert!(!event(&c,EVAC));
    walk(&mut c,&r,(57,10));assert!(path(&mut c,&r,(79,3)).is_none());
    assert_ne!(c.shell.shell.session().overworld().map.metatile_at(39,1),Some(5));
    talk(&mut c,Up);page(&mut c,"MnBasinPilotText");
    at(&mut c,RESERVOIR,(57,10));
    let s=c.snapshot()?;assert_eq!(s.visible_object_runtime_tiles[PILOT],TilePosition::new(61,10));
    assert_eq!(s.visible_object_facings[PILOT],Direction::Up);
    assert!(event(&c,EVAC));assert!(!event(&c,FOREMAN));assert!(!event(&c,RESTORED));
    assert_eq!(c.shell.shell.session().overworld().map.metatile_at(39,1),Some(5));
    if let Some(folder)=std::env::var_os("NORTHSTAR_STORY_PROOF_DIR") {
        let dir=PathBuf::from(folder);std::fs::create_dir_all(&dir)?;
        c.save(dir.join("32-basin-pilot-signal.crystalsave"))?;
        c=minneapolis::capture(c,"NORTHSTAR_STORY_PROOF_DIR","32-basin-pilot-signal")?;
    }
    super::winona::cinematic_read(&mut c,"MnBasinPilotText",&["pontoon","launch","northeast LIFT","B1","FORK"]);
    assert_eq!(c.shell.shell.session().overworld().object_runtime_tile_by_id(PILOT)?,TilePosition::new(57,9));
    c=save(&mut c,&root,&r,"basin-pilot-real-signal");
    assert_eq!(c.shell.shell.session().overworld().object_runtime_tile_by_id(PILOT)?,TilePosition::new(57,9));
    assert!(event(&c,EVAC)&&event(&c,PONTOON));
    assert_eq!(c.shell.shell.session().overworld().map.metatile_at(39,1),Some(5));
    walk(&mut c,&r,(79,4));travel(&mut c,Up,LANDING,(79,4));
    assert!(!event(&c,FOREMAN));assert!(!event(&c,RESTORED));
    Ok(())
}
