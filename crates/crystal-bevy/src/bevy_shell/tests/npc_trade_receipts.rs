//! Player-scale output from the live LCD and keyboard schedule, with no manual
//! changes to the party, confirmation state or presentation clock.
use std::path::Path;

use bevy::prelude::{App, Assets, Image, KeyCode, Mut};
use image::RgbaImage;

use crate::bevy_shell::tests::{
    menu_render_test_app, pokemon_overworld_context_canvas_scaled,
    press_key_for_runtime_hotkey_app, tile_animation_app,
};
use crate::bevy_shell::{BevyRuntimeShell, VisiblePcConfirmation, VisibleShellController};

pub(super) fn frame(shell: &BevyRuntimeShell) -> u16 {
    shell
        .npc_trade_reveal
        .as_ref()
        .expect("active trade reveal")
        .frame
}

fn shell(app: &App) -> &BevyRuntimeShell {
    app.world().resource::<BevyRuntimeShell>()
}

fn capture(app: &mut App, dir: &Path, name: &str) -> RgbaImage {
    assert_eq!(shell(app).last_error, None, "{name}");
    let lcd = app
        .world_mut()
        .resource_scope(|world, images: Mut<Assets<Image>>| {
            pokemon_overworld_context_canvas_scaled(world, &images, 4)
        });
    assert_eq!(lcd.dimensions(), (160, 144));
    lcd.save(dir.join(format!("{name}.png")))
        .expect("native trade LCD");
    image::imageops::resize(&lcd, 640, 576, image::imageops::FilterType::Nearest)
        .save(dir.join(format!("{name}-4x.png")))
        .expect("player-scale trade LCD");
    lcd
}

fn tap(app: &mut App, key: KeyCode) {
    press_key_for_runtime_hotkey_app(app, key);
    app.update();
    assert_eq!(shell(app).last_error, None);
}

fn controller(mut app: App) -> VisibleShellController {
    VisibleShellController {
        shell: app
            .world_mut()
            .remove_resource()
            .expect("return trade controller"),
    }
}

pub(super) fn no_match(c: VisibleShellController, dir: &Path) -> VisibleShellController {
    let mut app = tile_animation_app(c.shell);
    app.update();
    capture(&mut app, dir, "00-no-match");
    controller(app)
}

pub(super) fn only_partner(c: VisibleShellController, dir: &Path) -> VisibleShellController {
    let mut app = menu_render_test_app(c.shell);
    app.update();
    tap(&mut app, KeyCode::KeyZ);
    tap(&mut app, KeyCode::KeyZ);
    let choice = shell(&app).yes_no_cursor.as_ref().expect("confirm the only partner");
    assert_eq!(choice.option_index, 1);
    capture(&mut app, dir, "solo-confirm");
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::KeyZ);
    if frame(shell(&app)) != 264 {
        tap(&mut app, KeyCode::KeyX);
    }
    assert_eq!(frame(shell(&app)), 264);
    capture(&mut app, dir, "solo-receipt");
    tap(&mut app, KeyCode::KeyZ);
    assert!(shell(&app).npc_trade_reveal.is_none());
    controller(app)
}

pub(super) fn exchange(c: VisibleShellController, dir: &Path) -> VisibleShellController {
    let original = c.shell.shell.snapshot().expect("before selection").party;
    let mut app = menu_render_test_app(c.shell);
    app.update();
    assert!(matches!(
        shell(&app).pc_confirmation.as_ref(),
        Some(VisiblePcConfirmation::NpcTrade(_))
    ));
    capture(&mut app, dir, "01-offer");

    tap(&mut app, KeyCode::KeyZ);
    assert!(shell(&app).party_menu_open);
    assert_eq!(shell(&app).party_cursor, 1);
    capture(&mut app, dir, "02-party");

    tap(&mut app, KeyCode::KeyZ);
    let Some(VisiblePcConfirmation::NpcTradeExchange(pending)) =
        shell(&app).pc_confirmation.as_ref()
    else {
        let state = shell(&app);
        panic!("missing final confirmation: party={} row={} text={} action={:?} boundary={:?}",
            state.party_menu_open, state.party_cursor, state.field_text_consumed_a,
            state.last_action_status, state.special_boundary);
    };
    assert_eq!(pending.party_index, 1);
    let trade_id = pending.trade_id.clone();
    let choice = shell(&app).yes_no_cursor.as_ref().expect("default No");
    assert_eq!(choice.option_index, 1);
    capture(&mut app, dir, "03-confirm");
    tap(&mut app, KeyCode::ArrowUp);
    let choice = shell(&app).yes_no_cursor.as_ref().expect("Yes");
    assert_eq!(choice.option_index, 0);
    capture(&mut app, dir, "03-yes");
    let pending = shell(&app).shell.snapshot().expect("before final A");
    assert_eq!(pending.party, original);
    assert!(!pending.script_events.completed_trades.contains(&trade_id));

    press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    let committed = shell(&app).shell.snapshot().expect("exchange");
    assert!(committed.script_events.completed_trades.contains(&trade_id));
    assert_eq!(
        shell(&app).special_boundary.as_ref().map(|b| b.label.as_str()),
        Some("MnNpcTradeReveal")
    );
    if !crate::bevy_shell::northstar_opening::prefers_reduced_motion() {
        assert!(frame(shell(&app)) <= 1);
        let mut previous = capture(&mut app, dir, "04-send");
        let sequence = dir.join("sequence");
        std::fs::create_dir_all(&sequence).expect("trade sequence directory");
        previous.save(sequence.join("000.png")).expect("first frame");
        for (target, name) in [
            (55, "05-recall"),
            (94, "06-transit"),
            (114, "07-crossing"),
            (177, "08-arrival"),
            (228, "09-welcome"),
            (264, "10-receipt"),
        ] {
            for _ in frame(shell(&app))..target {
                app.update();
                let tick = frame(shell(&app));
                if tick.is_multiple_of(3) {
                    let lcd = app.world_mut().resource_scope(|world, images: Mut<Assets<Image>>| {
                        pokemon_overworld_context_canvas_scaled(world, &images, 4)
                    });
                    lcd.save(sequence.join(format!("{tick:03}.png"))).expect("trade animation");
                }
            }
            assert_eq!(frame(shell(&app)), target);
            let lcd = capture(&mut app, dir, name);
            assert!(lcd != previous, "{name} must replace the previous trade view");
            previous = lcd;
        }
    } else {
        assert_eq!(frame(shell(&app)), 264);
        capture(&mut app, dir, "10-receipt");
    }
    for _ in 0..20 {
        app.update();
    }
    assert_eq!(frame(shell(&app)), 264, "receipt waits for a separate input");
    tap(&mut app, KeyCode::KeyX);
    assert!(shell(&app).npc_trade_reveal.is_none());
    capture(&mut app, dir, "11-return");
    let after = shell(&app).shell.snapshot().expect("after receipt");
    assert_eq!(after.party, committed.party);
    controller(app)
}
