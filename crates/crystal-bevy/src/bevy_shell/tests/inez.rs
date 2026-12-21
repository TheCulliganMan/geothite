//! Stationary Battle Club interaction, independent of player saves.
use std::path::PathBuf;

use anyhow::{Context, Result};
use bevy::prelude::{Assets, Image, Mut};
use crystal_core::input::GameButton::{A, B, Down, Right, Up};
use crystal_core::models::Dv;
use crystal_runtime::RuntimeBattleKind;

use crate::bevy_shell::tests::{
    badge_trails::load, interior_life::fixture, menu_render_test_app,
    pokemon_overworld_context_canvas_scaled, winona::press,
};
use crate::bevy_shell::{BevyRuntimeShell, VisibleShellController, mark_runtime_snapshot_dirty};

const COACH: &str = "MN_MP_CLUB_COACH_INEZ";
const CLUB: &str = "MnMinneapolisBattleClub";

fn capture(c: VisibleShellController, label: &str) -> Result<VisibleShellController> {
    let Some(dir) = std::env::var_os("INEZ_CAPTURE_DIR") else {
        return Ok(c);
    };
    let dir = PathBuf::from(dir);
    std::fs::create_dir_all(&dir)?;
    let mut app = menu_render_test_app(c.shell);
    app.update();
    app.update();
    let image = app
        .world_mut()
        .resource_scope(|world, images: Mut<Assets<Image>>| {
            pokemon_overworld_context_canvas_scaled(world, &images, 1)
        });
    image.save(dir.join(format!("{label}.png")))?;
    let shell = app
        .world_mut()
        .remove_resource::<BevyRuntimeShell>()
        .context("club shell")?;
    assert_eq!(shell.last_error, None);
    Ok(VisibleShellController { shell })
}

fn ask(c: &mut VisibleShellController) -> Result<()> {
    press(c, A);
    for _ in 0..8 {
        c.wait_frames(128)?;
        let s = c.snapshot()?;
        assert!(s.battle.is_none(), "battle before consent");
        if s.ui.pending_yes_no.is_some() && c.shell.yes_no_cursor.is_some() {
            // The question must actually own the cursor, including on the
            // last page of a conversation.
            press(c, Down);
            if c.shell
                .yes_no_cursor
                .as_ref()
                .is_some_and(|v| v.option_index == 1)
            {
                press(c, Up);
                return Ok(());
            }
        }
        press(c, A);
    }
    anyhow::bail!("coach did not offer a choice")
}

#[test]
#[ignore = "requires Headwaters in MN_BADGE_TRAILS_PACK"]
fn inez_club_consent() -> Result<()> {
    let (root, runtime) = load();
    let room = &runtime.data().maps[CLUB];
    let coach = room
        .objects
        .iter()
        .find(|o| o.script == COACH)
        .context("coach")?;
    assert_eq!((coach.x, coach.y, coach.radius), (14, 10, 0));
    let flag = &room.trainer_scripts[COACH].event_flag;
    let mut c = fixture(&root, &runtime, CLUB, (12, 10));
    let state = c.shell.shell.session_mut().state_mut();
    for (name, level) in [("KINDLIT", 13), ("PINIT", 12)] {
        let partner = runtime.data().create_pokemon(name, level, Dv::default())?;
        assert!(state.storage.party.add_pokemon(partner));
    }
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    press(&mut c, Right);
    c.wait_frames(32)?;
    let s = c.snapshot()?;
    assert_eq!((s.overworld.tile.x, s.overworld.tile.y), (13, 10));
    assert!(s.battle.is_none() && s.ui.pending_yes_no.is_none());
    let state = c.shell.shell.session().state();
    let party = state.storage.party.clone();
    let bag = state.bag.clone();
    let money = state.money;
    for cancel in [false, true] {
        ask(&mut c)?;
        if cancel {
            press(&mut c, B);
        } else {
            press(&mut c, Down);
            press(&mut c, A);
        }
        c.wait_frames(32)?;
        let s = c.snapshot()?;
        assert!(s.ui.pending_yes_no.is_none() && s.battle.is_none());
        assert!(!c.has_pending_script_work());
        let state = c.shell.shell.session().state();
        assert_eq!(state.storage.party, party);
        assert_eq!(state.bag, bag);
        assert_eq!(state.money, money);
        assert!(!state.flags.is_event_flag_set(flag)?);
    }
    ask(&mut c)?;
    c = capture(c, "prompt")?;
    press(&mut c, A);
    for _ in 0..8 {
        c.wait_frames(64)?;
        if c.snapshot()?.battle.is_some() {
            break;
        }
        assert!(c.snapshot()?.ui.pending_yes_no.is_none());
        press(&mut c, A);
    }
    let battle = c.snapshot()?.battle.context("coach accepted")?;
    assert!(
        matches!(battle.kind, RuntimeBattleKind::Trainer { ref trainer_id, .. } if trainer_id == COACH)
    );
    let state = c.shell.shell.session().state();
    assert!(state.is_double_battle());
    assert!(!state.flags.is_event_flag_set(flag)?);
    assert_eq!(battle.enemy_party.len(), 2);
    for (mon, species) in battle.enemy_party.iter().zip(["SODCALF", "VANECHICK"]) {
        assert_eq!(mon.species.id, species);
        assert_eq!(mon.level, 12);
        assert!(!mon.moves.is_empty());
        for mv in &mon.moves {
            assert!(
                runtime.data().learnsets[species]
                    .iter()
                    .any(|entry| entry.0 <= 12 && entry.1 == mv.name)
            );
        }
        println!("{} Lv{} {:?}", species, mon.level, mon.moves);
    }
    let _ = capture(c, "doubles")?;
    Ok(())
}
