//! The Route 20 officer's challenge and first battle menu, without a player save.
use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton::{A, Right};
use crystal_core::models::Dv;
use crystal_core::state::BattleMemory;
use crystal_runtime::CrystalRuntime;

use super::super::{BevyRuntimeShell, RenderedTilesetArt, mark_runtime_snapshot_dirty};
use super::brainerd_guide::capture;
use super::duluth_story::press;
use super::held_picnic::at_battle_menu;
use super::interior_life::fixture;
use super::{battle_render_regression_app, render_live_battle_canvas_for_test};

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn beacon_trainer_route_twenty_introduction_and_battle() -> Result<()> {
    let pack = PathBuf::from(env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?);
    let frames = env::var_os("CRYSTAL_GRANDSTAND_CAPTURE").map(PathBuf::from);
    let root = AssetRoot::new(pack.parent().context("pack directory")?);
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(pack)?,
    )?;
    let mut controller = fixture(&root, &runtime, "MnR20C00R00", (10, 43));
    let trainer = controller.snapshot()?.trainer;
    controller.shell.shell.add_party_pokemon(
        "BOREALYNX",
        42,
        None,
        None,
        &trainer.player_name,
        trainer.player_id,
        Dv::default(),
    )?;
    mark_runtime_snapshot_dirty(&mut controller.shell);
    press(&mut controller, Right);
    for (index, page) in [
        "First lesson at\nthe academy was",
        "WAIT. WAYWOLF's\nstill sitting.",
        "Time for battle\npractice. MOVE!",
    ]
    .into_iter()
    .enumerate()
    {
        press(&mut controller, A);
        let text = controller.snapshot()?.ui.text.context("officer dialogue")?;
        assert_eq!(text.asm_text.as_deref(), Some(page));
        controller = capture(
            controller,
            frames.as_deref(),
            &format!("route20-intro-{}.png", index + 1),
        );
    }

    // The cursor exists during Parker's challenge, before either send-out.
    for _ in 0..32 {
        if at_battle_menu(&controller) {
            break;
        }
        press(&mut controller, A);
    }
    assert!(at_battle_menu(&controller));
    let battle = controller.snapshot()?.battle.context("first battle menu")?;
    assert_eq!(battle.enemy_pokemon.nickname, "WAYWOLF");
    let state = controller.shell.shell.session().state();
    let BattleMemory::Trainer { enemy_party, .. } = &state.battle else {
        panic!("expected the Route 20 officer's trainer battle");
    };
    let team = enemy_party
        .iter()
        .map(|member| (member.species.id.as_str(), member.level))
        .collect::<Vec<_>>();
    assert_eq!(
        team,
        [("WAYWOLF", 42), ("LATCHQUILL", 42), ("DOUBLEHEX", 41)]
    );

    let mut app = battle_render_regression_app(controller.shell);
    app.update();
    app.update();
    let world = app.world_mut();
    assert_eq!(world.resource::<BevyRuntimeShell>().last_error, None);
    let panels = &world.resource::<RenderedTilesetArt>().battle_panels;
    assert!(panels.sides.iter().all(Option::is_some));
    let lcd = render_live_battle_canvas_for_test(world, "Route 20 officer");
    if let Some(directory) = frames {
        lcd.save(directory.join("route20-battle.png"))?;
    }
    Ok(())
}
