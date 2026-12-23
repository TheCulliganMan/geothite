//! Explicit local placement followed only by production inputs and Continue.
use crystal_core::input::GameButton;

use super::super::VisibleShellController;
use super::authored_route_fixture::indoor_walk;
use super::duluth_story::{finish, fixture_at, save_path};

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn adena_answers_from_the_original_cabin_post() {
    let (root, runtime) = super::badge_trails::load();
    let room = &runtime.data().maps["MnRyansHouse"];
    assert_eq!(room.objects[0].script, "MN_RYAN");
    let actor = &room.objects[1];
    assert_eq!((actor.x, actor.y), (3, 5));
    assert_eq!(actor.sprite, "SPRITE_MN_CABIN_ADENA");
    assert_eq!(actor.spritemovedata, "SPRITEMOVEDATA_STANDING_DOWN");
    let bank = runtime.runtime_file("gfx/sprites/mn_cabin_adena.2bpp").expect("six poses");
    assert_eq!(bank.len(), 6 * 64);
    let mut c = super::interior_life::fixture_at_tile(&root, &runtime, "MnRyansHouse", (3, 6));
    let text = super::interior_life::talk(&mut c, (3, 5));
    assert!(text.contains("ADENA") && text.contains("falls"), "{text}");
}

fn press(c: &mut VisibleShellController, button: GameButton) {
    c.press(button).expect("production cabin input");
    c.wait_frames(24).expect("presentation");
    assert_eq!(c.shell.last_error, None);
}
fn at(c: &mut VisibleShellController, map: &str, tile: (i16, i16)) {
    let s = c.snapshot().expect("native position");
    assert_eq!(s.overworld.map_name, map);
    assert_eq!((s.overworld.tile.x, s.overworld.tile.y), tile);
}

/// Local art fixture. Start on the tile facing Ryan, check the welcome and
/// both replies in isolation, then hold the actual encounter for rendering.
pub(super) fn entrance(c: &mut VisibleShellController) -> anyhow::Result<()> {
    use crystal_core::models::Dv;

    let lead = c.shell.runtime.data().create_pokemon("VOYAGEAR", 86, Dv::default())?;
    let state = c.shell.shell.session_mut().state_mut();
    state.storage.party.pokemon[0] = Some(lead);
    state.sync_party_from_storage();
    let invitation = super::interior_life::talk(c, (6, 3));
    anyhow::ensure!(invitation.contains("LEAGUE"), "missing Ryan's invitation");
    c.shell.shell.session_mut().state_mut().hall_of_fame.count = 1;
    super::super::mark_runtime_snapshot_dirty(&mut c.shell);
    for yes in [false, true] {
        press(c, GameButton::Right);
        press(c, GameButton::A);
        super::dialogue_overhaul::answer(c, yes);
        if !yes {
            finish(c);
            at(c, "MnRyansHouse", (5, 3));
            anyhow::ensure!(c.snapshot()?.battle.is_none(), "declined match began");
        }
    }
    for _ in 0..32 {
        if c.snapshot()?.battle.is_some() {
            return Ok(());
        }
        press(c, GameButton::A);
    }
    anyhow::bail!("the accepted cabin battle did not start")
}

fn enter(c: &mut VisibleShellController) {
    for _ in 0..8 {
        if c.snapshot().expect("entrance").overworld.map_name == "MnRyansHouse" {
            at(c, "MnRyansHouse", (5, 6));
            return;
        }
        press(c, GameButton::Up);
    }
    panic!("real bank door never entered Ryan's house");
}

#[test]
#[ignore = "requires the published external Ryan's house pack"]
fn ryans_house_controller_enters_talks_reads_sign_exits_both_carpets_and_continues() {
    let (root, runtime, mut c) =
        fixture_at("MnR11C00R00", (23, 24), [false; 8], false, false, false);
    let initial = c.shell.shell.session().state().clone();
    enter(&mut c);
    indoor_walk(&mut c, &runtime, (5, 3));
    press(&mut c, GameButton::Right);
    press(&mut c, GameButton::A);
    let text = c
        .snapshot()
        .expect("Ryan speaking")
        .ui
        .text
        .expect("native dialogue");
    assert_eq!(text.label, "MN_RYANText");
    assert!(text.asm_text.expect("visible text").contains("RYAN"));
    press(&mut c, GameButton::Down);
    at(&mut c, "MnRyansHouse", (5, 3));
    finish(&mut c);
    let save = save_path("ryans-house-interior");
    c.save(&save).expect("inside save");
    c = VisibleShellController::load_save(root.clone(), runtime.clone(), save, None)
        .expect("Continue indoors");
    at(&mut c, "MnRyansHouse", (5, 3));
    for x in [5, 6] {
        indoor_walk(&mut c, &runtime, (x, 6));
        for _ in 0..8 {
            if c.snapshot().expect("exit").overworld.map_name == "MnR11C00R00" {
                break;
            }
            press(&mut c, GameButton::Down);
        }
        at(&mut c, "MnR11C00R00", (23, 22));
        if x == 5 {
            enter(&mut c);
        }
    }
    indoor_walk(&mut c, &runtime, (26, 23));
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    let text = c
        .snapshot()
        .expect("sign")
        .ui
        .text
        .expect("actual readable sign");
    assert!(text.asm_text.expect("sign text").contains("RYAN'S HOUSE"));
    finish(&mut c);
    indoor_walk(&mut c, &runtime, (23, 24));
    let save = save_path("ryans-house-porch");
    c.save(&save).expect("bank save");
    c = VisibleShellController::load_save(root, runtime, save, None).expect("Continue outdoors");
    at(&mut c, "MnR11C00R00", (23, 24));
    let state = c.shell.shell.session().state();
    // Map transitions materialize temporary false entries; compare the actual
    // event/engine values, including every key on either side of Continue.
    for flag in state
        .flags
        .event_flags
        .keys()
        .chain(initial.flags.event_flags.keys())
    {
        assert_eq!(
            state.flags.is_event_flag_set(flag),
            initial.flags.is_event_flag_set(flag),
            "event {flag}"
        );
    }
    for flag in state
        .flags
        .engine_flags
        .keys()
        .chain(initial.flags.engine_flags.keys())
    {
        assert_eq!(
            state.flags.is_engine_flag_set(flag),
            initial.flags.is_engine_flag_set(flag),
            "engine {flag}"
        );
    }
    assert_eq!(state.badges, initial.badges);
    assert_eq!(state.storage.party, initial.storage.party);
    assert_eq!(state.bag, initial.bag);
    assert_eq!(state.money, initial.money);
}
