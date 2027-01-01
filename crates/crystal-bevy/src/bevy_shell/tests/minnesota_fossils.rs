//! Explicit access/party fixtures; every choice, gift and retry uses input.
#[path = "minnesota_fossil_lab.rs"]
mod lab;

use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;

use super::super::{
    VisibleShellController, mark_runtime_snapshot_dirty, visible_field_dialog_pages,
    visible_start_menu_entries,
};
use super::interior_life::fixture;
use super::minnesota_research_access::choices;
use super::northstar_dialogue::canonical_pages;
use super::northstar_ice_lair::choice;
use super::r10_gallery::continue_save;
use super::winona::{at, load, press};

fn event(c: &VisibleShellController, name: &str) -> bool {
    c.shell
        .shell
        .session()
        .state()
        .flags
        .is_event_flag_set(name)
        .expect("fossil event")
}

fn quantity(c: &VisibleShellController, item: &str) -> u16 {
    c.shell
        .shell
        .session()
        .state()
        .bag
        .quantity(&c.shell.shell.runtime().data().items[item])
}

pub(super) fn finish(c: &mut VisibleShellController) {
    for _ in 0..128 {
        c.wait_frames(64).expect("fossil text presentation");
        if let Some(name) = &c.shell.pending_name_choice {
            if name.nickname_pages.len() > 1 {
                press(c, GameButton::A);
            } else {
                if name.selected != 1 {
                    press(c, GameButton::Down);
                }
                press(c, GameButton::A);
            }
            continue;
        }
        let s = c.snapshot().expect("fossil conversation");
        assert!(
            s.ui.pending_yes_no.is_none(),
            "answer fossil choices explicitly"
        );
        if !s.ui.text_window_open && !c.has_pending_script_work() {
            return;
        }
        press(c, GameButton::A);
    }
    panic!("fossil conversation did not release input");
}

pub(super) fn talk(c: &mut VisibleShellController, facing: GameButton, answers: &[bool]) {
    press(c, facing);
    press(c, GameButton::A);
    for answer in answers {
        choice(c, *answer);
    }
    finish(c);
}

fn restoration_fixture(root: &AssetRoot, runtime: &CrystalRuntime) -> VisibleShellController {
    if runtime.data().maps.contains_key("MnRochesterFossilLab") {
        fixture(root, runtime, "MnRochesterFossilLab", (3, 5))
    } else {
        fixture(root, runtime, "MnRochester", (20, 11))
    }
}

pub(super) fn hunter_approach(runtime: &CrystalRuntime) -> ((i16, i16), GameButton) {
    let hunter = runtime.data().maps["MnR01C00R00"]
        .objects
        .iter()
        .find(|actor| actor.script == "MnFossilBluff")
        .expect("fossil hunter");
    match (hunter.x, hunter.y) {
        (26, 14) => ((26, 15), GameButton::Up),
        (39, 21) => ((40, 21), GameButton::Left),
        position => panic!("unreviewed fossil hunter position {position:?}"),
    }
}

fn select_fossil(c: &mut VisibleShellController, fossil: Option<&str>) {
    for _ in 0..16 {
        c.wait_frames(128).expect("fossil offer");
        let page = c.snapshot().expect("fossil menu");
        assert!(page.ui.pending_yes_no.is_none(), "offer both fossils by name");
        if let Some(rows) = choices::menu_rows(c) {
            assert_eq!(rows, ["SPIRE", "LENS"]);
            choices::select(c, fossil);
            finish(c);
            return;
        }
        press(c, GameButton::A);
    }
    panic!("the hunter never offered the two fossils");
}

pub(super) fn take_fossil(c: &mut VisibleShellController, facing: GameButton, fossil: &str) {
    press(c, facing);
    press(c, GameButton::A);
    select_fossil(c, Some(fossil));
}

pub(super) fn leave_bluff(c: &mut VisibleShellController, runtime: &CrystalRuntime) {
    // Retrace the eastern stair. A direct path west crosses the cave at (36, 19).
    for tile in [(26, 16), (31, 16), (31, 18), (39, 18), (39, 20), (39, 24)] {
        super::rochester::trail(c, runtime, tile);
        at(c, "MnR01C00R00", tile);
    }
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the original Basin fossil offer"]
fn prior_fossil_prompts_remain_valid_continue_points() {
    let (_, runtime) = load();
    let data = runtime.data();
    for (script, page, label) in [
        ("MnFossilBluff", 4, "MnFossilSlabText"),
        ("MnFossilBluff", 7, "MnFossilLensChoiceText"),
        ("MnFossilBluff", 10, "MnFossilLensConfirmText"),
        ("MnFossilSpireConfirm", 0, "MnFossilSpireConfirmText"),
    ] {
        data.validate_saved_text_reference("active_text_label", label)
            .expect("saved hunter page");
        data.validate_saved_script_command_payload_reference(
            "text_events",
            script,
            page,
            "writetext",
            &[label.to_owned()],
        )
        .expect("saved hunter text command");
        data.validate_saved_script_command_payload_reference(
            "pending_yes_no",
            script,
            page + 1,
            "yesorno",
            &[],
        )
        .expect("saved hunter prompt");
    }
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the cliff fossil hunter"]
fn fossil_hunter_cliff_conversation_and_route_remain_accessible() {
    let (root, runtime) = load();
    let map = &runtime.data().maps["MnR01C00R00"];
    let hunter = map
        .objects
        .iter()
        .find(|actor| actor.script == "MnFossilBluff")
        .expect("fossil hunter");
    assert_eq!((hunter.x, hunter.y), (26, 14));

    // The starting position and escort are fixtures; all subsequent travel,
    // dialogue, and fossil choices use the production controller.
    let mut c = fixture(&root, &runtime, "MnR01C00R00", (40, 21));
    let mut partner = runtime
        .data()
        .create_pokemon("POUCHID", 10, Dv::default())
        .expect("Minnesota escort");
    partner.item = Some("SMOKE_BALL".into());
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);

    // Climb from the lower road via the relocated stair, beside the new cave
    // mouth. This must not warp into the cave or require a field move.
    super::rochester::trail(&mut c, &runtime, (39, 20));
    at(&mut c, "MnR01C00R00", (39, 20));
    super::rochester::trail(&mut c, &runtime, (39, 18));
    at(&mut c, "MnR01C00R00", (39, 18));
    super::rochester::trail(&mut c, &runtime, (26, 15));
    at(&mut c, "MnR01C00R00", (26, 15));
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    let expected_pages = canonical_pages(&runtime, "MnR01C00R00", "MnFossilOfferText");
    let speech = expected_pages.join(" ").replace('\n', " ");
    for detail in [
        "two fossils",
        "steps",
        "ROCHESTER lab",
        "revive",
        "Which fossil would you like?",
    ] {
        assert!(
            speech.contains(detail),
            "the hunter must explain {detail:?}: {speech}"
        );
    }
    let presentation = c
        .shell
        .shell
        .presentation_snapshot()
        .expect("hunter opens fossil offer");
    assert_eq!(
        visible_field_dialog_pages(&presentation, &c.shell).expect("hunter's native pages"),
        expected_pages,
        "the installed fossil offer must match all authored pages"
    );
    for (index, expected) in expected_pages.iter().enumerate() {
        c.wait_frames(64).expect("fossil page presentation");
        let page = c.snapshot().expect("hunter dialogue");
        let text = page.ui.text.expect("hunter's visible page");
        assert_eq!(text.label, "MnFossilOfferText");
        assert_eq!(text.asm_text.as_deref(), Some(expected.as_str()));
        if index + 1 < expected_pages.len() {
            press(&mut c, GameButton::A);
        }
    }
    select_fossil(&mut c, None);
    assert!(!event(&c, "EVENT_MN_FOSSIL_CHOSEN"));

    take_fossil(&mut c, GameButton::Up, "LENS");
    assert!(event(&c, "EVENT_MN_FOSSIL_CHOSEN"));
    assert_eq!(quantity(&c, "LENS_FOSSIL"), 1);
    leave_bluff(&mut c, &runtime);
    for tile in [(0, 24), (63, 24)] {
        super::rochester::trail(&mut c, &runtime, tile);
        at(&mut c, "MnR01C00R00", tile);
    }
    press(&mut c, GameButton::Start);
    assert!(c.snapshot().expect("Start after route").ui.menu.is_some());
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with Minnesota fossil research"]
fn fossils_controller_both_choices_decline_persist_and_restored_exchange() {
    let (root, r) = load();
    let (approach, facing) = hunter_approach(&r);
    for (fossil, selected, other) in [
        ("SPIRE", "SPIRE_FOSSIL", "LENS_FOSSIL"),
        ("LENS", "LENS_FOSSIL", "SPIRE_FOSSIL"),
    ] {
        let mut c = fixture(&root, &r, "MnR01C00R00", approach);
        press(&mut c, facing);
        press(&mut c, GameButton::A);
        select_fossil(&mut c, None);
        assert!(!event(&c, "EVENT_MN_FOSSIL_CHOSEN"));
        assert!(!event(&c, "EVENT_MN_FOSSIL_CHOSE_LENS"));
        assert_eq!(quantity(&c, selected), 0);
        assert_eq!(quantity(&c, other), 0);
        take_fossil(&mut c, facing, fossil);
        assert!(event(&c, "EVENT_MN_FOSSIL_CHOSEN"));
        assert_eq!(event(&c, "EVENT_MN_FOSSIL_CHOSE_LENS"), fossil == "LENS");
        assert_eq!(quantity(&c, selected), 1);
        assert_eq!(quantity(&c, other), 0);
        c = continue_save(root.clone(), r.clone(), &mut c);
        talk(&mut c, facing, &[]);
        assert_eq!(quantity(&c, selected), 1);
        assert_eq!(quantity(&c, other), 0);
    }
    // Separate declared restoration fixtures, not an earned restoration claim.
    for lens in [true, false] {
        let mut c = fixture(&root, &r, "MnR01C00R00", approach);
        {
            let state = c.shell.shell.session_mut().state_mut();
            for flag in [
                "EVENT_MN_FOSSIL_CHOSEN",
                if lens {
                    "EVENT_MN_TRILUME_RESTORED"
                } else {
                    "EVENT_MN_SIPHLET_RESTORED"
                },
            ] {
                state
                    .flags
                    .set_event_flag(flag, true)
                    .expect("restored fossil fixture");
            }
            state
                .flags
                .set_event_flag("EVENT_MN_FOSSIL_CHOSE_LENS", lens)
                .expect("choice fixture");
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        let other = if lens { "SPIRE_FOSSIL" } else { "LENS_FOSSIL" };
        talk(&mut c, facing, &[false]);
        assert!(!event(&c, "EVENT_MN_FOSSIL_EXCHANGED"));
        talk(&mut c, facing, &[true]);
        assert!(event(&c, "EVENT_MN_FOSSIL_EXCHANGED"));
        assert_eq!(quantity(&c, other), 1);
        c = continue_save(root.clone(), r.clone(), &mut c);
        talk(&mut c, facing, &[]);
        assert_eq!(quantity(&c, other), 1);
    }
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with Minnesota fossil research"]
fn fossils_controller_badge_full_party_and_actual_restoration_continue() {
    let (root, r) = load();
    for (species, item) in [("TRILUME", "LENS_FOSSIL"), ("SIPHLET", "SPIRE_FOSSIL")] {
        for (badge, party_count) in [(false, 0), (true, 6), (true, 5)] {
            let mut c = restoration_fixture(&root, &r);
            {
                let state = c.shell.shell.session_mut().state_mut();
                state.badges.johto[0] = badge;
                state
                    .flags
                    .set_engine_flag("ENGINE_ZEPHYRBADGE", badge)
                    .expect("declared badge fixture");
                assert!(
                    state
                        .bag
                        .add_item(&r.data().items[item], 1)
                        .expect("declared specimen")
                );
                for slot in 0..party_count {
                    state.storage.party.pokemon[slot] = Some(
                        r.data()
                            .create_pokemon("POUCHID", 10, Dv::default())
                            .expect("native party fixture"),
                    );
                }
                state.sync_party_from_storage();
            }
            mark_runtime_snapshot_dirty(&mut c.shell);
            // No state, inventory, flags, party, position or RNG writes below.
            talk(&mut c, GameButton::Up, if badge { &[true] } else { &[] });
            let restored = format!("EVENT_MN_{species}_RESTORED");
            if !badge || party_count == 6 {
                assert_eq!(quantity(&c, item), 1);
                assert!(!event(&c, &restored));
                assert_eq!(
                    c.snapshot().expect("retained party").party.slots.len(),
                    party_count
                );
            } else {
                assert_eq!(quantity(&c, item), 0);
                assert!(event(&c, &restored));
                let s = c.snapshot().expect("native restored creature");
                let gift = &s.party.slots[party_count].pokemon;
                assert_eq!(gift.species.id, species);
                assert_eq!(gift.level, 10);
                assert!(c.shell.shell.session().state().pokedex.has_caught(species));
            }
            c = continue_save(root.clone(), r.clone(), &mut c);
            if badge && party_count == 5 {
                talk(&mut c, GameButton::Up, &[]);
                assert_eq!(
                    c.snapshot().expect("no duplicate gift").party.slots.len(),
                    6
                );
                assert_eq!(quantity(&c, item), 0);
            } else {
                assert_eq!(quantity(&c, item), 1);
                assert!(!event(&c, &restored));
            }
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with Minnesota fossil research"]
fn fossils_controller_native_level_34_evolutions_and_continue() {
    let (root, r) = load();
    for (species, evolved) in [("TRILUME", "PANOPLITE"), ("SIPHLET", "OBELURK")] {
        let mut c = restoration_fixture(&root, &r);
        {
            let state = c.shell.shell.session_mut().state_mut();
            state.storage.party.pokemon[0] = Some(
                r.data()
                    .create_pokemon(species, 33, Dv::default())
                    .expect("declared pre-evolution party"),
            );
            state.sync_party_from_storage();
            assert!(
                state
                    .bag
                    .add_item(&r.data().items["RARE_CANDY"], 1)
                    .expect("declared evolution item")
            );
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        // The fixture supplies level33. Actual PACK use must earn level34 and
        // run the native evolution, consume the item and survive Continue.
        press(&mut c, GameButton::Start);
        for _ in 0..8 {
            if visible_start_menu_entries(&c.shell)
                .expect("Start menu")
                .iter()
                .any(|s| s == ">PACK")
            {
                break;
            }
            press(&mut c, GameButton::Down);
        }
        assert!(
            visible_start_menu_entries(&c.shell)
                .expect("PACK selection")
                .iter()
                .any(|s| s == ">PACK")
        );
        press(&mut c, GameButton::A);
        let index = c
            .snapshot()
            .expect("native bag")
            .bag
            .items
            .iter()
            .filter(|item| item.quantity > 0)
            .position(|item| item.item_id == "RARE_CANDY")
            .expect("carried candy");
        for _ in 0..index {
            press(&mut c, GameButton::Down);
        }
        for _ in 0..3 {
            press(&mut c, GameButton::A);
        }
        let mut visible_evolution = false;
        for _ in 0..128 {
            let s = c.snapshot().expect("visible growth and evolution");
            visible_evolution |=
                s.ui.text
                    .as_ref()
                    .and_then(|text| text.asm_text.as_ref())
                    .is_some_and(|text| text.contains("evolved"));
            let state = c.shell.shell.session().state();
            if state.pending_move_learn.is_none()
                && state.pending_move_learn_queue.is_empty()
                && c.shell.field_notice.is_none()
                && c.shell.field_notice_queue.is_empty()
                && c.shell.field_evolution_cancellation.is_none()
                && c.shell.battle_messages.is_empty()
                && c.shell.battle_evolution_cancellations.is_empty()
                && c.shell.special_boundary.is_none()
            {
                break;
            }
            press(&mut c, GameButton::A);
        }
        let s = c.snapshot().expect("native fossil evolution");
        assert_eq!(s.party.slots[0].pokemon.level, 34);
        assert_eq!(quantity(&c, "RARE_CANDY"), 0);
        assert_eq!(s.party.slots[0].pokemon.species.id, evolved);
        assert!(visible_evolution, "native evolution dialogue must complete");
        assert!(c.shell.shell.session().state().pokedex.has_caught(evolved));
        for _ in 0..8 {
            press(&mut c, GameButton::B);
        }
        c = continue_save(root.clone(), r.clone(), &mut c);
        assert_eq!(
            c.snapshot()
                .expect("continued fossil evolution")
                .party
                .slots[0]
                .pokemon
                .species
                .id,
            evolved
        );
    }
}
