//! Declared prior chapter state; all travel and encounter actions use input.
#[path = "devils_kettle_recovery.rs"]
mod recovery;
use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_core::models::{Dv, PcBox};
use crystal_runtime::CrystalRuntime;

use super::super::{VisibleShellController, mark_runtime_snapshot_dirty};
use super::interior_life::fixture;
use super::northstar_ice_lair::{choice, event, walk};
use super::r10_gallery::{continue_save, settle};
use super::winona::{at, load, press, travel};

const MAP: &str = "MnDevilsKettle";
const OUTSIDE: &str = "MnMaraisCedarApproach";
const LANDING: (i16, i16) = (12, 5);
const ACTOR: &str = "MN_DEVILS_KETTLURK";
const CAUGHT: &str = "EVENT_MN_DEVILS_KETTLE_CAUGHT";

enum FixtureParty {
    Surveyor,
    Full,
    Counter,
    Weak,
}

fn setup(released: bool, restored: bool) -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    setup_storage(released, restored, false)
}

fn setup_storage(
    released: bool,
    restored: bool,
    full_party: bool,
) -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    setup_party(
        released,
        restored,
        if full_party {
            FixtureParty::Full
        } else {
            FixtureParty::Surveyor
        },
    )
}

fn setup_party(
    released: bool,
    restored: bool,
    party: FixtureParty,
) -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let (root, runtime) = load();
    let mut c = fixture(&root, &runtime, OUTSIDE, (14, 9));
    {
        let state = c.shell.shell.session_mut().state_mut();
        for (flag, value) in [
            ("EVENT_MN_KETTLURK_RELEASED", released),
            ("EVENT_MN_SURVEY_RESTORED", restored),
        ] {
            state
                .flags
                .set_event_flag(flag, value)
                .expect("declared prior chapter");
        }
        let partners: &[(&str, u8)] = match party {
            FixtureParty::Surveyor | FixtureParty::Full => &[("POUCHID", 60)],
            FixtureParty::Counter => &[("BEETYNAMO", 60), ("TILTAWISP", 60)],
            FixtureParty::Weak => &[("CINDORE", 1)],
        };
        for (slot, &(species, level)) in partners.iter().enumerate() {
            let mut partner = runtime
                .data()
                .create_pokemon(species, level, Dv::default())
                .expect("declared legal native partner");
            partner.item = Some("SMOKE_BALL".into());
            state.storage.party.pokemon[slot] = Some(partner);
        }
        if matches!(party, FixtureParty::Weak) {
            state.last_spawn_map_constant = Some("MN_GRAND_MARAIS_POKECENTER".into());
            // Restored-survey access already implies the late-game coastal
            // prerequisites. Declare them before input, including the return
            // through Grand Marais's actual north guard after a blackout.
            for (index, flag) in [
                "ENGINE_ZEPHYRBADGE",
                "ENGINE_HIVEBADGE",
                "ENGINE_PLAINBADGE",
                "ENGINE_FOGBADGE",
                "ENGINE_STORMBADGE",
                "ENGINE_MINERALBADGE",
                "ENGINE_GLACIERBADGE",
                "ENGINE_RISINGBADGE",
            ]
            .iter()
            .enumerate()
            {
                state.badges.johto[index] = true;
                state
                    .flags
                    .set_engine_flag(flag, true)
                    .expect("declared prior eight-badge access");
            }
            state
                .flags
                .set_event_flag("EVENT_MN_LIGHTHOUSE_SIGNAL", true)
                .expect("declared prior lighthouse signal");
        }
        if matches!(party, FixtureParty::Full) {
            for slot in 1..6 {
                state.storage.party.pokemon[slot] = Some(
                    runtime
                        .data()
                        .create_pokemon("POUCHID", 60, Dv::default())
                        .expect("declared full native party"),
                );
            }
            state.current_pc_box = 3;
            while state.storage.pc_boxes.len() <= state.current_pc_box {
                state
                    .storage
                    .pc_boxes
                    .push(PcBox::new(state.storage.pc_boxes.len()));
            }
        }
        state.sync_party_from_storage();
        if matches!(party, FixtureParty::Surveyor | FixtureParty::Full) {
            assert!(
                state
                    .bag
                    .add_item(&runtime.data().items["MASTER_BALL"], 1)
                    .expect("declared capture item")
            );
        }
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    (root, runtime, c)
}

pub(super) fn enter(c: &mut VisibleShellController, runtime: &CrystalRuntime) {
    walk(c, runtime, LANDING);
    travel(c, GameButton::Up, MAP, (30, 32));
    // Ascend past the exit landing before planning the walk into the valley.
    // A floor-only shortest path otherwise walks left over that active exit.
    travel(c, GameButton::Up, MAP, (30, 31));
    // The restored-and-not-caught arrival owns this exact square. Acknowledge
    // the real ranger cinematic through ordinary A inputs before proceeding;
    // repeated Up presses cannot release a native text window.
    settle(c, "genuine Kettle entrance ranger scene");
    travel(c, GameButton::Up, MAP, (30, 30));
    walk(c, runtime, (21, 12));
}

fn visible(c: &mut VisibleShellController) -> bool {
    c.snapshot()
        .expect("falls presentation")
        .visible_objects
        .iter()
        .any(|o| o.object_identifier.as_deref() == Some(ACTOR))
}

fn leave(c: &mut VisibleShellController, runtime: &CrystalRuntime) {
    walk(c, runtime, (30, 31));
    travel(c, GameButton::Down, MAP, (30, 32));
    travel(c, GameButton::Left, OUTSIDE, LANDING);
}

fn ask(c: &mut VisibleShellController, yes: bool) {
    press(c, GameButton::Left);
    press(c, GameButton::A);
    choice(c, yes);
}

fn battle(c: &mut VisibleShellController) {
    ask(c, true);
    for _ in 0..128 {
        if let Some(battle) = c.snapshot().expect("native battle transition").battle {
            assert_eq!(battle.enemy_pokemon.species.id, "KETTLURK");
            assert_eq!(battle.enemy_pokemon.level, 60);
            return;
        }
        c.wait_frames(64).expect("battle transition");
    }
    panic!("native Kettlurk battle did not begin");
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the Cedar trail stairs"]
fn devils_kettle_controller_walks_both_stair_lanes_and_returns_after_continue() {
    for (column, row, restored) in [(12, 32, false), (13, 33, true)] {
        let (root, runtime, mut c) = setup(restored, restored);
        // Walk from the former return point. Neither old trigger may whisk
        // the player past the stairs, including when resuming on that tile.
        travel(&mut c, GameButton::Left, OUTSIDE, (column, 9));
        travel(&mut c, GameButton::Up, OUTSIDE, (column, 8));
        c = continue_save(root.clone(), runtime.clone(), &mut c);
        for y in (5..=7).rev() {
            travel(&mut c, GameButton::Up, OUTSIDE, (column, y));
        }
        travel(&mut c, GameButton::Up, MAP, (30, 32));
        let world = c.shell.shell.session().overworld();
        let kettlurk = world
            .objects
            .iter()
            .find(|object| object.object_identifier.as_deref() == Some(ACTOR))
            .expect("Kettlurk map event");
        assert_eq!(world.is_object_visible(kettlurk), restored);

        // Both returns must be approachable from the east. The lower
        // approach used to be blocked by a rock at (29, 33).
        if row == 33 {
            travel(&mut c, GameButton::Down, MAP, (30, row));
        }
        travel(&mut c, GameButton::Left, MAP, (29, row));
        travel(&mut c, GameButton::Left, OUTSIDE, LANDING);
        c = continue_save(root, runtime, &mut c);
        at(&mut c, OUTSIDE, LANDING);
        travel(&mut c, GameButton::Down, OUTSIDE, (12, 9));
        assert_eq!(event(&c, "EVENT_MN_KETTLURK_RELEASED"), restored);
        assert_eq!(event(&c, "EVENT_MN_SURVEY_RESTORED"), restored);
        assert!(!event(&c, CAUGHT));
    }
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the Devil's Kettle branch"]
fn devils_kettle_controller_stairs_both_story_requirements_and_continue() {
    for (released, restored) in [(false, false), (true, false), (false, true), (true, true)] {
        let (root, runtime, mut c) = setup(released, restored);
        // No state, party, bag, position, flags or RNG writes after setup.
        enter(&mut c, &runtime);
        assert_eq!(visible(&mut c), released && restored);
        assert!(!event(&c, CAUGHT));
        c = continue_save(root, runtime.clone(), &mut c);
        assert_eq!(visible(&mut c), released && restored);
        leave(&mut c, &runtime);
        at(&mut c, OUTSIDE, LANDING);
    }
}

/// The ranger's repeat clue follows the same native release/restoration/caught
/// conditions as the actual optional animal, not the water flag alone.
#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the Devil's Kettle branch"]
fn devils_kettle_ranger_visible_retry_and_caught_cues_match_native_actor() {
    for (released,restored,caught,label,expected) in [
        (false,true,false,"MnN2KettleRangerWaitingText","Finish the rescue"),
        (true,true,false,"MnN2KettleRangerReturnText","go back to CEDAR"),
        (true,true,true,"MnN2KettleRangerQuietText","no need"),
    ] {
        let (_,runtime,mut c)=setup(released,restored);
        c.shell.shell.session_mut().state_mut().flags.set_event_flag(CAUGHT,caught).unwrap();
        mark_runtime_snapshot_dirty(&mut c.shell);
        enter(&mut c,&runtime);
        assert_eq!(visible(&mut c),released&&restored&&!caught);
        let ranger=runtime.data().maps[MAP].objects.iter().find(|o|o.script=="MnDevilsKettleRanger").unwrap();
        let (x,y)=(ranger.x as i16,ranger.y as i16);
        let (stand,face)=[((x,y+1),GameButton::Up),((x-1,y),GameButton::Right),((x+1,y),GameButton::Left),((x,y-1),GameButton::Down)]
            .into_iter().find(|(at,_)|super::interior_life::collision(&runtime,&runtime.data().maps[MAP],*at)==Some("FLOOR") && !runtime.data().maps[MAP].objects.iter().any(|o|(o.x as i16,o.y as i16)==*at)).expect("actual walking bank beside ranger");
        walk(&mut c,&runtime,stand);
        press(&mut c,face);
        assert_eq!(c.shell.shell.current_overworld_interaction_checked().unwrap().as_ref().map(|h|h.script.as_str()),Some("MnDevilsKettleRanger"));
        press(&mut c,GameButton::A);
        super::northstar_ice_lair::page(&mut c,label);
        let mut seen=Vec::<String>::new();
        for _ in 0..64 {
            c.wait_frames(128).unwrap();
            let snap=c.snapshot().unwrap();
            let Some(text)=snap.ui.text.as_ref() else{break};
            if text.label!=label{break}
            if let Some(page)=text.asm_text.as_ref(){
                if seen.last()!=Some(page){
                    seen.push(page.clone());
                    let name=format!("{label}-p{:02}",seen.len());
                    eprintln!("NATIVE KETTLE RANGER {name}: {}",page.replace('\n'," | "));
                    c=super::minneapolis::capture(c,"NORTHSTAR_KETTLE_CLUE_PROOF_DIR",&name).unwrap();
                }
            }
            press(&mut c,GameButton::A);
        }
        let spoken=seen.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(spoken.contains(expected),"{label}: {spoken}");
        if released && restored && !caught {
            assert!(spoken.contains("east lip") && spoken.contains("face west. Press A"),
                "the visible ranger must tell players how to reach and interact: {spoken}");
        }
        settle(&mut c,"ranger repeat clue");
        assert_eq!(event(&c,CAUGHT),caught);
        assert_eq!(event(&c,"EVENT_MN_KETTLURK_RELEASED"),released);
        assert_eq!(event(&c,"EVENT_MN_SURVEY_RESTORED"),restored);
        // The ranger is at (30,25), far from the Kettlurk pool (20,12).
        // Snapshot visible_objects reports loaded object structs, not the
        // whole map. Walk back to the same real pool viewing square before
        // testing whether the repeat clue changed the actor's availability.
        walk(&mut c,&runtime,(21,12));
        at(&mut c,MAP,(21,12));
        settle(&mut c,"return to actual Kettlurk pool");
        assert_eq!(visible(&mut c),released&&restored&&!caught);
    }
}

/// The old left half of the entrance neck bypassed the ranger. The same
/// mandatory first clue must reach a player taking that natural side path.
/// Then the directions lead through the actual dry rock cut and to the animal.
#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the Devil's Kettle branch"]
fn devils_kettle_west_entry_clue_names_actual_rock_cut_and_optional_contact() {
    let (_, runtime, mut c) = setup(true, true);
    let mut lanes = runtime.data().maps[MAP].events.coord_events.iter()
        .filter(|event| event.script_name == "MnN2OptionalKettleEntry")
        .map(|event| (event.x, event.y)).collect::<Vec<_>>();
    lanes.sort_unstable();
    assert_eq!(lanes, vec![(28,31), (29,31), (30,31), (31,31)]);
    walk(&mut c, &runtime, LANDING);
    travel(&mut c, GameButton::Up, MAP, (30, 32));
    assert!(!event(&c, "EVENT_MN_N2_KETTLE_WELCOME"));
    travel(&mut c, GameButton::Left, MAP, (29, 32));
    travel(&mut c, GameButton::Up, MAP, (29, 31));
    super::winona::cinematic_read(&mut c, "MnN2OptionalKettleText", &[
        "Take the left cut between the rocks.", "Follow it north.",
        "Round the boulder.", "take the east lip.", "face west.", "No WATERFALL is needed",
    ]);
    assert!(event(&c, "EVENT_MN_N2_KETTLE_WELCOME"));
    assert!(!event(&c, CAUGHT));
    // Terrain waypoints, not a teleport: west of the ranger, through the
    // narrow bend and around the stone shoulder, then the east lip of the
    // upper pool. No Surf/Waterfall or movement-mode manipulation.
    for point in [(26,25), (23,22), (24,19), (24,13), (22,13)] {
        walk(&mut c, &runtime, point);
        assert_eq!(c.snapshot().unwrap().overworld.mode, crystal_core::world::movement::MovementMode::Normal);
    }
    travel(&mut c, GameButton::Left, MAP, (21, 13));
    super::winona::cinematic_read(&mut c, "MnN2OptionalKettleWakeText", &["face west.", "Press A to meet."]);
    assert!(event(&c, "EVENT_MN_N2_KETTLE_WAKE"));
    walk(&mut c, &runtime, (21, 12));
    let bag = c.shell.shell.session().state().bag.clone();
    assert!(visible(&mut c));
    ask(&mut c, false);
    settle(&mut c, "ordinary refusal at the actual east-lip contact");
    assert_eq!(c.shell.shell.session().state().bag, bag);
    assert!(visible(&mut c));
    assert!(!event(&c, CAUGHT));
    assert!(event(&c, "EVENT_MN_KETTLURK_RELEASED") && event(&c, "EVENT_MN_SURVEY_RESTORED"));
    // Reenter through the original center lane: the actual same one-time
    // welcome receipt prevents another lecture. Physical exit/entry still
    // works and the optional creature remains available, not auto-caught.
    leave(&mut c, &runtime);
    at(&mut c, OUTSIDE, LANDING);
    travel(&mut c, GameButton::Up, MAP, (30, 32));
    travel(&mut c, GameButton::Up, MAP, (30, 31));
    c.wait_frames(128).unwrap();
    assert!(!c.snapshot().unwrap().ui.text_window_open);
    assert!(!c.has_pending_script_work());
    assert!(event(&c, "EVENT_MN_N2_KETTLE_WELCOME"));
    assert!(!event(&c, CAUGHT));
    walk(&mut c, &runtime, (21, 12));
    assert!(visible(&mut c));
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the Devil's Kettle branch"]
fn devils_kettle_controller_refusal_run_hidden_continue_and_physical_retry() {
    let (root, runtime, mut c) = setup(true, true);
    enter(&mut c, &runtime);
    let bag = c.shell.shell.session().state().bag.clone();
    ask(&mut c, false);
    settle(&mut c, "refused optional approach");
    assert!(visible(&mut c));
    assert_eq!(c.shell.shell.session().state().bag, bag);
    battle(&mut c);
    super::rochester::flee(&mut c);
    settle(&mut c, "native RUN retreat");
    assert!(!event(&c, CAUGHT) && !visible(&mut c));
    c = continue_save(root, runtime.clone(), &mut c);
    assert!(!visible(&mut c));
    leave(&mut c, &runtime);
    enter(&mut c, &runtime);
    assert!(visible(&mut c));
    battle(&mut c);
    super::rochester::flee(&mut c);
    settle(&mut c, "native retry complete");
    assert!(!event(&c, CAUGHT));
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the Devil's Kettle branch"]
fn devils_kettle_controller_capture_dex_continue_and_permanent_removal() {
    let (root, runtime, mut c) = setup(true, true);
    enter(&mut c, &runtime);
    let path = super::authored_route_fixture::reached_save_path(
        "devils-kettle-reached-before-capture.crystalsave",
    );
    c.save(&path).expect("actual walked falls checkpoint");
    super::authored_route_fixture::cleanup_reached_save(&path);
    battle(&mut c);
    capture(&mut c);
    assert!(event(&c, CAUGHT) && !visible(&mut c));
    let state = c.shell.shell.session().state();
    assert!(state.pokedex.has_caught("KETTLURK"));
    assert_eq!(state.bag.quantity(&runtime.data().items["MASTER_BALL"]), 0);
    assert!(
        state
            .storage
            .party
            .pokemon
            .iter()
            .flatten()
            .any(|p| p.species.id == "KETTLURK")
    );
    c = continue_save(root, runtime.clone(), &mut c);
    assert!(event(&c, CAUGHT) && !visible(&mut c));
    leave(&mut c, &runtime);
    enter(&mut c, &runtime);
    assert!(event(&c, CAUGHT) && !visible(&mut c));
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .storage
            .party
            .pokemon
            .iter()
            .flatten()
            .filter(|p| p.species.id == "KETTLURK")
            .count(),
        1
    );
}

fn capture(c: &mut VisibleShellController) {
    for _ in 0..256 {
        let snapshot = c.snapshot().expect("native capture menus");
        if event(c, CAUGHT) && snapshot.battle.is_none() {
            settle(c, "capture continuation");
            return;
        }
        if let Some(choice) = &c.shell.pending_name_choice {
            if choice.nickname_pages.len() > 1 {
                press(c, GameButton::A);
            } else {
                press(c, GameButton::Down);
                press(c, GameButton::A);
            }
            continue;
        }
        let button = if c.shell.pokedex_menu_open
            || (snapshot.ui.menu.is_none() && snapshot.ui.text.is_some())
            || c.shell.field_pack_action_cursor.is_some()
            || c.shell.ball_cursor.is_some()
        {
            GameButton::A
        } else if c.shell.bag_cursor.is_some() {
            GameButton::Right
        } else if let Some(cursor) = &c.shell.battle_action_cursor {
            match cursor.option_index {
                0 | 1 => GameButton::Down,
                3 => GameButton::Left,
                _ => GameButton::A,
            }
        } else {
            GameButton::A
        };
        press(c, button);
    }
    panic!("native Kettlurk capture did not finish");
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the Devil's Kettle branch"]
fn devils_kettle_controller_full_party_selected_pc_capture_and_reentry() {
    let (root, runtime, mut c) = setup_storage(true, true, true);
    // Six native partners, the fourth PC box and one ball are declared setup.
    // No storage, party, bag, position, flag, battle or RNG writes below.
    let before = c.shell.shell.session().state().storage.clone();
    enter(&mut c, &runtime);
    battle(&mut c);
    capture(&mut c);
    assert!(event(&c, CAUGHT) && !visible(&mut c));
    let state = c.shell.shell.session().state();
    assert_eq!(state.current_pc_box, 3);
    assert_eq!(state.storage.party, before.party);
    for (index, original) in before.pc_boxes.iter().enumerate() {
        if index != 3 {
            assert_eq!(&state.storage.pc_boxes[index], original);
        }
    }
    let boxed = state.storage.pc_boxes[3].pokemon[0]
        .as_ref()
        .expect("captured in selected PC box");
    assert_eq!(boxed.species.id, "KETTLURK");
    assert_eq!(
        state.storage.pc_boxes[3].pokemon.iter().flatten().count(),
        1
    );
    assert_eq!(state.bag.quantity(&runtime.data().items["MASTER_BALL"]), 0);
    assert!(state.pokedex.has_caught("KETTLURK"));
    let captured = state.storage.clone();
    c = continue_save(root, runtime.clone(), &mut c);
    assert!(event(&c, CAUGHT) && !visible(&mut c));
    assert_eq!(c.shell.shell.session().state().storage, captured);
    leave(&mut c, &runtime);
    enter(&mut c, &runtime);
    assert!(event(&c, CAUGHT) && !visible(&mut c));
    assert_eq!(c.shell.shell.session().state().storage, captured);
}
