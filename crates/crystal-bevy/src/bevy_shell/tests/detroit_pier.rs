//! A real Old Rod bite earns tackle once. Returning rangers can take the lesson too.
use std::path::PathBuf;

use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::{
    PendingScriptPartySelection, VisibleFishingPhase, VisibleShellController,
    mark_runtime_snapshot_dirty,
};
use super::interior_life::fixture;
use super::minneapolis::capture;
use super::native_city_ports::city_port;
use super::northstar_ice_lair::{choice, event, page, talk, walk};
use super::r10_gallery::{continue_save, settle};
use super::rochester::flee;
use super::winona::{at, press, travel};

const TOWN: &str = "MnDetroitLakes";
const CABIN: &str = "MnDetroitLakesCanoeCabin";
const BITE: &str = "EVENT_MN_DETROIT_BITE";
const PAID: &str = "EVENT_MN_DETROIT_TACKLE";
const NOTES: &str = "EVENT_MN_LAKE_OBSERVATIONS_REWARDED";
const TIP: (i16, i16) = (17, 28);

fn cast(c: &mut VisibleShellController) {
    for attempt in 0..64 {
        press(c, GameButton::Select);
        assert!(c.shell.visible_fishing_animation.is_some());
        for _ in 0..512 {
            if c.shell
                .visible_fishing_animation
                .as_ref()
                .is_some_and(|a| a.phase == VisibleFishingPhase::AwaitText)
            {
                break;
            }
            c.wait_frames(1).expect("rod animation");
        }
        for _ in 0..128 {
            if c.snapshot().expect("cast result").battle.is_some() {
                assert!(event(c, BITE));
                assert!(!event(c, PAID));
                flee(c);
                at(c, TOWN, TIP);
                return;
            }
            if c.shell.visible_fishing_animation.is_none()
                && c.shell.field_notice.is_none()
                && !c.has_pending_script_work()
            {
                break;
            }
            press(c, GameButton::A);
        }
        assert!(!event(c, BITE), "misses cannot earn the tackle");
        c.wait_frames(17 + attempt % 11).expect("idle at the pier");
    }
    panic!("no Old Rod bite at the Detroit Lakes pier");
}

fn begin_lesson(c: &mut VisibleShellController) {
    assert_eq!(c.snapshot().expect("lesson party").party.slots.len(), 1);
    choice(c, true);
    for _ in 0..16 {
        if c.shell.pending_script_party_selection.is_some() {
            break;
        }
        press(c, GameButton::A);
    }
    assert!(matches!(
        &c.shell.pending_script_party_selection,
        Some(PendingScriptPartySelection::MoveTutor { move_id, reminder: false, .. })
            if move_id == "ICE_BEAM"
    ));
    assert!(
        c.shell.party_menu_open,
        "party picker closed, {:?}",
        c.shell.last_audio_events
    );
}

// Party and move sprites live above the field canvas used for the pier.
fn picker(mut c: VisibleShellController, frame: &str) -> VisibleShellController {
    let snapshot = c.snapshot().expect("picker scene");
    assert!(!super::super::scene_dialog_surface_active(
        &snapshot, &c.shell
    ));
    if std::env::var_os("POKEGEAR_PC_RENDER_DIR").is_some() {
        let mut app = super::menu_render_test_app(c.shell);
        app.update();
        app.update();
        super::save_live_menu_lcd_for_test(app.world_mut(), frame);
        c.shell = app.world_mut().remove_resource().expect("tutor shell");
        assert_eq!(c.shell.last_error, None);
    }
    c
}

fn finish_lesson(c: &mut VisibleShellController) {
    page(c, "MnPierIceDoneText");
    settle(c, "finish ICE BEAM lesson");
    let after = c.snapshot().expect("tutored partner");
    assert!(
        after.party.slots[0]
            .pokemon
            .moves
            .iter()
            .any(|m| m.name == "ICE_BEAM")
    );
}

#[test]
#[ignore = "requires CRYSTAL_WEST_PACK"]
fn west_detroit_pier_bite_tackle_and_ranger_return() -> anyhow::Result<()> {
    let path = PathBuf::from(std::env::var_os("CRYSTAL_WEST_PACK").expect("western towns pack"));
    let root = AssetRoot::new(path.parent().expect("pack folder"));
    let r = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(path)?,
    )?;
    let data = r.data();
    // Sol's offered species must actually be able to take this lesson.
    let sol = &data.npc_trades["NPC_TRADE_MN_MOORHEAD"];
    assert_eq!(sol.nickname, "BLOOM");
    assert_eq!(sol.offered_species, "THAWBONNET");
    // Route 16's Stembolt is level 32. Keep the four ordinary moves so
    // the cabin uses the normal forget-a-move prompt for this trade.
    let mut partner = data.create_pokemon(&sol.offered_species, 32, Default::default())?;
    partner.nickname.clone_from(&sol.nickname);
    assert_eq!(partner.moves.len(), 4);
    assert!(!partner.moves.iter().any(|m| m.name == "ICE_BEAM"));
    partner.item = Some("SMOKE_BALL".into());
    let lures = |c: &VisibleShellController| {
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&data.items["LURE_BALL"])
    };

    // Only starting inventory, partner and earlier ranger progress are fixtures.
    for (road, start, ranger) in [
        ("MnR15C00R00", (0, 24), false),
        ("MnR19C00R01", (25, 8), true),
    ] {
        let mut c = fixture(&root, &r, road, start);
        let state = c.shell.shell.session_mut().state_mut();
        let mut visitor = partner.clone();
        if ranger {
            // Also cover an open move slot on an existing survey save.
            visitor.moves.truncate(3);
        }
        assert!(state.storage.party.add_pokemon(visitor));
        state.sync_party_from_storage();
        if ranger {
            state.flags.set_event_flag(NOTES, true)?;
        } else {
            assert!(state.bag.add_item(&data.items["OLD_ROD"], 1).expect("rod"));
            state.registered_key_item = Some("OLD_ROD".into());
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        c.wait_frames(32)?;

        if ranger {
            travel(&mut c, GameButton::Down, "MnR19DetroitGate", (4, 1));
            walk(&mut c, &r, (4, 6));
            travel(&mut c, GameButton::Down, TOWN, (25, 4));
        } else {
            travel(&mut c, GameButton::Left, TOWN, (47, 18));
            walk(&mut c, &r, (20, 29));
            talk(&mut c, GameButton::Right);
            page(&mut c, "MN_DETROIT_DOCK_ANGLERText");
            settle(&mut c, "pier directions");
            assert!(!event(&c, BITE) && !event(&c, PAID));
            walk(&mut c, &r, TIP);
            press(&mut c, GameButton::Left);
            at(&mut c, TOWN, TIP);
            c = capture(c, "CRYSTAL_WEST_FRAMES", "detroit-pier")?;
            cast(&mut c);
            assert_eq!(lures(&c), 0);
            walk(&mut c, &r, (20, 29));
            talk(&mut c, GameButton::Right);
            page(&mut c, "MnPierPrizeText");
            c = continue_save(root.clone(), r.clone(), &mut c);
            assert!(event(&c, PAID));
            assert_eq!(lures(&c), 3);
            talk(&mut c, GameButton::Right);
            page(&mut c, "MnPierReturnText");
            settle(&mut c, "return to the angler");
            assert_eq!(lures(&c), 3);
        }
        let (outside, inside) = city_port(&r, TOWN, CABIN);
        walk(&mut c, &r, outside);
        travel(&mut c, GameButton::Up, CABIN, inside);
        walk(&mut c, &r, (3, 4));
        talk(&mut c, GameButton::Up);
        if ranger {
            page(&mut c, "MN_DETROIT_CANOE_HOSTVisit0Text");
        } else {
            page(&mut c, "MnPierIceAskText");
            choice(&mut c, false);
            page(&mut c, "MnPierBloomText");
            c = capture(c, "CRYSTAL_WEST_FRAMES", "detroit-cabin")?;
            settle(&mut c, "decline the lesson");
            talk(&mut c, GameButton::Up);
            page(&mut c, "MnPierIceAskText");
        }
        begin_lesson(&mut c);
        if !ranger {
            c = picker(c, "detroit-party.png");
            press(&mut c, GameButton::B);
            settle(&mut c, "cancel at party selection");
            assert!(
                !c.snapshot()?.party.slots[0]
                    .pokemon
                    .moves
                    .iter()
                    .any(|m| m.name == "ICE_BEAM")
            );
            talk(&mut c, GameButton::Up);
            page(&mut c, "MnPierIceAskText");
            begin_lesson(&mut c);
        }
        press(&mut c, GameButton::A);
        assert!(c.shell.pc_confirmation.is_some() || c.shell.special_boundary.is_some());
        if !ranger {
            for _ in 0..24 {
                if c.shell.party_move_cursor.is_some() {
                    break;
                }
                c.wait_frames(128)?;
                press(&mut c, GameButton::A);
            }
            assert!(c.shell.party_move_cursor.is_some());
            c = picker(c, "detroit-moves.png");
        }
        finish_lesson(&mut c);
        walk(&mut c, &r, inside);
        travel(&mut c, GameButton::Down, TOWN, outside);
        assert_eq!(event(&c, BITE), !ranger);
        assert_eq!(event(&c, PAID), !ranger);
        assert_eq!(lures(&c), if ranger { 0 } else { 3 });
    }
    Ok(())
}
