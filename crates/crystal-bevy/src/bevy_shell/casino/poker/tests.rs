use crystal_core::input::GameButton::{A, B, Down, Left, Right, Select, Start, Up};

use super::{CARD_TICKS, Card, Game, Hand, Phase, Wallet};

// Ten through king of hearts. The fifth position needs the ace below.
fn almost_royal(wallet: &mut Wallet<'_>) -> Game {
    let mut game = Game::new();
    game.input(Down, wallet);
    game.input(A, wallet);
    game.cards = [9, 10, 11, 12, 14].map(Card);
    game.deck = vec![Card(0)];
    game
}

fn hold_four(game: &mut Game, wallet: &mut Wallet<'_>) {
    for _ in 0..4 {
        game.input(A, wallet);
        game.input(Right, wallet);
    }
}

pub(in crate::bevy_shell::casino) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    let mut coins = 20;
    let mut seed = 714;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = almost_royal(&mut wallet);
    game.tick(CARD_TICKS * 2 + 4);
    let deal = game.render(wallet.coins());
    game.tick(usize::MAX);
    hold_four(&mut game, &mut wallet);
    let hold = game.render(wallet.coins());
    game.input(B, &mut wallet);
    game.tick(CARD_TICKS / 2 + 2);
    let draw = game.render(wallet.coins());
    game.tick(usize::MAX);
    vec![
        ("poker", Game::new().render(20)),
        ("poker-deal", deal),
        ("poker-hold", hold),
        ("poker-draw", draw),
        ("poker-win", game.render(wallet.coins())),
    ]
}

#[test]
fn all_paytable_hands_include_ace_edges_and_do_not_wrap() {
    for (ids, category, amount) in [
        ([11, 10, 0, 9, 12], Hand::Royal, 250),
        ([13, 14, 15, 16, 17], Hand::StraightFlush, 50),
        ([0, 13, 26, 39, 9], Hand::Four, 25),
        ([2, 15, 28, 4, 17], Hand::FullHouse, 9),
        ([26, 35, 37, 31, 38], Hand::Flush, 6),
        ([39, 27, 4, 16, 2], Hand::Straight, 4),
        ([0, 9, 23, 37, 51], Hand::Straight, 4),
        ([8, 21, 34, 12, 14], Hand::Three, 3),
        ([1, 14, 2, 28, 44], Hand::TwoPair, 2),
        ([10, 23, 2, 6, 9], Hand::HighPair, 1),
        ([0, 13, 2, 6, 9], Hand::HighPair, 1),
        ([9, 22, 1, 6, 8], Hand::Nothing, 0),
        ([11, 25, 0, 1, 2], Hand::Nothing, 0),
    ] {
        let cards = ids.map(Card);
        assert_eq!(Hand::evaluate(cards), category, "{ids:?}");
        assert_eq!(category.payout(5), amount * 5);
        let game = Game {
            cards,
            phase: Phase::Result { paid: amount * 5 },
            bet: 5,
            ..Game::new()
        };
        game.render(9999);
    }
}

#[test]
fn a_single_draw_holds_four_and_pays_once_even_when_skipped_or_capped() {
    for (mut coins, expected) in [(20, 1265), (9998, 9999)] {
        let mut seed = 71;
        let mut wallet = Wallet::new(&mut coins, &mut seed);
        let mut game = almost_royal(&mut wallet);
        assert!(!game.input(B, &mut wallet), "skip deal without drawing");
        assert_eq!(game.phase, Phase::Holding);
        hold_four(&mut game, &mut wallet);
        assert!(game.lines(wallet.coins()).contains("B DRAW 1"));
        assert!(!game.input(B, &mut wallet));
        assert_eq!(wallet.coins(), expected);
        assert_eq!(game.remaining, CARD_TICKS);
        assert!(game.lines(wallet.coins()).contains("10H HELD"));
        assert!(!game.lines(wallet.coins()).contains("AH"));
        assert_eq!(game.render(0), game.render(9999));
        let mut skipped = game.clone();
        skipped.input(A, &mut wallet);
        for _ in 0..CARD_TICKS {
            assert!(game.tick(1));
            game.render(wallet.coins());
        }
        assert!(!game.tick(1));
        assert_eq!(skipped, game);
        assert_eq!(Hand::evaluate(game.cards), Hand::Royal);
        game.input(A, &mut wallet);
        assert_eq!(game.phase, Phase::Betting);
        assert!(game.input(B, &mut wallet));
        assert_eq!(wallet.coins(), expected);
    }
}

#[test]
fn empty_wallet_and_uncommitted_exit_do_not_shuffle() {
    let mut seed = 71;
    let mut coins = 0;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    game.input(A, &mut wallet);
    assert_eq!(game, Game::new());
    assert!(game.input(B, &mut wallet));
    assert_eq!(seed, 71);
}

#[test]
fn all_hold_patterns_replace_only_discards_from_the_same_deck() {
    for mask in 0..32 {
        let mut seed = 270;
        let mut coins = 3;
        let mut wallet = Wallet::new(&mut coins, &mut seed);
        let mut game = Game::new();
        for button in [Up, Up, A, A, Select, Start, Left, Right] {
            assert!(!game.input(button, &mut wallet));
        }
        assert_eq!(wallet.coins(), 0);
        assert_eq!(game.cursor, 0);
        assert_eq!(game.phase, Phase::Holding);
        let dealt = game.cards;
        for i in 0..5 {
            if mask & (1 << i) != 0 {
                game.input(A, &mut wallet);
            }
            game.input(Right, &mut wallet);
        }
        assert!(!game.input(B, &mut wallet));
        for (i, card) in game.cards.iter().enumerate() {
            assert_eq!(dealt.contains(card), mask & (1 << i) != 0);
            if game.held[i] {
                assert_eq!(*card, dealt[i]);
            }
        }
        assert_eq!(wallet.coins(), Hand::evaluate(game.cards).payout(3));
        game.tick(usize::MAX);
        assert!(game.input(B, &mut wallet));
    }
}
