use crystal_core::input::GameButton::{A, B, Down, Up};

use super::{Call, Card, FLIP, Game, Hand, Wallet};

// Seven of hearts face up, remaining cards in a specified draw order.
fn table(next: &[u8]) -> Game {
    let mut deck: Vec<_> = (0..52)
        .filter(|&i| i != 6 && !next.contains(&i))
        .map(Card)
        .collect();
    deck.extend(next.iter().rev().copied().map(Card));
    Game {
        bet: 5,
        hand: Some(Hand::new(Card(6), 5, 1)),
        deck,
        frame: FLIP,
    }
}

pub(in crate::bevy_shell::casino) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    let mut game = table(&[48]);
    let mut seed = 18;
    let mut coins = 20;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let call = game.render(20);
    game.input(A, &mut wallet);
    game.tick(9);
    let flip = game.render(wallet.coins());
    game.tick(FLIP);
    vec![
        ("high-low-bet", Game::new().render(20)),
        ("high-low-call", call),
        ("high-low-flip", flip),
        ("high-low-win", game.render(wallet.coins())),
    ]
}

#[test]
fn same_odds_and_art_for_every_hidden_card() {
    let reference = table(&[0]);
    let art = reference.render(20);
    let text = reference.lines(20);
    assert!(text.contains("hidden") && text.contains("24/51 PAY 10"));
    for i in (0..52).filter(|&i| i != 6) {
        let game = table(&[i]);
        assert_eq!(game.lines(20), text);
        assert_eq!(game.render(20), art);
    }
}

#[test]
fn odds_for_both_calls_have_no_rounding_advantage() {
    for base in 1..=11 {
        let deck: Vec<_> = (0..52).filter(|&i| i != base).map(Card).collect();
        for stake in 1..=5 {
            let mut hand = Hand::new(Card(base), stake, 1);
            for call in [Call::Higher, Call::Lower] {
                hand.call = call;
                let odds = hand.odds(&deck);
                assert_eq!(odds.ties, 3);
                assert_eq!(
                    odds.whole * odds.hits + odds.remainder + odds.ties * u32::from(stake),
                    51 * u32::from(stake),
                );
                assert!(odds.remainder < odds.hits);
            }
        }
    }
}

#[test]
fn four_digit_pay_ranges_and_the_wallet_limit_fit_the_board() {
    for call in [Call::Higher, Call::Lower] {
        let mut game = table(&[48]);
        let hand = game.hand.as_mut().expect("starter");
        hand.call = call;
        hand.number = 3;
        hand.stake = 1_003;
        // Two lower ranks have already been seen earlier in the run.
        game.deck.retain(|card| !matches!(card.0, 1 | 2));
        let (status, odds, controls) = game.captions(1_003);
        assert!(odds.contains('-'));
        for text in [status.as_str(), odds.as_str(), controls] {
            assert!(text.len() <= 26, "{text}");
        }
        game.render(1_003);
        let capped = game.lines(9_999);
        assert!(capped.contains("PAY 1003"));
        assert!(!capped.contains("+1 ODDS"));
        game.render(9_999);
    }
}

#[test]
fn skip_and_wait_settle_once_and_banking_never_costs_another_stake() {
    for (next, start, end) in [(19, 20, 20), (0, 20, 15), (48, 20, 25), (48, 9998, 9999)] {
        let mut game = table(&[next]);
        let mut seed = 6;
        let mut coins = start;
        let mut wallet = Wallet::new(&mut coins, &mut seed);
        game.input(A, &mut wallet);
        assert_eq!(wallet.coins(), end);
        let mut skipped = game.clone();
        skipped.input(A, &mut wallet);
        for _ in 0..FLIP {
            game.render(end);
            assert!(game.tick(1));
        }
        assert!(!game.tick(usize::MAX));
        assert_eq!(game, skipped);
        assert_eq!(game.deck.len(), 50);
        if next == 19 {
            assert!(game.lines(end).contains("TIE   RETURNED 5"));
        }
        assert!(!game.input(B, &mut wallet));
        assert!(game.input(B, &mut wallet));
        assert_eq!(wallet.coins(), end);
    }
}

#[test]
fn new_starter_and_three_successive_calls_use_one_deck() {
    let mut coins = 20;
    let mut seed = 54;
    let mut wallet = Wallet::new(&mut coins, &mut seed);
    let mut game = Game::new();
    game.input(Up, &mut wallet);
    game.input(A, &mut wallet);
    let hand = game.hand.as_ref().expect("active hand");
    assert!((2..=12).contains(&hand.base.rank()));
    assert!(!game.deck.contains(&hand.base));
    assert_eq!(game.deck.len(), 51);
    assert_eq!(wallet.coins(), 20);

    let mut game = table(&[8, 5, 9]);
    for (i, key) in [Up, Down, Up].into_iter().enumerate() {
        game.input(key, &mut wallet);
        game.input(A, &mut wallet);
        game.tick(usize::MAX);
        assert_eq!(game.deck.len(), 50 - i);
        let balance = wallet.coins();
        game.render(balance);
        game.input(A, &mut wallet);
        assert_eq!(wallet.coins(), balance);
        assert_eq!(game.hand.is_some(), i < 2);
    }
}
