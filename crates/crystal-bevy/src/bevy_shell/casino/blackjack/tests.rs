use crystal_core::input::GameButton::{A, B, Left, Right, Up};

use super::{CARD_TICKS, Card, Game, Outcome, Phase, Wallet, score};

/// Put known cards on top in deal order. The wallet, deal, controls and
/// settlement are the same ones used by a shuffled hand.
fn deal(wallet: &mut Wallet<'_>, order: &[u8]) -> Game {
    let mut game = Game::new();
    assert!(wallet.bet(game.bet));
    game.deck = order.iter().rev().copied().map(Card).collect();
    game.deal(wallet);
    game
}

pub(in crate::bevy_shell::casino) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    let mut coins = 20;
    let mut seed = 71;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = deal(&mut wallet, &[4, 12, 18, 31, 48, 27]);
    game.tick(2 * CARD_TICKS + 4);
    let flight = game.render(wallet.coins());
    game.tick(usize::MAX);
    let choice = game.render(wallet.coins());
    game.input(Up, &mut wallet);
    game.tick(CARD_TICKS + 5);
    let flip = game.render(wallet.coins());
    game.tick(usize::MAX);
    vec![
        ("blackjack-bet", Game::new().render(20)),
        ("blackjack-deal", flight),
        ("blackjack-play", choice),
        ("blackjack-flip", flip),
        ("blackjack-win", game.render(wallet.coins())),
    ]
}

#[test]
fn shuffled_deal_uses_one_deck_and_even_affordable_stakes() {
    let mut coins = 9;
    let mut seed = 42;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    game.input(Left, &mut wallet);
    assert_eq!(game.bet, 8);
    game.input(Right, &mut wallet);
    assert_eq!(game.bet, 2);
    game.input(A, &mut wallet);
    let mut ids: Vec<_> = game
        .deck
        .iter()
        .chain(&game.player)
        .chain(&game.dealer)
        .map(|c| c.0)
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, (0..52).collect::<Vec<_>>());
    assert_eq!(game.player.len(), 2);
    assert_eq!(game.dealer.len(), 2);

    let mut coins = 1;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    game.input(A, &mut wallet);
    assert_eq!(game, Game::new());
    assert!(game.lines(wallet.coins()).contains("NEED 2 COINS"));
    assert!(game.input(B, &mut wallet));
    assert_eq!(wallet.coins(), 1);
}

#[test]
fn naturals_settle_once_including_push_and_wallet_cap() {
    for (cards, balance, outcome, paid) in [
        ([0, 3, 12, 5], 10, Outcome::Blackjack, 5),
        ([0, 3, 12, 5], 9999, Outcome::Blackjack, 2),
        ([0, 13, 12, 10], 10, Outcome::Push, 2),
        ([9, 0, 8, 10], 10, Outcome::DealerBlackjack, 0),
    ] {
        let mut coins = balance;
        let mut seed = 1;
        let mut wallet = Wallet::new(&mut coins, &mut seed);
        let mut game = deal(&mut wallet, &cards);
        assert_eq!(game.phase, Phase::Settled { outcome, paid });
        assert!(!game.input(A, &mut wallet), "skip to result");
        assert!(game.lines(wallet.coins()).contains(outcome.label()));
        game.render(wallet.coins());
        assert!(game.input(B, &mut wallet));
        assert_eq!(wallet.coins(), balance - 2 + paid);
    }
}

#[test]
fn hole_card_stays_private_until_standing_and_house_keeps_soft_seventeen() {
    let mut coins = 10;
    let mut seed = 1;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut a = deal(&mut wallet, &[8, 0, 7, 5]);
    let mut b = deal(&mut wallet, &[8, 0, 7, 6]);
    for _ in 0..=4 * CARD_TICKS {
        assert_eq!(a.lines(6), b.lines(6));
        assert_eq!(a.render(6), b.render(6));
        a.tick(1);
        b.tick(1);
    }
    assert!(a.lines(6).contains("hidden"));
    a.input(B, &mut wallet);
    b.input(B, &mut wallet);
    a.tick(CARD_TICKS);
    b.tick(CARD_TICKS);
    assert!(a.lines(8).contains("PUSH"));
    assert!(b.lines(8).contains("DEALER WINS"));
    assert_ne!(a.render(8), b.render(8));
    assert_eq!(wallet.coins(), 8);
}

#[test]
fn double_requires_funds_and_only_one_card_then_stands() {
    let mut coins = 4;
    let mut seed = 1;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = deal(&mut wallet, &[4, 12, 18, 31, 48, 27]);
    game.tick(usize::MAX);
    game.input(Up, &mut wallet);
    assert_eq!(game.stake(), 4);
    assert_eq!(game.player.len(), 3);
    assert_eq!(game.dealer.len(), 3);
    assert_eq!(wallet.coins(), 8);
    assert_eq!(
        game.render(8),
        game.render(0),
        "no early reveal in the LCD balance"
    );
    let mut skipped = game.clone();
    skipped.input(A, &mut wallet);
    for _ in 0..3 * CARD_TICKS {
        game.render(wallet.coins());
        game.tick(1);
    }
    assert_eq!(game, skipped);
    game.input(A, &mut wallet);
    assert_eq!(game.stake(), 2);
    assert_eq!(wallet.coins(), 8);

    let mut coins = 3;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = deal(&mut wallet, &[4, 12, 18, 31]);
    game.tick(usize::MAX);
    let before = game.clone();
    game.input(Up, &mut wallet);
    assert_eq!(game, before);
    assert_eq!(wallet.coins(), 1);
}

#[test]
fn aces_demote_after_hits_and_bust_does_not_draw_for_house() {
    let mut coins = 10;
    let mut seed = 1;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = deal(&mut wallet, &[0, 1, 13, 2, 12, 11]);
    game.tick(usize::MAX);
    assert_eq!(score(&game.player), 12);
    assert!(game.lines(wallet.coins()).contains("(12 or 2)"));
    game.input(A, &mut wallet);
    game.tick(usize::MAX);
    assert_eq!(score(&game.player), 12);
    assert!(!game.lines(wallet.coins()).contains("(12 or 2)"));
    game.input(Up, &mut wallet);
    assert_eq!(game.phase, Phase::Playing, "no double after a hit");
    game.input(A, &mut wallet);
    game.tick(usize::MAX);
    assert!(game.lines(wallet.coins()).contains("YOU BUST"));
    assert_eq!(wallet.coins(), 8);
}

#[test]
fn hitting_twenty_one_draws_for_the_house_without_a_natural_bonus() {
    let mut coins = 10;
    let mut seed = 1;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = deal(&mut wallet, &[4, 12, 5, 18, 11, 10]);
    game.tick(usize::MAX);
    game.input(A, &mut wallet);
    game.tick(usize::MAX);
    assert!(game.lines(wallet.coins()).contains("DEALER BUST"));
    assert_eq!(wallet.coins(), 12);
}
