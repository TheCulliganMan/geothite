use crystal_core::input::GameButton;
use crystal_core::input::GameButton::{A, B, Down, Left, Right, Select, Start, Up};
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::{AURORA, Cue, Game, Phase, Wallet};

impl Game {
    pub(in crate::bevy_shell::casino) fn preview_tap(&self) -> Option<GameButton> {
        let position = self.ball.position();
        if self.ball.in_lane() || self.ball.velocity().y <= 0.0 || position.y < 106.0 {
            return None;
        }
        let right = position.x >= 56.5;
        (self.flippers[usize::from(right)] == 0).then_some(if right { Right } else { Left })
    }
}

#[test]
fn an_early_tap_buffers_one_full_stroke_and_cannot_cross_a_drain() {
    let mut game = Game::new();
    game.phase = Phase::Live;
    game.ball = super::Ball::launch(2, 8);
    game.tap(0);
    game.tick(11);
    game.tap(0);
    game.tap(0);
    assert_eq!(game.queued, [true, false]);
    game.tick(4);
    assert_eq!(game.flippers, [1, 0]);
    assert_eq!(game.queued, [false; 2]);
    game.tick(11);
    game.tap(0);
    game.drain();
    assert_eq!(game.queued, [false; 2]);
    assert_eq!(game.flippers, [0; 2]);
}

pub(in crate::bevy_shell::casino) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    let mut coins = 14;
    let mut seed = 123;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    let ready = game.render(wallet.coins(), Default::default());
    game.input(A, &mut wallet);
    game.tick(32);
    let live = game.render(wallet.coins(), Default::default());
    for star in 0..3 {
        game.flashes[star] = 0;
        game.hit(star);
    }
    game.input(Left, &mut wallet);
    game.tick(4);
    vec![
        ("pinball", ready),
        ("pinball-live", live),
        ("pinball-aurora", game.render(wallet.coins(), Default::default())),
    ]
}

#[test]
fn one_wager_three_balls_then_exactly_one_acknowledged_payment() {
    let mut coins = 1;
    let mut seed = 19;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    for n in 1..=3 {
        assert_eq!(game.number, n);
        assert!(!game.input(A, &mut wallet));
        assert_eq!(game.take_cue(), Some(Cue::Launch));
        assert_eq!(game.take_cue(), None);
        assert_eq!(game.phase, Phase::Live);
        assert_eq!(wallet.coins(), 0);
        game.tick(1_400);
        if game.bonus.is_some() {
            game.input(B, &mut wallet);
            game.input(A, &mut wallet);
            game.tick(1_400);
        }
        assert_ne!(game.phase, Phase::Live);
        assert_eq!(game.take_cue(), Some(Cue::Drain));
    }
    assert_eq!(game.phase, Phase::Finish);
    game.score = 2_999;
    assert!(!game.tick(usize::MAX));
    assert_eq!(wallet.coins(), 0);
    assert!(!game.input(A, &mut wallet));
    assert_eq!(wallet.coins(), 59);
    assert_eq!(game.take_cue(), Some(Cue::Win));
    assert!(game.input(B, &mut wallet));
    assert_eq!(wallet.coins(), 59);
}

#[test]
fn bonus_preserves_the_main_shot_and_the_book_survives_cash_out() {
    let mut coins = 1;
    let mut seed = 19;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    game.input(A, &mut wallet);
    game.tick(5);
    let shot = game.ball;
    for target in [3, 4, 5, 0, 3, 5] {
        game.mission_hit(target);
    }
    assert_eq!(game.book.caught, 3);
    assert_eq!(game.phase, Phase::Launch);
    game.input(A, &mut wallet);
    assert_eq!(game.phase, Phase::Live);
    game.input(Select, &mut wallet);
    let reading = game.clone();
    assert!(!game.tick(180));
    assert_eq!(game, reading);
    game.input(B, &mut wallet);
    game.hit(3);
    game.hit(4);
    game.hit(5);
    assert_eq!(game.phase, Phase::Return(true));
    assert_eq!(game.ball, shot);
    assert_eq!(game.number, 1);
    assert_eq!(game.book.cleared, 1);
    assert_eq!(wallet.coins(), 0);
    let book = game.book;
    assert!(game.input(B, &mut wallet));
    assert_eq!(wallet.coins(), 70);
    assert_eq!(game.book, book);
}

#[test]
fn pause_preserves_the_shot_and_early_exit_honors_both_caps() {
    let mut coins = GAME_CORNER_MAX_COINS - 2;
    let mut seed = 19;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    game.input(A, &mut wallet);
    game.score = 80_000;
    assert_eq!(game.due(0), 200);
    game.input(Start, &mut wallet);
    let paused = game.clone();
    assert!(!game.tick(999));
    assert!(!game.text_turn());
    assert_eq!(paused, game);
    assert_eq!(game.due(wallet.coins()), 3);
    assert!(game.input(B, &mut wallet));
    assert_eq!(wallet.coins(), GAME_CORNER_MAX_COINS);
    assert_eq!(game.score, 0);
}

#[test]
fn three_distinct_stars_start_a_timed_multiplier() {
    let mut game = Game::new();
    game.hit(0);
    game.hit(0);
    assert_eq!(game.score, 100);
    game.hit(2);
    assert_eq!(game.aurora, 0);
    game.hit(1);
    assert_eq!(game.take_cue(), Some(Cue::Bonus));
    assert_eq!(game.aurora, AURORA);
    assert_eq!(game.stars, 0);
    assert_eq!(game.score, 550);
    game.hit(3);
    assert_eq!(game.score, 650);
    game.drain();
    assert!(!game.tick(100));
    assert_eq!(game.aurora, AURORA);
}

#[test]
fn no_free_launch_and_text_turns_never_debit_a_second_coin() {
    let mut coins = 0;
    let mut seed = 19;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    game.input(A, &mut wallet);
    assert_eq!(game, Game::new());
    wallet.pay(1);
    for button in [Left, Right, A, B, Up, A, Down] {
        game.input(button, &mut wallet);
        game.tick(1);
        game.text_turn();
        assert_eq!(game.render(wallet.coins(), Default::default()).len(), 160 * 144 * 4);
    }
    assert_eq!(game.phase, Phase::Live);
    assert_eq!(wallet.coins(), 0);
    assert!(game.lines(0, Default::default()).contains("UP WAIT"));
}
