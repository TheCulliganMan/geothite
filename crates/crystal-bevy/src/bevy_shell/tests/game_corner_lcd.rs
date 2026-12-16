//! Isolated machine fixtures at the actual board positions.

use bevy::prelude::{Assets, Image, KeyCode};
use crystal_core::input::GameButton::{A, B, Down, Left, Right, Select, Start, Up};

use super::super::interior_life::collision;
use super::super::{
    menu_render_test_app, press_key_for_runtime_hotkey_app, retained_fullscreen_surface,
};
use super::{ROOM, load, press, ready};
use crate::bevy_shell::{BevyRuntimeShell, RenderedTilesetArt, VisibleShellController, casino};

fn read(controller: &mut VisibleShellController, name: &str) -> (u16, String) {
    let view = controller.snapshot().expect("machine snapshot");
    let text = view.ui.text.expect("machine owns the terminal");
    assert_eq!(text.label, format!("visible-shell:{name}"));
    assert!(view.ui.menu.is_none());
    (view.trainer.coins, text.asm_text.expect("game text"))
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the Minnesota Game Corner"]
fn casino_runners_mark_one_walkable_seat_per_machine() {
    let (_, runtime, _) = load();
    let map = &runtime.data().maps[ROOM];
    let mut machines = map
        .events
        .bg_events
        .iter()
        .filter(|event| matches!(event.script.as_str(), "MnCornerSlots" | "MnCornerCards"))
        .collect::<Vec<_>>();
    assert_eq!(machines.len(), 30);
    let mut star = None;
    let mut diamond = None;
    let mut midway = None;
    crystal_render_api::minnesota_places::draw(ROOM, &mut |print| {
        let at = (print.x as i16, print.y as i16);
        assert_eq!(collision(&runtime, map, at), Some("FLOOR"), "{at:?}");
        let index = machines
            .iter()
            .position(|event| {
                i32::from(event.y) == print.y && (i32::from(event.x) - print.x).abs() == 1
            })
            .expect("a machine alongside this runner");
        let script = &machines.swap_remove(index).script;
        let bank = if print.y >= 10 {
            &mut midway
        } else if script == "MnCornerSlots" {
            &mut star
        } else {
            &mut diamond
        };
        assert_eq!(*bank.get_or_insert(print.inks), print.inks);
    });
    assert!(machines.is_empty());
    assert_ne!(star, diamond);
    assert!(midway.is_some());
    assert_ne!(midway, star);
    assert_ne!(midway, diamond);
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the Minnesota Game Corner"]
fn violet_seats_open_the_matching_midway_cabinet_without_betting() {
    for (at, face, title, label) in [
        ((5, 10), Right, "LOOBIT LOCK", "loobit_lock"),
        ((14, 10), Left, "PARTY RUSH", "party_rush"),
        ((5, 11), Right, "PINBALL", "pinball"),
        ((14, 11), Left, "PACHINKO", "pachinko"),
    ] {
        let mut c = ready(at);
        c.press(face).expect("face machine");
        c.press(A).expect("open floor");
        let (coins, floor) = read(&mut c, "game_corner");
        assert_eq!(coins, 20);
        assert!(floor.contains("MIDWAY ARCADE") && floor.contains(&format!("> {title}")));
        c.press(Start).expect("read rules");
        let (balance, rules) = read(&mut c, "game_corner");
        assert_eq!(balance, 20);
        assert!(rules.starts_with(&format!("{title} RULES")));
        c.press(A).expect("dismiss rules");
        assert_eq!(read(&mut c, "game_corner"), (coins, floor.clone()));
        c.press(A).expect("sit at machine");
        assert_eq!(read(&mut c, label).0, 20);
        c.press(B).expect("back to the same seat");
        assert_eq!(read(&mut c, "game_corner"), (coins, floor));
        c.press(B).expect("leave machine");
        assert!(!c.has_pending_script_work());
    }
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the Minnesota Game Corner"]
fn prize_desk_claims_once_and_respects_cancellation_and_party_capacity() {
    let mut c = ready((5, 11));
    let state = c.shell.shell.session_mut().state_mut();
    state.northstar.arcade.medals = 3;
    state.northstar.arcade.reserve = 100;
    for button in [Right, A, Start, Right, A, A] {
        c.press(button).expect("enter and claim");
    }
    assert_eq!(read(&mut c, "game_corner").0, 120);
    for button in [Right, Right, Right, A, B] {
        c.press(button).expect("cancel Crispip");
    }
    assert_eq!(read(&mut c, "game_corner").0, 120);
    let state = c.shell.shell.session_mut().state_mut();
    let old_party = state.storage.party.clone();
    state.storage.party.pokemon.fill(Some(
        c.shell.runtime.data().create_pokemon("BIRCHIT", 20, Default::default()).expect("fixture"),
    ));
    state.sync_party_from_storage();
    for button in [A, A] {
        c.press(button).expect("try a full team");
    }
    let (coins, screen) = read(&mut c, "game_corner");
    assert_eq!(coins, 120);
    assert!(screen.contains("PARTY FULL"));
    let state = c.shell.shell.session_mut().state_mut();
    state.storage.party = old_party;
    state.sync_party_from_storage();
    for button in [A, A, A] {
        c.press(button).expect("redeem once");
    }
    let (coins, screen) = read(&mut c, "game_corner");
    assert_eq!(coins, 55);
    assert!(screen.contains("ALREADY JOINED"));
    let state = c.shell.shell.session().state();
    assert_eq!(state.northstar.arcade.redeemed, 1);
    assert!(state.storage.party.pokemon.iter().flatten().any(|p| p.nickname == "POPCORN"));
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the Minnesota Game Corner"]
fn pinball_pause_stops_the_ball_and_cash_out_closes_the_wager() {
    let mut c = ready((5, 11));
    for key in [Right, A, A, A, Start] {
        c.press(key).expect("launch and pause");
    }
    let (balance, paused) = read(&mut c, "pinball");
    assert_eq!(balance, 19);
    assert!(paused.contains("PAUSED") && paused.contains("PRIZE +0"));
    c.wait_frames(120).expect("paused clock");
    assert_eq!(read(&mut c, "pinball"), (balance, paused));
    c.press(B).expect("cash out");
    assert_eq!(read(&mut c, "game_corner").0, 19);
    c.press(A).expect("ready a new game");
    let (balance, fresh) = read(&mut c, "pinball");
    assert_eq!(balance, 19);
    assert!(fresh.contains("BALL 1/3  SCORE 0") && fresh.contains("A FIRE"));
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the Minnesota Game Corner"]
fn minnesota_casino_floor_seats_and_all_three_card_games_use_one_case() {
    let mut c = ready((14, 7));
    let act = |c: &mut VisibleShellController, keys: &[crystal_core::input::GameButton]| {
        for &key in keys {
            c.press(key).expect("casino input");
        }
    };
    act(&mut c, &[Left, A]);
    let (coins, floor) = read(&mut c, "game_corner");
    assert_eq!(coins, 20);
    assert!(
        floor.contains("AURORA CASINO") && floor.contains("> DRAW POKER"),
        "{floor}"
    );
    act(&mut c, &[A, Up, A, A, A, Right, Select]);
    let (staked, hand) = read(&mut c, "poker");
    assert_eq!(staked, 18);
    assert!(
        hand.contains(" HELD") && hand.contains("B DRAW 4"),
        "{hand}"
    );
    act(&mut c, &[B, A]);
    let (after_draw, result) = read(&mut c, "poker");
    assert!(
        result.contains("A BETS") && result.contains(" HELD"),
        "{result}"
    );
    assert!(after_draw >= staked);

    act(&mut c, &[B, Right, Up, A, Right, Up, A]);
    let (after_bet, deal) = read(&mut c, "baccarat");
    assert!(deal.contains("BANKER") && deal.contains("A SKIP"), "{deal}");
    act(&mut c, &[Select, A]);
    let (after_baccarat, outcome) = read(&mut c, "baccarat");
    assert_eq!(after_baccarat, after_bet);
    assert!([after_draw - 2, after_draw, after_draw + 2].contains(&after_baccarat));
    assert!(outcome.contains("A BETS") && outcome.contains("PLAYER") && outcome.contains("BANKER"));

    act(&mut c, &[B, Down, A, A, Down]);
    let (before_call, offer) = read(&mut c, "high_low");
    assert_eq!(before_call, after_baccarat);
    assert!(
        offer.contains("hidden") && offer.contains("A FLIP"),
        "{offer}"
    );
    act(&mut c, &[A, A]);
    let (after_call, flip) = read(&mut c, "high_low");
    assert!(!flip.contains("hidden") && after_call >= before_call - 1);
    act(&mut c, &[B, B, Select]);
    assert!(read(&mut c, "game_corner").1.contains("> PACHINKO"));
    act(&mut c, &[Select]);
    let (balance, floor) = read(&mut c, "game_corner");
    assert_eq!(balance, after_call);
    assert!(floor.contains("STARLIGHT CASINO") && floor.contains("> LUCKY DICE"));
    act(&mut c, &[B]);
    assert!(!c.has_pending_script_work());
    let snapshot = c.snapshot().expect("back on the casino aisle");
    assert_eq!(snapshot.trainer.coins, after_call);
    assert_eq!(
        (snapshot.overworld.tile.x, snapshot.overworld.tile.y),
        (14, 7)
    );
    assert!(!snapshot.ui.text_window_open);
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the Minnesota Game Corner"]
fn quick_play_machines_reopen_immediately_after_quitting() {
    for (at, facing, table) in [((5, 6), Right, "slots"), ((14, 6), Left, "card_flip")] {
        let mut c = ready(at);
        c.press(facing).expect("face the machine");
        for _ in 0..2 {
            c.press(A).expect("open quick play");
            assert_eq!(read(&mut c, table).0, 20);
            c.press(B).expect("quit before betting");
            assert!(!c.has_pending_script_work());
            assert!(!casino::active(&c.shell));
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the Minnesota Game Corner"]
fn minnesota_casino_aisle_rejects_unfunded_tables_and_closes_without_a_bet() {
    let mut c = ready((5, 7));
    c.shell.shell.session_mut().state_mut().coins = 1;
    super::mark_runtime_snapshot_dirty(&mut c.shell);
    for key in [Right, A, A] {
        c.press(key).expect("one coin cannot buy a blackjack hand");
    }
    let (coins, floor) = read(&mut c, "game_corner");
    assert_eq!(coins, 1);
    assert!(floor.contains("> BLACKJACK") && floor.contains("NEED MORE COINS"));
    c.press(B).expect("leave with one coin");
    assert!(!c.has_pending_script_work());
    assert_eq!(c.snapshot().expect("wallet after exit").trainer.coins, 1);

    c.shell.shell.session_mut().state_mut().coins = 0;
    super::mark_runtime_snapshot_dirty(&mut c.shell);
    c.press(A).expect("reopen immediately after B");
    assert!(read(&mut c, "game_corner").1.contains("> BLACKJACK"));
    c.press(Select).expect("browse with an empty case");
    c.press(A).expect("an empty case cannot buy a hand");
    let (coins, floor) = read(&mut c, "game_corner");
    assert_eq!(coins, 0);
    assert!(floor.contains("> DRAW POKER") && floor.contains("NEED MORE COINS"));
    c.press(B).expect("leave with an empty case");
    assert!(!c.has_pending_script_work());
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the Minnesota Game Corner"]
fn minnesota_game_corner_keys_update_the_retained_lcd_on_both_banks() {
    use KeyCode::{ArrowDown, ArrowRight, ArrowUp, KeyX, KeyZ, ShiftRight};

    let mut c = ready((5, 6));
    press(&mut c, Right);
    press(&mut c, A);
    let mut app = menu_render_test_app(c.shell);
    app.update();
    for (key, table) in [
        (ArrowDown, "slots"),
        (ShiftRight, "game_corner"),
        (ArrowDown, "game_corner"),
        (KeyZ, "blackjack"),
        (KeyX, "game_corner"),
        (ArrowUp, "game_corner"),
        (ArrowRight, "game_corner"),
        (KeyZ, "roulette"),
        (KeyX, "game_corner"),
        (ArrowDown, "game_corner"),
        (KeyZ, "dice"),
        (KeyX, "game_corner"),
        (ArrowRight, "game_corner"),
        (KeyZ, "poker"),
        (KeyX, "game_corner"),
        (ArrowRight, "game_corner"),
        (KeyZ, "high_low"),
        (KeyX, "game_corner"),
        (ArrowUp, "game_corner"),
        (KeyZ, "baccarat"),
        (KeyX, "game_corner"),
        (ArrowRight, "game_corner"),
        (KeyZ, "loobit_lock"),
        (KeyX, "game_corner"),
        (ArrowDown, "game_corner"),
        (KeyZ, "pinball"),
        (KeyX, "game_corner"),
        (ArrowRight, "game_corner"),
        (KeyZ, "pachinko"),
        (KeyX, "game_corner"),
        (ArrowUp, "game_corner"),
        (KeyZ, "party_rush"),
        (KeyX, "game_corner"),
        (ArrowRight, "game_corner"),
        (ShiftRight, "game_corner"),
        (KeyZ, "card_flip"),
        (ShiftRight, "game_corner"),
        (ArrowUp, "game_corner"),
    ] {
        press_key_for_runtime_hotkey_app(&mut app, key);
        app.update();
        retained_fullscreen_surface(app.world_mut());
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert_eq!(shell.last_error, None, "{key:?} to {table}");
        let (name, text) = casino::lines(shell).expect("table owns input");
        assert_eq!(name, table, "{key:?} gave {text}");
        let art = app.world().resource::<RenderedTilesetArt>();
        let surface = art
            .intro_presented_surface
            .as_ref()
            .expect("full-screen casino");
        let texture = app
            .world()
            .resource::<Assets<Image>>()
            .get(&surface.handle)
            .expect("LCD");
        assert!(texture.data == casino::render(shell), "stale {table} frame");
        assert_eq!(shell.shell.session().state().coins, 20);
    }
    press_key_for_runtime_hotkey_app(&mut app, KeyX);
    app.update();
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert!(!casino::active(shell));
    assert_eq!(shell.last_error, None);
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the Minnesota Game Corner"]
fn minnesota_game_corner_right_bank_roulette_and_dice_need_no_idle_clock() {
    let mut c = ready((14, 6));
    for key in [Left, A, Select, Left, A, Right, Up, A] {
        c.press(key).expect("spin two on black");
    }
    let (coins, rolling) = read(&mut c, "roulette");
    assert!(rolling.contains("BLACK") && rolling.contains("A SKIP"));
    assert!([18, 22].contains(&coins));
    for key in [Start, Select, Left, Up] {
        c.press(key).expect("spin owns input");
    }
    assert_eq!(read(&mut c, "roulette"), (coins, rolling));
    c.press(A).expect("skip animation");
    let (settled, result) = read(&mut c, "roulette");
    assert_eq!(coins, settled);
    assert_eq!(result.contains("PAID 4"), coins == 22);
    assert!(result.contains("A BETS"));
    for key in [B, Down, A, Right, Up, A, A] {
        c.press(key).expect("roll two on seven");
    }
    let (after_dice, result) = read(&mut c, "dice");
    let won = result.contains("B BANK");
    assert_eq!(
        after_dice,
        if won { coins + 10 } else { coins - 2 },
        "{result}"
    );
    if won {
        c.press(B).expect("bank without recrediting");
        assert_eq!(read(&mut c, "dice").0, after_dice);
    }
    c.press(B).expect("return to game picker");
    assert_eq!(read(&mut c, "game_corner").0, after_dice);
    c.press(B).expect("exit");
    assert!(!c.has_pending_script_work());
    let snap = c.snapshot().expect("back in room");
    assert_eq!((snap.overworld.tile.x, snap.overworld.tile.y), (14, 6));
    assert_eq!(snap.trainer.coins, after_dice);
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with the Minnesota Game Corner"]
fn minnesota_game_corner_locks_stakes_and_allows_manual_card_selection() {
    let mut c = ready((5, 6));
    for key in [Right, A, A, Select, B] {
        c.press(key).expect("committed to slots");
    }
    let (coins, prompt) = read(&mut c, "slots");
    assert_eq!(coins, 17);
    assert!(prompt.contains("A STOP REEL"));
    for key in [A, A, A, A, Select, Select, A, A, Right] {
        c.press(key).expect("switch at replay to right card");
    }
    let (coins, choice) = read(&mut c, "card_flip");
    assert!(choice.contains("RIGHT card"));
    c.wait_frames(49).expect("manual selection persists");
    assert_eq!(read(&mut c, "card_flip"), (coins, choice));
    for key in [A, Select, B, Up, Up] {
        c.press(key).expect("choose color");
    }
    let (held, prompt) = read(&mut c, "card_flip");
    assert_eq!(coins, held);
    assert!(prompt.contains("RED pays 6"));
    c.press(A).expect("reveal");
    let (end, result) = read(&mut c, "card_flip");
    assert!(result.contains("A CONTINUE"));
    assert_eq!(end, coins + if result.contains("WIN 6") { 6 } else { 0 });
}
