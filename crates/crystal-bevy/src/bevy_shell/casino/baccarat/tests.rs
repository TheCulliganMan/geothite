use crystal_core::input::GameButton::{A, B, Left, Right, Up};

use super::{Bet, Card, Deal, Game, STEP, Wallet, banker_draws, points, score};

fn draw(order: &[u8]) -> Deal {
    Deal::draw(order.iter().rev().copied().map(Card).collect())
}

pub(in crate::bevy_shell::casino) fn previews() -> Vec<(&'static str, Vec<u8>)> {
    let mut game = Game::new();
    let mut frames = vec![("baccarat-bet", game.render(20))];
    let mut deal = draw(&[0, 13, 1, 15, 5, 3]);
    deal.paid = game.bet.credit(deal.winner(), game.stake);
    game.deal = Some(deal);
    game.tick(4 * STEP + 6);
    frames.push(("baccarat-draw", game.render(21)));
    game.tick(usize::MAX);
    frames.push(("baccarat-result", game.render(21)));
    frames
}

#[test]
fn natural_stops_both_hands_and_totals_wrap() {
    for rank in 9..13 {
        assert_eq!(points(Card(rank)), 0);
    }
    let natural = draw(&[7, 13, 0, 25]);
    assert_eq!(natural.winner(), Bet::Player);
    assert_eq!(natural.cards.len(), 4);
    assert_eq!(draw(&[3, 20, 10, 22]).winner(), Bet::Banker);
    let tie = draw(&[8, 20, 9, 13]);
    assert_eq!(tie.winner(), Bet::Tie);
    for bet in Bet::ALL {
        let credit = bet.credit(tie.winner(), 5);
        assert_eq!(credit, if bet == Bet::Tie { 45 } else { 5 });
    }
    let both = draw(&[0, 13, 1, 15, 5, 7]);
    assert_eq!(both.cards.len(), 6);
    assert_eq!(score(&both.cards, Bet::Banker), 2);
}

#[test]
fn banker_observes_player_third_card_or_stand() {
    let rows = [
        "0123456789",
        "0123456789",
        "0123456789",
        "012345679",
        "234567",
        "4567",
        "67",
        "",
        "",
        "",
    ];
    for total in 0u8..10 {
        assert_eq!(banker_draws(total, None), total <= 5);
        for third in 0..10 {
            assert_eq!(
                banker_draws(total, Some(third)),
                rows[usize::from(total)].contains(char::from(b'0' + third))
            );
        }
    }
    let only_banker = draw(&[5, 13, 10, 16, 32]);
    assert_eq!(only_banker.cards.len(), 5);
    assert_eq!(only_banker.cards[4].0, Bet::Banker);
}

#[test]
fn stake_once_skip_without_a_second_payment_and_preserve_cap() {
    for start in [0, 1, 20, 9999] {
        let mut coins = start;
        let mut seed = 5;
        let mut wallet = Wallet::new(&mut coins, &mut seed);
        let mut game = Game::new();
        game.input(Left, &mut wallet);
        assert_eq!(game.bet, Bet::Tie);
        game.input(Right, &mut wallet);
        for _ in 0..6 {
            game.input(Up, &mut wallet);
        }
        assert_eq!(game.stake, start.clamp(1, 5));
        game.input(A, &mut wallet);
        if start == 0 {
            assert!(game.deal.is_none());
            assert_eq!(wallet.coins(), 0);
            continue;
        }
        let winner = game.deal.as_ref().expect("funded hand").winner();
        let expected = (start - game.stake + game.bet.credit(winner, game.stake)).min(9999);
        assert_eq!(game.lines(0), game.lines(9999), "no early disclosure");
        assert_eq!(game.render(0), game.render(9999));
        let mut normal = game.clone();
        while normal.tick(1) {
            normal.render(expected);
        }
        assert!(!game.input(A, &mut wallet));
        assert_eq!(game, normal);
        assert!(!game.tick(usize::MAX));
        game.input(A, &mut wallet);
        assert!(game.input(B, &mut wallet));
        assert_eq!(wallet.coins(), expected);
    }
}
