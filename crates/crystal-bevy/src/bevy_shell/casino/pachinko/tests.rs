use crystal_core::input::GameButton::{A, B, Down, Left, Right, Up};
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::{BONUS, Cue, Game, Wallet, board};

// Reproduce a straight launch with both outer bells already lit.
fn middle_bell() -> (Game, u64) {
    let seed = (0..4096)
        .find(|&seed| {
            let mut seed = seed;
            let mut coins = 1;
            Wallet::new(&mut coins, &mut seed).draw(121) == 60
        })
        .expect("a centered plunger draw");
    let mut game = Game::new();
    game.bells = 0b101;
    (game, seed)
}

pub(in crate::bevy_shell::casino) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    let (mut game, mut seed) = middle_bell();
    let mut coins = 20;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let aiming = game.render(wallet.coins());
    game.input(A, &mut wallet);
    let shot = game.shot.as_ref().expect("shot in play");
    let hit = shot
        .track
        .frames
        .iter()
        .position(|frame| frame.lit == board::ALL)
        .expect("the center bell rings");
    game.tick(hit + 2);
    let bouncing = game.render(wallet.coins());
    game.tick(usize::MAX);
    vec![
        ("pachinko", aiming),
        ("pachinko-bell", bouncing),
        ("pachinko-bonus", game.render(wallet.coins())),
    ]
}

#[test]
fn aim_and_power_change_the_physical_path_without_charging() {
    let mut coins = 8;
    let mut seed = 99;
    let mut game = Game::new();
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    for _ in 0..10 {
        game.input(Left, &mut wallet);
        game.input(Down, &mut wallet);
    }
    assert_eq!((game.aim, game.power), (-4, 1));
    let low = board::release(game.aim, game.power, 0, 0);
    for _ in 0..10 {
        game.input(Up, &mut wallet);
    }
    let high = board::release(game.aim, game.power, 0, 0);
    for _ in 0..10 {
        game.input(Right, &mut wallet);
    }
    assert_eq!((game.aim, game.power), (4, 5));
    let right = board::release(game.aim, game.power, 0, 0);
    assert!(low.frames[5].x > high.frames[5].x);
    assert!(right.frames[5].x > board::START.0);
    assert_eq!(game.take_cue(), Some(Cue::Select));
    assert_eq!(game.take_cue(), None);
    assert!(!game.tick(1));
    assert_eq!((coins, seed), (8, 99));
}

#[test]
fn gate_is_where_the_visible_ball_stops_and_bells_are_reachable() {
    let mut lit = 0;
    let mut gates = [false; 9];
    for aim in -4..=4 {
        for power in 1..=5 {
            for offset in [-60, -30, 0, 30, 60] {
                let track = board::release(aim, power, offset, 0);
                let end = track.frames.last().expect("final ball position");
                if let Some(index) = track.gate {
                    gates[index] = true;
                    assert_eq!(end.y, board::LANDING);
                    assert_eq!(usize::from((end.x - board::LEFT) / board::WIDTH), index);
                    lit |= end.lit;
                } else {
                    assert!(end.y < board::LANDING);
                }
            }
        }
    }
    assert_eq!(lit, board::ALL);
    assert!(gates[4]);
    assert!(gates.iter().zip(board::GATES).any(|(&hit, pay)| hit && pay == 0));
}

#[test]
fn complete_bank_pays_once_on_launch_and_unlights_after_the_bonus() {
    let (mut game, mut seed) = middle_bell();
    let mut coins = 10;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    assert!(!game.input(A, &mut wallet));
    assert_eq!(game.take_cue(), Some(Cue::Launch));
    let shot = game.shot.as_ref().expect("shot in play");
    let gate = shot.track.gate.expect("the shot lands");
    let expected = 9 + BONUS + board::GATES[gate];
    assert_eq!(wallet.coins(), expected);
    assert_eq!(game.visible_bells(), 0b101);
    assert!(!game.lines(expected).contains("PAID"));
    let mut skipped = game.clone();
    let mut terminal = game.clone();
    assert!(!skipped.input(B, &mut wallet));
    assert!(terminal.text_turn());
    assert!(!terminal.text_turn());
    assert_eq!(terminal, skipped);
    assert!(!game.tick(0));
    let mut rang = false;
    while game.tick(1) {
        if game.shot.as_ref().is_some_and(|shot| shot.running()) {
            rang |= game.take_cue() == Some(Cue::Bumper);
        }
    }
    assert!(rang);
    assert_eq!(game, skipped);
    assert_eq!(game.take_cue(), Some(Cue::Bonus));
    assert_eq!(game.visible_bells(), 0);
    assert!(game.lines(expected).contains("3 BELLS +3"));
    assert!(game.input(B, &mut wallet));
    assert_eq!(wallet.coins(), expected);
}

#[test]
fn last_coin_and_case_limit_do_not_trap_the_player() {
    for initial in [0, GAME_CORNER_MAX_COINS] {
        let mut coins = initial;
        let mut seed = 1;
        let mut wallet = Wallet::new(&mut coins, &mut seed);
        let mut game = Game::new();
        assert!(!game.input(A, &mut wallet));
        assert!(game.shot.is_none());
        assert!(game.input(B, &mut wallet));
        assert_eq!((coins, seed), (initial, 1));
    }

    let (mut game, mut seed) = middle_bell();
    let mut coins = GAME_CORNER_MAX_COINS - 1;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    game.input(A, &mut wallet);
    game.input(A, &mut wallet);
    assert_eq!(wallet.coins(), GAME_CORNER_MAX_COINS);
    assert!(game.lines(wallet.coins()).contains("PAID 2"));
    let settled = game.clone();
    game.input(A, &mut wallet);
    assert_eq!(game, settled);
    assert!(game.input(B, &mut wallet));
}

#[test]
fn losing_the_last_coin_cannot_launch_another_ball() {
    for mut seed in 0..256 {
        let mut coins = 1;
        let mut wallet = Wallet::new(&mut coins, &mut seed);
        let mut game = Game::new();
        game.input(A, &mut wallet);
        game.text_turn();
        if wallet.coins() > 0 {
            continue;
        }
        assert_eq!(game.take_cue(), Some(Cue::Drain));
        assert!(game.lines(0).contains("DRAIN   LOST 1"));
        let settled = game.clone();
        assert!(!game.input(A, &mut wallet));
        assert_eq!(game, settled);
        assert!(game.input(B, &mut wallet));
        assert_eq!(wallet.coins(), 0);
        return;
    }
    panic!("expected at least one drain in the seeded launch range");
}
