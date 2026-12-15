use crystal_core::input::GameButton::{A, B, Left, Right, Up};

use super::{Bet, Game, POCKETS, SPIN, Spin, Wallet};

#[test]
fn all_wagers_are_reachable_and_pay_the_same_total_over_one_wheel() {
    let mut game = Game::new();
    let mut coins = 20;
    let mut random = 17;
    let mut wallet = Wallet::new(&mut coins, &mut random);
    for index in 0..17 {
        let bet = game.bet;
        assert_eq!(bet.step(true).step(false), bet);
        if index >= 4 {
            assert_eq!(bet, Bet::Number(index - 4));
        }
        let hits = POCKETS.iter().filter(|&&n| bet.covers(n)).count() as u16;
        assert_eq!(hits * bet.multiplier(), 12);
        if bet.covers(0) {
            assert_eq!(bet, Bet::Number(0));
        }
        game.input(Right, &mut wallet);
    }
    assert_eq!(game, Game::new());
    assert_eq!(wallet.coins(), 20);
}

#[test]
fn skipping_and_waiting_show_the_same_locked_result_and_never_repay() {
    for mut random in 0..64 {
        let mut game = Game::new();
        let mut coins = 12;
        let mut wallet = Wallet::new(&mut coins, &mut random);
        game.input(Up, &mut wallet);
        game.input(A, &mut wallet);
        let pocket = game.spin.as_ref().expect("rolling").pocket;
        let expected = if Bet::Red.covers(POCKETS[pocket]) {
            14
        } else {
            10
        };
        assert_eq!(wallet.coins(), expected);
        let mut regular = game.clone();
        regular.tick(SPIN);
        for button in [Right, Left, Up, B] {
            assert!(!game.input(button, &mut wallet));
        }
        assert_eq!(regular, game);
        game.tick(usize::MAX);
        game.input(A, &mut wallet);
        assert_eq!(game.bet, Bet::Red);
        assert_eq!(wallet.coins(), expected);
        assert!(game.input(B, &mut wallet));
    }
}

#[test]
fn wheel_labels_and_maximum_bets_fit_in_every_sector() {
    let mut game = Game::new();
    game.stake = 5;
    for (pocket, &number) in POCKETS.iter().enumerate() {
        game.bet = Bet::Number(number);
        game.render(9999);
        for frame in [0, 51, 94, SPIN] {
            game.spin = Some(Spin {
                pocket,
                frame,
                paid: 5,
            });
            game.render(9999);
        }
        assert!(game.lines(9999).contains("PAID 5 MAX"));
        game.spin = None;
    }
}
